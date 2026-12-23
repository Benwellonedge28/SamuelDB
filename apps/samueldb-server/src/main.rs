#![forbid(unsafe_code)]

// Independent synthetic host wiring only. Production Core/Registry/StorageMemory
// and transaction adapter are used directly; no EnginePort implementation here.
use samueldb_core::{
    capability::{Capability, CapabilityRequest},
    context::{LocalContext, Namespace, SyntheticPrincipal},
    database::open_volatile,
    database_builder::DatabaseBuilder,
    database_id::HostRootIdentity,
    lifecycle::{CloseDeadline, DrainObservation},
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_model::{
    CheckedText, CreationSpec, DeclaredType, G1vReadRequest, G1vReadResult, G1vWriteRequest,
    ObjectRef, OwnedCreationSpec, RowOrValue, Value, Visibility,
};
use samueldb_numeric::{BigInt, Sign};
use samueldb_platform::{HostDescriptor, HostIdentity, VolatileHost};
use samueldb_registry::{
    Descriptor, LocalScope, Registry, ReviewedStaticRecord, Role, SemanticEvidence,
};
use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
use samueldb_security::{Action, ActionSet, LocalPolicy, ObjectScope, PermissionSet};
use samueldb_storage_api::BoundG1vEncoder;
use samueldb_storage_memory::{MemoryCapacity, MemoryStore, ProviderOwner, SyntheticClock};
use samueldb_transaction::{AdapterBudget, VolatileAdapter};

fn quantities(n: u64) -> Quantities {
    Quantities::ZERO
        .with(Dimension::MemoryBytes, n)
        .with(Dimension::RetainedBytes, n)
        .with(Dimension::InputBytes, n)
        .with(Dimension::OutputBytes, n)
        .with(Dimension::BufferedRows, n)
        .with(Dimension::WorkUnits, n)
        .with(Dimension::NestingDepth, 64)
        .with(Dimension::DurationTicks, 1000)
}
fn ledger() -> ResourceLedger {
    ResourceLedger::new(
        quantities(1_000_000_000)
            .with(Dimension::NestingDepth, 100_000)
            .with(Dimension::DurationTicks, 1_000_000),
    )
}
fn grant(l: &ResourceLedger) -> Result<RequestGrant<'_>> {
    l.admit(Estimate::known(quantities(4_000_000)))
}
fn object<'p, 'a>(l: &'a ResourceLedger, name: &str) -> Result<ObjectRef<'p, 'a>> {
    Ok(ObjectRef::ExactName(CheckedText::from_str(
        name,
        &mut grant(l)?,
    )?))
}
fn integer(l: &ResourceLedger, n: i64) -> Result<Value<'_>> {
    Ok(Value::Integer(BigInt::from_i64(n, &mut grant(l)?)?))
}
fn exact(v: &Value<'_>, n: i64) -> bool {
    let Value::Integer(big) = v else {
        return false;
    };
    let magnitude = n.unsigned_abs();
    let low = magnitude as u32;
    let high = (magnitude >> 32) as u32;
    let expected = if high != 0 {
        &[low, high][..]
    } else if low != 0 {
        &[low][..]
    } else {
        &[][..]
    };
    big.limbs() == expected
        && (n == 0
            || (n > 0 && big.sign() == Sign::Positive)
            || (n < 0 && big.sign() == Sign::Negative))
}
fn require(ok: bool) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(G1vError::refusal(
            ErrorCode::Corrupt,
            OperationPhase::Validation,
        ))
    }
}
fn full_actions() -> ActionSet {
    ActionSet::empty()
        .with(Action::OpenVolatile)
        .with(Action::BeginRead)
        .with(Action::BeginWrite)
        .with(Action::CreateRelation)
        .with(Action::CreateKV)
        .with(Action::Get)
        .with(Action::Scan)
        .with(Action::Put)
        .with(Action::Delete)
        .with(Action::CommitWrite)
}

fn run() -> Result<()> {
    let l = ledger();
    let mut registry = Registry::new(grant(&l)?, 8)?;
    let mut auth = registry.bootstrap()?;
    let boot_view = auth.view()?;
    let scope = LocalScope::from_reviewed_label([7; 16]);
    let ctx = LocalContext::new(
        SyntheticPrincipal::from_host_label([8; 16])?,
        scope,
        Namespace::Main,
        1,
    );
    let desc = Descriptor::local_g1v([9; 32], [10; 32]);
    let owner = ProviderOwner::new();
    let clock = SyntheticClock::new(1);
    let store = MemoryStore::new(
        HostRootIdentity::from_registry_view(&boot_view),
        &owner,
        &clock,
        MemoryCapacity {
            roots: 16,
            pins: 16,
            borrows: 16,
        },
    )?;
    let hdesc = HostDescriptor::local_volatile(HostIdentity::new([3; 16], 1, [4; 32])?);
    let phost = VolatileHost::qualify(
        hdesc,
        hdesc,
        &[samueldb_platform::Capability::VolatileMemory],
    )?;
    let adapter = VolatileAdapter::new(
        store,
        HostRootIdentity::from_registry_view(&boot_view),
        LocalPolicy::new(
            ctx,
            PermissionSet::new(full_actions(), ObjectScope::AllMain),
        ),
        BoundG1vEncoder::new(phost.memory_provider()),
        AdapterBudget {
            catalog_capacity: 8,
            provider_open: quantities(100_000)
                .with(Dimension::NestingDepth, 0)
                .with(Dimension::DurationTicks, 0),
            provider_begin: quantities(10_000)
                .with(Dimension::NestingDepth, 0)
                .with(Dimension::DurationTicks, 100),
            member_read: quantities(100_000)
                .with(Dimension::NestingDepth, 0)
                .with(Dimension::DurationTicks, 100),
            provider_prepare: quantities(100_000)
                .with(Dimension::NestingDepth, 0)
                .with(Dimension::DurationTicks, 100),
            page_limit: 8,
        },
    );
    let reviewed = ReviewedStaticRecord {
        descriptor: desc,
        scope,
        semantic_evidence: SemanticEvidence {
            read_semantics: true,
            write_semantics: true,
            key_order_semantics: true,
        },
    };
    let binding = auth.prepare_static(&adapter, desc, scope, reviewed)?;
    let binding = auth.bind_approved_static(binding, boot_view.generation())?;
    let view = auth.view()?;
    let open = DatabaseBuilder::validate(
        view.project_same_root(),
        ctx,
        CapabilityRequest::volatile(
            &[
                Capability::Volatile,
                Capability::TypedRead,
                Capability::TypedWrite,
                Capability::ExactKeys,
            ],
            &[],
        ),
        quantities(4_000_000),
        8,
        &mut grant(&l)?,
    )?;
    let port = binding.acquire(
        &view,
        open.capabilities().offer(),
        Role::LocalEnginePort,
        scope,
        grant(&l)?,
    )?;
    let db = open_volatile(open, port, grant(&l)?)?;
    require(db.opening_stamp().frontier() == 0)?;
    require(db.opening_stamp().catalog_epoch() == 0)?;
    require(auth.usage()?.adopted == 1)?;
    let mut w = db.begin_write(grant(&l)?)?;
    w.write(
        G1vWriteRequest::CreateKV {
            spec: OwnedCreationSpec::copy_from(
                CreationSpec::Kv {
                    name: "service_fixture",
                    key: DeclaredType::Integer,
                    value: DeclaredType::Integer,
                },
                &mut grant(&l)?,
            )?,
            expected_epoch: 0,
        },
        grant(&l)?,
    )?;
    require(w.commit(grant(&l)?)?.frontier() == 1)?;
    w.end_committed()?;
    let mut w = db.begin_write(grant(&l)?)?;
    w.write(
        G1vWriteRequest::Put {
            object: object(&l, "service_fixture")?,
            key: integer(&l, 7)?,
            row_or_value: RowOrValue::Value(integer(&l, 9007199254740993)?),
        },
        grant(&l)?,
    )?;
    require(w.commit(grant(&l)?)?.frontier() == 2)?;
    w.end_committed()?;
    let mut server = samueldb_server::LocalService::start_local(db, grant(&l)?)?;
    let found = server.read_local(
        G1vReadRequest::Get {
            object: object(&l, "service_fixture")?,
            key: integer(&l, 7)?,
        },
        grant(&l)?,
        grant(&l)?,
    )?;
    require(
        matches!(&found,G1vReadResult::Found(e) if exact(e.entry().key(),7) && e.entry().visibility()==Visibility::Committed(2) && matches!(e.entry().value(),RowOrValue::Value(v) if exact(v,9007199254740993))),
    )?;
    drop(found);
    require(matches!(
        server.read_local(
            G1vReadRequest::Get {
                object: object(&l, "service_fixture")?,
                key: integer(&l, 8)?
            },
            grant(&l)?,
            grant(&l)?
        )?,
        G1vReadResult::NotFound
    ))?;
    require(
        server.shutdown_local(CloseDeadline::Immediate)? == DrainObservation::Closed
            && auth.usage()?.adopted == 0,
    )?;
    Ok(())
}
fn main() -> std::process::ExitCode {
    use std::io::Write;
    let mut args = std::env::args_os();
    let _ = args.next();
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--local-reference"))
        || args.next().is_some()
    {
        return std::process::ExitCode::from(2);
    }
    if run().is_err() {
        return std::process::ExitCode::from(7);
    }
    let mut out = std::io::stdout().lock();
    if out.write_all(b"local-reference complete; volatile frontier=2; typed value verified; owner closed; no network service\n").and_then(|()|out.flush()).is_err(){return std::process::ExitCode::from(7);}
    std::process::ExitCode::SUCCESS
}
