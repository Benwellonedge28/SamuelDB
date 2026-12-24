//! Independently selected, self-contained, synthetic G1-V demonstration.
//! No user data, network, filesystem provider, durable receipts or testkit.
//! The injected clock and reviewed labels are fixture inputs, not production
//! provider, host-clock, or build-provenance qualification.
#![forbid(unsafe_code)]
#[cfg(any(
    all(feature = "sql0-q0", feature = "sdl0-q0"),
    all(feature = "sql0-q0", feature = "agg0-global"),
    all(feature = "sql0-q0", feature = "agg0-grouped"),
    all(feature = "sql0-q0", feature = "q0-order1"),
    all(feature = "sdl0-q0", feature = "agg0-global"),
    all(feature = "sdl0-q0", feature = "agg0-grouped"),
    all(feature = "sdl0-q0", feature = "q0-order1"),
    all(feature = "agg0-global", feature = "agg0-grouped"),
    all(feature = "agg0-global", feature = "q0-order1"),
    all(feature = "agg0-grouped", feature = "q0-order1"),
    all(
        feature = "sqlj1-local",
        any(
            feature = "sql0-q0",
            feature = "sdl0-q0",
            feature = "agg0-global",
            feature = "agg0-grouped",
            feature = "q0-order1"
        )
    ),
    all(
        feature = "sdl-k1-local",
        any(
            feature = "sql0-q0",
            feature = "sdl0-q0",
            feature = "agg0-global",
            feature = "agg0-grouped",
            feature = "q0-order1",
            feature = "sqlj1-local"
        )
    )
))]
compile_error!("Select exactly one optional query host profile");

use std::process::ExitCode;

#[cfg(all(feature = "g1-v", not(feature = "sdl-k1-local")))]
mod local {
    use samueldb_core::{
        capability::{Capability, CapabilityRequest},
        context::{LocalContext, Namespace, SyntheticPrincipal},
        database::{open_volatile, ReadMode},
        database_builder::DatabaseBuilder,
        database_id::HostRootIdentity,
        lifecycle::{CloseDeadline, DrainObservation},
    };
    use samueldb_error::{ErrorCode, G1vError};
    use samueldb_model::{
        CheckedText, CreationSpec, DeclaredType, FieldDeclaration, FieldRole, FieldSpec,
        FieldValue, FieldValues, G1vReadRequest, G1vReadResult, G1vWriteRequest, G1vWriteResult,
        ObjectRef, OwnedCreationSpec, Record, RecordLayout, RowOrValue, TypeContext, Value,
        Visibility,
    };
    use samueldb_numeric::{BigDecimal, BigInt, Sign};
    use samueldb_platform::{HostDescriptor, HostIdentity, VolatileHost};
    #[cfg(feature = "q0-order1")]
    use samueldb_query::{Order1Intent, Order1ReferenceExecutor, Order1Statement};
    #[cfg(feature = "sqlj1-local")]
    use samueldb_query::{SqlJ1ReferenceExecutor, SqlJ1Statement};
    #[cfg(feature = "sqlj1-local")]
    use samueldb_registry::{Q0JoinConformanceEvidence, ReviewedQ0JoinStaticRecord};
    #[cfg(feature = "q0-order1")]
    use samueldb_registry::{Q0OrderedConformanceEvidence, ReviewedQ0OrderedStaticRecord};
    #[cfg(feature = "sqlj1-local")]
    use samueldb_security::{
        JoinRole, Q0JoinFieldGrant, Q0JoinFieldUse, Q0JoinFieldUses, Q0JoinRoleGrant,
    };
    #[cfg(feature = "sqlj1-local")]
    use samueldb_transaction::Q0JoinAdapter;
    #[cfg(feature = "q0-order1")]
    use samueldb_transaction::Q0OrderAdapter;

    #[cfg(all(feature = "agg0-global", not(feature = "agg0-grouped")))]
    use samueldb_query::{
        release_aggregate, Agg0Intent, Agg0Reducer, Agg0ReferenceExecutor, Agg0Statement,
    };
    #[cfg(feature = "agg0-grouped")]
    use samueldb_query::{
        release_grouped_aggregate, Agg0Reducer, Group0Intent, Group0ReferenceExecutor,
        Group0Statement,
    };
    #[cfg(all(
        feature = "q0-reference",
        not(any(
            feature = "agg0-global",
            feature = "agg0-grouped",
            feature = "q0-order1",
            feature = "sqlj1-local"
        ))
    ))]
    use samueldb_query::{
        Q0CompareOp, Q0Domain, Q0Intent, Q0Operand, Q0Predicate, Q0ReferenceExecutor, Q0Statement,
    };
    #[cfg(not(feature = "q0-reference"))]
    use samueldb_registry::ReviewedStaticRecord;
    use samueldb_registry::{Descriptor, LocalScope, Registry, Role, SemanticEvidence};
    #[cfg(feature = "agg0-global")]
    use samueldb_registry::{Q0AggregateConformanceEvidence, ReviewedQ0AggregateStaticRecord};
    #[cfg(all(
        feature = "q0-reference",
        not(any(
            feature = "agg0-global",
            feature = "agg0-grouped",
            feature = "q0-order1",
            feature = "sqlj1-local"
        ))
    ))]
    use samueldb_registry::{Q0ConformanceEvidence, ReviewedQ0StaticRecord};
    #[cfg(feature = "agg0-grouped")]
    use samueldb_registry::{Q0GroupedConformanceEvidence, ReviewedQ0GroupedStaticRecord};
    use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
    use samueldb_security::{Action, ActionSet, LocalPolicy, ObjectScope, PermissionSet};
    #[cfg(all(feature = "q0-reference", not(feature = "sqlj1-local")))]
    use samueldb_security::{Q0FieldGrant, Q0FieldUse, Q0FieldUses};
    #[cfg(feature = "q0-reference")]
    use samueldb_security::{Q0FieldPolicy, Q0RelationGrant};
    use samueldb_storage_api::BoundG1vEncoder;
    use samueldb_storage_memory::{MemoryCapacity, MemoryStore, ProviderOwner, SyntheticClock};
    #[cfg(all(
        feature = "q0-reference",
        not(any(
            feature = "agg0-global",
            feature = "agg0-grouped",
            feature = "q0-order1",
            feature = "sqlj1-local"
        ))
    ))]
    use samueldb_transaction::Q0Adapter;
    #[cfg(feature = "agg0-global")]
    use samueldb_transaction::Q0AggregateAdapter;
    #[cfg(feature = "agg0-grouped")]
    use samueldb_transaction::Q0GroupedAdapter;
    use samueldb_transaction::{AdapterBudget, VolatileAdapter};
    use samueldb_types::LayoutIdentity;
    use std::io::{self, Write};

    // Fixed synthetic example estimates and capacities, not database-wide
    // semantic limits. Work and custody remain independently metered.
    fn bound(n: u64) -> Quantities {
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
    fn provider_bound(n: u64, ticks: u64) -> Quantities {
        bound(n)
            .with(Dimension::NestingDepth, 0)
            .with(Dimension::DurationTicks, ticks)
    }
    fn grant(ledger: &ResourceLedger) -> samueldb_error::Result<RequestGrant<'_>> {
        ledger.admit(Estimate::known(bound(4_000_000)))
    }
    fn integer(l: &ResourceLedger, n: i64) -> samueldb_error::Result<Value<'_>> {
        Ok(Value::Integer(BigInt::from_i64(n, &mut grant(l)?)?))
    }
    fn object<'p, 'a>(l: &'a ResourceLedger) -> samueldb_error::Result<ObjectRef<'p, 'a>> {
        Ok(ObjectRef::ExactName(CheckedText::from_str(
            "items",
            &mut grant(l)?,
        )?))
    }

    #[derive(Debug)]
    pub enum DemoError {
        Owner(G1vError),
        Unexpected(&'static str),
        Console(io::Error),
    }
    impl From<G1vError> for DemoError {
        fn from(e: G1vError) -> Self {
            Self::Owner(e)
        }
    }
    impl From<io::Error> for DemoError {
        fn from(e: io::Error) -> Self {
            Self::Console(e)
        }
    }
    type DemoResult<T> = std::result::Result<T, DemoError>;
    fn require(ok: bool, what: &'static str) -> DemoResult<()> {
        if ok {
            Ok(())
        } else {
            Err(DemoError::Unexpected(what))
        }
    }
    fn actions() -> ActionSet {
        let actions = ActionSet::empty()
            .with(Action::OpenVolatile)
            .with(Action::BeginRead)
            .with(Action::BeginWrite)
            .with(Action::CreateRelation)
            .with(Action::Get)
            .with(Action::Put)
            .with(Action::CommitWrite);
        #[cfg(feature = "q0-reference")]
        let actions = actions.with(Action::Scan);
        actions
    }
    // Host assembly is repeated independently for a genuinely fresh registry.
    // No synthetic replacement EnginePort or provider implementation.
    macro_rules! open_host {
        ($l:ident,$registry:ident,$auth:ident,$adapter:ident,$db:ident) => {
            let mut $registry=Registry::new(grant(&$l)?,8)?;
            let mut $auth=$registry.bootstrap()?;
            let boot=$auth.view()?;
            let scope=LocalScope::from_reviewed_label([7;16]);
            let ctx=LocalContext::new(SyntheticPrincipal::from_host_label([8;16])?,scope,Namespace::Main,1);
            #[cfg(not(feature="q0-reference"))]
            let descriptor=Descriptor::local_g1v([9;32],[10;32]);
            // Fixed reviewed synthetic labels only; these are not a production
            // artifact, executor or platform-clock cryptographic attestation.
            #[cfg(all(feature="q0-reference",not(any(feature="agg0-global",feature="agg0-grouped",feature="q0-order1",feature="sqlj1-local"))))]
            let descriptor=Descriptor::local_q0_reference([9;32],[10;32],[11;32],[12;32]);
            #[cfg(feature="agg0-global")]
            let descriptor=Descriptor::local_q0_aggregate_reference([9;32],[10;32],[13;32],[12;32]);
            #[cfg(feature="agg0-grouped")]
            let descriptor=Descriptor::local_q0_grouped_reference([9;32],[10;32],[14;32],[12;32]);
            #[cfg(feature="q0-order1")]
            let descriptor=Descriptor::local_q0_ordered_reference([9;32],[10;32],[15;32],[12;32]);
            #[cfg(feature="sqlj1-local")]
            let descriptor=Descriptor::local_q0_join_reference([9;32],[10;32],[16;32],[12;32]);
            let semantics=SemanticEvidence{read_semantics:true,write_semantics:true,key_order_semantics:true};
            let owner=ProviderOwner::new();
            let clock=SyntheticClock::new(1);
            let store=MemoryStore::new(HostRootIdentity::from_registry_view(&boot),&owner,&clock,
                MemoryCapacity{roots:16,pins:16,borrows:16})?;
            let hd=HostDescriptor::local_volatile(HostIdentity::new([3;16],1,[4;32])?);
            let platform=VolatileHost::qualify(hd,hd,&[samueldb_platform::Capability::VolatileMemory])?;
            let policy=LocalPolicy::new(ctx,PermissionSet::new(actions(),ObjectScope::AllMain));
            #[cfg(all(feature="q0-reference",not(any(feature="agg0-global",feature="agg0-grouped",feature="q0-order1",feature="sqlj1-local"))))]
            let field_grants=[
                Q0FieldGrant::new(1_u128.to_be_bytes(),Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder).with(Q0FieldUse::Predicate)),
                Q0FieldGrant::new(2_u128.to_be_bytes(),Q0FieldUses::empty().with(Q0FieldUse::Projection)),
            ];
            #[cfg(all(feature="q0-reference",not(any(feature="agg0-global",feature="agg0-grouped",feature="q0-order1",feature="sqlj1-local"))))]
            let relation_grants=[Q0RelationGrant::new(2_u128.to_be_bytes(),true,true,&field_grants)];
            #[cfg(feature="agg0-global")]
            let field_grants=[Q0FieldGrant::new(1_u128.to_be_bytes(),Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder).with(Q0FieldUse::AggregateOperand))];
            #[cfg(feature="agg0-global")]
            let relation_grants=[Q0RelationGrant::new(2_u128.to_be_bytes(),true,false,&field_grants).with_aggregate_rights(true,true)];
            #[cfg(feature="agg0-grouped")]
            let field_grants=[
                Q0FieldGrant::new(1_u128.to_be_bytes(),Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder).with(Q0FieldUse::AggregateOperand)),
                Q0FieldGrant::new(3_u128.to_be_bytes(),Q0FieldUses::empty().with(Q0FieldUse::GroupingKey))
            ];
            #[cfg(feature="agg0-grouped")]
            let relation_grants=[Q0RelationGrant::new(2_u128.to_be_bytes(),true,false,&field_grants).with_grouped_rights(true,true,true,true,true)];
            #[cfg(feature="q0-order1")]
            let field_grants=[
                Q0FieldGrant::new(1_u128.to_be_bytes(),Q0FieldUses::empty().with(Q0FieldUse::PrimaryOrder).with(Q0FieldUse::RankingKey)),
                Q0FieldGrant::new(2_u128.to_be_bytes(),Q0FieldUses::empty().with(Q0FieldUse::Projection))
            ];
            #[cfg(feature="q0-order1")]
            let relation_grants=[Q0RelationGrant::new(2_u128.to_be_bytes(),true,true,&field_grants).with_order_rights(true)];
            #[cfg(feature="sqlj1-local")]
            let join_fields=[
                Q0JoinFieldGrant::new(1_u128.to_be_bytes(),Q0JoinFieldUses::empty().with(Q0JoinFieldUse::PrimaryOrder).with(Q0JoinFieldUse::Equality)),
                Q0JoinFieldGrant::new(2_u128.to_be_bytes(),Q0JoinFieldUses::empty().with(Q0JoinFieldUse::Projection))
            ];
            #[cfg(feature="sqlj1-local")]
            let relation_grants=[Q0RelationGrant::new(2_u128.to_be_bytes(),true,true,&[])
                .with_join_role(JoinRole::Left,Q0JoinRoleGrant::new(true,true,true,false,&join_fields))
                .with_join_role(JoinRole::Right,Q0JoinRoleGrant::new(true,true,true,true,&join_fields))];
            #[cfg(feature="q0-reference")]
            let policy=policy.with_q0_fields(Q0FieldPolicy::new(&relation_grants));
            let ordinary=VolatileAdapter::new(store,HostRootIdentity::from_registry_view(&boot),
                policy,
                BoundG1vEncoder::new(platform.memory_provider()),AdapterBudget{
                    catalog_capacity:8,provider_open:provider_bound(100_000,0),
                    provider_begin:provider_bound(10_000,100),member_read:provider_bound(100_000,100),
                    provider_prepare:provider_bound(100_000,100),page_limit:8,
            });
            #[cfg(not(feature="q0-reference"))]
            let $adapter=ordinary;
            #[cfg(all(feature="q0-reference",not(any(feature="agg0-global",feature="agg0-grouped",feature="q0-order1",feature="sqlj1-local"))))]
            let $adapter=Q0Adapter::new(ordinary,Q0ReferenceExecutor::new());
            #[cfg(feature="agg0-global")]
            let $adapter=Q0AggregateAdapter::new(ordinary,Agg0ReferenceExecutor::new());
            #[cfg(feature="agg0-grouped")]
            let $adapter=Q0GroupedAdapter::new(ordinary,Group0ReferenceExecutor::new());
            #[cfg(feature="q0-order1")]
            let $adapter=Q0OrderAdapter::new(ordinary,Order1ReferenceExecutor::new());
            #[cfg(feature="sqlj1-local")]
            let $adapter=Q0JoinAdapter::new(ordinary,SqlJ1ReferenceExecutor::new());
            #[cfg(not(feature="q0-reference"))]
            let approved=$auth.prepare_static(&$adapter,descriptor,scope,
                ReviewedStaticRecord{descriptor,scope,semantic_evidence:semantics})?;
            #[cfg(all(feature="q0-reference",not(any(feature="agg0-global",feature="agg0-grouped",feature="q0-order1",feature="sqlj1-local"))))]
            let approved=$auth.prepare_q0_static(&$adapter,descriptor,scope,
                ReviewedQ0StaticRecord::new(&$adapter,descriptor,scope,semantics,
                    Q0ConformanceEvidence{field_rights:true,exact_drain:true,final_transfer:true,no_pre_release_disclosure:true}))?;
            #[cfg(feature="agg0-global")]
            let approved=$auth.prepare_q0_aggregate_static(&$adapter,descriptor,scope,
                ReviewedQ0AggregateStaticRecord::new(&$adapter,descriptor,scope,semantics,
                    Q0AggregateConformanceEvidence{operand_output_permission_separation:true,count_only_zero_operand:true,exact_drain:true,disjoint_envelope_custody:true,final_transfer:true,no_pre_release_disclosure:true}))?;
            #[cfg(feature="agg0-grouped")]
            let approved=$auth.prepare_q0_grouped_static(&$adapter,descriptor,scope,
                ReviewedQ0GroupedStaticRecord::new(&$adapter,descriptor,scope,semantics,
                Q0GroupedConformanceEvidence{grouping_operand_output_permission_separation:true,nullable_key_exact_order:true,exact_drain:true,disjoint_envelope_custody:true,final_transfer:true,no_pre_release_disclosure:true}))?;
            #[cfg(feature="q0-order1")]
            let approved=$auth.prepare_q0_ordered_static(&$adapter,descriptor,scope,
                ReviewedQ0OrderedStaticRecord::new(&$adapter,descriptor,scope,semantics,
                Q0OrderedConformanceEvidence{ordering_operand_output_permission_separation:true,exact_stable_null_last_order:true,exact_drain:true,disjoint_envelope_custody:true,final_transfer:true,no_pre_release_disclosure:true}))?;
            #[cfg(feature="sqlj1-local")]
            let approved=$auth.prepare_q0_join_static(&$adapter,descriptor,scope,
                ReviewedQ0JoinStaticRecord::new(&$adapter,descriptor,scope,semantics,
                    Q0JoinConformanceEvidence{distinct_role_permission_separation:true,exact_role_pass_completion:true,exact_drain:true,disjoint_envelope_custody:true,final_transfer:true,no_pre_release_disclosure:true}))?;
            let binding=$auth.bind_approved_static(approved,boot.generation())?;
            let view=$auth.view()?;
            // Separate unsupported admission: no lease is acquired and no
            // provider opened from this durable/network request.
            let before=$auth.usage()?;
            let unsupported=DatabaseBuilder::validate(view.project_same_root(),ctx,
                CapabilityRequest::volatile(&[Capability::Durability],&[]),bound(4_000_000),8,&mut grant(&$l)?);
            require(matches!(unsupported,Err(e) if e.code()==ErrorCode::Unsupported),"durable admission")?;
            let network=DatabaseBuilder::validate(view.project_same_root(),ctx,
                CapabilityRequest::volatile(&[Capability::Network],&[]),bound(4_000_000),8,&mut grant(&$l)?);
            require(matches!(network,Err(e) if e.code()==ErrorCode::Unsupported),"network admission")?;
            let after=$auth.usage()?;
            require(before.pending==after.pending && before.adopted==after.adopted,"unsupported lease accounting")?;
            let ctx=DatabaseBuilder::validate(view.project_same_root(),ctx,
                CapabilityRequest::volatile(&[Capability::Volatile,Capability::TypedRead,Capability::TypedWrite,Capability::ExactKeys,
                    #[cfg(feature="q0-reference")] Capability::TypedQuery],&[]),
                bound(4_000_000),8,&mut grant(&$l)?)?;
            let port=binding.acquire(&view,ctx.capabilities().offer(),Role::LocalEnginePort,scope,grant(&$l)?)?;
            let $db=open_volatile(ctx,port,grant(&$l)?)?;
            require($db.opening_stamp().frontier()==0 && $db.opening_stamp().catalog_epoch()==0,"genesis cut")?;
            require($auth.usage()?.adopted==1,"adopted original lease")?;
        }
    }

    // Exact independent expected limbs, not presentation or host-double
    // conversion. The expected 9007199254740993 is 2^53+1 = [1,2^21].
    const WIDE_KEY: i64 = 9_007_199_254_740_993;
    fn wide(v: &Value<'_>) -> bool {
        matches!(v,Value::Integer(n) if n.sign()==Sign::Positive && n.limbs()==[1,2_097_152])
    }
    fn normalized_price(v: &Value<'_>) -> bool {
        matches!(v,Value::Decimal(d) if d.coefficient().sign()==Sign::Positive
            && d.coefficient().limbs()==[123] && d.exponent().sign()==Sign::Negative
            && d.exponent().limbs()==[1])
    }
    fn check_row(entry: &samueldb_model::Entry<'_, '_>, visibility: Visibility) -> DemoResult<()> {
        require(
            wide(entry.key()) && entry.visibility() == visibility,
            "key or visibility",
        )?;
        let RowOrValue::Row(row) = entry.value() else {
            return Err(DemoError::Unexpected("not a relation row"));
        };
        let f = row.fields();
        require(
            f.len() == (if cfg!(feature = "agg0-grouped") { 3 } else { 2 })
                && wide(f[0].value())
                && normalized_price(f[1].value()),
            "exact row or normalization",
        )
    }

    pub fn run() -> DemoResult<()> {
        // ResourceLedger capacity funds the whole finite demo. Synthetic ticks
        // stay at one; this executable does not qualify a real host clock.
        let ledger = ResourceLedger::new(
            bound(1_000_000_000)
                .with(Dimension::NestingDepth, 100_000)
                .with(Dimension::DurationTicks, 1_000_000),
        );
        open_host!(ledger, registry, auth, adapter, db);
        let genesis = db.begin_read(ReadMode::Snapshot, grant(&ledger)?)?;
        let fields = [
            FieldDeclaration::new("id", DeclaredType::Integer, false, true)?,
            FieldDeclaration::new("price", DeclaredType::Decimal, true, false)?,
            #[cfg(feature = "agg0-grouped")]
            FieldDeclaration::new("bucket", DeclaredType::Integer, true, false)?,
        ];
        let spec = OwnedCreationSpec::copy_from(
            CreationSpec::Relation {
                name: "items",
                fields: &fields,
            },
            &mut grant(&ledger)?,
        )?;
        let mut w = db.begin_write(grant(&ledger)?)?;
        require(
            matches!(
                w.write(
                    G1vWriteRequest::CreateRelation {
                        spec,
                        expected_epoch: 0
                    },
                    grant(&ledger)?
                )?,
                G1vWriteResult::Staged(_)
            ),
            "create stage",
        )?;
        let create = w.commit(grant(&ledger)?)?;
        require(
            (create.frontier(), create.catalog_epoch()) == (1, 1)
                && create.stamp().database_id() == db.identity().database_id(),
            "create receipt",
        )?;
        w.end_committed()?;
        macro_rules! get {
            ($reader:ident) => {
                $reader.read(
                    G1vReadRequest::Get {
                        object: object(&ledger)?,
                        key: integer(&ledger, WIDE_KEY)?,
                    },
                    grant(&ledger)?,
                )?
            };
        }
        require(
            matches!(get!(genesis), G1vReadResult::NotFound),
            "genesis isolation",
        )?;
        genesis.end()?;
        let old = db.begin_read(ReadMode::Snapshot, grant(&ledger)?)?;
        require(
            matches!(get!(old), G1vReadResult::NotFound),
            "pre-insert absence",
        )?;

        // Inert expected fixture descriptor, projected onto the actual live
        // original Registry root. It is merely a typed request shape; the
        // transaction checks it against its real pinned Catalog.
        let host_id = db.identity().project_for_host(&auth.view()?)?;
        let layout_id = LayoutIdentity::projected(
            &host_id,
            TypeContext::from_effective(db.effective_capabilities())?,
            2_u128.to_be_bytes(),
            1,
        )?;
        let defs = [
            FieldSpec::projected(1_u128.to_be_bytes(), DeclaredType::Integer, false, true)?,
            FieldSpec::projected(2_u128.to_be_bytes(), DeclaredType::Decimal, true, false)?,
            #[cfg(feature = "agg0-grouped")]
            FieldSpec::projected(3_u128.to_be_bytes(), DeclaredType::Integer, true, false)?,
        ];
        let layout = RecordLayout::validate(&layout_id, &defs, &mut grant(&ledger)?)?;
        let key = integer(&ledger, WIDE_KEY)?;
        let mut fields = FieldValues::with_capacity(
            if cfg!(feature = "agg0-grouped") { 3 } else { 2 },
            &mut grant(&ledger)?,
        )?;
        fields.push(FieldValue::new(
            FieldRole::projected(&layout_id, 1_u128.to_be_bytes())?,
            integer(&ledger, WIDE_KEY)?,
        ))?;
        let price = BigDecimal::new(
            &BigInt::from_i64(1230, &mut grant(&ledger)?)?,
            &BigInt::from_i64(-2, &mut grant(&ledger)?)?,
            &mut grant(&ledger)?,
        )?;
        fields.push(FieldValue::new(
            FieldRole::projected(&layout_id, 2_u128.to_be_bytes())?,
            Value::Decimal(price),
        ))?;
        #[cfg(feature = "agg0-grouped")]
        fields.push(FieldValue::new(
            FieldRole::projected(&layout_id, 3_u128.to_be_bytes())?,
            Value::Null,
        ))?;
        let row = Record::checked(&layout, fields, &key, &mut grant(&ledger)?)?;

        let mut w = db.begin_write(grant(&ledger)?)?;
        require(
            matches!(
                w.write(
                    G1vWriteRequest::Put {
                        object: object(&ledger)?,
                        key,
                        row_or_value: RowOrValue::Row(row)
                    },
                    grant(&ledger)?
                )?,
                G1vWriteResult::Staged(_)
            ),
            "insert stage",
        )?;
        let G1vWriteResult::Found(staged) = w.write(
            G1vWriteRequest::Get {
                object: object(&ledger)?,
                key: integer(&ledger, WIDE_KEY)?,
            },
            grant(&ledger)?,
        )?
        else {
            return Err(DemoError::Unexpected("writer private result"));
        };
        check_row(&staged, Visibility::Staged)?;
        drop(staged);
        require(
            matches!(get!(old), G1vReadResult::NotFound),
            "precommit isolation",
        )?;
        let commit = w.commit(grant(&ledger)?)?;
        require(
            (commit.frontier(), commit.catalog_epoch()) == (2, 1)
                && commit.stamp().database_id() == db.identity().database_id(),
            "insert receipt",
        )?;
        w.end_committed()?;
        let fresh = db.begin_read(ReadMode::Snapshot, grant(&ledger)?)?;
        let G1vReadResult::Found(found) = get!(fresh) else {
            return Err(DemoError::Unexpected("fresh committed row"));
        };
        check_row(found.entry(), Visibility::Committed(2))?;
        drop(found);
        require(
            matches!(get!(old), G1vReadResult::NotFound),
            "postcommit old pin isolation",
        )?;
        #[cfg(all(
            feature = "q0-reference",
            not(any(
                feature = "agg0-global",
                feature = "agg0-grouped",
                feature = "q0-order1",
                feature = "sqlj1-local"
            ))
        ))]
        {
            let projection = [2_u128.to_be_bytes()];
            let filter_literal = integer(&ledger, WIDE_KEY)?;
            let filter = [Q0Predicate::Compare(
                Q0CompareOp::Ge,
                Q0Operand::Field(1_u128.to_be_bytes()),
                Q0Operand::Literal(
                    Q0Domain {
                        declared: DeclaredType::Integer,
                        nullable: false,
                    },
                    &filter_literal,
                ),
            )];
            let query_object = object(&ledger)?;
            let intent = Q0Intent::from_selector("q0-reference")?;
            let statement =
                || Q0Statement::new(intent, &query_object, &projection, Some(&filter), &[], &[]);
            let older = old.query_q0(statement()?, grant(&ledger)?)?;
            require(older.as_slice().is_empty(), "Q0 historical empty result")?;
            drop(older);
            let result = fresh.query_q0(statement()?, grant(&ledger)?)?;
            let rows = result.as_slice();
            require(
                rows.len() == 1
                    && rows[0].as_slice().len() == 1
                    && normalized_price(&rows[0].as_slice()[0]),
                "Q0 exact authorized projection",
            )?;
            drop(result);
        }
        #[cfg(all(
            feature = "sql0-q0",
            not(any(
                feature = "agg0-global",
                feature = "agg0-grouped",
                feature = "q0-order1",
                feature = "sqlj1-local"
            ))
        ))]
        {
            // Bind to the same independently chosen original relation and
            // borrowed old/fresh read; parsing cannot create a ReadTxn.
            use samueldb_query::language::sql::parse_sql0;
            let selected_relation = object(&ledger)?;
            let parsed = parse_sql0(
                "SELECT price FROM ITEMS WHERE id >= 9007199254740993;",
                &mut grant(&ledger)?,
            )
            .map_err(G1vError::from)?;
            let make =
                || Q0Statement::from_sql0(&selected_relation, 2_u128.to_be_bytes(), &parsed, &[]);
            let past = old.query_q0(make()?, grant(&ledger)?)?;
            require(past.as_slice().is_empty(), "SQL0 old pinned result")?;
            drop(past);
            let current = fresh.query_q0(make()?, grant(&ledger)?)?;
            require(
                current.as_slice().len() == 1
                    && current.as_slice()[0].as_slice().len() == 1
                    && normalized_price(&current.as_slice()[0].as_slice()[0]),
                "SQL0 exact authorized projection",
            )?;
            drop(current);
            parsed.release_checked().map_err(G1vError::from)?;
            let unsupported = parse_sql0("SELECT price FROM items LIMIT 0", &mut grant(&ledger)?)
                .map_err(G1vError::from)?;
            require(
                matches!(Q0Statement::from_sql0(&selected_relation,2_u128.to_be_bytes(),&unsupported,&[]),
                Err(e) if e.code()==ErrorCode::Unsupported),
                "SQL0 LIMIT refusal before dispatch",
            )?;
            unsupported.release_checked().map_err(G1vError::from)?;
        }
        #[cfg(all(
            feature = "sdl0-q0",
            not(any(
                feature = "agg0-global",
                feature = "agg0-grouped",
                feature = "q0-order1",
                feature = "sqlj1-local"
            ))
        ))]
        {
            use samueldb_sdl::parse_sdl0;
            let selected_relation = object(&ledger)?;
            let mut frontend = grant(&ledger)?;
            let parsed = parse_sdl0(
                "FROM ITEMS WHERE id >= INT \"9007199254740993\" SELECT price;",
                &mut frontend,
            )
            .map_err(|d| d.error())?;
            let neutral = parsed.lower(&mut frontend).map_err(|d| d.error())?;
            let make = || {
                Q0Statement::from_sdl0_neutral(
                    &selected_relation,
                    2_u128.to_be_bytes(),
                    &neutral,
                    &[],
                )
            };
            let past = old.query_q0(make()?, grant(&ledger)?)?;
            require(past.as_slice().is_empty(), "SDL0 old pinned result")?;
            samueldb_transaction::release_q0_rows(past)?;
            let current = fresh.query_q0(make()?, grant(&ledger)?)?;
            require(
                current.as_slice().len() == 1
                    && current.as_slice()[0].as_slice().len() == 1
                    && normalized_price(&current.as_slice()[0].as_slice()[0]),
                "SDL0 exact authorized projection",
            )?;
            samueldb_transaction::release_q0_rows(current)?;
            parsed.release_checked()?;
            let unsupported = parse_sdl0("FROM items SELECT price LIMIT 0", &mut frontend)
                .map_err(|d| d.error())?;
            require(
                matches!(unsupported.lower(&mut frontend),Err(d) if d.error().code()==ErrorCode::Unsupported),
                "SDL0 LIMIT refusal before dispatch",
            )?;
            unsupported.release_checked()?;
            frontend.release_checked()?;
        }
        #[cfg(feature = "agg0-global")]
        {
            let selected_relation = object(&ledger)?;
            let reductions = [
                Agg0Reducer::CountRows,
                Agg0Reducer::SumInteger(1_u128.to_be_bytes()),
                Agg0Reducer::CountField(1_u128.to_be_bytes()),
                Agg0Reducer::SumInteger(1_u128.to_be_bytes()),
            ];
            let intent = Agg0Intent::from_selector("agg0-global")?;
            let make = || Agg0Statement::new(intent, &selected_relation, &reductions);
            let earlier = old.query_q0(make()?, grant(&ledger)?)?;
            let rows = earlier.as_slice();
            require(rows.len() == 1, "AGG0 empty-source complete row")?;
            let old_slots = rows[0].values();
            require(
                old_slots.len() == 4
                    && matches!(&old_slots[0],Value::Integer(n) if n.sign()==Sign::Zero)
                    && matches!(&old_slots[1], Value::Null)
                    && matches!(&old_slots[2],Value::Integer(n) if n.sign()==Sign::Zero)
                    && matches!(&old_slots[3], Value::Null),
                "AGG0 exact empty source counts and nullable sums",
            )?;
            release_aggregate(earlier)?;
            let current = fresh.query_q0(make()?, grant(&ledger)?)?;
            let rows = current.as_slice();
            require(
                rows.len() == 1 && rows[0].descriptors().len() == 4 && rows[0].values().len() == 4,
                "AGG0 complete one-row positional envelope",
            )?;
            require(
                rows[0].descriptors().iter().enumerate().all(|(i, d)| {
                    d.position() == i as u64
                        && d.declared_type() == DeclaredType::Integer
                        && d.nullable() == (i == 1 || i == 3)
                }),
                "AGG0 exact positional descriptors",
            )?;
            let v = rows[0].values();
            require(
                matches!(&v[0],Value::Integer(n) if n.sign()==Sign::Positive && n.limbs()==[1])
                    && wide(&v[1])
                    && matches!(&v[2],Value::Integer(n) if n.sign()==Sign::Positive && n.limbs()==[1])
                    && wide(&v[3]),
                "AGG0 repeated exact wide SUM and independent COUNT",
            )?;
            release_aggregate(current)?;
        }
        #[cfg(feature = "agg0-grouped")]
        {
            let selected = object(&ledger)?;
            let reducers = [
                Agg0Reducer::CountRows,
                Agg0Reducer::SumInteger(1_u128.to_be_bytes()),
            ];
            let make = || {
                Group0Statement::new(
                    Group0Intent::from_selector("agg0-grouped")?,
                    &selected,
                    3_u128.to_be_bytes(),
                    &reducers,
                    2,
                )
            };
            let past = old.query_q0(make()?, grant(&ledger)?)?;
            require(
                past.as_slice().len() == 1
                    && past.as_slice()[0].rows().is_empty()
                    && past.as_slice()[0].descriptors().len() == 3,
                "GROUP0 empty result with schema",
            )?;
            release_grouped_aggregate(past)?;
            let current = fresh.query_q0(make()?, grant(&ledger)?)?;
            let groups = current.as_slice()[0].rows();
            require(
                groups.len() == 1
                    && groups[0].values().len() == 3
                    && matches!(&groups[0].values()[0], Value::Null)
                    && matches!(&groups[0].values()[1],Value::Integer(n) if n.limbs()==[1])
                    && wide(&groups[0].values()[2]),
                "GROUP0 null-last bucket and exact wide sum",
            )?;
            release_grouped_aggregate(current)?;
        }
        #[cfg(feature = "q0-order1")]
        {
            let selected = object(&ledger)?;
            let projection = [2_u128.to_be_bytes()];
            let make = || {
                Order1Statement::new(
                    Order1Intent::from_selector("q0-order1")?,
                    &selected,
                    1_u128.to_be_bytes(),
                    &projection,
                    None,
                    &[],
                    &[],
                    2,
                    bound(100_000)
                        .with(Dimension::DurationTicks, 0)
                        .with(Dimension::NestingDepth, 0),
                )
            };
            let past = old.query_q0(make()?, grant(&ledger)?)?;
            require(
                past.as_slice().is_empty(),
                "ORDER1 old ordered result empty",
            )?;
            samueldb_transaction::release_q0_rows(past)?;
            let current = fresh.query_q0(make()?, grant(&ledger)?)?;
            require(
                current.as_slice().len() == 1
                    && current.as_slice()[0].as_slice().len() == 1
                    && normalized_price(&current.as_slice()[0].as_slice()[0]),
                "ORDER1 complete projection without ranking key",
            )?;
            samueldb_transaction::release_q0_rows(current)?;
        }
        #[cfg(feature = "sqlj1-local")]
        {
            use samueldb_query::language::sql::parse_sqlj1;
            let selected = object(&ledger)?;
            let parsed = parse_sqlj1(
                "SELECT l.price,r.price FROM items AS l INNER JOIN items AS r ON r.id=l.id;",
                &mut grant(&ledger)?,
            )
            .map_err(G1vError::from)?;
            let make = || {
                SqlJ1Statement::new(
                    &selected,
                    2_u128.to_be_bytes(),
                    &selected,
                    2_u128.to_be_bytes(),
                    &parsed,
                    &[],
                )
            };
            let past = old.query_q0(make()?, grant(&ledger)?)?;
            require(
                past.as_slice().len() == 1
                    && past.as_slice()[0].rows().is_empty()
                    && past.as_slice()[0].descriptors().len() == 2,
                "SQL-J1 old pin empty",
            )?;
            samueldb_query::release_join(past)?;
            let current = fresh.query_q0(make()?, grant(&ledger)?)?;
            require(
                current.as_slice().len() == 1
                    && current.as_slice()[0].rows().len() == 1
                    && current.as_slice()[0].rows()[0].values().len() == 2
                    && normalized_price(&current.as_slice()[0].rows()[0].values()[0])
                    && normalized_price(&current.as_slice()[0].rows()[0].values()[1]),
                "SQL-J1 exact self join",
            )?;
            samueldb_query::release_join(current)?;
            parsed.release_checked().map_err(G1vError::from)?;
        }
        old.end()?;
        fresh.end()?;
        require(
            db.close(CloseDeadline::Immediate)? == DrainObservation::Closed
                && auth.usage()?.adopted == 0,
            "first owner retirement",
        )?;

        // Independently selected fresh incarnation, never a recovery attempt.
        open_host!(ledger, registry2, auth2, adapter2, db2);
        require(
            db.identity().sequence() == db2.identity().sequence()
                && !db.identity().same_instance(&db2.identity()),
            "fresh identity",
        )?;
        let reopened = db2.begin_read(ReadMode::Snapshot, grant(&ledger)?)?;
        require(
            matches!(get!(reopened), G1vReadResult::NotFound),
            "fresh empty instance",
        )?;
        reopened.end()?;
        require(
            db2.close(CloseDeadline::Immediate)? == DrainObservation::Closed
                && auth2.usage()?.adopted == 0,
            "fresh owner retirement",
        )?;
        // Emit only fixed, independently checked synthetic results after both
        // original owners have affirmed cleanup. No raw data/error/secret.
        let mut out = io::stdout().lock();
        writeln!(
            out,
            "synthetic G1-V: CommittedVolatile, frontier=2, catalog_epoch=1"
        )?;
        writeln!(
            out,
            "exact key=9007199254740993, normalized decimal=12.3; old reader absent"
        )?;
        writeln!(
            out,
            "fresh incarnation: frontier=0, catalog_epoch=0, absent; both closed"
        )?;
        writeln!(
            out,
            "durability=unsupported; network=unsupported; synthetic clock only"
        )?;
        #[cfg(all(
            feature = "q0-reference",
            not(any(
                feature = "agg0-global",
                feature = "agg0-grouped",
                feature = "q0-order1",
                feature = "sqlj1-local"
            ))
        ))]
        writeln!(
            out,
            "synthetic Q0: exact projected decimal=12.3; old pinned result empty; complete output"
        )?;
        #[cfg(all(feature = "sql0-q0",not(any(feature="agg0-global",feature="agg0-grouped",feature="q0-order1",feature="sqlj1-local"))))]
        writeln!(out,
            "synthetic SQL0-Q0: exact projected decimal=12.3; old pinned result empty; LIMIT refused")?;
        #[cfg(all(feature = "sdl0-q0", not(any(feature = "agg0-global", feature = "agg0-grouped", feature = "q0-order1",feature = "sqlj1-local"))))]
        writeln!(out, "synthetic SDL0-Q0: exact projected decimal=12.3; old pinned result empty; LIMIT refused")?;
        #[cfg(feature = "agg0-global")]
        writeln!(out,"synthetic AGG0: empty [0,NULL,0,NULL]; current [1,9007199254740993,1,9007199254740993]; complete owner result")?;
        #[cfg(feature = "agg0-grouped")]
        writeln!(
            out,
            "synthetic GROUP0: empty groups with schema; [NULL,1,9007199254740993] complete"
        )?;
        #[cfg(feature="q0-order1")]
        writeln!(out,"synthetic ORDER1: empty old read; complete exact projected decimal=12.3 without hidden ranking key")?;
        #[cfg(feature = "sqlj1-local")]
        writeln!(out,"synthetic SQL-J1: same-cut two-role self join; old pin empty; exact decimal projections=12.3")?;
        out.flush()?;
        Ok(())
    }

    pub fn report_failure(e: DemoError) {
        let mut err = io::stderr().lock();
        match e {
            DemoError::Owner(e) => {
                let _ = writeln!(
                    err,
                    "synthetic G1-V refused: {:?} at {:?}",
                    e.code(),
                    e.phase()
                );
            }
            DemoError::Unexpected(stage) => {
                let _ = writeln!(err, "synthetic G1-V verification failed: {}", stage);
            }
            DemoError::Console(e) => {
                let _ = writeln!(err, "synthetic G1-V console failure: {:?}", e.kind());
            }
        }
    }
}
#[cfg(all(feature = "g1-v", not(feature = "sdl-k1-local")))]
fn main() -> ExitCode {
    // No runtime profile switches or unbounded user input.
    if std::env::args_os().nth(1).is_some() {
        return ExitCode::FAILURE;
    }
    match local::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            local::report_failure(e);
            ExitCode::FAILURE
        }
    }
}
#[cfg(not(feature = "g1-v"))]
fn main() -> ExitCode {
    // A default-off binary cannot silently select a provider/profile.
    ExitCode::FAILURE
}

#[cfg(feature = "sdl-k1-local")]
mod local_k1 {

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
        CheckedText, CreationSpec, DeclaredType, G1vReadResult, G1vWriteRequest, G1vWriteResult,
        ObjectRef, OwnedCreationSpec, RowOrValue, Value,
    };
    use samueldb_numeric::{BigInt, BigRational};
    use samueldb_platform::{HostDescriptor, HostIdentity, VolatileHost};
    use samueldb_query::{K1Intent, K1ReferenceExecutor, K1Statement};
    use samueldb_registry::{
        Descriptor, K1PointConformanceEvidence, LocalScope, Registry, ReviewedK1PointStaticRecord,
        Role, SemanticEvidence,
    };
    use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
    use samueldb_sdl::parse_sdl_k1;
    use samueldb_security::{
        Action, ActionSet, LocalPolicy, ObjectScope, PermissionSet, Q0FieldPolicy, Q0RelationGrant,
    };
    use samueldb_storage_api::BoundG1vEncoder;
    use samueldb_storage_memory::{MemoryCapacity, MemoryStore, ProviderOwner, SyntheticClock};
    use samueldb_transaction::{release_k1_point, AdapterBudget, K1Adapter, VolatileAdapter};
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

    fn rational(l: &ResourceLedger, n: i64, d: i64) -> Result<Value<'_>> {
        Ok(Value::Rational(BigRational::new(
            &BigInt::from_i64(n, &mut grant(l)?)?,
            &BigInt::from_i64(d, &mut grant(l)?)?,
            &mut grant(l)?,
        )?))
    }
    fn text<'a>(l: &'a ResourceLedger, s: &str) -> Result<Value<'a>> {
        Ok(Value::Text(CheckedText::from_str(s, &mut grant(l)?)?))
    }
    pub fn run() -> Result<()> {
        let l = ledger();
        let mut registry = Registry::new(grant(&l)?, 8)?;
        let mut auth = registry.bootstrap()?;
        let boot = auth.view()?;
        let scope = LocalScope::from_reviewed_label([7; 16]);
        let ctx = LocalContext::new(
            SyntheticPrincipal::from_host_label([8; 16])?,
            scope,
            Namespace::Main,
            1,
        );
        let clock = SyntheticClock::new(1);
        let owner = ProviderOwner::new();
        let store = MemoryStore::new(
            HostRootIdentity::from_registry_view(&boot),
            &owner,
            &clock,
            MemoryCapacity {
                roots: 16,
                pins: 16,
                borrows: 16,
            },
        )?;
        let hd = HostDescriptor::local_volatile(HostIdentity::new([3; 16], 1, [4; 32])?);
        let phost =
            VolatileHost::qualify(hd, hd, &[samueldb_platform::Capability::VolatileMemory])?;
        let relations = [
            Q0RelationGrant::new(2_u128.to_be_bytes(), false, false, &[])
                .with_k1_rights(true, true, true),
        ];
        let policy = LocalPolicy::new(
            ctx,
            PermissionSet::new(full_actions(), ObjectScope::AllMain),
        )
        .with_q0_fields(Q0FieldPolicy::new(&relations));
        let budget = |n, ticks| {
            quantities(n)
                .with(Dimension::NestingDepth, 0)
                .with(Dimension::DurationTicks, ticks)
        };
        let adapter = K1Adapter::new(
            VolatileAdapter::new(
                store,
                HostRootIdentity::from_registry_view(&boot),
                policy,
                BoundG1vEncoder::new(phost.memory_provider()),
                AdapterBudget {
                    catalog_capacity: 8,
                    provider_open: budget(100_000, 0),
                    provider_begin: budget(10_000, 100),
                    member_read: budget(100_000, 100),
                    provider_prepare: budget(100_000, 100),
                    page_limit: 1,
                },
            ),
            K1ReferenceExecutor::new(),
        );
        let descriptor =
            Descriptor::local_k1_point_reference([9; 32], [10; 32], [11; 32], [12; 32]);
        let reviewed = ReviewedK1PointStaticRecord::new(
            &adapter,
            descriptor,
            scope,
            SemanticEvidence {
                read_semantics: true,
                write_semantics: true,
                key_order_semantics: true,
            },
            K1PointConformanceEvidence {
                exact_descriptor_key_rights: true,
                exact_single_point_resolution: true,
                distinct_point_child_drain: true,
                disjoint_envelope_custody: true,
                final_transfer: true,
                no_pre_release_disclosure: true,
            },
        );
        let approved = auth.prepare_k1_point_static(&adapter, descriptor, scope, reviewed)?;
        let binding = auth.bind_approved_static(approved, boot.generation())?;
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
                    Capability::TypedQuery,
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

        let spec = OwnedCreationSpec::copy_from(
            CreationSpec::Kv {
                name: "ratios",
                key: DeclaredType::Text,
                value: DeclaredType::Rational,
            },
            &mut grant(&l)?,
        )?;
        let mut w = db.begin_write(grant(&l)?)?;
        require(matches!(
            w.write(
                G1vWriteRequest::CreateKV {
                    spec,
                    expected_epoch: 0
                },
                grant(&l)?
            )?,
            G1vWriteResult::Staged(_)
        ))?;
        require(w.commit(grant(&l)?)?.frontier() == 1)?;
        w.end_committed()?;
        let old = db.begin_read(ReadMode::Snapshot, grant(&l)?)?;
        let mut w = db.begin_write(grant(&l)?)?;
        require(matches!(
            w.write(
                G1vWriteRequest::Put {
                    object: object(&l, "ratios")?,
                    key: text(&l, "one-third")?,
                    row_or_value: RowOrValue::Value(rational(&l, 1, 3)?)
                },
                grant(&l)?
            )?,
            G1vWriteResult::Staged(_)
        ))?;
        require(w.commit(grant(&l)?)?.frontier() == 2)?;
        w.end_committed()?;
        let read = db.begin_read(ReadMode::Snapshot, grant(&l)?)?;
        let mut frontend = grant(&l)?;
        let parsed = parse_sdl_k1(
            "LOOKUP ratios KEY \"one-third\" RETURN VALUE",
            &mut frontend,
        )
        .map_err(|d| d.error())?;
        let neutral = parsed.lower(&mut frontend).map_err(|d| d.error())?;
        let make = || {
            K1Statement::from_sdl_k1_neutral(
                K1Intent::from_selector("sdl-k1-local")?,
                2_u128.to_be_bytes(),
                neutral,
                &[],
            )
        };
        let point = old.query_q0(make()?, grant(&l)?)?;
        let absent = matches!(point.as_slice(), [G1vReadResult::NotFound]);
        release_k1_point(point)?;
        require(absent)?;
        let point = read.query_q0(make()?, grant(&l)?)?;
        let found = matches!(point.as_slice(),[G1vReadResult::Found(entry)] if matches!(entry.entry().value(),RowOrValue::Value(Value::Rational(r)) if r.numerator().limbs()==[1] && r.denominator().limbs()==[3]) && matches!(entry.entry().key(),Value::Text(t) if t.as_bytes()==b"one-third") && entry.entry().visibility()==samueldb_model::Visibility::Committed(2));
        release_k1_point(point)?;
        require(found)?;
        parsed.release_checked()?;
        frontend.release_checked()?;
        old.end()?;
        read.end()?;
        require(db.close(CloseDeadline::Immediate)? == DrainObservation::Closed)?;
        require(auth.usage()?.adopted == 0)?;
        Ok(())
    }
    fn require(condition: bool) -> Result<()> {
        if condition {
            Ok(())
        } else {
            Err(G1vError::refusal(
                ErrorCode::Corrupt,
                OperationPhase::Validation,
            ))
        }
    }
}
#[cfg(feature = "sdl-k1-local")]
fn main() -> ExitCode {
    if std::env::args_os().nth(1).is_some() {
        return ExitCode::FAILURE;
    }
    match local_k1::run() {
        Ok(()) => {
            use std::io::Write;
            let mut out = std::io::stdout().lock();
            if writeln!(
                out,
                "synthetic SDL-K1: old pinned absence; current one-third=1/3; exact complete point"
            )
            .and_then(|()| out.flush())
            .is_ok()
            {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            use std::io::Write;
            let _ = writeln!(
                std::io::stderr().lock(),
                "synthetic SDL-K1 refused: {:?} at {:?}",
                e.code(),
                e.phase()
            );
            ExitCode::FAILURE
        }
    }
}
