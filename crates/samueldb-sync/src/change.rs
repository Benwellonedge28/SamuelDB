//! Immutable original historical operation and complete contiguous group evidence.
use crate::{invalid, step};
use core::sync::atomic::AtomicBool;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope {
    pub tenant: [u8; 16],
    pub device: [u8; 16],
    pub incarnation: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Semantic {
    General,
    NonfinancialGrowOnly,
    Financial,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Operation {
    pub scope: Scope,
    pub sequence: u64,
    pub key: [u8; 16],
    pub request: [u8; 32],
    pub historical_schema: [u8; 32],
    pub base: u64,
    pub semantic: Semantic,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupKey {
    pub scope: Scope,
    pub id: [u8; 16],
    pub sealed: [u8; 32],
}
pub struct Group<'a> {
    pub(crate) key: GroupKey,
    pub(crate) members: &'a [Operation],
}
impl<'a> Group<'a> {
    pub fn checked(
        key: GroupKey,
        members: &'a [Operation],
        g: &mut RequestGrant<'_>,
        s: &AtomicBool,
    ) -> Result<Self> {
        step(g, s)?;
        if members.is_empty() {
            return Err(invalid());
        }
        let mut previous: Option<u64> = None;
        for (i, m) in members.iter().enumerate() {
            step(g, s)?;
            if m.scope != key.scope
                || previous.is_some_and(|p| p.checked_add(1) != Some(m.sequence))
            {
                return Err(invalid());
            }
            for prior in &members[..i] {
                step(g, s)?;
                if prior.key == m.key {
                    return Err(invalid());
                }
            }
            previous = Some(m.sequence);
        }
        step(g, s)?;
        Ok(Self { key, members })
    }
    pub fn key(&self) -> GroupKey {
        self.key
    }
    pub fn first(&self) -> u64 {
        self.members[0].sequence
    }
    pub fn last(&self) -> u64 {
        self.members[self.members.len() - 1].sequence
    }
}
