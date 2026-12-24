//! Structurally admitted inert transfer inventory; no archive codec/hash/transfer.
use crate::{error, invalid, shortage, ErrorCode, Result, Work};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArchiveRole {
    CompanionData,
    CompanionMetadata,
    Unsupported,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArchiveEntry {
    pub identity: u64,
    pub role: ArchiveRole,
    pub length: u64,
    pub digest: [u8; 32],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArchiveContext {
    pub source: u64,
    pub cut: u64,
    pub schema: u64,
    pub scope: u64,
    pub approved_profile: bool,
    pub complete: bool,
}
pub struct TransferInput<'a> {
    pub observed: ArchiveContext,
    pub expected_entries: &'a [ArchiveEntry],
    pub observed_entries: &'a [ArchiveEntry],
    pub destination_scope: u64,
    pub authorized_destination_scope: Option<u64>,
}
pub struct TransferPlan<'o> {
    entries: &'o mut [ArchiveEntry],
    origin: ArchiveContext,
    destination: u64,
}
impl TransferPlan<'_> {
    pub fn entries(&self) -> &[ArchiveEntry] {
        self.entries
    }
    pub fn origin(&self) -> ArchiveContext {
        self.origin
    }
    pub fn destination_scope(&self) -> u64 {
        self.destination
    }
}
pub fn plan_transfer<'o>(
    input: TransferInput<'_>,
    expected: ArchiveContext,
    buffer: &'o mut [ArchiveEntry],
    w: &mut Work<'_>,
) -> Result<TransferPlan<'o>> {
    w.step()?;
    if !expected.approved_profile || !input.observed.approved_profile {
        return Err(error(ErrorCode::Unsupported));
    }
    if input.authorized_destination_scope != Some(input.destination_scope)
        || input.destination_scope == 0
        || input.destination_scope == expected.scope
    {
        return Err(error(ErrorCode::Denied));
    }
    if input.observed != expected
        || !expected.complete
        || expected.source == 0
        || expected.schema == 0
        || expected.scope == 0
        || input.expected_entries.len() != input.observed_entries.len()
    {
        return Err(error(ErrorCode::Unavailable));
    }
    let out = buffer
        .get_mut(..input.expected_entries.len())
        .ok_or_else(shortage)?;
    let result = (|| {
        let mut prior = 0;
        for (i, (original, observed)) in input
            .expected_entries
            .iter()
            .zip(input.observed_entries)
            .enumerate()
        {
            w.step()?;
            if original.identity == 0 || original.identity <= prior {
                return Err(invalid());
            }
            prior = original.identity;
            if matches!(original.role, ArchiveRole::Unsupported) {
                return Err(error(ErrorCode::Unsupported));
            }
            if original != observed {
                return Err(error(ErrorCode::Unavailable));
            }
            *out.get_mut(i).ok_or_else(invalid)? = *original;
        }
        w.step()?;
        Ok(())
    })();
    if let Err(e) = result {
        out.fill(ArchiveEntry {
            identity: 0,
            role: ArchiveRole::Unsupported,
            length: 0,
            digest: [0; 32],
        });
        return Err(e);
    }
    Ok(TransferPlan {
        entries: out,
        origin: expected,
        destination: input.destination_scope,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::AtomicBool;
    #[test]
    fn exact_structural_plan_and_changed_member() {
        let context = ArchiveContext {
            source: 1,
            cut: 3,
            schema: 2,
            scope: 1,
            approved_profile: true,
            complete: true,
        };
        let entries = [
            ArchiveEntry {
                identity: 1,
                role: ArchiveRole::CompanionMetadata,
                length: 10,
                digest: [1; 32],
            },
            ArchiveEntry {
                identity: 2,
                role: ArchiveRole::CompanionData,
                length: 8,
                digest: [2; 32],
            },
        ];
        let c = AtomicBool::new(false);
        let mut w = Work::new(100, &c);
        let mut out = [entries[0]; 2];
        let input = |observed_entries| TransferInput {
            observed: context,
            expected_entries: &entries,
            observed_entries,
            destination_scope: 2,
            authorized_destination_scope: Some(2),
        };
        let plan = plan_transfer(input(&entries), context, &mut out, &mut w).unwrap();
        assert_eq!(plan.entries(), entries);
        assert_eq!(plan.destination_scope(), 2);
        let mut bad = entries;
        bad[1].digest[0] ^= 1;
        assert!(plan_transfer(input(&bad), context, &mut out, &mut w).is_err());
        assert!(out.iter().all(|x| x.identity == 0));
    }
}
