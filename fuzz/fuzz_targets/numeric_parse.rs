//! Finite deterministic strict ASCII integer campaign. No product invocation.
#![forbid(unsafe_code)]
#[cfg(any(
    feature = "fuzz-g1v-cv1",
    feature = "fuzz-w1-inert",
    feature = "fuzz-sdl0"
))]
compile_error!("Select exactly one reference fuzz cell");
use samueldb_error::ErrorCode;
use samueldb_numeric::{parse_integer, Sign};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};

fn bounds(input: u64, work: u64) -> Quantities {
    Quantities::ZERO
        .with(Dimension::InputBytes, input)
        .with(Dimension::WorkUnits, work)
        .with(Dimension::MemoryBytes, 1024)
        .with(Dimension::RetainedBytes, 1024)
}
fn oracle(bytes: &[u8]) -> Option<i32> {
    let (negative, digits) = if bytes.first() == Some(&b'-') {
        (true, &bytes[1..])
    } else {
        (false, bytes)
    };
    if digits.is_empty() || (digits.len() > 1 && digits[0] == b'0') {
        return None;
    }
    let mut n = 0i32;
    for x in digits {
        if !x.is_ascii_digit() {
            return None;
        }
        n = n.checked_mul(10)?.checked_add(i32::from(*x - b'0'))?;
    }
    Some(if negative { -n } else { n })
}

#[test]
fn exhaustive_259_small_tokens() {
    const ALPHABET: [u8; 6] = *b"-+019 ";
    let mut total = 0;
    for len in 0..=3u32 {
        for number in 0..6usize.pow(len) {
            let ledger = ResourceLedger::new(bounds(3, 1024));
            let mut g = ledger.admit(Estimate::known(bounds(3, 1024))).unwrap();
            // Three-byte fixture stack extent is bounded and work is charged
            // before generating digits or invoking the independent oracle.
            g.consume_work(u64::from(len) * 2 + 1).unwrap();
            let mut bytes = [0; 3];
            let mut n = number;
            for digit in &mut bytes[..len as usize] {
                *digit = ALPHABET[n % 6];
                n /= 6;
            }
            let token = &bytes[..len as usize];
            g.check_input_bytes(u64::from(len)).unwrap();
            match oracle(token) {
                Some(n) => {
                    let actual = parse_integer(token, &mut g).unwrap();
                    let want = if n == 0 {
                        Sign::Zero
                    } else if n < 0 {
                        Sign::Negative
                    } else {
                        Sign::Positive
                    };
                    assert_eq!(actual.sign(), want, "{token:?}");
                    if n == 0 {
                        assert!(actual.limbs().is_empty());
                    } else {
                        assert_eq!(actual.limbs(), &[n.unsigned_abs()]);
                    }
                    actual.release_checked().unwrap();
                }
                None => assert_eq!(
                    parse_integer(token, &mut g).err().unwrap().code(),
                    ErrorCode::InvalidValue,
                    "{token:?}"
                ),
            }
            g.release_checked().unwrap();
            assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
            total += 1;
        }
    }
    assert_eq!(total, 259);
}

#[test]
fn wide_exact_and_resource_precedence() {
    let q = bounds(256, 10000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let n = parse_integer(b"1361129467683753853853498429727072845947", &mut g).unwrap();
    // Independent known value = 4*2^128 + 123.
    assert_eq!(n.sign(), Sign::Positive);
    assert_eq!(n.limbs(), &[123, 0, 0, 0, 4]);
    n.release_checked().unwrap();
    for bad in [b"001".as_slice(), "−1".as_bytes(), b"1x"] {
        assert_eq!(
            parse_integer(bad, &mut g).err().unwrap().code(),
            ErrorCode::InvalidValue
        );
    }
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    let q = bounds(2, 1);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    assert_eq!(
        parse_integer(b"1x", &mut g).err().unwrap().code(),
        ErrorCode::ResourceExhausted
    );
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
