//! # Ownership
//! Exact immutable Integer, Decimal and Rational reference kernels for G1-V.
//! # Does not own
//! Type/schema admission, SQL, locales, CV1, transaction decisions or new resource grants.
//! # Invariants
//! Canonical owned results; exact arithmetic or typed refusal. No implicit casts.
//! # Integration
//! Resource owner grant → numeric checked kernel → canonical numeric result.
//! # Resource safety
//! Every variable-size buffer uses the existing checked Resource custody path.
//! # Testing
//! Independent exact vectors, signed quotient/remainder, normalization and budget refusal.

#![forbid(unsafe_code)]
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod arithmetic;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod bigdecimal;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod bigint;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod bigrational;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod comparison;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod conversion;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod digit_count;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod formatting;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod limb;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod parsing;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod precision;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
mod sign;

#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use arithmetic::{integer_add, integer_div_rem, integer_mul, integer_sub};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use bigdecimal::BigDecimal;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use bigint::BigInt;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use bigrational::BigRational;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use comparison::{decimal_cmp, integer_cmp, rational_cmp};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use conversion::{quantize_decimal, rational_to_decimal_exact, DecimalQuantizationRequest};
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use parsing::parse_integer;
#[cfg(any(feature = "g1-v", feature = "d1c-id1"))]
pub use sign::Sign;

#[cfg(all(test, any(feature = "g1-v", feature = "d1c-id1")))]
mod tests {
    use super::*;
    use core::cmp::Ordering;
    use samueldb_error::{ErrorCode, ErrorReason};
    use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
    pub(crate) fn ledger() -> ResourceLedger {
        ResourceLedger::new(
            Quantities::ZERO
                .with(Dimension::MemoryBytes, 20_000_000)
                .with(Dimension::RetainedBytes, 20_000_000)
                .with(Dimension::InputBytes, 10_000)
                .with(Dimension::WorkUnits, 100_000_000),
        )
    }
    fn grant(owner: &ResourceLedger) -> RequestGrant<'_> {
        owner
            .admit(Estimate::known(owner.snapshot().unwrap().limit()))
            .unwrap()
    }
    fn small(v: &BigInt<'_>) -> i128 {
        let mut n = 0_i128;
        for x in v.limbs().iter().rev() {
            n = (n << 32) | i128::from(*x);
        }
        if v.sign() == Sign::Negative {
            -n
        } else {
            n
        }
    }
    #[test]
    fn n10_named_half_even_refused_before_payload_or_resource_work() {
        use samueldb_error::{EffectDisposition, OperationPhase};

        let owner = ledger();
        let mut g = grant(&owner);
        let exponent = BigInt::from_i64(-1, &mut g).unwrap();
        let zero_quantum = BigInt::zero();
        let mut no_work_or_output = owner.admit(Estimate::known(Quantities::ZERO)).unwrap();
        for coefficient in [25, 35, -25, -35, 24, -26] {
            let c = BigInt::from_i64(coefficient, &mut g).unwrap();
            let value = BigDecimal::new(&c, &exponent, &mut g).unwrap();
            let before = owner.snapshot().unwrap();
            for request_grant in [&mut g, &mut no_work_or_output] {
                let grant_before = request_grant.held();
                let refusal = quantize_decimal(
                    DecimalQuantizationRequest::HalfEven {
                        value: &value,
                        quantum: &zero_quantum,
                    },
                    request_grant,
                )
                .unwrap_err();
                assert_eq!(refusal.code(), ErrorCode::Unsupported);
                assert_eq!(refusal.phase(), OperationPhase::Scope);
                assert_eq!(refusal.disposition(), EffectDisposition::NoNewPublication);
                assert_eq!(refusal.reason(), None);
                assert_eq!(owner.snapshot().unwrap(), before);
                assert_eq!(request_grant.held(), grant_before);
                assert_eq!(small(value.coefficient()), i128::from(coefficient));
                assert_eq!(small(value.exponent()), -1);
                assert!(zero_quantum.is_zero());
            }
        }
    }

    #[test]
    fn nested_numeric_custody_does_not_alias_foreign_ledger() {
        let owner = ledger();
        let other = ledger();
        let mut g = grant(&owner);
        let foreign = grant(&other);
        let n = BigInt::from_i64(-17, &mut g).unwrap();
        let d = BigInt::from_i64(9, &mut g).unwrap();
        let decimal = BigDecimal::new(&n, &d, &mut g).unwrap();
        let rational = BigRational::new(&n, &d, &mut g).unwrap();
        assert!(n.same_ledger(&g));
        assert!(!n.same_ledger(&foreign));
        assert!(decimal.same_ledger(&g));
        assert!(!decimal.same_ledger(&foreign));
        assert!(rational.same_ledger(&g));
        assert!(!rational.same_ledger(&foreign));
        assert!(BigInt::zero().same_ledger(&foreign));
    }

    #[test]
    fn exact_attempt_lineage_rejects_same_ledger_mixed_numeric_members() {
        let owner = ledger();
        let other = ledger();
        let mut root = grant(&owner);
        let mut foreign = grant(&other);
        let bound = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100_000)
            .with(Dimension::RetainedBytes, 100_000)
            .with(Dimension::InputBytes, 128)
            .with(Dimension::WorkUnits, 100_000);
        let (mut a, a_lineage) = root.split_attempt(bound).unwrap();
        let (mut b, b_lineage) = root.split_attempt(bound).unwrap();
        let mut descendant = a
            .split(
                Quantities::ZERO
                    .with(Dimension::RetainedBytes, 100)
                    .with(Dimension::MemoryBytes, 100)
                    .with(Dimension::WorkUnits, 100),
            )
            .unwrap();
        let integer = BigInt::from_i64(-17, &mut descendant).unwrap();
        let exponent = BigInt::from_i64(9, &mut a).unwrap();
        let f = BigInt::from_i64(9, &mut foreign).unwrap();
        let decimal = BigDecimal::new(&integer, &exponent, &mut a).unwrap();
        let rational = BigRational::new(&integer, &exponent, &mut a).unwrap();
        // Existing same-ledger canonical constructors do not assign attempt
        // lineage. These deliberately mixed member values remain canonical,
        // but cannot appear in any exact-attempt output.
        let mixed_decimal = BigDecimal::from_canonical_parts(
            BigInt::from_i64(17, &mut a).unwrap(),
            BigInt::from_i64(9, &mut b).unwrap(),
            &mut a,
        )
        .unwrap();
        let mixed_rational = BigRational::from_canonical_parts(
            BigInt::from_i64(17, &mut a).unwrap(),
            BigInt::from_i64(9, &mut b).unwrap(),
            &mut a,
        )
        .unwrap();
        let zero_rational = BigRational::new(&BigInt::zero(), &exponent, &mut a).unwrap();
        let before = owner.snapshot().unwrap();
        let foreign_before = other.snapshot().unwrap();
        assert!(integer.matches_attempt(a_lineage));
        assert!(!integer.matches_attempt(b_lineage));
        assert!(!f.matches_attempt(a_lineage));
        assert!(decimal.matches_attempt(a_lineage));
        assert!(!decimal.matches_attempt(b_lineage));
        assert!(rational.matches_attempt(a_lineage));
        assert!(!rational.matches_attempt(b_lineage));
        assert!(mixed_decimal.same_ledger(&a));
        assert!(mixed_rational.same_ledger(&a));
        for lineage in [a_lineage, b_lineage] {
            assert!(!mixed_decimal.matches_attempt(lineage));
            assert!(!mixed_rational.matches_attempt(lineage));
            assert!(BigInt::zero().matches_attempt(lineage));
            assert!(BigDecimal::zero().matches_attempt(lineage));
        }
        assert!(zero_rational.matches_attempt(a_lineage));
        assert!(!zero_rational.matches_attempt(b_lineage)); // denominator owns [1]
        assert_eq!(owner.snapshot().unwrap(), before);
        assert_eq!(other.snapshot().unwrap(), foreign_before);
        for v in [integer, exponent, f] {
            v.release_checked().unwrap();
        }
        for v in [decimal, mixed_decimal] {
            v.release_checked().unwrap();
        }
        for v in [rational, mixed_rational, zero_rational] {
            v.release_checked().unwrap();
        }
        descendant.release_checked().unwrap();
        a.release_checked().unwrap();
        b.release_checked().unwrap();
        root.release_checked().unwrap();
        foreign.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), Quantities::ZERO);
        assert_eq!(other.snapshot().unwrap().held(), Quantities::ZERO);
    }

    #[test]
    fn zero_shortcuts_and_domain_decisions_require_inspection_work() {
        let l = ledger();
        let mut admitted = grant(&l);
        let z = BigInt::zero();
        let one = BigInt::from_u64(1, &mut admitted).unwrap();
        let rz = BigRational::new(&z, &one, &mut admitted).unwrap();
        let dz = BigDecimal::zero();
        let other = ResourceLedger::new(Quantities::ZERO);
        let mut none = other.admit(Estimate::known(Quantities::ZERO)).unwrap();
        // No owner proof of domain/zero result can be issued before its
        // mandatory sign/operand inspection work is admitted.
        assert_eq!(
            integer_div_rem(&z, &z, &mut none).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            integer_mul(&z, &z, &mut none).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            integer_add(&z, &z, &mut none).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            integer_sub(&z, &z, &mut none).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            BigDecimal::new(&z, &one, &mut none).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            dz.mul(&dz, &mut none).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            dz.add(&dz, &mut none).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            BigRational::new(&z, &z, &mut none).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            rz.div(&rz, &mut none).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(
            rational_to_decimal_exact(&rz, &mut none)
                .unwrap_err()
                .code(),
            ErrorCode::ResourceExhausted
        );
        // Admitted sign inspection proves actual domain error, not a
        // quotient allocation refusal. Original canonical zero unaffected.
        let inspect_owner = ResourceLedger::new(Quantities::ZERO.with(Dimension::WorkUnits, 1));
        let mut inspect = inspect_owner
            .admit(Estimate::known(
                Quantities::ZERO.with(Dimension::WorkUnits, 1),
            ))
            .unwrap();
        assert_eq!(
            integer_div_rem(&z, &z, &mut inspect).unwrap_err().reason(),
            Some(ErrorReason::DivisionByZero)
        );
        assert!(z.is_zero());
    }
    #[test]
    fn strict_ascii_and_canonical_zero() {
        let l = ledger();
        let mut g = grant(&l);
        for token in [b"0".as_slice(), b"-0"] {
            let n = parse_integer(token, &mut g).unwrap();
            assert_eq!(n.sign(), Sign::Zero);
            assert!(n.limbs().is_empty());
        }
        for token in [
            b"".as_slice(),
            b"-",
            b"+1",
            b"00",
            b"-001",
            b"001",
            b"1 ",
            b" 1",
            b"1x",
            "−1".as_bytes(),
            "١".as_bytes(),
        ] {
            assert_eq!(
                parse_integer(token, &mut g).unwrap_err().code(),
                ErrorCode::InvalidValue
            );
        }
        let n = parse_integer(b"-340282366920938463463374607431768211455", &mut g).unwrap();
        assert_eq!(n.sign(), Sign::Negative);
        assert_eq!(n.limbs(), &[u32::MAX; 4]);
    }
    #[test]
    fn lexical_budget_refuses_before_uninspected_suffix() {
        let l = ledger();
        let estimate = Quantities::ZERO
            .with(Dimension::InputBytes, 3)
            .with(Dimension::WorkUnits, 2)
            .with(Dimension::MemoryBytes, 40)
            .with(Dimension::RetainedBytes, 40);
        let mut g = l.admit(Estimate::known(estimate)).unwrap();
        assert_eq!(
            parse_integer(b"12x", &mut g).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(l.snapshot().unwrap().held().get(Dimension::MemoryBytes), 40);
    }
    #[test]
    fn independent_wide_integer_vectors() {
        let l = ledger();
        let mut g = grant(&l);
        let a =
            parse_integer(b"1461501637330902918327141621728628698557167110866", &mut g).unwrap();
        let b = parse_integer(b"79228162514264337603420493546", &mut g).unwrap();
        assert_eq!(a.limbs(), &[1312754386, 3279151342, 2397638646, 1, 0, 1]);
        assert_eq!(b.limbs(), &[1286608618, 2, 0, 1]);
        assert_eq!(
            integer_add(&a, &b, &mut g).unwrap().limbs(),
            &[2599363004, 3279151344, 2397638646, 2, 0, 1]
        );
        assert_eq!(
            integer_sub(&a, &b, &mut g).unwrap().limbs(),
            &[26145768, 3279151340, 2397638646, 0, 0, 1]
        );
        assert_eq!(
            integer_mul(&a, &b, &mut g).unwrap().limbs(),
            &[3102601204, 2630790334, 1794921640, 3817914220, 3279151345, 3684247264, 3, 0, 1]
        );
        let (q, r) = integer_div_rem(&a, &b, &mut g).unwrap();
        assert_eq!(q.limbs(), &[u32::MAX, u32::MAX]);
        assert_eq!(r.limbs(), &[2599363004, 3279151344, 1111030028]);
        let prod = integer_mul(&q, &b, &mut g).unwrap();
        assert_eq!(
            integer_cmp(&integer_add(&prod, &r, &mut g).unwrap(), &a, &mut g).unwrap(),
            Ordering::Equal
        );
    }
    #[test]
    fn signed_arithmetic_against_native_oracle() {
        let l = ledger();
        let mut g = grant(&l);
        for x in [-99_i64, -1, 0, 1, 12, 99, i64::MAX, i64::MIN] {
            for y in [-32_i64, -1, 0, 1, 7, 31] {
                let a = BigInt::from_i64(x, &mut g).unwrap();
                let b = BigInt::from_i64(y, &mut g).unwrap();
                let (x, y) = (i128::from(x), i128::from(y));
                assert_eq!(small(&integer_add(&a, &b, &mut g).unwrap()), x + y);
                assert_eq!(small(&integer_sub(&a, &b, &mut g).unwrap()), x - y);
                assert_eq!(small(&integer_mul(&a, &b, &mut g).unwrap()), x * y);
                assert_eq!(integer_cmp(&a, &b, &mut g).unwrap(), x.cmp(&y));
                if y != 0 {
                    let (q, r) = integer_div_rem(&a, &b, &mut g).unwrap();
                    assert_eq!((small(&q), small(&r)), (x / y, x % y));
                    if r.is_zero() {
                        assert_eq!(r.sign(), Sign::Zero);
                    }
                } else {
                    let e = integer_div_rem(&a, &b, &mut g).unwrap_err();
                    assert_eq!(e.code(), ErrorCode::InvalidValue);
                    assert_eq!(e.reason(), Some(ErrorReason::DivisionByZero));
                }
            }
        }
    }
    fn dec<'a>(c: i64, e: i64, g: &mut RequestGrant<'a>) -> BigDecimal<'a> {
        let c = BigInt::from_i64(c, g).unwrap();
        let e = BigInt::from_i64(e, g).unwrap();
        BigDecimal::new(&c, &e, g).unwrap()
    }
    fn frac<'a>(n: i64, d: i64, g: &mut RequestGrant<'a>) -> BigRational<'a> {
        let n = BigInt::from_i64(n, g).unwrap();
        let d = BigInt::from_i64(d, g).unwrap();
        BigRational::new(&n, &d, g).unwrap()
    }
    fn dparts(x: &BigDecimal<'_>) -> (i128, i128) {
        (small(x.coefficient()), small(x.exponent()))
    }
    fn rparts(x: &BigRational<'_>) -> (i128, i128) {
        (small(x.numerator()), small(x.denominator()))
    }
    #[test]
    fn exact_decimal_normalization_and_arithmetic() {
        let l = ledger();
        let mut g = grant(&l);
        let a = dec(-1200, -3, &mut g);
        let b = dec(34, -2, &mut g);
        assert_eq!(dparts(&a), (-12, -1));
        assert_eq!(dparts(&b), (34, -2));
        assert_eq!(dparts(&a.add(&b, &mut g).unwrap()), (-86, -2));
        assert_eq!(dparts(&a.sub(&b, &mut g).unwrap()), (-154, -2));
        assert_eq!(dparts(&a.mul(&b, &mut g).unwrap()), (-408, -3));
        assert_eq!(dparts(&a.sub(&a, &mut g).unwrap()), (0, 0));
        assert_eq!(decimal_cmp(&a, &b, &mut g).unwrap(), Ordering::Less);
        let c = dec(12300, -2, &mut g);
        let d = dec(123, 0, &mut g);
        assert_eq!(decimal_cmp(&c, &d, &mut g).unwrap(), Ordering::Equal);
    }
    #[test]
    fn exact_decimal_comparison_and_sum_independent_scaled_grid() {
        // Every oracle input scales exactly to 10^-12; native i128 supplies
        // an independent bounded reference, not a production precision limit.
        let cases = [
            (-1_000_000_001, -9),
            (-999_999_999, -9),
            (-12, 2),
            (-12300, -4),
            (-1, -12),
            (0, 12),
            (1, -12),
            (123, -2),
            (12300, -4),
            (999_999_999, -9),
            (1_000_000_001, -9),
            (3, 12),
        ];
        let l = ledger();
        let mut g = grant(&l);
        fn scaled(c: i128, e: i128) -> i128 {
            if c == 0 {
                return 0;
            }
            c * 10i128.pow(u32::try_from(e + 12).unwrap())
        }
        for &(ac, ae) in &cases {
            for &(bc, be) in &cases {
                let a = dec(ac, ae, &mut g);
                let b = dec(bc, be, &mut g);
                let ax = scaled(i128::from(ac), i128::from(ae));
                let bx = scaled(i128::from(bc), i128::from(be));
                assert_eq!(
                    decimal_cmp(&a, &b, &mut g).unwrap(),
                    ax.cmp(&bx),
                    "{ac}e{ae} vs {bc}e{be}"
                );
                let sum = a.add(&b, &mut g).unwrap();
                let (c, e) = dparts(&sum);
                assert_eq!(scaled(c, e), ax + bx);
                assert!(c == 0 && e == 0 || c % 10 != 0);
                sum.release_checked().unwrap();
                a.release_checked().unwrap();
                b.release_checked().unwrap();
            }
        }
        drop(g);
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn exact_rational_cross_product_oracle_grid() {
        let cases = [
            (-2_147_483_647, 2_147_483_646),
            (-2, 3),
            (0, -17),
            (1, -3),
            (1, 7),
            (2, 6),
            (2_147_483_646, 2_147_483_647),
            (2_147_483_647, 2_147_483_646),
        ];
        fn normalized(a: i128, b: i128) -> (i128, i128) {
            let (mut x, mut y) = (a.unsigned_abs(), b.unsigned_abs());
            while y != 0 {
                (x, y) = (y, x % y);
            }
            let sign = if b < 0 { -1 } else { 1 };
            (
                sign * a / i128::try_from(x).unwrap(),
                sign * b / i128::try_from(x).unwrap(),
            )
        }
        let l = ledger();
        let mut g = grant(&l);
        for &(an, ad) in &cases {
            for &(bn, bd) in &cases {
                let a = frac(an, ad, &mut g);
                let b = frac(bn, bd, &mut g);
                let (an, ad) = normalized(i128::from(an), i128::from(ad));
                let (bn, bd) = normalized(i128::from(bn), i128::from(bd));
                assert_eq!(
                    rational_cmp(&a, &b, &mut g).unwrap(),
                    (an * bd).cmp(&(bn * ad))
                );
                let sum = a.add(&b, &mut g).unwrap();
                assert_eq!(rparts(&sum), normalized(an * bd + bn * ad, ad * bd));
                let product = a.mul(&b, &mut g).unwrap();
                assert_eq!(rparts(&product), normalized(an * bn, ad * bd));
                if bn != 0 {
                    let quotient = a.div(&b, &mut g).unwrap();
                    assert_eq!(rparts(&quotient), normalized(an * bd, ad * bn));
                    quotient.release_checked().unwrap();
                }
                sum.release_checked().unwrap();
                product.release_checked().unwrap();
                a.release_checked().unwrap();
                b.release_checked().unwrap();
            }
        }
        drop(g);
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn sparse_decimal_compare_does_not_expand_huge_exponent() {
        let l = ledger();
        let mut g = grant(&l);
        let e = parse_integer(b"10000000000000000000000000000000000000000", &mut g).unwrap();
        let one = BigInt::from_u64(1, &mut g).unwrap();
        let nine = BigInt::from_u64(9, &mut g).unwrap();
        let prev = integer_sub(&e, &one, &mut g).unwrap();
        let a = BigDecimal::new(&one, &e, &mut g).unwrap();
        let b = BigDecimal::new(&nine, &prev, &mut g).unwrap();
        assert_eq!(decimal_cmp(&a, &b, &mut g).unwrap(), Ordering::Greater);
        let tiny = dec(1, 0, &mut g);
        assert_eq!(
            a.add(&tiny, &mut g).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(a.exponent().limbs(), e.limbs());
    }
    #[test]
    fn sparse_coefficient_padding_and_negative_order() {
        let l = ledger();
        let mut g = grant(&l);
        let a = dec(123, 1, &mut g);
        let b = dec(1231, 0, &mut g);
        assert_eq!(decimal_cmp(&a, &b, &mut g).unwrap(), Ordering::Less);
        let a = dec(-123, 1, &mut g);
        let b = dec(-1231, 0, &mut g);
        assert_eq!(decimal_cmp(&a, &b, &mut g).unwrap(), Ordering::Greater);
    }
    #[test]
    fn rational_reduction_and_cross_cancel() {
        let l = ledger();
        let mut g = grant(&l);
        let a = frac(18, -24, &mut g);
        let b = frac(10, 21, &mut g);
        assert_eq!(rparts(&a), (-3, 4));
        assert_eq!(rparts(&b), (10, 21));
        assert_eq!(rparts(&a.add(&b, &mut g).unwrap()), (-23, 84));
        assert_eq!(rparts(&a.mul(&b, &mut g).unwrap()), (-5, 14));
        assert_eq!(rparts(&a.div(&b, &mut g).unwrap()), (-63, 40));
        assert_eq!(rational_cmp(&a, &b, &mut g).unwrap(), Ordering::Less);
        assert_eq!(rparts(&frac(0, -42, &mut g)), (0, 1));
        let z = BigInt::zero();
        assert_eq!(
            BigRational::new(&z, &z, &mut g).unwrap_err().reason(),
            Some(ErrorReason::DivisionByZero)
        );
    }
    #[test]
    fn rational_exact_decimal_and_nonterminating() {
        let l = ledger();
        let mut g = grant(&l);
        let a = frac(1, 8, &mut g);
        assert_eq!(
            dparts(&rational_to_decimal_exact(&a, &mut g).unwrap()),
            (125, -3)
        );
        let b = frac(-3, 20, &mut g);
        assert_eq!(
            dparts(&rational_to_decimal_exact(&b, &mut g).unwrap()),
            (-15, -2)
        );
        let c = frac(1, 3, &mut g);
        assert_eq!(
            rational_to_decimal_exact(&c, &mut g).unwrap_err().code(),
            ErrorCode::NonTerminating
        );
        let d = frac(5, 1, &mut g);
        assert_eq!(
            dparts(&rational_to_decimal_exact(&d, &mut g).unwrap()),
            (5, 0)
        );
    }
    #[test]
    fn canonical_constructor_and_refusal_preserve_source() {
        let l = ledger();
        let small_budget = Quantities::ZERO
            .with(Dimension::MemoryBytes, 16)
            .with(Dimension::InputBytes, 8)
            .with(Dimension::RetainedBytes, 16)
            .with(Dimension::WorkUnits, 100);
        let mut g = l.admit(Estimate::known(small_budget)).unwrap();
        assert!(BigInt::from_limbs(Sign::Positive, &[1, 0], &mut g).is_err());
        assert!(BigInt::from_limbs(Sign::Zero, &[1], &mut g).is_err());
        let a = BigInt::from_limbs(Sign::Positive, &[0, 1], &mut g).unwrap();
        let _b = a.copy_charged(&mut g).unwrap();
        assert_eq!(
            a.copy_charged(&mut g).unwrap_err().code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(a.limbs(), &[0, 1]);
    }

    #[test]
    fn exact_4933_digit_integer_without_machine_width_cap() {
        let l = ledger();
        let mut g = grant(&l);
        const DECIMAL:&str=concat!(
            "118973149535723176508575932662800713076344468709651023747267482123326135818048368690448859547261",
            "203991511543748483930925889766738130868742627452469834156500608087163436600489752214325161953144",
            "684595234570948213584703664746483098478471428096784561413847604433840488612290528685531323615869",
            "599988579010635701812081536332078096432371275716429061340687520241736532395026788008906751737227",
            "061083564754575578079343162221345190381785963069031134385065753936064964519328317829176765896540",
            "528511355613436979328172588801590841467528983253806341923488859989898062311402512167447205187243",
            "932132319840294270534136695127473901459381689828899444517340036461792837713807441134579184857359",
            "507717043764419174388964488537768473832224060823907906139947567533473978401649174262148522901484",
            "767233597789715839733422634973481144165307775825098892603089478960467615310425726014180682302758",
            "800344195145532770159807128158959716941396560843950498317125506228202662620004804214980820000206",
            "099343368123762385788062747972707287748283843870504803416463333701338540599804070190866238730160",
            "501818826257372376627924079893171770880790174026540793097641964887786960401751769193868798808800",
            "894425125882696968836419413394578015784436494605271365545490632718742853189510027869511932349680",
            "870363043619392759269234482081283429736447868686206416904245855513653205505050818989186684686379",
            "991764754729137157350070101519755909745304003303152068351821649419563669607774811059828490134361",
            "146921427412181049507797927555664516498385006205106651708464736946403664056933946483717218335295",
            "687391204264000361161878927819571005209456276130670355184033011064510199543516762668866962776382",
            "060434248035790641535421273294675607300690708887049612505006815665925276129766406549834749266179",
            "882406231221040927458456558726484641765016012317587403472626195728908146619765155383074442470969",
            "863475362777035622712614505254912522944804014911479568135987596851280857524427187145545408489498",
            "615502079480698093921565805531916564168110596645415995147690858312972150329881658514207306148088",
            "802176981833841712939687837145957584605258314292844724970369854812529577592093645002265142724994",
            "958070820396608284755092189115213332104801197388363657782553332598885215632543933502131531213408",
            "139045102125536370790349591696312592420116787719010893525591453948821689711794326937360863907447",
            "279275111671512710639642508135355313721355289053980260297864531979510097643293909192466022887891",
            "290065421011828729829870738215971718456954051540302917330729245439178956867421964076145117360061",
            "775218699191336683703388720158207162586824713310451331509727471344272834060664289040649663610444",
            "321775281122747002916285809372770104964649954022098398193278661320425422646424368961010742992319",
            "763868154583756177353556898453605362723442427710576092486402378162966552631491090696048807347521",
            "700512113631187043992576250866603256621375041669571991967422321060672472137347123402161354071218",
            "823990970197194394434748031421790388631776777992153989217733434436890755031880083354685234437032",
            "708928414750164058944848200125423738668007445734191093377489195968101651606910614990557242581089",
            "558693883306749020490036862416630196855300568704028509545048484007352864382657040376715728651238",
            "025510995451885701347658818930000413884971588313986607154757481647672763511643546280440111271139",
            "252918057079419342268681835321279906897224769719147426815791219597379419280729888695236110088026",
            "425880132092804001192815397080113074133955000329901592497825993697435872628614398052011245436927",
            "111408374791900780340659632135341700406886944340547214067596364099740500922580350567272646509550",
            "626733926889242436456189766190689842418677049103534408039924832709791171288114017038418205860161",
            "475828420075018350032935849969186406659053966070906953738160188767904665775965458800193711777134",
            "469832642879262289433801611244553353944708746204976340914754209924881552139592938800771117201789",
            "489779370660427348098516102881545878791116097911342243355754917090544202639727569528320730533184",
            "541999074934781052400619419720059165214786719369625433786498160383314635420170062881794717751811",
            "521767435201651117234772772707522005617774821892859715834674454133710735842775791966056258388382",
            "326217896169178722611886563276493428877240585975487775986923553065392993790119361166900747235474",
            "636076460187244203137994413982436682869879021292299617419272862589172005761250934910048254596415",
            "204647792511444650073216410909934525979945569009557678868639748706194885474902486360792185783420",
            "579379718883477965627347911238858570642483637907235541028678701852740165393421988836106194967196",
            "105506868696146801903562974942408658719504100440491526647627276107051156838706340126413651723721",
            "140991645879634762494921590453393721093752046579830017540801753886231271904236103712933889658602",
            "815004659607887244436556448054568903357595570298839671974452821298414257848395400508426432773084",
            "098542002140906948541232080526852009414679887611041458317039047398248889922809181821393428829567",
            "9717369943152460447027290669964066816",
        );
        let value = parse_integer(DECIMAL.as_bytes(), &mut g).unwrap();
        assert_eq!(value.sign(), Sign::Positive);
        assert_eq!(value.limbs().len(), 513);
        assert!(value.limbs()[..512].iter().all(|x| *x == 0));
        assert_eq!(value.limbs()[512], 1);
        // Carry across all 512 zero limbs and exact cancellation.
        let one = BigInt::from_u64(1, &mut g).unwrap();
        let smaller = integer_sub(&value, &one, &mut g).unwrap();
        assert_eq!(smaller.limbs().len(), 512);
        assert!(smaller.limbs().iter().all(|x| *x == u32::MAX));
        assert_eq!(
            integer_cmp(
                &integer_add(&smaller, &one, &mut g).unwrap(),
                &value,
                &mut g
            )
            .unwrap(),
            Ordering::Equal
        );
    }

    #[test]
    fn seeded_wide_differential_python_oracle() {
        #[derive(Clone, Copy)]
        struct Signed {
            sign: Sign,
            limbs: &'static [u32],
        }
        struct Case {
            a: Signed,
            b: Signed,
            sum: Signed,
            diff: Signed,
            product: Signed,
            q: Signed,
            r: Signed,
        }
        fn check(value: &BigInt<'_>, expected: Signed) {
            assert_eq!(value.sign(), expected.sign);
            assert_eq!(value.limbs(), expected.limbs);
        }
        // Offline-generated independent Python integer oracle, seed 201.
        let cases = [
            Case {
                a: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        288202001, 3068132584, 1398439431, 1805366006, 15785585, 3349364577,
                        1214608580, 1400952041,
                    ],
                },
                b: Signed {
                    sign: Sign::Positive,
                    limbs: &[3232793461, 3004293022, 2980177209, 2929988189],
                },
                sum: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        3520995462, 1777458310, 83649345, 440386900, 15785586, 3349364577,
                        1214608580, 1400952041,
                    ],
                },
                diff: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        1350375836, 63839561, 2713229518, 3170345112, 15785584, 3349364577,
                        1214608580, 1400952041,
                    ],
                },
                product: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        3974659013, 3327204224, 161527963, 3792553789, 3789968757, 1307240694,
                        1814390330, 488963680, 709963072, 1059309515, 2472409139, 955716924,
                    ],
                },
                q: Signed {
                    sign: Sign::Positive,
                    limbs: &[3322711938, 1457460356, 2971489350, 2053606639],
                },
                r: Signed {
                    sign: Sign::Positive,
                    limbs: &[4137713831, 2436187744, 294155029, 1983380248],
                },
            },
            Case {
                a: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        2665963350, 3237080542, 1162663832, 1937125322, 2071009557, 3713710546,
                        2401626485, 2620021742,
                    ],
                },
                b: Signed {
                    sign: Sign::Negative,
                    limbs: &[2036396711, 599712561, 3967270425, 2434041885, 1],
                },
                sum: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        407392765, 3836793104, 834966961, 76199912, 2071009559, 3713710546,
                        2401626485, 2620021742,
                    ],
                },
                diff: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        629566639, 2637367981, 1490360703, 3798050732, 2071009555, 3713710546,
                        2401626485, 2620021742,
                    ],
                },
                product: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        3343809818, 351015609, 720134877, 624675441, 2251059362, 1124798456,
                        3668937045, 2344705488, 1609249493, 2789882647, 2663436321, 4104839256,
                    ],
                },
                q: Signed {
                    sign: Sign::Positive,
                    limbs: &[3659503171, 2666689142, 2473425000, 1672297866],
                },
                r: Signed {
                    sign: Sign::Negative,
                    limbs: &[1948320673, 1441202803, 184830561, 3052179767],
                },
            },
            Case {
                a: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        2047749904, 267439340, 2301101238, 986236317, 923739251, 3887663065,
                        2986263338, 3966197897,
                    ],
                },
                b: Signed {
                    sign: Sign::Negative,
                    limbs: &[811059856, 59106447, 1286386486, 461627662],
                },
                sum: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        1236690048, 208332893, 1014714752, 524608655, 923739251, 3887663065,
                        2986263338, 3966197897,
                    ],
                },
                diff: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        2858809760, 326545787, 3587487724, 1447863979, 923739251, 3887663065,
                        2986263338, 3966197897,
                    ],
                },
                product: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        3616348416, 1737263848, 436971095, 2381833299, 2231629334, 3777490988,
                        2943925274, 2306247808, 3586809846, 4056363528, 4236930183, 426291176,
                    ],
                },
                q: Signed {
                    sign: Sign::Negative,
                    limbs: &[3492804986, 1490895311, 296457146, 2541625331, 8],
                },
                r: Signed {
                    sign: Sign::Positive,
                    limbs: &[3686897264, 428215174, 1928508200, 16869275],
                },
            },
            Case {
                a: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        2398770887, 1146194759, 4058312892, 776317041, 2810341041, 3234731443,
                        2071065732, 2858509302,
                    ],
                },
                b: Signed {
                    sign: Sign::Positive,
                    limbs: &[3077110976, 130664032, 3882289873, 2471714976, 1],
                },
                sum: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        3616627207, 1015530726, 176023019, 2599569361, 2810341039, 3234731443,
                        2071065732, 2858509302,
                    ],
                },
                diff: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        1180914567, 1276858792, 3645635469, 3248032018, 2810341042, 3234731443,
                        2071065732, 2858509302,
                    ],
                },
                product: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        721746240, 247948485, 658192628, 1347876697, 949734213, 1742774615,
                        3063149905, 2634133237, 4121593537, 3013753349, 161204172, 208588352, 1,
                    ],
                },
                q: Signed {
                    sign: Sign::Negative,
                    limbs: &[3469093461, 1864070803, 460593626, 1814360934],
                },
                r: Signed {
                    sign: Sign::Negative,
                    limbs: &[1931930375, 3008943677, 366629662, 2237916861],
                },
            },
            Case {
                a: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        335478001, 3266126170, 2763930129, 3089804082, 1749649983, 2149925791,
                        2313157122, 3589653237,
                    ],
                },
                b: Signed {
                    sign: Sign::Negative,
                    limbs: &[3271189625, 4237901974, 3344951216, 2396287293, 1],
                },
                sum: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        1359255672, 3323191491, 3713946208, 693516788, 1749649982, 2149925791,
                        2313157122, 3589653237,
                    ],
                },
                diff: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        3606667626, 3209060848, 1813914050, 1191124080, 1749649985, 2149925791,
                        2313157122, 3589653237,
                    ],
                },
                product: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        3014504937, 1487416138, 1438585763, 2057730326, 3431764715, 3183494312,
                        2376603619, 3648319452, 388552605, 2337315483, 1290824941, 1297457988, 1,
                    ],
                },
                q: Signed {
                    sign: Sign::Negative,
                    limbs: &[3914169289, 3930381892, 3134510052, 2304118465],
                },
                r: Signed {
                    sign: Sign::Positive,
                    limbs: &[1438316272, 4021998182, 620366493, 1131811536],
                },
            },
            Case {
                a: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        3194515406, 1260371075, 2083958039, 405889915, 3272258597, 2506850682,
                        1340715016, 2296026681,
                    ],
                },
                b: Signed {
                    sign: Sign::Negative,
                    limbs: &[1491707065, 3835714563, 2410687150, 3786879646],
                },
                sum: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        391255175, 801118343, 199677894, 4192769562, 3272258597, 2506850682,
                        1340715016, 2296026681,
                    ],
                },
                diff: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        1702808341, 1719623808, 3968238184, 913977564, 3272258596, 2506850682,
                        1340715016, 2296026681,
                    ],
                },
                product: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        328647646, 2553752598, 1147840379, 2161029441, 970171538, 527024112,
                        1665194071, 2474768360, 1811482444, 4270654153, 927249345, 2024410457,
                    ],
                },
                q: Signed {
                    sign: Sign::Positive,
                    limbs: &[2882427983, 1385144914, 718662635, 2604085798],
                },
                r: Signed {
                    sign: Sign::Negative,
                    limbs: &[926817975, 991015227, 4219563781, 736338513],
                },
            },
            Case {
                a: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        805482344, 128618776, 1765829253, 1892992133, 3051332339, 174861298,
                        1798500802, 3780892812,
                    ],
                },
                b: Signed {
                    sign: Sign::Positive,
                    limbs: &[4149529238, 1160439328, 57615247, 867422580],
                },
                sum: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        660044286, 1289058105, 1823444500, 2760414713, 3051332339, 174861298,
                        1798500802, 3780892812,
                    ],
                },
                diff: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        950920402, 3263146743, 1708214005, 1025569553, 3051332339, 174861298,
                        1798500802, 3780892812,
                    ],
                },
                product: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        639293168, 1068355373, 3389072109, 2902639400, 793742235, 945899469,
                        727537351, 541491639, 4182504274, 354848475, 2147010456, 763598782,
                    ],
                },
                q: Signed {
                    sign: Sign::Positive,
                    limbs: &[3117931258, 2326830734, 4138365508, 1540892014, 4],
                },
                r: Signed {
                    sign: Sign::Positive,
                    limbs: &[3904314604, 842059895, 267795992, 618407227],
                },
            },
            Case {
                a: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        599714453, 3620120711, 3060960568, 4073102855, 1068147325, 2172568346,
                        53421011, 1081275273,
                    ],
                },
                b: Signed {
                    sign: Sign::Negative,
                    limbs: &[2857855632, 2541008708, 2699412378, 1369259829],
                },
                sum: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        3457570085, 1866162123, 1465405651, 1147395389, 1068147326, 2172568346,
                        53421011, 1081275273,
                    ],
                },
                diff: Signed {
                    sign: Sign::Negative,
                    limbs: &[
                        2036826117, 1079112002, 361548190, 2703843026, 1068147325, 2172568346,
                        53421011, 1081275273,
                    ],
                },
                product: Signed {
                    sign: Sign::Positive,
                    limbs: &[
                        3542656464, 3424354573, 400884659, 991238944, 2098829097, 4067234459,
                        2937634416, 839554964, 2797589797, 496589672, 2135273901, 344716663,
                    ],
                },
                q: Signed {
                    sign: Sign::Positive,
                    limbs: &[3801054255, 2273227041, 2095303581, 3391644036],
                },
                r: Signed {
                    sign: Sign::Negative,
                    limbs: &[3752106533, 3120898289, 2068220500, 1345872619],
                },
            },
        ];
        let l = ledger();
        let mut g = grant(&l);
        for c in cases {
            let a = BigInt::from_limbs(c.a.sign, c.a.limbs, &mut g).unwrap();
            let b = BigInt::from_limbs(c.b.sign, c.b.limbs, &mut g).unwrap();
            check(&integer_add(&a, &b, &mut g).unwrap(), c.sum);
            check(&integer_sub(&a, &b, &mut g).unwrap(), c.diff);
            check(&integer_mul(&a, &b, &mut g).unwrap(), c.product);
            let (q, r) = integer_div_rem(&a, &b, &mut g).unwrap();
            check(&q, c.q);
            check(&r, c.r);
        }
    }

    #[test]
    fn exact_only_half_tie_inputs_never_implicitly_quantize() {
        // N10's positive/negative HalfEven operands are exact first-cell
        // values. This is an exact-only control, not evidence that optional
        // named HalfEven request negotiation exists or has passed.
        let l = ledger();
        let mut g = grant(&l);
        for (n, c) in [(5, 25), (7, 35), (-5, -25), (-7, -35)] {
            let source = frac(n, 2, &mut g);
            let result = rational_to_decimal_exact(&source, &mut g).unwrap();
            assert_eq!(dparts(&result), (c, -1));
            assert_eq!(rparts(&source), (i128::from(n), 2));
            result.release_checked().unwrap();
            source.release_checked().unwrap();
        }
        let third = frac(1, 3, &mut g);
        assert_eq!(
            rational_to_decimal_exact(&third, &mut g)
                .unwrap_err()
                .code(),
            ErrorCode::NonTerminating
        );
        let no_work = ResourceLedger::new(Quantities::ZERO);
        let mut refused = no_work.admit(Estimate::known(Quantities::ZERO)).unwrap();
        assert_eq!(
            rational_to_decimal_exact(&third, &mut refused)
                .unwrap_err()
                .code(),
            ErrorCode::ResourceExhausted
        );
        assert_eq!(rparts(&third), (1, 3));
        third.release_checked().unwrap();
        drop(g);
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn factor_budget_refusal_cannot_assert_nontermination() {
        let l = ledger();
        let generous = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, 100000);
        let mut initial = l.admit(Estimate::known(generous)).unwrap();
        let value = frac(1, 3, &mut initial);
        drop(initial);
        let tiny = Quantities::ZERO
            .with(Dimension::MemoryBytes, 32)
            .with(Dimension::RetainedBytes, 32)
            .with(Dimension::WorkUnits, 1);
        let mut restricted = l.admit(Estimate::known(tiny)).unwrap();
        let refusal = rational_to_decimal_exact(&value, &mut restricted).unwrap_err();
        assert_eq!(refusal.code(), ErrorCode::ResourceExhausted);
        assert_eq!(rparts(&value), (1, 3));
    }

    #[test]
    fn multiplication_cancels_wide_decimal_exponents_exactly() {
        let l = ledger();
        let mut g = grant(&l);
        let e = parse_integer(b"1234567890123456789012345678901234567890", &mut g).unwrap();
        let ne = parse_integer(b"-1234567890123456789012345678901234567890", &mut g).unwrap();
        let two = BigInt::from_u64(2, &mut g).unwrap();
        let three = BigInt::from_u64(3, &mut g).unwrap();
        let a = BigDecimal::new(&two, &e, &mut g).unwrap();
        let b = BigDecimal::new(&three, &ne, &mut g).unwrap();
        assert_eq!(dparts(&a.mul(&b, &mut g).unwrap()), (6, 0));
    }
}

#[cfg(all(feature = "numeric-rnd-q1", feature = "numeric-crat-local1"))]
compile_error!("exclusive private Numeric cells");
#[cfg(all(feature = "numeric-rnd-q1", feature = "numeric-irat-local1"))]
compile_error!("exclusive private Numeric cells");
#[cfg(all(feature = "numeric-crat-local1", feature = "numeric-irat-local1"))]
compile_error!("exclusive private Numeric cells");
#[cfg(all(
    feature = "d1c-id1",
    any(
        feature = "numeric-rnd-q1",
        feature = "numeric-crat-local1",
        feature = "numeric-irat-local1"
    )
))]
compile_error!("exclusive private Numeric cells");
#[cfg(feature = "numeric-crat-local1")]
#[allow(dead_code)] // Private source cell; no public caller admitted.
mod complex;
#[cfg(any(feature = "numeric-irat-local1", feature = "numeric-unit-meas-local1"))]
#[allow(dead_code)] // Private source cell; no public caller admitted.
mod interval;
#[cfg(any(feature = "numeric-rnd-q1", feature = "numeric-bf-local1"))]
#[allow(dead_code)] // Private source cell; no public caller admitted.
mod rounding;

#[cfg(all(feature = "numeric-rnd-q1", feature = "numeric-unit-meas-local1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-rnd-q1", feature = "numeric-dag-ad-local1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-rnd-q1", feature = "numeric-bf-local1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-crat-local1", feature = "numeric-unit-meas-local1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-crat-local1", feature = "numeric-dag-ad-local1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-crat-local1", feature = "numeric-bf-local1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-irat-local1", feature = "numeric-unit-meas-local1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-irat-local1", feature = "numeric-dag-ad-local1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-irat-local1", feature = "numeric-bf-local1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(
    feature = "numeric-unit-meas-local1",
    feature = "numeric-dag-ad-local1"
))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-unit-meas-local1", feature = "numeric-bf-local1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-unit-meas-local1", feature = "d1c-id1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-dag-ad-local1", feature = "numeric-bf-local1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-dag-ad-local1", feature = "d1c-id1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(all(feature = "numeric-bf-local1", feature = "d1c-id1"))]
compile_error!("exclusive private Numeric cells");

#[cfg(feature = "numeric-unit-meas-local1")]
#[allow(dead_code)] // Private selected candidate, no admitted public caller.
mod units;

#[cfg(feature = "numeric-unit-meas-local1")]
#[allow(dead_code)] // Private selected candidate, no admitted public caller.
mod measurement_context;

#[cfg(feature = "numeric-dag-ad-local1")]
#[allow(dead_code)] // Private selected candidate, no admitted public caller.
mod symbolic;

#[cfg(feature = "numeric-dag-ad-local1")]
#[allow(dead_code)] // Private selected candidate, no admitted public caller.
mod expression;

#[cfg(feature = "numeric-bf-local1")]
#[allow(dead_code)] // Private selected candidate, no admitted public caller.
mod bigfloat;
