//! Exact synthetic G1-V numeric fixture. No database, external input,
//! formatter backend, approximation, or publication before all checks pass.
#![forbid(unsafe_code)]

#[cfg(feature = "g1-v")]
mod selected {
    use samueldb_error::{ErrorCode, Result};
    use samueldb_numeric::{parse_integer, rational_to_decimal_exact, BigInt, BigRational, Sign};
    use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};

    fn capacities(work: u64) -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 4096)
            .with(Dimension::RetainedBytes, 4096)
            .with(Dimension::InputBytes, 512)
            .with(Dimension::WorkUnits, work)
    }
    fn canonical(value: &BigInt<'_>, sign: Sign, magnitude: &[u32]) {
        assert_eq!(value.sign(), sign);
        assert_eq!(value.limbs(), magnitude);
    }
    fn rational<'a>(n: i64, d: i64, g: &mut RequestGrant<'a>) -> Result<BigRational<'a>> {
        let n = BigInt::from_i64(n, g)?;
        let d = match BigInt::from_i64(d, g) {
            Ok(v) => v,
            Err(e) => {
                n.release_checked()?;
                return Err(e);
            }
        };
        let answer = BigRational::new(&n, &d, g);
        n.release_checked()?;
        d.release_checked()?;
        answer
    }

    // Independent handwritten limb vectors, not a second numeric implementation.
    // Output text is specific to this verified synthetic fixture, not arbitrary formatting.
    pub fn fixture() -> Result<[&'static str; 7]> {
        let ledger = ResourceLedger::new(capacities(100_000));
        let mut grant = ledger.admit(Estimate::known(capacities(100_000)))?;
        let zero = parse_integer(b"-0", &mut grant)?;
        canonical(&zero, Sign::Zero, &[]);
        zero.release_checked()?;
        let wide = parse_integer(b"1361129467683753853853498429727072845947", &mut grant)?;
        // 2^130 + 123. Five little-endian 32-bit limbs.
        canonical(&wide, Sign::Positive, &[123, 0, 0, 0, 4]);
        wide.release_checked()?;
        let above_binary64 = parse_integer(b"9007199254740993", &mut grant)?;
        canonical(&above_binary64, Sign::Positive, &[1, 2_097_152]);
        above_binary64.release_checked()?;

        let negative = rational(6, -8, &mut grant)?;
        canonical(negative.numerator(), Sign::Negative, &[3]);
        canonical(negative.denominator(), Sign::Positive, &[4]);
        negative.release_checked()?;

        let eighth = rational(1, 8, &mut grant)?;
        let finite = rational_to_decimal_exact(&eighth, &mut grant);
        eighth.release_checked()?;
        let finite = finite?;
        canonical(finite.coefficient(), Sign::Positive, &[125]);
        canonical(finite.exponent(), Sign::Negative, &[3]);
        finite.release_checked()?;

        let third = rational(1, 3, &mut grant)?;
        let nonterminal = rational_to_decimal_exact(&third, &mut grant);
        third.release_checked()?;
        match nonterminal {
            Err(e) => assert_eq!(e.code(), ErrorCode::NonTerminating),
            Ok(value) => {
                value.release_checked()?;
                panic!("unexpected rounded or finite third")
            }
        }
        grant.release_checked()?;
        assert_eq!(ledger.snapshot()?.held(), Quantities::ZERO);

        // A genuinely insufficient work grant must not masquerade as a math verdict.
        let mut grant = ledger.admit(Estimate::known(capacities(1)))?;
        match parse_integer(b"12", &mut grant) {
            Err(e) => assert_eq!(e.code(), ErrorCode::ResourceExhausted),
            Ok(value) => {
                value.release_checked()?;
                panic!("unadmitted result")
            }
        }
        grant.release_checked()?;
        assert_eq!(ledger.snapshot()?.held(), Quantities::ZERO);

        Ok([
            "Integer -0 = 0 (exact)",
            "Integer 1361129467683753853853498429727072845947 (exact)",
            "Integer 9007199254740993 (exact)",
            "Rational 6/-8 = -3/4 (exact)",
            "Rational 1/8 = Decimal 0.125 (exact)",
            "Rational 1/3 to finite Decimal: NonTerminating (no value)",
            "Integer 12 under insufficient work: ResourceExhausted (no value)",
        ])
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn exact_oracle_and_refusal_transcript() {
            let transcript = super::fixture().unwrap();
            assert_eq!(transcript[0], "Integer -0 = 0 (exact)");
            assert_eq!(transcript[4], "Rational 1/8 = Decimal 0.125 (exact)");
            assert!(transcript[5].ends_with("NonTerminating (no value)"));
            assert!(transcript[6].ends_with("ResourceExhausted (no value)"));
        }
    }
}

#[cfg(feature = "g1-v")]
fn main() -> std::process::ExitCode {
    match selected::fixture() {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            std::process::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Synthetic numeric fixture refused: {:?}", error.code());
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(feature = "g1-v"))]
fn main() -> std::process::ExitCode {
    eprintln!("Synthetic numeric fixture requires the explicit G1-V selection");
    std::process::ExitCode::FAILURE
}
