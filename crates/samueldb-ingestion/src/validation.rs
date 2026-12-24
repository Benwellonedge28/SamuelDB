//! Exact canonical row decimal parser.
use crate::{invalid, pipeline::Row, step, AtomicBool, RequestGrant, Result};
fn decimal(bytes: &[u8], limit: u128, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Result<u128> {
    if bytes.is_empty() || bytes.len() > 1 && bytes.first() == Some(&b'0') {
        return Err(invalid());
    }
    let mut out = 0u128;
    for &x in bytes {
        step(g, c, 1)?;
        if !x.is_ascii_digit() {
            return Err(invalid());
        }
        let d = u128::from(x - b'0');
        if out > limit.checked_sub(d).ok_or_else(invalid)? / 10 {
            return Err(invalid());
        }
        out = out * 10 + d;
    }
    Ok(out)
}
pub(crate) fn parse_one(
    bytes: &[u8],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<(Row, usize)> {
    let mut tab = None;
    let mut end = None;
    for (i, &b) in bytes.iter().enumerate() {
        step(g, c, 1)?;
        if b == b'\n' {
            end = Some(i);
            break;
        }
        if b == b'\t' && tab.replace(i).is_some() {
            return Err(invalid());
        }
    }
    let end = end.ok_or_else(invalid)?;
    let tab = tab.ok_or_else(invalid)?;
    let id = decimal(bytes.get(..tab).ok_or_else(invalid)?, u64::MAX.into(), g, c)?;
    let id = u64::try_from(id).map_err(|_| invalid())?;
    if id == 0 {
        return Err(invalid());
    }
    let value = bytes.get(tab + 1..end).ok_or_else(invalid)?;
    let value = if value == b"NULL" {
        step(g, c, 4)?;
        None
    } else {
        let (negative, magnitude) = if let Some(rest) = value.strip_prefix(b"-") {
            (true, rest)
        } else {
            (false, value)
        };
        let n = decimal(
            magnitude,
            if negative {
                1u128 << 127
            } else {
                i128::MAX as u128
            },
            g,
            c,
        )?;
        if negative && n == 0 {
            return Err(invalid());
        }
        Some(if negative && n == 1u128 << 127 {
            i128::MIN
        } else {
            let i = i128::try_from(n).map_err(|_| invalid())?;
            if negative {
                -i
            } else {
                i
            }
        })
    };
    Ok((Row { id, value }, end.checked_add(1).ok_or_else(invalid)?))
}
