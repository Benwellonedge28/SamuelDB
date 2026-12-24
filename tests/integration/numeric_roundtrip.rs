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
use samueldb_error::ErrorCode;
use samueldb_model::{DeclaredType, Value};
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
fn grant(l: &ResourceLedger) -> RequestGrant<'_> {
    l.admit(Estimate::known(quantities(4_000_000))).unwrap()
}

fn integer_value(v: &Value<'_>) -> i128 {
    let Value::Integer(n) = v else {
        panic!("expected integer")
    };
    let magnitude = n
        .limbs()
        .iter()
        .rev()
        .fold(0_i128, |m, &x| (m << 32) + i128::from(x));
    if n.sign() == Sign::Negative {
        -magnitude
    } else {
        magnitude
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
macro_rules! host {
    ($l:ident,$registry:ident,$auth:ident,$adapter:ident,$db:ident,$actions:expr,$objects:expr) => {
        let $l = ledger();
        host_on_ledger!($l, $registry, $auth, $adapter, $db, clock, $actions, $objects);
    };
}
macro_rules! host_on_ledger {
    ($l:ident,$registry:ident,$auth:ident,$adapter:ident,$db:ident,$clock:ident,$actions:expr,$objects:expr) => {
        let mut $registry = Registry::new(grant(&$l), 8).unwrap();
        let mut $auth = $registry.bootstrap().unwrap();
        let boot_view = $auth.view().unwrap();
        let scope = LocalScope::from_reviewed_label([7; 16]);
        let ctx = LocalContext::new(
            SyntheticPrincipal::from_host_label([8; 16]).unwrap(),
            scope,
            Namespace::Main,
            1,
        );
        let desc = Descriptor::local_g1v([9; 32], [10; 32]);
        let owner = ProviderOwner::new();
        let $clock = SyntheticClock::new(1);
        let store = MemoryStore::new(
            HostRootIdentity::from_registry_view(&boot_view),
            &owner,
            &$clock,
            MemoryCapacity {
                roots: 16,
                pins: 16,
                borrows: 16,
            },
        )
        .unwrap();
        let hdesc = HostDescriptor::local_volatile(HostIdentity::new([3; 16], 1, [4; 32]).unwrap());
        let phost = VolatileHost::qualify(
            hdesc,
            hdesc,
            &[samueldb_platform::Capability::VolatileMemory],
        )
        .unwrap();
        let $adapter = VolatileAdapter::new(
            store,
            HostRootIdentity::from_registry_view(&boot_view),
            LocalPolicy::new(ctx, PermissionSet::new($actions, $objects)),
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
        let binding = $auth
            .prepare_static(&$adapter, desc, scope, reviewed)
            .unwrap();
        let binding = $auth
            .bind_approved_static(binding, boot_view.generation())
            .unwrap();
        let view = $auth.view().unwrap();
        // Unsupported before provider opening, not a durability test.
        let before = $auth.usage().unwrap();
        let unsupported = DatabaseBuilder::validate(
            view.project_same_root(),
            ctx,
            CapabilityRequest::volatile(&[Capability::Durability], &[]),
            quantities(4_000_000),
            8,
            &mut grant(&$l),
        );
        assert_eq!(unsupported.err().unwrap().code(), ErrorCode::Unsupported);
        let after = $auth.usage().unwrap();
        assert_eq!(before.pending, after.pending);
        assert_eq!(before.adopted, after.adopted);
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
            &mut grant(&$l),
        )
        .unwrap();
        let port = binding
            .acquire(
                &view,
                open.capabilities().offer(),
                Role::LocalEnginePort,
                scope,
                grant(&$l),
            )
            .unwrap();
        let $db = open_volatile(open, port, grant(&$l)).unwrap();
        assert_eq!($db.opening_stamp().frontier(), 0);
        assert_eq!($db.opening_stamp().catalog_epoch(), 0);
        assert_eq!($auth.usage().unwrap().adopted, 1);
    };
}

#[test]
fn n01_through_n09_exact_numeric_and_cv1_literal_oracles() {
    use core::cmp::Ordering;
    use samueldb_encoding::{
        admit, CodecRequest, Direction, G1vTypedDecoder, G1vTypedEncoder, ScopeStatus,
    };
    use samueldb_model::{TypeContext, TypeDescriptor, TypeRole};
    use samueldb_numeric::{
        decimal_cmp, integer_div_rem, parse_integer, rational_to_decimal_exact, BigDecimal,
        BigRational,
    };
    host!(
        l,
        registry,
        auth,
        adapter,
        db,
        full_actions(),
        ObjectScope::AllMain
    );
    let d = TypeContext::from_effective(db.effective_capabilities()).unwrap();
    let mut g = grant(&l);
    let e = admit(
        ScopeStatus::Admitted,
        CodecRequest::G1vScalar,
        Direction::Encode,
    )
    .unwrap();
    let r = admit(
        ScopeStatus::Admitted,
        CodecRequest::G1vScalar,
        Direction::Decode,
    )
    .unwrap();
    // Exact independently transcribed profile goldens, not encoder-derived expectations.
    fn check<'a>(
        v: &Value<'a>,
        expected: &[u8],
        t: TypeDescriptor,
        e: &samueldb_encoding::AdmittedCodec,
        r: &samueldb_encoding::AdmittedCodec,
        provider: &samueldb_platform::VolatileMemoryProvider<'_>,
        g: &mut RequestGrant<'a>,
    ) {
        let bytes = G1vTypedEncoder::encode_scalar(e, provider, t, v, g).unwrap();
        assert_eq!(bytes.as_slice(), expected);
        let decoded = G1vTypedDecoder::decode_scalar(r, t, expected, g).unwrap();
        assert_eq!(decoded.consumed(), expected.len());
        assert_eq!(decoded.value().declared_type(), v.declared_type());
        let round = G1vTypedEncoder::encode_scalar(e, provider, t, decoded.value(), g).unwrap();
        assert_eq!(round.as_slice(), expected);
    }
    let hd = HostDescriptor::local_volatile(HostIdentity::new([5; 16], 1, [6; 32]).unwrap());
    let host =
        VolatileHost::qualify(hd, hd, &[samueldb_platform::Capability::VolatileMemory]).unwrap();
    let provider = host.memory_provider();
    let ti = TypeDescriptor::bind(
        d,
        DeclaredType::Integer,
        TypeRole::Field { nullable: false },
    )
    .unwrap();
    let td = TypeDescriptor::bind(
        d,
        DeclaredType::Decimal,
        TypeRole::Field { nullable: false },
    )
    .unwrap();
    let tr = TypeDescriptor::bind(
        d,
        DeclaredType::Rational,
        TypeRole::Field { nullable: false },
    )
    .unwrap();
    let zero = Value::Integer(parse_integer(b"-0", &mut g).unwrap());
    check(&zero, &[3, 1, 0], ti, &e, &r, &provider, &mut g);
    for b in [b"01".as_slice(), b"+1".as_slice(), "−0".as_bytes()] {
        assert_eq!(
            parse_integer(b, &mut g).err().unwrap().code(),
            ErrorCode::InvalidValue
        );
    }
    let negative = Value::Integer(parse_integer(b"-256", &mut g).unwrap());
    check(&negative, &[3, 3, 2, 1, 0], ti, &e, &r, &provider, &mut g);
    let wide =
        Value::Integer(parse_integer(b"1361129467683753853853498429727072845947", &mut g).unwrap());
    check(
        &wide,
        &[
            3, 18, 1, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 123,
        ],
        ti,
        &e,
        &r,
        &provider,
        &mut g,
    );
    let c = BigInt::from_i64(1230, &mut g).unwrap();
    let exp = BigInt::from_i64(-2, &mut g).unwrap();
    let dec = Value::Decimal(BigDecimal::new(&c, &exp, &mut g).unwrap());
    check(
        &dec,
        &[4, 8, 3, 2, 1, 123, 3, 2, 2, 1],
        td,
        &e,
        &r,
        &provider,
        &mut g,
    );
    let c = BigInt::from_i64(123, &mut g).unwrap();
    let exp = BigInt::from_i64(-1, &mut g).unwrap();
    let normalized = Value::Decimal(BigDecimal::new(&c, &exp, &mut g).unwrap());
    check(
        &normalized,
        &[4, 8, 3, 2, 1, 123, 3, 2, 2, 1],
        td,
        &e,
        &r,
        &provider,
        &mut g,
    );
    let a = BigInt::from_i64(6, &mut g).unwrap();
    let b = BigInt::from_i64(-8, &mut g).unwrap();
    let rat = Value::Rational(BigRational::new(&a, &b, &mut g).unwrap());
    check(
        &rat,
        &[5, 8, 3, 2, 2, 3, 3, 2, 1, 4],
        tr,
        &e,
        &r,
        &provider,
        &mut g,
    );
    let one = BigInt::from_i64(1, &mut g).unwrap();
    let three = BigInt::from_i64(3, &mut g).unwrap();
    let third = BigRational::new(&one, &three, &mut g).unwrap();
    assert_eq!(
        rational_to_decimal_exact(&third, &mut g)
            .err()
            .unwrap()
            .code(),
        ErrorCode::NonTerminating
    );
    check(
        &Value::Rational(third),
        &[5, 8, 3, 2, 1, 1, 3, 2, 1, 3],
        tr,
        &e,
        &r,
        &provider,
        &mut g,
    );
    let eight = BigInt::from_i64(8, &mut g).unwrap();
    let fraction = BigRational::new(&one, &eight, &mut g).unwrap();
    let exact = Value::Decimal(rational_to_decimal_exact(&fraction, &mut g).unwrap());
    check(
        &exact,
        &[4, 8, 3, 2, 1, 125, 3, 2, 2, 3],
        td,
        &e,
        &r,
        &provider,
        &mut g,
    );
    for (a, b, q, rs) in [(-7, 3, -2, -1), (7, -3, -2, 1)] {
        let a = BigInt::from_i64(a, &mut g).unwrap();
        let b = BigInt::from_i64(b, &mut g).unwrap();
        let (obtained, rem) = integer_div_rem(&a, &b, &mut g).unwrap();
        assert_eq!(integer_value(&Value::Integer(obtained)), q);
        assert_eq!(integer_value(&Value::Integer(rem)), rs);
    }
    let numerator = parse_integer(
        b"-6277101735386680764176071790128604879694857260411769585676",
        &mut g,
    )
    .unwrap();
    let divisor = parse_integer(b"18446744073709551617", &mut g).unwrap();
    let expected_q = parse_integer(b"-340282366920938463463374607431768211463", &mut g).unwrap();
    let expected_r = BigInt::from_i64(-5, &mut g).unwrap();
    let (q, remainder) = integer_div_rem(&numerator, &divisor, &mut g).unwrap();
    assert_eq!(
        samueldb_numeric::integer_cmp(&q, &expected_q, &mut g).unwrap(),
        Ordering::Equal
    );
    assert_eq!(
        samueldb_numeric::integer_cmp(&remainder, &expected_r, &mut g).unwrap(),
        Ordering::Equal
    );
    assert_eq!(
        integer_div_rem(&numerator, &BigInt::zero(), &mut g)
            .err()
            .unwrap()
            .code(),
        ErrorCode::InvalidValue
    );
    let exponent = parse_integer(b"999999999999999999999999999999999999999999998", &mut g).unwrap();
    let c1 = BigInt::from_i64(123, &mut g).unwrap();
    let c2 = BigInt::from_i64(124, &mut g).unwrap();
    let v1 = BigDecimal::new(&c1, &exponent, &mut g).unwrap();
    let v2 = BigDecimal::new(&c2, &exponent, &mut g).unwrap();
    assert_eq!(decimal_cmp(&v1, &v2, &mut g).unwrap(), Ordering::Less);
    let n1 = BigDecimal::new(&BigInt::from_i64(-123, &mut g).unwrap(), &exponent, &mut g).unwrap();
    let n2 = BigDecimal::new(&BigInt::from_i64(-124, &mut g).unwrap(), &exponent, &mut g).unwrap();
    assert_eq!(decimal_cmp(&n1, &n2, &mut g).unwrap(), Ordering::Greater);
    let mut prefix = l
        .admit(Estimate::known(
            Quantities::ZERO
                .with(Dimension::InputBytes, 2)
                .with(Dimension::WorkUnits, 32)
                .with(Dimension::NestingDepth, 1),
        ))
        .unwrap();
    assert_eq!(
        G1vTypedDecoder::decode_scalar(&r, ti, &[3, 2, 1], &mut prefix)
            .err()
            .unwrap()
            .code(),
        ErrorCode::InvalidValue
    );
    assert_eq!(
        G1vTypedDecoder::decode_scalar(&r, ti, &[3, 2, 1, 1], &mut prefix)
            .err()
            .unwrap()
            .code(),
        ErrorCode::ResourceExhausted
    );
    assert_eq!(
        db.close(CloseDeadline::Immediate).unwrap(),
        DrainObservation::Closed
    );
    assert_eq!(auth.usage().unwrap().adopted, 0);
}

/// N10 explicitly exercises the public refusal entry, independent of the
/// CV1 encoder or host arithmetic. Exact-only G1-V never rounds a half tie.
#[test]
fn n10_explicit_half_even_refusal_keeps_exact_inputs_and_custody() {
    use samueldb_error::{EffectDisposition, OperationPhase};
    use samueldb_numeric::{
        quantize_decimal, rational_to_decimal_exact, BigDecimal, BigRational,
        DecimalQuantizationRequest,
    };

    let l = ledger();
    let mut g = grant(&l);
    let exponent = BigInt::from_i64(-1, &mut g).unwrap();
    let quantum = BigInt::zero();
    let mut zero_grant = l.admit(Estimate::known(Quantities::ZERO)).unwrap();

    for coefficient in [25_i64, 35, -25, -35, 24, -26] {
        let original = BigInt::from_i64(coefficient, &mut g).unwrap();
        let value = BigDecimal::new(&original, &exponent, &mut g).unwrap();
        let before = l.snapshot().unwrap();
        for admitted in [&mut g, &mut zero_grant] {
            let grant_before = admitted.held();
            let refusal = quantize_decimal(
                DecimalQuantizationRequest::HalfEven {
                    value: &value,
                    quantum: &quantum,
                },
                admitted,
            )
            .unwrap_err();
            assert_eq!(refusal.code(), ErrorCode::Unsupported);
            assert_eq!(refusal.phase(), OperationPhase::Scope);
            assert_eq!(refusal.disposition(), EffectDisposition::NoNewPublication);
            assert_eq!(refusal.reason(), None);
            assert_eq!(l.snapshot().unwrap(), before);
            assert_eq!(admitted.held(), grant_before);
            assert_eq!(
                value.coefficient().limbs(),
                &[u32::try_from(coefficient.unsigned_abs()).unwrap()]
            );
            assert_eq!(
                value.coefficient().sign(),
                if coefficient < 0 {
                    Sign::Negative
                } else {
                    Sign::Positive
                }
            );
            assert_eq!(value.exponent().limbs(), &[1]);
            assert_eq!(value.exponent().sign(), Sign::Negative);
            assert!(quantum.is_zero());
        }
    }

    let one = BigInt::from_i64(1, &mut g).unwrap();
    let three = BigInt::from_i64(3, &mut g).unwrap();
    let third = BigRational::new(&one, &three, &mut g).unwrap();
    let held = l.snapshot().unwrap().held();
    let mut exact_grant = grant(&l);
    assert_eq!(
        rational_to_decimal_exact(&third, &mut exact_grant)
            .unwrap_err()
            .code(),
        ErrorCode::NonTerminating
    );
    exact_grant.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), held);
    assert_eq!(third.numerator().limbs(), &[1]);
    assert_eq!(third.denominator().limbs(), &[3]);
}
