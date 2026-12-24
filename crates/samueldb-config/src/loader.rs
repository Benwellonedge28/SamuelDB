//! Exact borrowed synthetic fixture text parser, no filesystem or EOF authority.
use crate::reload::FixtureRefusal;
use crate::{Entry, FieldSelector};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixtureTerminal {
    Complete,
    Interrupted,
    ReadError,
}
#[derive(Clone, Copy)]
pub struct FixtureSource<'b> {
    pub bytes: &'b [u8],
    pub terminal: FixtureTerminal,
}
pub(crate) struct Overrides {
    entries: [Entry; 2],
    len: usize,
}
impl Overrides {
    pub(crate) fn entries(&self) -> &[Entry] {
        &self.entries[..self.len]
    }
}
const DATA: &[u8] = b"data-memory-bytes = ";
const OP: &[u8] = b"active-operation-memory-bytes = ";
fn decimal_line(rest: &[u8]) -> Result<(u64, &[u8]), FixtureRefusal> {
    let mut n = 0u64;
    let mut digits = 0u64;
    let mut first_zero = false;
    let mut invalid = false;
    let mut overflow = false;
    for (i, &byte) in rest.iter().enumerate() {
        if byte == b'\n' {
            if digits == 0 || invalid || (first_zero && digits > 1) {
                return Err(FixtureRefusal::InvalidSyntax);
            }
            if overflow || digits > 20 {
                return Err(FixtureRefusal::RangeOverflow);
            }
            let end = i.checked_add(1).ok_or(FixtureRefusal::RangeOverflow)?;
            return Ok((n, rest.get(end..).ok_or(FixtureRefusal::InvalidSyntax)?));
        }
        if !byte.is_ascii_digit() {
            invalid = true;
            continue;
        }
        if digits == 0 {
            first_zero = byte == b'0';
        }
        digits = digits.checked_add(1).ok_or(FixtureRefusal::RangeOverflow)?;
        if !overflow {
            match n
                .checked_mul(10)
                .and_then(|n| n.checked_add(u64::from(byte - b'0')))
            {
                Some(v) => n = v,
                None => overflow = true,
            }
        }
    }
    Err(FixtureRefusal::InvalidSyntax)
}
fn malformed_known_prefix(rest: &[u8], name: &[u8]) -> bool {
    rest.strip_prefix(name).is_some_and(|suffix| {
        suffix
            .first()
            .is_none_or(|b| b.is_ascii_whitespace() || *b == b'=')
    })
}
pub(crate) fn decode(
    source: FixtureSource<'_>,
    allowance: u64,
) -> Result<Overrides, FixtureRefusal> {
    match source.terminal {
        FixtureTerminal::Complete => {}
        FixtureTerminal::Interrupted => return Err(FixtureRefusal::Interrupted),
        FixtureTerminal::ReadError => return Err(FixtureRefusal::ReadError),
    }
    if u64::try_from(source.bytes.len()).map_err(|_| FixtureRefusal::RangeOverflow)? > allowance {
        return Err(FixtureRefusal::ByteAllowance);
    }
    let mut rest = source.bytes;
    let mut slots = Overrides {
        entries: [Entry {
            field: FieldSelector::Unsupported,
            bytes: 0,
        }; 2],
        len: 0,
    };
    while !rest.is_empty() {
        if slots.len == 2 {
            return Err(FixtureRefusal::LayerShape);
        }
        let (field, tail) = if let Some(x) = rest.strip_prefix(DATA) {
            (FieldSelector::DataMemoryBytes, x)
        } else if let Some(x) = rest.strip_prefix(OP) {
            (FieldSelector::ActiveOperationMemoryBytes, x)
        } else if malformed_known_prefix(rest, b"data-memory-bytes")
            || malformed_known_prefix(rest, b"active-operation-memory-bytes")
            || rest.first() == Some(&b'\n')
        {
            return Err(FixtureRefusal::InvalidSyntax);
        } else {
            return Err(FixtureRefusal::UnsupportedField);
        };
        if slots.entries().iter().any(|entry| entry.field == field) {
            return Err(FixtureRefusal::DuplicateField);
        }
        let (bytes, remaining) = decimal_line(tail)?;
        let dst = slots
            .entries
            .get_mut(slots.len)
            .ok_or(FixtureRefusal::LayerShape)?;
        *dst = Entry { field, bytes };
        slots.len += 1;
        rest = remaining;
    }
    Ok(slots)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn complete(bytes: &[u8]) -> FixtureSource<'_> {
        FixtureSource {
            bytes,
            terminal: FixtureTerminal::Complete,
        }
    }
    #[test]
    fn canonical_complete_and_boundaries() {
        let v = decode(
            complete(b"data-memory-bytes = 0\nactive-operation-memory-bytes = 0\n"),
            u64::MAX,
        )
        .unwrap();
        assert_eq!(v.entries(), &[Entry::data(0), Entry::operation(0)]);
        assert!(decode(complete(b""), 0).unwrap().entries().is_empty());
        let b = b"active-operation-memory-bytes = 18446744073709551615\n";
        assert_eq!(
            decode(complete(b), b.len() as u64).unwrap().entries(),
            &[Entry::operation(u64::MAX)]
        );
        assert_eq!(
            decode(complete(b), b.len() as u64 - 1).err(),
            Some(FixtureRefusal::ByteAllowance)
        );
    }
    #[test]
    fn failure_order_and_no_partial_map() {
        for (bytes,expected) in [
          (b"data-memory-bytes = 18446744073709551616\n".as_slice(),FixtureRefusal::RangeOverflow),
          (b"data-memory-bytes = 184467440737095516160bad\n",FixtureRefusal::InvalidSyntax),
          (b"data-memory-bytes = 00\n",FixtureRefusal::InvalidSyntax),
          (b"data-memory-bytes = 0\nactive-operation-memory-bytes = 0\ndata-memory-bytes = 0\n",FixtureRefusal::LayerShape),
          (b"data-memory-bytes = 0\ndata-memory-bytes = -6\n",FixtureRefusal::DuplicateField),
          (b"data-memory-bytes = 0",FixtureRefusal::InvalidSyntax),
          (b"data-memory-bytes = 0\r\n",FixtureRefusal::InvalidSyntax),
          (b"unknown = 0\n",FixtureRefusal::UnsupportedField),
          (b"data-memory-bytes = +0\n",FixtureRefusal::InvalidSyntax),
          (b"data-memory-bytes = 0.0\n",FixtureRefusal::InvalidSyntax),
        ]{assert_eq!(decode(complete(bytes),u64::MAX).err(),Some(expected));}
        assert_eq!(
            decode(
                FixtureSource {
                    bytes: b"invalid",
                    terminal: FixtureTerminal::Interrupted
                },
                0
            )
            .err(),
            Some(FixtureRefusal::Interrupted)
        );
        assert_eq!(
            decode(
                FixtureSource {
                    bytes: b"",
                    terminal: FixtureTerminal::ReadError
                },
                0
            )
            .err(),
            Some(FixtureRefusal::ReadError)
        );
    }
}
