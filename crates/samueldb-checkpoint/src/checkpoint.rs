//! Exact mode3 OutcomeRoot, terminal entry, and retained allocation framing.
//! Parsing returns private structural candidate, not proven terminal outcome
//! or durable allocation; source owner reconciliation is separate.
use crate::{
    invalid,
    metadata::{read_pair, ObjectPair},
    n64, push, shortage, Cursor,
};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_storage_api::{
    structural_digest, verify_f1_frame, verify_f1_header, DigestPurpose, F1Frame, F1Header,
    FileKind,
};
use std::sync::atomic::AtomicBool;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct WalCoordinate {
    pub pair: ObjectPair,
    pub ordinal: u64,
}
pub(crate) fn coord(
    r: &mut Cursor<'_>,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<WalCoordinate> {
    Ok(WalCoordinate {
        pair: read_pair(r, g, c)?,
        ordinal: r.u64(g, c)?,
    })
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Fence<'b> {
    pub tenant: [u8; 16],
    pub kind: &'b [u8],
    pub client: [u8; 16],
    pub epoch: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OutcomeEntry<'b> {
    pub tenant: [u8; 16],
    pub kind: &'b [u8],
    pub client: [u8; 16],
    pub key: &'b [u8],
    pub epoch: u64,
    pub digest: [u8; 32],
    pub tx: [u8; 16],
    pub disposition: Terminal,
    pub origin: WalCoordinate,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Terminal {
    Committed(u64),
    Aborted(u8),
}
impl<'b> OutcomeEntry<'b> {
    pub fn operation(
        &self,
        g: &mut RequestGrant<'_>,
        c: &AtomicBool,
    ) -> Result<(&'b str, &'b [u8])> {
        let kind = samueldb_storage_api::verify_cv1_atom(self.kind, Some(6), g, c)?;
        let kind = core::str::from_utf8(kind).map_err(|_| invalid())?;
        let key = samueldb_storage_api::verify_cv1_atom(self.key, Some(7), g, c)?;
        if kind.is_empty() || key.is_empty() {
            return Err(invalid());
        }
        Ok((kind, key))
    }
    pub(crate) fn sort_key(&self) -> ([u8; 16], &'b [u8], [u8; 16], u64, &'b [u8]) {
        (self.tenant, self.kind, self.client, self.epoch, self.key)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AllocationEntry<'b> {
    pub object: u128,
    pub body: &'b [u8],
    pub reservation: samueldb_wal::Reservation<'b>,
    pub origin: WalCoordinate,
}
pub struct OutcomeSnapshot<'b, 'a> {
    identity: F1Header,
    bytes: &'b [u8],
    store: [u8; 16],
    position: u64,
    coverage: WalCoordinate,
    highwater: u128,
    fences: ChargedBuffer<'a, Vec<Fence<'b>>>,
    outcomes: ChargedBuffer<'a, Vec<OutcomeEntry<'b>>>,
    allocations: ChargedBuffer<'a, Vec<AllocationEntry<'b>>>,
    digest: [u8; 32],
}
impl<'b, 'a> OutcomeSnapshot<'b, 'a> {
    pub(crate) fn same_ledger(&self, g: &RequestGrant<'a>) -> bool {
        self.fences.same_ledger(g)
            && self.outcomes.same_ledger(g)
            && self.allocations.same_ledger(g)
    }
    pub fn identity(&self) -> F1Header {
        self.identity
    }
    pub fn bytes(&self) -> &'b [u8] {
        self.bytes
    }
    pub fn store(&self) -> [u8; 16] {
        self.store
    }
    pub fn position(&self) -> u64 {
        self.position
    }
    pub fn coverage(&self) -> WalCoordinate {
        self.coverage
    }
    pub fn highwater(&self) -> u128 {
        self.highwater
    }
    pub fn allocations(&self) -> &[AllocationEntry<'b>] {
        self.allocations.as_slice()
    }
    pub fn outcomes(&self) -> &[OutcomeEntry<'b>] {
        self.outcomes.as_slice()
    }
    pub fn fences(&self) -> &[Fence<'b>] {
        self.fences.as_slice()
    }
    pub fn full_digest(&self) -> [u8; 32] {
        self.digest
    }
    pub fn release_checked(self) -> Result<()> {
        let a = self.fences.release_checked();
        let b = self.outcomes.release_checked();
        let d = self.allocations.release_checked();
        a.and(b).and(d)
    }
}
fn next_frame<'b>(
    bytes: &'b [u8],
    offset: &mut usize,
    ordinal: u64,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Result<F1Frame<'b>> {
    let rest = bytes.get(*offset..).ok_or_else(invalid)?;
    let prefix = rest.get(..16).ok_or_else(invalid)?;
    crate::step(g, c, 16)?;
    let n = usize::try_from(u32::from_le_bytes(
        prefix[4..8].try_into().map_err(|_| invalid())?,
    ))
    .map_err(|_| shortage())?;
    let total = n.checked_add(20).ok_or_else(shortage)?;
    let exact = rest.get(..total).ok_or_else(invalid)?;
    let frame = verify_f1_frame(FileKind::Outcome, ordinal, exact, g, c)?;
    *offset = offset.checked_add(total).ok_or_else(shortage)?;
    Ok(frame)
}
pub fn parse_outcome<'b, 'a>(
    bytes: &'b [u8],
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<OutcomeSnapshot<'b, 'a>> {
    g.check_input_bytes(n64(bytes.len())?)?;
    let identity = verify_f1_header(
        FileKind::Outcome,
        bytes.get(..64).ok_or_else(invalid)?,
        g,
        c,
    )?;
    let mut offset = 64;
    let root = next_frame(bytes, &mut offset, 0, g, c)?;
    let mut r = Cursor::new(root.payload());
    let store = r.id(g, c)?;
    let position = r.u64(g, c)?;
    let coverage = coord(&mut r, g, c)?;
    let outcome_count = u64::from(r.u32(g, c)?);
    let fence_count = u64::from(r.u32(g, c)?);
    if fence_count > n64(r.remaining() / 44)? {
        return Err(invalid());
    }
    let mut fences = g.try_retained_vector::<Fence>(fence_count)?;
    for _ in 0..fence_count {
        let f = Fence {
            tenant: r.id(g, c)?,
            kind: r.lp(g, c)?,
            client: r.id(g, c)?,
            epoch: r.u64(g, c)?,
        };
        let kind = samueldb_storage_api::verify_cv1_atom(f.kind, Some(6), g, c)?;
        if let Some(old) = fences.as_slice().last() {
            crate::step(
                g,
                c,
                n64(old.kind.len())?
                    .checked_add(n64(f.kind.len())?)
                    .ok_or_else(shortage)?,
            )?;
        }
        if core::str::from_utf8(kind)
            .map_err(|_| invalid())?
            .is_empty()
            || f.epoch == 0
            || fences.as_slice().last().is_some_and(|old| {
                (old.tenant, old.kind, old.client) >= (f.tenant, f.kind, f.client)
            })
        {
            return Err(invalid());
        }
        push(&mut fences, f)?;
    }
    let highwater = u128::from_be_bytes(r.array(g, c)?);
    let allocation_count = r.u64(g, c)?;
    r.end()?;
    if highwater.checked_sub(1) != Some(u128::from(allocation_count))
        || outcome_count
            .checked_add(allocation_count)
            .ok_or_else(shortage)?
            > n64((bytes.len() - offset) / 20)?
    {
        return Err(invalid());
    }
    let mut outcomes = g.try_retained_vector::<OutcomeEntry>(outcome_count)?;
    let mut allocations = g.try_retained_vector::<AllocationEntry>(allocation_count)?;
    let mut ordinal = 1_u64;
    for _ in 0..outcome_count {
        let frame = next_frame(bytes, &mut offset, ordinal, g, c)?;
        if frame.kind() != 4 {
            return Err(invalid());
        }
        let mut r = Cursor::new(frame.payload());
        let tenant = r.id(g, c)?;
        let kind = r.lp(g, c)?;
        let client = r.id(g, c)?;
        let key = r.lp(g, c)?;
        let epoch = r.u64(g, c)?;
        let digest = r.array(g, c)?;
        let tx = r.id(g, c)?;
        let disposition = match r.u8(g, c)? {
            1 => {
                let p = r.u64(g, c)?;
                if p == 0 || p > position {
                    return Err(invalid());
                }
                Terminal::Committed(p)
            }
            2 => {
                let x = r.u8(g, c)?;
                if !(1..=5).contains(&x) {
                    return Err(invalid());
                }
                Terminal::Aborted(x)
            }
            _ => return Err(invalid()),
        };
        let origin = coord(&mut r, g, c)?;
        r.end()?;
        let e = OutcomeEntry {
            tenant,
            kind,
            client,
            key,
            epoch,
            digest,
            tx,
            disposition,
            origin,
        };
        e.operation(g, c)?;
        if let Some(old) = outcomes.as_slice().last() {
            for width in [old.kind.len(), old.key.len(), kind.len(), key.len()] {
                crate::step(g, c, n64(width)?)?;
            }
        }
        if epoch == 0
            || kind.is_empty()
            || key.is_empty()
            || outcomes
                .as_slice()
                .last()
                .is_some_and(|old| old.sort_key() >= e.sort_key())
        {
            return Err(invalid());
        }
        for f in fences.as_slice() {
            crate::step(
                g,
                c,
                n64(f.kind.len())?
                    .checked_add(n64(kind.len())?)
                    .ok_or_else(shortage)?,
            )?;
            if (f.tenant, f.kind, f.client) == (tenant, kind, client) && epoch <= f.epoch {
                return Err(invalid());
            }
        }
        for old in outcomes.as_slice() {
            crate::step(g, c, 1)?;
            if old.origin == e.origin || old.tx == e.tx {
                return Err(invalid());
            }
        }
        push(&mut outcomes, e)?;
        ordinal = ordinal.checked_add(1).ok_or_else(shortage)?;
    }
    for i in 0..allocation_count {
        let frame = next_frame(bytes, &mut offset, ordinal, g, c)?;
        if frame.kind() != 7 {
            return Err(invalid());
        }
        let payload = frame.payload();
        // Original 0x0016 payload bytes are compared to a checked WAL reservation
        // by the independent coverage verifier; no second allocation parser here.
        let split = payload.len().checked_sub(32).ok_or_else(invalid)?;
        let body = payload.get(..split).ok_or_else(invalid)?;
        let reservation = samueldb_wal::parse_reservation_body(body, g, c)?;
        if reservation.store != store {
            return Err(invalid());
        }
        let object = u128::from_be_bytes(reservation.object);
        if object != u128::from(i) + 2 {
            return Err(invalid());
        }
        let mut origin = Cursor::new(&payload[split..]);
        let origin = coord(&mut origin, g, c)?;
        for old in allocations.as_slice() {
            crate::step(
                g,
                c,
                crate::n64(old.body.len())?
                    .checked_add(crate::n64(body.len())?)
                    .ok_or_else(shortage)?,
            )?;
            if old.origin == origin
                || old.reservation.tx == reservation.tx
                || (old.reservation.window == reservation.window
                    && old.reservation.key == reservation.key)
            {
                return Err(invalid());
            }
        }
        push(
            &mut allocations,
            AllocationEntry {
                object,
                body,
                reservation,
                origin,
            },
        )?;
        ordinal = ordinal.checked_add(1).ok_or_else(shortage)?;
    }
    if offset != bytes.len() {
        return Err(invalid());
    }
    let digest = structural_digest(
        DigestPurpose::OutcomeObject,
        n64(bytes.len())?,
        &[bytes],
        g,
        c,
    )?;
    Ok(OutcomeSnapshot {
        identity,
        bytes,
        store,
        position,
        coverage,
        highwater,
        fences,
        outcomes,
        allocations,
        digest,
    })
}

/// First qualified local candidate accepts no fences without independent
/// closed-window proof. The complete terminal and reservation inventory is
/// independently compared to actual checked WAL by prepare_checkpoint.
pub struct OutcomeDraft<'r, 'b> {
    pub identity: ObjectPair,
    pub store: [u8; 16],
    pub position: u64,
    pub coverage: WalCoordinate,
    pub highwater: u128,
    pub outcomes: &'r [OutcomeEntry<'b>],
    pub allocations: &'r [AllocationEntry<'b>],
}
fn put_coord<'a>(
    w: &mut crate::ByteWriter<'a>,
    x: WalCoordinate,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<()> {
    crate::metadata::put_pair(w, x.pair, g, c)?;
    w.u64(x.ordinal, g, c)
}
fn terminal_len(x: &OutcomeEntry<'_>) -> Result<u64> {
    let fixed = match x.disposition {
        Terminal::Committed(_) => 137,
        Terminal::Aborted(_) => 130,
    };
    crate::add_len(
        crate::add_len(fixed, n64(x.kind.len())?)?,
        n64(x.key.len())?,
    )
}
pub fn encode_outcome<'a>(
    d: OutcomeDraft<'_, '_>,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    use crate::{add_len, output_allowed, ByteWriter};
    use samueldb_storage_api::{encode_f1_frame, encode_f1_header};
    let outcome_count = u32::try_from(d.outcomes.len()).map_err(|_| invalid())?;
    let allocation_count = n64(d.allocations.len())?;
    if d.highwater.checked_sub(1) != Some(u128::from(allocation_count)) {
        return Err(invalid());
    }
    // Two passes: exact total measured before allocation, no partial result.
    let mut total = 172_u64;
    for x in d.outcomes {
        crate::step(g, c, 1)?;
        let n = terminal_len(x)?;
        u32::try_from(n).map_err(|_| invalid())?;
        total = add_len(total, add_len(n, 20)?)?;
    }
    for x in d.allocations {
        crate::step(g, c, 1)?;
        let n = add_len(n64(x.body.len())?, 32)?;
        u32::try_from(n).map_err(|_| invalid())?;
        total = add_len(total, add_len(n, 20)?)?;
    }
    output_allowed(total, g)?;
    let mut output = ByteWriter::new(total, g)?;
    let header = encode_f1_header(
        F1Header {
            kind: FileKind::Outcome,
            writer: d.identity.writer,
            object: d.identity.object,
        },
        g,
        c,
    )?;
    output.write(&header, g, c)?;
    let mut root = ByteWriter::new(88, g)?;
    root.write(&d.store, g, c)?;
    root.u64(d.position, g, c)?;
    put_coord(&mut root, d.coverage, g, c)?;
    root.u32(outcome_count, g, c)?;
    root.u32(0, g, c)?;
    root.write(&d.highwater.to_be_bytes(), g, c)?;
    root.u64(allocation_count, g, c)?;
    let root = root.finish()?;
    let frame = encode_f1_frame(FileKind::Outcome, 6, 0, root.as_slice(), g, c)?;
    output.write(frame.as_slice(), g, c)?;
    root.release_checked()?;
    frame.release_checked()?;
    let mut ordinal = 1_u64;
    for x in d.outcomes {
        x.operation(g, c)?;
        let mut payload = ByteWriter::new(terminal_len(x)?, g)?;
        payload.write(&x.tenant, g, c)?;
        payload.lp(x.kind, g, c)?;
        payload.write(&x.client, g, c)?;
        payload.lp(x.key, g, c)?;
        payload.u64(x.epoch, g, c)?;
        payload.write(&x.digest, g, c)?;
        payload.write(&x.tx, g, c)?;
        match x.disposition {
            Terminal::Committed(position) => {
                payload.write(&[1], g, c)?;
                payload.u64(position, g, c)?;
            }
            Terminal::Aborted(reason) => payload.write(&[2, reason], g, c)?,
        }
        put_coord(&mut payload, x.origin, g, c)?;
        let payload = payload.finish()?;
        let frame = encode_f1_frame(FileKind::Outcome, 4, ordinal, payload.as_slice(), g, c)?;
        output.write(frame.as_slice(), g, c)?;
        payload.release_checked()?;
        frame.release_checked()?;
        ordinal = ordinal.checked_add(1).ok_or_else(shortage)?;
    }
    for x in d.allocations {
        let reservation = samueldb_wal::parse_reservation_body(x.body, g, c)?;
        if reservation != x.reservation || u128::from_be_bytes(reservation.object) != x.object {
            return Err(invalid());
        }
        let mut payload = ByteWriter::new(add_len(n64(x.body.len())?, 32)?, g)?;
        payload.write(x.body, g, c)?;
        put_coord(&mut payload, x.origin, g, c)?;
        let payload = payload.finish()?;
        let frame = encode_f1_frame(FileKind::Outcome, 7, ordinal, payload.as_slice(), g, c)?;
        output.write(frame.as_slice(), g, c)?;
        payload.release_checked()?;
        frame.release_checked()?;
        ordinal = ordinal.checked_add(1).ok_or_else(shortage)?;
    }
    let complete = output.finish()?;
    let verified = parse_outcome(complete.as_slice(), g, c)?;
    verified.release_checked()?;
    Ok(complete)
}
