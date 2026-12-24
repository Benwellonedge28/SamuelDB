#![forbid(unsafe_code)]

// Independent synthetic host wiring only. Production Core/Registry/StorageMemory
// and transaction adapter are used directly; no EnginePort implementation here.
use samueldb_core::{
    capability::{Capability, CapabilityRequest},
    context::{LocalContext, Namespace, SyntheticPrincipal},
    database::{open_volatile, ReadMode},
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
    use samueldb_model::{
        FieldDeclaration, FieldRole, FieldSpec, FieldValue, FieldValues, PageTerminal, Range,
        Record, RecordLayout, TypeContext,
    };
    use samueldb_types::LayoutIdentity;
    let genesis = db.begin_read(ReadMode::Snapshot, grant(&l)?)?;
    let fields = [
        FieldDeclaration::new("id", DeclaredType::Integer, false, true)?,
        FieldDeclaration::new("amount", DeclaredType::Integer, false, false)?,
    ];
    let mut w = db.begin_write(grant(&l)?)?;
    w.write(
        G1vWriteRequest::CreateRelation {
            spec: OwnedCreationSpec::copy_from(
                CreationSpec::Relation {
                    name: "items",
                    fields: &fields,
                },
                &mut grant(&l)?,
            )?,
            expected_epoch: 0,
        },
        grant(&l)?,
    )?;
    {
        let r = w.commit(grant(&l)?)?;
        require(r.frontier() == 1 && r.catalog_epoch() == 1)?;
    }
    w.end_committed()?;
    let host_id = db.identity().project_for_host(&auth.view()?)?;
    let id = LayoutIdentity::projected(
        &host_id,
        TypeContext::from_effective(db.effective_capabilities())?,
        2_u128.to_be_bytes(),
        1,
    )?;
    let defs = [
        FieldSpec::projected(1_u128.to_be_bytes(), DeclaredType::Integer, false, true)?,
        FieldSpec::projected(2_u128.to_be_bytes(), DeclaredType::Integer, false, false)?,
    ];
    let layout = RecordLayout::validate(&id, &defs, &mut grant(&l)?)?;
    let pair = |key: i64, amount: i64| -> Result<_> {
        let k = integer(&l, key)?;
        let mut fields = FieldValues::with_capacity(2, &mut grant(&l)?)?;
        fields.push(FieldValue::new(
            FieldRole::projected(&id, 1_u128.to_be_bytes())?,
            integer(&l, key)?,
        ))?;
        fields.push(FieldValue::new(
            FieldRole::projected(&id, 2_u128.to_be_bytes())?,
            integer(&l, amount)?,
        ))?;
        let row = Record::checked(&layout, fields, &k, &mut grant(&l)?)?;
        Ok(RowOrValue::Row(row))
    };
    macro_rules! stage {
        ($writer:ident,$key:expr,$pk:expr,$amount:expr) => {
            $writer.write(
                G1vWriteRequest::Put {
                    object: object(&l, "items")?,
                    key: integer(&l, $key)?,
                    row_or_value: pair($pk, $amount)?,
                },
                grant(&l)?,
            )
        };
    }
    macro_rules! get {
        ($reader:ident,$key:expr) => {
            $reader.read(
                G1vReadRequest::Get {
                    object: object(&l, "items")?,
                    key: integer(&l, $key)?,
                },
                grant(&l)?,
            )
        };
    }
    macro_rules! scan {
        ($reader:ident) => {
            $reader.read(
                G1vReadRequest::Scan {
                    object: object(&l, "items")?,
                    range: Range::new(integer(&l, 0)?, integer(&l, 10)?),
                    requested_page_size: 8,
                    continuation: None,
                },
                grant(&l)?,
            )
        };
    }
    let row_exact = |entry: &samueldb_model::Entry<'_, '_>, key: i64, amount: i64| {
        matches!(entry.value(),RowOrValue::Row(row) if row.fields().len()==2 && exact(row.fields()[0].value(),key) && exact(row.fields()[1].value(),amount))
            && exact(entry.key(), key)
            && entry.visibility() == Visibility::Committed(2)
    };
    require(matches!(get!(genesis, 7)?, G1vReadResult::NotFound))?;
    genesis.end()?;
    let before = db.begin_read(ReadMode::Snapshot, grant(&l)?)?;
    let mut w = db.begin_write(grant(&l)?)?;
    stage!(w, 7, 7, 12)?;
    stage!(w, 9, 9, 15)?;
    require(matches!(db.begin_write(grant(&l)?),Err(e) if e.code()==ErrorCode::Busy))?;
    let cancel = w.request_cancel()?;
    cancel.cancel()?;
    require(matches!(w.commit(grant(&l)?),Err(e) if e.code()==ErrorCode::Cancelled))?;
    w.end_committed()?;
    let after_cancel = db.begin_read(ReadMode::Snapshot, grant(&l)?)?;
    require(
        matches!(get!(after_cancel, 7)?, G1vReadResult::NotFound)
            && matches!(get!(after_cancel, 9)?, G1vReadResult::NotFound),
    )?;
    after_cancel.end()?;
    let mut w = db.begin_write(grant(&l)?)?;
    stage!(w, 7, 7, 12)?;
    stage!(w, 9, 9, 15)?;
    {
        let r = w.commit(grant(&l)?)?;
        require(r.frontier() == 2 && r.catalog_epoch() == 1)?;
    }
    w.end_committed()?;
    require(
        matches!(get!(before, 7)?, G1vReadResult::NotFound)
            && matches!(get!(before, 9)?, G1vReadResult::NotFound),
    )?;
    before.end()?;
    let current = db.begin_read(ReadMode::Snapshot, grant(&l)?)?;
    let rows = scan!(current)?;
    require(
        matches!(&rows,G1vReadResult::Page(p) if p.entries().len()==2 && row_exact(&p.entries()[0],7,12) && row_exact(&p.entries()[1],9,15) && matches!(p.terminal(),PageTerminal::Complete)),
    )?;
    drop(rows);
    current.end()?;
    require(
        db.close(CloseDeadline::Immediate)? == DrainObservation::Closed
            && auth.usage()?.adopted == 0,
    )?;
    Ok(())
}
fn main() -> std::process::ExitCode {
    use std::io::Write;
    if std::env::args_os().nth(1).is_some() {
        return std::process::ExitCode::from(2);
    }
    if run().is_err() {
        return std::process::ExitCode::from(7);
    }
    let mut out = std::io::stdout().lock();
    if out.write_all(b"local volatile fixture complete; frontier=2; exact row/snapshot checks; owner closed\n").and_then(|()|out.flush()).is_err(){return std::process::ExitCode::from(7);}
    std::process::ExitCode::SUCCESS
}
