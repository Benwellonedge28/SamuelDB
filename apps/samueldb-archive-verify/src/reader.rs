//! Independent private U1-F implementation, no archive-format or Encoding edge.
use compute_sha256::Sha256;
use samueldb_resource::{ChargedBuffer, Dimension, Quantities, RequestGrant};
use std::sync::atomic::{AtomicBool, Ordering};
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum Verdict {
    ValidUnauthenticated,
    Refused,
    Invalid,
    Unsupported,
    Indeterminate,
}
type Check<T> = Result<T, Verdict>;
fn count(n: usize) -> Check<u64> {
    u64::try_from(n).map_err(|_| Verdict::Indeterminate)
}
struct Meter<'g, 'a> {
    grant: &'g mut RequestGrant<'a>,
    cancel: &'g AtomicBool,
}
impl Meter<'_, '_> {
    fn work(&mut self, n: u64) -> Check<()> {
        if self.cancel.load(Ordering::Acquire) {
            return Err(Verdict::Indeterminate);
        }
        self.grant
            .consume_work(n)
            .map_err(|_| Verdict::Indeterminate)
    }
    fn bytes(&mut self, n: usize) -> Check<()> {
        self.work(count(n)?)
    }
    fn equal(&mut self, a: &[u8], b: &[u8]) -> Check<bool> {
        self.work(1)?;
        if a.len() != b.len() {
            return Ok(false);
        }
        for (x, y) in a.iter().zip(b) {
            self.work(2)?;
            if x != y {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn less(&mut self, a: &[u8], b: &[u8]) -> Check<bool> {
        self.work(1)?;
        for (x, y) in a.iter().zip(b) {
            self.work(2)?;
            if x != y {
                return Ok(x < y);
            }
        }
        Ok(a.len() < b.len())
    }
}
struct Slot<'a> {
    name: ChargedBuffer<'a, Vec<u8>>,
    raw: Option<ChargedBuffer<'a, Vec<u8>>>,
}
struct Capture<'a> {
    slots: ChargedBuffer<'a, Vec<Slot<'a>>>,
    complete: bool,
}
fn copy<'a, T: Copy>(src: &[T], g: &mut RequestGrant<'a>) -> Check<ChargedBuffer<'a, Vec<T>>> {
    let mut out = g
        .try_retained_vector(count(src.len())?)
        .map_err(|_| Verdict::Indeterminate)?;
    for x in src {
        if g.consume_work(1).is_err() || out.try_push_owned(*x).is_err() {
            out.release_checked().map_err(|_| Verdict::Indeterminate)?;
            return Err(Verdict::Indeterminate);
        }
    }
    Ok(out)
}
impl Capture<'_> {
    fn drain(mut self) -> Check<()> {
        let mut good = true;
        while let Some(s) = self.slots.swap_remove_owned(0) {
            good &= s.name.release_checked().is_ok();
            if let Some(x) = s.raw {
                good &= x.release_checked().is_ok()
            }
        }
        good &= self.slots.release_checked().is_ok();
        if good {
            Ok(())
        } else {
            Err(Verdict::Indeterminate)
        }
    }
}
fn capture<'a>(
    inputs: &[(&[u8], Option<&[u8]>)],
    complete: bool,
    g: &mut RequestGrant<'a>,
) -> Check<Capture<'a>> {
    let mut total = 0u64;
    for (name, raw) in inputs {
        total = total
            .checked_add(count(name.len())?)
            .and_then(|n| n.checked_add(u64::try_from(raw.map_or(0, |x| x.len())).ok()?))
            .ok_or(Verdict::Indeterminate)?;
    }
    g.check_input_bytes(total)
        .map_err(|_| Verdict::Indeterminate)?;
    let mut cap = Capture {
        slots: g
            .try_retained_vector(count(inputs.len())?)
            .map_err(|_| Verdict::Indeterminate)?,
        complete,
    };
    let built = (|| {
        for (n, r) in inputs {
            let name = copy(n, g)?;
            let raw = match r {
                Some(r) => match copy(r, g) {
                    Ok(x) => Some(x),
                    Err(e) => {
                        name.release_checked().map_err(|_| Verdict::Indeterminate)?;
                        return Err(e);
                    }
                },
                None => None,
            };
            if let Err(s) = cap.slots.try_push_owned(Slot { name, raw }) {
                let a = s.name.release_checked();
                let b = s.raw.map(|x| x.release_checked());
                if a.is_err() || b.is_some_and(|r| r.is_err()) {
                    return Err(Verdict::Indeterminate);
                }
                return Err(Verdict::Indeterminate);
            }
        }
        Ok(())
    })();
    if let Err(e) = built {
        cap.drain()?;
        return Err(e);
    }
    Ok(cap)
}
#[derive(Copy, Clone)]
struct Field<'b> {
    tag: u8,
    body: &'b [u8],
}
impl<'b> Field<'b> {
    fn tagged(self, tag: u8) -> Check<&'b [u8]> {
        if self.tag == tag {
            Ok(self.body)
        } else {
            Err(Verdict::Invalid)
        }
    }
    fn text(self, m: &mut Meter<'_, '_>) -> Check<&'b [u8]> {
        let b = self.tagged(6)?;
        m.bytes(b.len())?;
        std::str::from_utf8(b).map_err(|_| Verdict::Invalid)?;
        Ok(b)
    }
    fn identity<const N: usize>(self, m: &mut Meter<'_, '_>) -> Check<[u8; N]> {
        let b = self.tagged(7)?;
        m.bytes(b.len())?;
        b.try_into().map_err(|_| Verdict::Invalid)
    }
    fn natural(self, m: &mut Meter<'_, '_>) -> Check<u64> {
        let p = self.tagged(3)?;
        m.bytes(p.len())?;
        match p {
            [0] => Ok(0),
            [1, rest @ ..] if !rest.is_empty() && rest.len() <= 8 && rest[0] != 0 => {
                Ok(rest.iter().fold(0, |n, b| (n << 8) | u64::from(*b)))
            }
            _ => Err(Verdict::Invalid),
        }
    }
}
struct Frames<'b>(&'b [u8]);
impl<'b> Frames<'b> {
    fn next(&mut self, m: &mut Meter<'_, '_>) -> Check<Option<Field<'b>>> {
        m.work(1)?;
        if self.0.is_empty() {
            return Ok(None);
        }
        let tag = self.0[0];
        let mut n = 0u64;
        let mut at = 1;
        loop {
            m.work(1)?;
            let byte = *self.0.get(at).ok_or(Verdict::Invalid)?;
            if at > 10 || (at == 10 && byte > 1) {
                return Err(Verdict::Invalid);
            }
            n |= u64::from(byte & 127) << (7 * (at - 1));
            at += 1;
            if byte < 128 {
                if at > 2 && byte == 0 {
                    return Err(Verdict::Invalid);
                }
                break;
            }
        }
        let length = usize::try_from(n).map_err(|_| Verdict::Invalid)?;
        let end = at.checked_add(length).ok_or(Verdict::Invalid)?;
        let body = self.0.get(at..end).ok_or(Verdict::Invalid)?;
        self.0 = &self.0[end..];
        Ok(Some(Field { tag, body }))
    }
    fn required(&mut self, m: &mut Meter<'_, '_>) -> Check<Field<'b>> {
        self.next(m)?.ok_or(Verdict::Invalid)
    }
}
fn exact_map<'b, const N: usize>(
    f: Field<'b>,
    keys: [&[u8]; N],
    m: &mut Meter<'_, '_>,
) -> Check<[Field<'b>; N]> {
    let mut cur = Frames(f.tagged(9)?);
    let mut values = [Field { tag: 0, body: &[] }; N];
    for (key, out) in keys.into_iter().zip(&mut values) {
        let k = cur.required(m)?.text(m)?;
        if !m.equal(k, key)? {
            return Err(Verdict::Invalid);
        }
        *out = cur.required(m)?;
    }
    if cur.next(m)?.is_some() {
        return Err(Verdict::Invalid);
    }
    Ok(values)
}
struct Descriptor<'b> {
    digest: [u8; 32],
    framing: &'b [u8],
    kind: &'b [u8],
    len: u64,
    ordinal: u64,
    schema: [u8; 16],
    scope: [u8; 16],
}
fn descriptor<'b>(f: Field<'b>, m: &mut Meter<'_, '_>) -> Check<Descriptor<'b>> {
    let [d, fr, k, l, o, sc, s] = exact_map(
        f,
        [
            b"digest", b"framing", b"kind", b"length", b"ordinal", b"schema", b"scope",
        ],
        m,
    )?;
    Ok(Descriptor {
        digest: d.identity(m)?,
        framing: fr.text(m)?,
        kind: k.text(m)?,
        len: l.natural(m)?,
        ordinal: o.natural(m)?,
        schema: sc.identity(m)?,
        scope: s.identity(m)?,
    })
}
fn outer<'b>(raw: &'b [u8], m: &mut Meter<'_, '_>) -> Check<Field<'b>> {
    let mut all = Frames(raw);
    let root = all.required(m)?;
    if all.next(m)?.is_some() {
        return Err(Verdict::Invalid);
    }
    let mut fields = Frames(root.tagged(9)?);
    let mut prev = None;
    let (mut profile, mut version, mut codec) = (None, None, None);
    while let Some(key) = fields.next(m)? {
        let k = key.text(m)?;
        m.bytes(k.len())?;
        if !k.is_ascii() {
            return Err(Verdict::Invalid);
        }
        if let Some(p) = prev {
            if !m.less(p, k)? {
                return Err(Verdict::Invalid);
            }
        }
        prev = Some(k);
        let v = fields.required(m)?;
        if m.equal(k, b"profile")? {
            profile = Some(v.text(m)?)
        } else if m.equal(k, b"version")? {
            version = Some(v.text(m)?)
        } else if m.equal(k, b"codec")? {
            codec = Some(v.text(m)?)
        }
    }
    let (p, v, c) = (
        profile.ok_or(Verdict::Invalid)?,
        version.ok_or(Verdict::Invalid)?,
        codec.ok_or(Verdict::Invalid)?,
    );
    if !m.equal(p, b"SDB-AP1")?
        || !m.equal(v, b"ap1-unsigned-draft-r174")?
        || !m.equal(c, b"SDB-CV1")?
    {
        return Err(Verdict::Unsupported);
    }
    Ok(root)
}
fn locate<'b, 'a>(slots: &'b [Slot<'a>], name: &[u8], m: &mut Meter<'_, '_>) -> Check<&'b [u8]> {
    for s in slots {
        m.work(1)?;
        if m.equal(s.name.as_slice(), name)? {
            return s.raw.as_ref().map(|x| x.as_slice()).ok_or(Verdict::Invalid);
        }
    }
    Err(Verdict::Invalid)
}
fn object<'b, 'a>(
    slots: &'b [Slot<'a>],
    d: &Descriptor<'_>,
    m: &mut Meter<'_, '_>,
) -> Check<&'b [u8]> {
    let hex = b"0123456789abcdef";
    for s in slots {
        m.work(1)?;
        let n = s.name.as_slice();
        if n.len() != 72 || !m.equal(&n[..8], b"objects/")? {
            continue;
        }
        let mut good = true;
        for (b, pair) in d.digest.iter().zip(n[8..].chunks_exact(2)) {
            m.work(3)?;
            if pair != [hex[(b >> 4) as usize], hex[(b & 15) as usize]] {
                good = false;
                break;
            }
        }
        if good {
            return s.raw.as_ref().map(|x| x.as_slice()).ok_or(Verdict::Invalid);
        }
    }
    Err(Verdict::Invalid)
}
fn inspect(
    cap: &Capture<'_>,
    scope: [u8; 16],
    roles: &[u64],
    m: &mut Meter<'_, '_>,
) -> Check<Verdict> {
    let slots = cap.slots.as_slice();
    for _ in slots {
        m.work(1)?
    }
    m.work(1)?;
    if !cap.complete {
        return Err(Verdict::Indeterminate);
    }
    for (i, s) in slots.iter().enumerate() {
        m.work(1)?;
        if s.raw.is_none() {
            return Err(Verdict::Invalid);
        }
        for t in &slots[i + 1..] {
            m.work(1)?;
            if m.equal(s.name.as_slice(), t.name.as_slice())? {
                return Err(Verdict::Invalid);
            }
        }
    }
    let root = outer(locate(slots, b"manifest.cv1", m)?, m)?;
    let [codec, coverage, critical, cut, digest, members, origin, policy, profile, schema, scopef, version] =
        exact_map(
            root,
            [
                b"codec",
                b"coverage",
                b"critical_features",
                b"cut",
                b"digest",
                b"members",
                b"origin",
                b"policy",
                b"profile",
                b"schema",
                b"scope",
                b"version",
            ],
            m,
        )?;
    let _ = (codec, profile, version);
    let coverage = coverage.text(m)?;
    let policy = policy.text(m)?;
    let _ = cut.natural(m)?;
    let _ = origin.identity::<16>(m)?;
    let declared_scope = scopef.identity::<16>(m)?;
    let schema = schema.identity::<16>(m)?;
    let digest = digest.text(m)?;
    let mut cf = Frames(critical.tagged(8)?);
    let mut mandatory = false;
    while let Some(f) = cf.next(m)? {
        mandatory = true;
        f.text(m)?;
    }
    let body = members.tagged(8)?;
    let mut frames = Frames(body);
    let mut prior: Option<Descriptor<'_>> = None;
    let mut total = 0u64;
    let mut unsupported = mandatory;
    while let Some(f) = frames.next(m)? {
        let d = descriptor(f, m)?;
        if !m.equal(&d.scope, &declared_scope)? || !m.equal(&d.schema, &schema)? {
            return Err(Verdict::Invalid);
        }
        if let Some(p) = prior {
            let ordered =
                m.less(p.kind, d.kind)? || (m.equal(p.kind, d.kind)? && p.ordinal < d.ordinal);
            if !ordered {
                return Err(Verdict::Invalid);
            }
        }
        let mut earlier = Frames(body);
        for _ in 0..total {
            let e = descriptor(earlier.required(m)?, m)?;
            if m.equal(&e.digest, &d.digest)? {
                return Err(Verdict::Invalid);
            }
        }
        unsupported |=
            !m.equal(d.framing, b"cv1-bytes-sequence-draft1")? || !m.equal(d.kind, b"companion")?;
        total = total.checked_add(1).ok_or(Verdict::Indeterminate)?;
        prior = Some(d);
    }
    if !m.equal(coverage, b"snapshot-only")? || !m.equal(policy, b"synthetic-public")? {
        return Err(Verdict::Invalid);
    }
    if unsupported || !m.equal(digest, b"SHA-256")? {
        return Err(Verdict::Unsupported);
    }
    if !m.equal(&scope, &declared_scope)? || total != count(roles.len())? {
        return Err(Verdict::Refused);
    }
    let mut frames = Frames(body);
    for role in roles {
        let d = descriptor(frames.required(m)?, m)?;
        if d.ordinal != *role {
            return Err(Verdict::Refused);
        }
    }
    if total.checked_add(1) != Some(count(slots.len())?) {
        return Err(Verdict::Invalid);
    }
    let mut frames = Frames(body);
    while let Some(f) = frames.next(m)? {
        let d = descriptor(f, m)?;
        object(slots, &d, m)?;
    }
    let mut frames = Frames(body);
    while let Some(f) = frames.next(m)? {
        let d = descriptor(f, m)?;
        let bytes = object(slots, &d, m)?;
        if count(bytes.len())? != d.len || bytes.is_empty() {
            return Err(Verdict::Invalid);
        }
        if d.len > ((1u64 << 61) - 1) {
            return Err(Verdict::Indeterminate);
        }
        let mut parts = Frames(bytes);
        while let Some(part) = parts.next(m)? {
            let p = part.tagged(7)?;
            m.bytes(p.len())?;
        }
        let mut sha = Sha256::new();
        for b in bytes {
            m.work(2)?;
            sha.update(std::slice::from_ref(b));
        }
        m.work(1)?;
        if !m.equal(&sha.finish(), &d.digest)? {
            return Err(Verdict::Invalid);
        }
    }
    Ok(Verdict::ValidUnauthenticated)
}
#[derive(Debug, Eq, PartialEq)]
enum Terminal {
    Empty,
    Selected(Verdict),
    Cancelled,
}
impl Terminal {
    fn cancel(&mut self) {
        if *self == Self::Empty {
            *self = Self::Cancelled
        }
    }
    fn select(&mut self, v: Verdict) {
        if *self == Self::Empty {
            *self = Self::Selected(v)
        }
    }
}
#[derive(Debug, Eq, PartialEq)]
struct Report {
    terminal: Terminal,
    delivered: bool,
}
fn run<'a>(
    cap: Capture<'a>,
    scope: [u8; 16],
    roles: &[u64],
    admitted: bool,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
    sink_fail: bool,
) -> Check<Report> {
    let mut state = Terminal::Empty;
    let fixed = std::mem::size_of::<[Field<'_>; 12]>()
        + 2 * std::mem::size_of::<[Field<'_>; 7]>()
        + 2 * std::mem::size_of::<Descriptor<'_>>()
        + std::mem::size_of::<Sha256>()
        + 4 * std::mem::size_of::<Frames<'_>>()
        + std::mem::size_of::<[u64; 16]>();
    let reserve = |n: u64| {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, n)
            .with(Dimension::RetainedBytes, n)
    };
    let result = match g.split(reserve(count(std::mem::size_of::<Report>())?)) {
        Ok(x) => x,
        Err(_) => {
            cap.drain()?;
            return Err(Verdict::Indeterminate);
        }
    };
    let scratch = match g.split(reserve(count(fixed)?)) {
        Ok(x) => x,
        Err(_) => {
            cap.drain()?;
            result
                .release_checked()
                .map_err(|_| Verdict::Indeterminate)?;
            return Err(Verdict::Indeterminate);
        }
    };
    let owned_roles = match copy(roles, g) {
        Ok(x) => x,
        Err(e) => {
            cap.drain()?;
            let a = scratch.release_checked();
            let b = result.release_checked();
            if a.is_err() || b.is_err() {
                return Err(Verdict::Indeterminate);
            }
            return Err(e);
        }
    };
    let v = if !admitted || scope == [0; 16] || roles.windows(2).any(|w| w[0] >= w[1]) {
        Verdict::Refused
    } else if !cap.slots.same_ledger(g) {
        Verdict::Indeterminate
    } else {
        inspect(
            &cap,
            scope,
            owned_roles.as_slice(),
            &mut Meter { grant: g, cancel },
        )
        .unwrap_or_else(|x| x)
    };
    let a = cap.drain();
    let b = owned_roles.release_checked();
    let d = scratch.release_checked();
    if a.is_err() || b.is_err() || d.is_err() {
        result
            .release_checked()
            .map_err(|_| Verdict::Indeterminate)?;
        return Err(Verdict::Indeterminate);
    }
    if cancel.load(Ordering::Acquire) {
        state.cancel()
    } else {
        state.select(v)
    }
    let delivered = matches!(state, Terminal::Selected(_)) && !sink_fail;
    result
        .release_checked()
        .map_err(|_| Verdict::Indeterminate)?;
    Ok(Report {
        terminal: state,
        delivered,
    })
}
#[path = "../../../tests/integration/archive_format_parity.rs"]
mod archive_format_parity;
