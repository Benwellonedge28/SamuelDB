//! Exact typed inert Hello only, owns field semantics; Encoding owns CV1.
use crate::{
    error::{exhausted, invalid},
    framing::{inspect_hello_frame, write_hello_header},
    FrameKind,
};
use samueldb_encoding::{
    decode_hello_map, prepare_hello_map, MetadataAtom, MetadataKind, MetadataSequence,
    MetadataValue, MetadataWriteField, MetadataWriteValue,
};
use samueldb_error::Result;
use samueldb_resource::{Dimension, RequestGrant};
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct VersionPair {
    pub major: u8,
    pub minor: u32,
}
#[derive(Clone, Copy, Debug)]
pub struct HelloView<'b> {
    pub selected_major: u8,
    pub correlation: u64,
    pub min: VersionPair,
    pub max: VersionPair,
    pub max_frame: u32,
    pub required: MetadataSequence<'b>,
    pub optional: MetadataSequence<'b>,
    pub client_name: Option<&'b str>,
}
#[derive(Clone, Copy, Debug)]
pub struct HelloInput<'b> {
    pub selected_major: u8,
    pub correlation: u64,
    pub min: VersionPair,
    pub max: VersionPair,
    pub max_frame: u32,
    pub required: &'b [&'b str],
    pub optional: &'b [&'b str],
    pub client_name: Option<&'b str>,
}
#[derive(Clone, Copy)]
pub struct Limits {
    pub payload: u32,
    pub client_name: u32,
}
fn units(n: usize) -> Result<u64> {
    u64::try_from(n).map_err(|_| exhausted())
}
fn cmp(a: &str, b: &str, g: &mut RequestGrant<'_>) -> Result<core::cmp::Ordering> {
    g.consume_work(
        units(a.len().min(b.len()))?
            .checked_add(1)
            .ok_or_else(exhausted)?,
    )?;
    Ok(a.as_bytes().cmp(b.as_bytes()))
}
fn version(s: MetadataValue<'_>, g: &mut RequestGrant<'_>) -> Result<VersionPair> {
    let MetadataValue::Sequence(s) = s else {
        return Err(invalid());
    };
    let mut i = s.items();
    let Some(MetadataAtom::UInt(a)) = i.next(g)? else {
        return Err(invalid());
    };
    let Some(MetadataAtom::UInt(b)) = i.next(g)? else {
        return Err(invalid());
    };
    if i.next(g)?.is_some() {
        return Err(invalid());
    }
    Ok(VersionPair {
        major: u8::try_from(a).map_err(|_| invalid())?,
        minor: b,
    })
}
fn list<'b>(v: MetadataValue<'b>, g: &mut RequestGrant<'_>) -> Result<MetadataSequence<'b>> {
    let MetadataValue::Sequence(s) = v else {
        return Err(invalid());
    };
    if s.kind().is_some_and(|k| k != MetadataKind::Text) {
        return Err(invalid());
    }
    let mut iter = s.items();
    let mut prior = None;
    while let Some(v) = iter.next(g)? {
        let MetadataAtom::Text(t) = v else {
            return Err(invalid());
        };
        g.consume_work(1)?;
        if t.is_empty() {
            return Err(invalid());
        }
        if let Some(p) = prior {
            if !cmp(p, t, g)?.is_lt() {
                return Err(invalid());
            }
        }
        prior = Some(t);
    }
    Ok(s)
}
fn next_text<'b>(
    it: &mut samueldb_encoding::MetadataItems<'b>,
    g: &mut RequestGrant<'_>,
) -> Result<Option<&'b str>> {
    match it.next(g)? {
        None => Ok(None),
        Some(MetadataAtom::Text(t)) => Ok(Some(t)),
        _ => Err(invalid()),
    }
}
fn separate(
    r: MetadataSequence<'_>,
    o: MetadataSequence<'_>,
    g: &mut RequestGrant<'_>,
) -> Result<()> {
    let (mut ri, mut oi) = (r.items(), o.items());
    let (mut a, mut b) = (next_text(&mut ri, g)?, next_text(&mut oi, g)?);
    while let (Some(x), Some(y)) = (a, b) {
        match cmp(x, y, g)? {
            core::cmp::Ordering::Equal => return Err(invalid()),
            core::cmp::Ordering::Less => a = next_text(&mut ri, g)?,
            core::cmp::Ordering::Greater => b = next_text(&mut oi, g)?,
        }
    }
    Ok(())
}
pub fn decode_hello<'b>(
    bytes: &'b [u8],
    selected_major: u8,
    limits: Limits,
    g: &mut RequestGrant<'_>,
) -> Result<HelloView<'b>> {
    let frame = inspect_hello_frame(bytes, selected_major, limits.payload, g)?;
    if frame.kind() != FrameKind::HelloShape {
        return Err(invalid());
    }
    let map = decode_hello_map(frame.payload(), g)?;
    let mut fields = map.fields();
    let (mut name, mut required, mut optional, mut max_frame, mut max, mut min) =
        (None, None, None, None, None, None);
    while let Some(field) = fields.next(g)? {
        let mut field_name = None;
        for label in [
            "client_name",
            "features_optional",
            "features_required",
            "max_frame",
            "version_max",
            "version_min",
        ] {
            if cmp(field.key, label, g)?.is_eq() {
                field_name = Some(label);
                break;
            }
        }
        match field_name.ok_or_else(invalid)? {
            "client_name" => {
                let MetadataValue::Text(v) = field.value else {
                    return Err(invalid());
                };
                if units(v.len())? > u64::from(limits.client_name) {
                    return Err(exhausted());
                }
                name = Some(v)
            }
            "features_optional" => optional = Some(list(field.value, g)?),
            "features_required" => required = Some(list(field.value, g)?),
            "max_frame" => {
                let MetadataValue::UInt(v) = field.value else {
                    return Err(invalid());
                };
                max_frame = Some(v)
            }
            "version_max" => max = Some(version(field.value, g)?),
            "version_min" => min = Some(version(field.value, g)?),
            _ => return Err(invalid()),
        }
    }
    let (required, optional, max_frame, min, max) = (
        required.ok_or_else(invalid)?,
        optional.ok_or_else(invalid)?,
        max_frame.ok_or_else(invalid)?,
        min.ok_or_else(invalid)?,
        max.ok_or_else(invalid)?,
    );
    g.consume_work(1)?;
    if min > max {
        return Err(invalid());
    }
    separate(required, optional, g)?;
    Ok(HelloView {
        selected_major: frame.major(),
        correlation: frame.correlation(),
        min,
        max,
        max_frame,
        required,
        optional,
        client_name: name,
    })
}
fn validate_texts(xs: &[&str], g: &mut RequestGrant<'_>) -> Result<()> {
    let mut prior = None;
    for &x in xs {
        g.consume_work(1)?;
        if x.is_empty() {
            return Err(invalid());
        }
        if let Some(p) = prior {
            if !cmp(p, x, g)?.is_lt() {
                return Err(invalid());
            }
        }
        prior = Some(x)
    }
    Ok(())
}
fn validate_input(h: &HelloInput<'_>, limits: Limits, g: &mut RequestGrant<'_>) -> Result<()> {
    if let Some(n) = h.client_name {
        g.consume_work(1)?;
        if units(n.len())? > u64::from(limits.client_name) {
            return Err(exhausted());
        }
    }
    validate_texts(h.optional, g)?;
    validate_texts(h.required, g)?;
    g.consume_work(1)?;
    if h.min > h.max {
        return Err(invalid());
    }
    let (mut i, mut j) = (0, 0);
    while i < h.required.len() && j < h.optional.len() {
        match cmp(h.required[i], h.optional[j], g)? {
            core::cmp::Ordering::Equal => return Err(invalid()),
            core::cmp::Ordering::Less => i += 1,
            core::cmp::Ordering::Greater => j += 1,
        }
    }
    Ok(())
}
/// Exact complete write into caller private extent, no change on refusal.
pub fn encode_hello(
    h: &HelloInput<'_>,
    limits: Limits,
    out: &mut [u8],
    g: &mut RequestGrant<'_>,
) -> Result<usize> {
    validate_input(h, limits, g)?;
    let max = [u32::from(h.max.major), h.max.minor];
    let min = [u32::from(h.min.major), h.min.minor];
    let fields = [
        MetadataWriteField {
            key: "client_name",
            value: MetadataWriteValue::Text(h.client_name.unwrap_or("")),
        },
        MetadataWriteField {
            key: "features_optional",
            value: MetadataWriteValue::Texts(h.optional),
        },
        MetadataWriteField {
            key: "features_required",
            value: MetadataWriteValue::Texts(h.required),
        },
        MetadataWriteField {
            key: "max_frame",
            value: MetadataWriteValue::UInt(h.max_frame),
        },
        MetadataWriteField {
            key: "version_max",
            value: MetadataWriteValue::UInts(&max),
        },
        MetadataWriteField {
            key: "version_min",
            value: MetadataWriteValue::UInts(&min),
        },
    ];
    let prepared = prepare_hello_map(
        if h.client_name.is_some() {
            &fields[..]
        } else {
            &fields[1..]
        },
        g,
    )?;
    let payload = u32::try_from(prepared.len()).map_err(|_| exhausted())?;
    let total = prepared.len().checked_add(20).ok_or_else(exhausted)?;
    if payload > limits.payload
        || total > out.len()
        || units(total)? > g.held().get(Dimension::OutputBytes)
    {
        return Err(exhausted());
    }
    g.consume_work(20)?;
    // Encoding's fill validates all remaining work/extent before writing.
    // After successful payload fill the fixed prechecked header copy cannot fail.
    let (header, body) = out[..total].split_at_mut(20);
    let header: &mut [u8; 20] = header.try_into().map_err(|_| invalid())?;
    prepared.fill(body, g)?;
    write_hello_header(header, h.selected_major, h.correlation, payload);
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const GOLDEN: [u8; 162] = [
        83, 68, 66, 49, 1, 1, 0, 0, 0, 0, 0, 142, 0, 0, 0, 0, 0, 0, 0, 0, 9, 139, 1, 6, 11, 99,
        108, 105, 101, 110, 116, 95, 110, 97, 109, 101, 6, 7, 102, 105, 120, 116, 117, 114, 101, 6,
        17, 102, 101, 97, 116, 117, 114, 101, 115, 95, 111, 112, 116, 105, 111, 110, 97, 108, 8, 7,
        6, 5, 97, 117, 100, 105, 116, 6, 17, 102, 101, 97, 116, 117, 114, 101, 115, 95, 114, 101,
        113, 117, 105, 114, 101, 100, 8, 7, 6, 5, 101, 120, 97, 99, 116, 6, 9, 109, 97, 120, 95,
        102, 114, 97, 109, 101, 3, 3, 1, 4, 0, 6, 11, 118, 101, 114, 115, 105, 111, 110, 95, 109,
        97, 120, 8, 8, 3, 2, 1, 1, 3, 2, 1, 2, 6, 11, 118, 101, 114, 115, 105, 111, 110, 95, 109,
        105, 110, 8, 7, 3, 2, 1, 1, 3, 1, 0,
    ];
    fn q() -> Quantities {
        Quantities::ZERO
            .with(Dimension::InputBytes, 4096)
            .with(Dimension::OutputBytes, 4096)
            .with(Dimension::WorkUnits, 100000)
    }
    const CAPS: Limits = Limits {
        payload: 1024,
        client_name: 50,
    };
    const OFFER: HelloInput<'static> = HelloInput {
        selected_major: 1,
        correlation: 0,
        min: VersionPair { major: 1, minor: 0 },
        max: VersionPair { major: 1, minor: 2 },
        max_frame: 1024,
        required: &["exact"],
        optional: &["audit"],
        client_name: Some("fixture"),
    };
    #[test]
    fn hc01_exact_canonical_bytes_and_borrowed_offer() {
        let q = q();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let v = decode_hello(&GOLDEN, 1, CAPS, &mut g).unwrap();
        assert_eq!(
            (v.min, v.max, v.max_frame, v.client_name),
            (OFFER.min, OFFER.max, 1024, Some("fixture"))
        );
        let mut r = v.required.items();
        assert_eq!(r.next(&mut g).unwrap(), Some(MetadataAtom::Text("exact")));
        assert!(r.next(&mut g).unwrap().is_none());
        let mut b = [0xcc; 200];
        let written = encode_hello(&OFFER, CAPS, &mut b, &mut g).unwrap();
        assert_eq!(written, 162);
        assert_eq!(&b[..written], &GOLDEN);
        assert_eq!(&b[written..], &[0xcc; 38]);
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn hc02_empty_optional_distinct_and_zero_advertised_cap() {
        let q = q();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        for name in [None, Some("")] {
            let h = HelloInput {
                client_name: name,
                required: &[],
                optional: &[],
                max_frame: 0,
                max: OFFER.min,
                ..OFFER
            };
            let mut out = [0xcc; 200];
            let n = encode_hello(&h, CAPS, &mut out, &mut g).unwrap();
            let v = decode_hello(&out[..n], 1, CAPS, &mut g).unwrap();
            assert_eq!(
                (v.client_name, v.min, v.max, v.max_frame),
                (name, OFFER.min, OFFER.min, 0)
            );
            assert!(v.required.items().next(&mut g).unwrap().is_none());
        }
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn hc03_04_reject_no_write_and_extent_precedence() {
        let q = q();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let mut b = GOLDEN;
        b[5] = 2;
        b[7] = 1;
        assert_eq!(
            decode_hello(&b, 1, CAPS, &mut g).unwrap_err().code(),
            ErrorCode::Unsupported
        );
        assert!(decode_hello(&GOLDEN[..161], 1, CAPS, &mut g).is_err());
        let mut b = GOLDEN;
        b[21] = 0x8a;
        assert!(decode_hello(&b, 1, CAPS, &mut g).is_err());
        for h in [
            HelloInput {
                required: &["exact", "exact"],
                ..OFFER
            },
            HelloInput {
                optional: &["exact"],
                ..OFFER
            },
            HelloInput {
                max: VersionPair { major: 0, minor: 0 },
                ..OFFER
            },
        ] {
            let mut b = [0xcc; 200];
            assert!(encode_hello(&h, CAPS, &mut b, &mut g).is_err());
            assert_eq!(b, [0xcc; 200]);
        }
        let mut b = [0xcc; 161];
        assert!(encode_hello(&OFFER, CAPS, &mut b, &mut g).is_err());
        assert_eq!(b, [0xcc; 161]);
        let mut low = g
            .split(Quantities::ZERO.with(Dimension::WorkUnits, 20))
            .unwrap();
        let mut b = [0xcc; 200];
        assert!(encode_hello(&OFFER, CAPS, &mut b, &mut low).is_err());
        assert_eq!(b, [0xcc; 200]);
        low.release_checked().unwrap();
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
    #[test]
    fn hc03_complete_structural_before_semantic_refusal() {
        let q = q();
        let l = ResourceLedger::new(q);
        let mut g = l.admit(Estimate::known(q)).unwrap();
        let pair = [1, 0];
        // Structurally complete map with overlapping features, later malformed
        // semantic version tuple, and unknown field are separate controls.
        let cases = [
            [
                MetadataWriteField {
                    key: "features_optional",
                    value: MetadataWriteValue::Texts(&["exact"]),
                },
                MetadataWriteField {
                    key: "features_required",
                    value: MetadataWriteValue::Texts(&["exact"]),
                },
                MetadataWriteField {
                    key: "max_frame",
                    value: MetadataWriteValue::UInt(0),
                },
                MetadataWriteField {
                    key: "version_max",
                    value: MetadataWriteValue::UInts(&pair),
                },
                MetadataWriteField {
                    key: "version_min",
                    value: MetadataWriteValue::UInts(&pair),
                },
            ],
            [
                MetadataWriteField {
                    key: "features_optional",
                    value: MetadataWriteValue::Texts(&[]),
                },
                MetadataWriteField {
                    key: "features_required",
                    value: MetadataWriteValue::Texts(&[]),
                },
                MetadataWriteField {
                    key: "max_frame",
                    value: MetadataWriteValue::UInt(0),
                },
                MetadataWriteField {
                    key: "version_max",
                    value: MetadataWriteValue::UInts(&[1, 0, 0]),
                },
                MetadataWriteField {
                    key: "version_min",
                    value: MetadataWriteValue::UInts(&pair),
                },
            ],
            [
                MetadataWriteField {
                    key: "features_optional",
                    value: MetadataWriteValue::Texts(&[]),
                },
                MetadataWriteField {
                    key: "features_required",
                    value: MetadataWriteValue::Texts(&[]),
                },
                MetadataWriteField {
                    key: "max_frame",
                    value: MetadataWriteValue::UInt(0),
                },
                MetadataWriteField {
                    key: "unknown",
                    value: MetadataWriteValue::Text("x"),
                },
                MetadataWriteField {
                    key: "version_min",
                    value: MetadataWriteValue::UInts(&pair),
                },
            ],
        ];
        for fields in &cases {
            let prepared = prepare_hello_map(fields, &mut g).unwrap();
            let mut b = [0u8; 200];
            let n = prepared.len() + 20;
            prepared.fill(&mut b[20..n], &mut g).unwrap();
            write_hello_header(
                (&mut b[..20]).try_into().unwrap(),
                1,
                0,
                prepared.len() as u32,
            );
            assert_eq!(
                decode_hello(&b[..n], 1, CAPS, &mut g).unwrap_err().code(),
                ErrorCode::InvalidValue
            );
            let mut low = g
                .split(
                    Quantities::ZERO
                        .with(Dimension::InputBytes, 512)
                        .with(Dimension::WorkUnits, 21),
                )
                .unwrap();
            assert_eq!(
                decode_hello(&b[..n], 1, CAPS, &mut low).unwrap_err().code(),
                ErrorCode::ResourceExhausted
            );
            low.release_checked().unwrap();
        }
        g.release_checked().unwrap();
        assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    }
}
