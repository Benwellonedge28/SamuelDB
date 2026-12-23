//! Complete independent role and original regular namespace matching before object hashing.
use super::super::{
    manifest::{member, Cursor, Manifest},
    member::{name_match, verify},
    pay, width, AtomicBool, Audit, Expected, RequestGrant, Slot, Status,
};
pub(super) fn namespace(
    slots: &[Slot<'_>],
    complete: bool,
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Audit<usize> {
    if !complete {
        return Err(Status::Indeterminate);
    }
    let mut manifest = None;
    for (i, s) in slots.iter().enumerate() {
        pay(g, c, 1)?;
        if s.payload.is_none() {
            return Err(Status::Invalid);
        }
        let name = s.name.as_slice();
        pay(g, c, width(name.len())?)?;
        if name == b"manifest.cv1" && manifest.replace(i).is_some() {
            return Err(Status::Invalid);
        }
        for p in &slots[..i] {
            pay(
                g,
                c,
                width(name.len())?
                    .checked_add(width(p.name.as_slice().len())?)
                    .ok_or(Status::Indeterminate)?,
            )?;
            if name == p.name.as_slice() {
                return Err(Status::Invalid);
            }
        }
    }
    manifest.ok_or(Status::Invalid)
}
pub(super) fn coverage(
    m: Manifest<'_>,
    expected: &Expected<'_>,
    slots: &[Slot<'_>],
    g: &mut RequestGrant<'_>,
    c: &AtomicBool,
) -> Audit<()> {
    pay(g, c, 1)?;
    if (m.scope, m.schema, m.origin, m.cut)
        != (
            expected.scope,
            expected.schema,
            expected.origin,
            expected.cut,
        )
        || m.count != width(expected.roles.len())?
    {
        return Err(Status::Refused);
    }
    let mut previous = None;
    let mut cursor = Cursor::new(m.members);
    for &role in expected.roles {
        pay(g, c, 1)?;
        if previous.is_some_and(|p| p >= role) {
            return Err(Status::Refused);
        }
        previous = Some(role);
        let item = member(cursor.next(g, c)?, g, c)?;
        if item.ordinal != role {
            return Err(Status::Refused);
        }
    }
    if !cursor.done() {
        return Err(Status::Refused);
    }
    if width(slots.len())?.checked_sub(1) != Some(m.count) {
        return Err(Status::Invalid);
    }
    let mut cursor = Cursor::new(m.members);
    while !cursor.done() {
        let item = member(cursor.next(g, c)?, g, c)?;
        let mut count = 0u64;
        for s in slots {
            if name_match(s.name.as_slice(), item, g, c)? {
                count = count.checked_add(1).ok_or(Status::Indeterminate)?;
            }
        }
        if count != 1 {
            return Err(Status::Invalid);
        }
    }
    let mut cursor = Cursor::new(m.members);
    while !cursor.done() {
        let item = member(cursor.next(g, c)?, g, c)?;
        let mut object = None;
        for s in slots {
            if name_match(s.name.as_slice(), item, g, c)? {
                object = s.payload.as_ref().map(|p| p.as_slice());
                break;
            }
        }
        verify(object.ok_or(Status::Invalid)?, item, g, c)?;
    }
    Ok(())
}
