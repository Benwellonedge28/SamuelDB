//! Exact bounded canonical CV1 framing and fixed structural companion registry.
use super::{pay, width, AtomicBool, Audit, RequestGrant, Status};
#[derive(Clone, Copy)]
pub(super) struct Frame<'b> {
    pub tag: u8,
    pub bytes: &'b [u8],
}
pub(super) struct Cursor<'b> {
    rest: &'b [u8],
}
impl<'b> Cursor<'b> {
    pub fn new(rest: &'b [u8]) -> Self {
        Self { rest }
    }
    pub fn done(&self) -> bool {
        self.rest.is_empty()
    }
    pub fn next(&mut self, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Audit<Frame<'b>> {
        pay(g, c, 1)?;
        let tag = *self.rest.first().ok_or(Status::Invalid)?;
        let mut size = 0u64;
        let mut at = 1usize;
        let mut closed = false;
        for i in 0..10u32 {
            pay(g, c, 1)?;
            let b = *self.rest.get(at).ok_or(Status::Invalid)?;
            at += 1;
            if i == 9 && b > 1 {
                return Err(Status::Invalid);
            }
            size |= u64::from(b & 127) << (7 * i);
            if b & 128 == 0 {
                if i > 0 && b == 0 {
                    return Err(Status::Invalid);
                }
                closed = true;
                break;
            }
        }
        if !closed {
            return Err(Status::Invalid);
        }
        let size = usize::try_from(size).map_err(|_| Status::Invalid)?;
        let end = at.checked_add(size).ok_or(Status::Invalid)?;
        let bytes = self.rest.get(at..end).ok_or(Status::Invalid)?;
        self.rest = self.rest.get(end..).ok_or(Status::Invalid)?;
        Ok(Frame { tag, bytes })
    }
}
fn tagged<'b>(f: Frame<'b>, tag: u8) -> Audit<&'b [u8]> {
    if f.tag != tag {
        Err(Status::Invalid)
    } else {
        Ok(f.bytes)
    }
}
fn map<'b, const N: usize>(
    f: Frame<'b>,
    keys: [&str; N],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Audit<[Frame<'b>; N]> {
    let mut cursor = Cursor::new(tagged(f, 9)?);
    let mut values = [Frame { tag: 0, bytes: &[] }; N];
    for (key, value) in keys.iter().zip(values.iter_mut()) {
        let k = cursor.next(g, c)?;
        let raw = tagged(k, 6)?;
        pay(
            g,
            c,
            width(raw.len())?
                .checked_add(width(key.len())?)
                .ok_or(Status::Indeterminate)?,
        )?;
        if raw != key.as_bytes() {
            return Err(Status::Invalid);
        }
        *value = cursor.next(g, c)?;
    }
    if !cursor.done() {
        return Err(Status::Invalid);
    }
    Ok(values)
}
fn text(f: Frame<'_>, expected: &str, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Audit<bool> {
    let bytes = tagged(f, 6)?;
    pay(
        g,
        c,
        width(bytes.len())?
            .checked_add(width(expected.len())?)
            .ok_or(Status::Indeterminate)?,
    )?;
    let text = core::str::from_utf8(bytes).map_err(|_| Status::Invalid)?;
    Ok(text == expected)
}
fn fixed<const N: usize>(f: Frame<'_>, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Audit<[u8; N]> {
    let bytes = tagged(f, 7)?;
    pay(g, c, width(bytes.len())?)?;
    bytes.try_into().map_err(|_| Status::Invalid)
}
fn integer(f: Frame<'_>, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Audit<u64> {
    let p = tagged(f, 3)?;
    pay(g, c, width(p.len())?)?;
    match p {
        [0] => Ok(0),
        [1, rest @ ..] if !rest.is_empty() && rest.len() <= 8 && rest[0] != 0 => {
            let mut v = 0;
            for b in rest {
                v = (v << 8) | u64::from(*b);
            }
            Ok(v)
        }
        _ => Err(Status::Invalid),
    }
}
fn null(f: Frame<'_>) -> Audit<()> {
    if f.tag == 0 && f.bytes.is_empty() {
        Ok(())
    } else {
        Err(Status::Invalid)
    }
}
#[derive(Clone, Copy)]
pub(super) struct Member {
    pub digest: [u8; 32],
    pub length: u64,
    pub ordinal: u64,
    pub schema: [u8; 16],
    pub scope: [u8; 16],
    supported: bool,
}
pub(super) fn member(f: Frame<'_>, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Audit<Member> {
    let v = map(
        f,
        [
            "digest", "framing", "kind", "length", "ordinal", "schema", "scope",
        ],
        g,
        c,
    )?;
    let digest = fixed(v[0], g, c)?;
    let framing = text(v[1], "cv1-bytes-sequence-v1", g, c)?;
    let kind = text(v[2], "companion", g, c)?;
    let length = integer(v[3], g, c)?;
    let ordinal = integer(v[4], g, c)?;
    let schema = fixed(v[5], g, c)?;
    let scope = fixed(v[6], g, c)?;
    Ok(Member {
        digest,
        length,
        ordinal,
        schema,
        scope,
        supported: framing && kind,
    })
}
pub(super) struct Manifest<'b> {
    pub cut: u64,
    pub origin: [u8; 16],
    pub schema: [u8; 16],
    pub scope: [u8; 16],
    pub members: &'b [u8],
    pub count: u64,
}
fn selected_outer(frame: Frame<'_>, g: &mut RequestGrant<'_>, c: &AtomicBool) -> Audit<()> {
    let mut map = Cursor::new(tagged(frame, 9)?);
    let mut previous = None::<&[u8]>;
    let mut profile = None;
    let mut version = None;
    while !map.done() {
        let key = tagged(map.next(g, c)?, 6)?;
        pay(g, c, width(key.len())?)?;
        if !key.is_ascii() {
            return Err(Status::Invalid);
        }
        if let Some(prior) = previous {
            pay(
                g,
                c,
                width(prior.len())?
                    .checked_add(width(key.len())?)
                    .ok_or(Status::Indeterminate)?,
            )?;
            if prior >= key {
                return Err(Status::Invalid);
            }
        }
        previous = Some(key);
        let value = map.next(g, c)?;
        if key == b"profile" {
            profile = Some(text(value, "SDB-AP1", g, c)?);
        }
        if key == b"version" {
            version = Some(text(value, "ap1-s1-unsigned-companion-v1", g, c)?);
        }
    }
    match (profile, version) {
        (Some(true), Some(true)) => Ok(()),
        (Some(_), Some(_)) => Err(Status::Unsupported),
        _ => Err(Status::Invalid),
    }
}
pub(super) fn manifest<'b>(
    bytes: &'b [u8],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Audit<Manifest<'b>> {
    let mut root = Cursor::new(bytes);
    let frame = root.next(g, c)?;
    if !root.done() {
        return Err(Status::Invalid);
    }
    selected_outer(frame, g, c)?;
    let v = map(
        frame,
        [
            "codec",
            "coverage",
            "critical_features",
            "cut",
            "digest",
            "equivalence_version",
            "history_coverage",
            "logical_root",
            "members",
            "origin",
            "parent_provenance",
            "policy",
            "profile",
            "receipt_coverage",
            "schema",
            "scope",
            "signature_suite",
            "version",
        ],
        g,
        c,
    )?;
    let profile = text(v[12], "SDB-AP1", g, c)?;
    let version = text(v[17], "ap1-s1-unsigned-companion-v1", g, c)?;
    if !profile || !version {
        return Err(Status::Unsupported);
    }
    for (i, value) in [
        (0, "SDB-CV1"),
        (1, "not-claimed"),
        (5, "not-claimed"),
        (6, "not-claimed"),
        (11, "unprotected-authorized"),
        (13, "not-claimed"),
    ] {
        if !text(v[i], value, g, c)? {
            return Err(Status::Invalid);
        }
    }
    null(v[7])?;
    null(v[10])?;
    let critical = tagged(v[2], 8)?;
    let mut cr = Cursor::new(critical);
    while !cr.done() {
        let f = cr.next(g, c)?;
        let bytes = tagged(f, 6)?;
        pay(g, c, width(bytes.len())?)?;
        core::str::from_utf8(bytes).map_err(|_| Status::Invalid)?;
    }
    let cut = integer(v[3], g, c)?;
    let digest = text(v[4], "SHA-256", g, c)?;
    let orig = fixed(v[9], g, c)?;
    let scope = fixed(v[15], g, c)?;
    let suite = text(v[16], "none", g, c)?;
    let schema = map(v[14], ["fields", "objects", "schema_id"], g, c)?;
    let fields = tagged(schema[0], 8)?;
    let objects = tagged(schema[1], 8)?;
    let schema = fixed(schema[2], g, c)?;
    // Nonempty typed tables are unsupported, but their frame extents must be complete.
    for table in [fields, objects] {
        let mut x = Cursor::new(table);
        while !x.done() {
            let _ = x.next(g, c)?;
        }
    }
    let members = tagged(v[8], 8)?;
    let mut cursor = Cursor::new(members);
    let mut count = 0u64;
    let mut previous = None;
    let mut supported =
        digest && suite && critical.is_empty() && fields.is_empty() && objects.is_empty();
    while !cursor.done() {
        let m = member(cursor.next(g, c)?, g, c)?;
        supported &= m.supported;
        if m.schema != schema || m.scope != scope || previous.is_some_and(|p| p >= m.ordinal) {
            return Err(Status::Invalid);
        }
        previous = Some(m.ordinal);
        let mut prior = Cursor::new(members);
        for _ in 0..count {
            let p = member(prior.next(g, c)?, g, c)?;
            pay(g, c, 32)?;
            if p.digest == m.digest {
                return Err(Status::Invalid);
            }
        }
        count = count.checked_add(1).ok_or(Status::Indeterminate)?;
    }
    if !supported {
        return Err(Status::Unsupported);
    }
    Ok(Manifest {
        cut,
        origin: orig,
        schema,
        scope,
        members,
        count,
    })
}
