//! Model-only qualification of caller-owned typed intents and complete results.
//! The coordinator supplies the already-retained coherent root, correct
//! read/write permit, current overlay/pin/cut and actual range-cover proof.
//! This module never accesses a physical provider, mints a live cursor or
//! releases a result independently of Core's final owner gate.
use crate::{
    Entry, Key, ModelDescriptor, ObjectRef, Page, PageTerminal, Range, ReadCut, RowOrValue,
    Visibility,
};
use core::cmp::Ordering;
use samueldb_catalog::CatalogRoot;
use samueldb_core::{
    context::{OperationPermit, PortPhase},
    ChargedBuffer, RequestGrant,
};
use samueldb_error::Result;

pub fn resolve_object<'r, 'p, 'a>(
    root: &'r CatalogRoot<'p, 'a>,
    permit: &OperationPermit<'_, 'a>,
    epoch: u64,
    object: &ObjectRef<'p, 'a>,
    grant: &mut RequestGrant<'a>,
) -> Result<Option<ModelDescriptor<'r, 'p, 'a>>> {
    // Reject foreign request backing or an inert handle from another exact
    // scope before comparing the caller's epoch to catalog metadata.
    match object {
        ObjectRef::ExactName(n) if !n.same_ledger(grant) => return Err(crate::denied()),
        ObjectRef::Handle(h) => h.check_scope(permit.identity(), epoch)?,
        _ => (),
    }
    root.validate_lookup(permit, epoch, grant)?;
    let writer = match permit.phase() {
        PortPhase::Read => false,
        PortPhase::Write => true,
        _ => return Err(crate::denied()),
    };
    let view = match object {
        ObjectRef::ExactName(n) => {
            let name = n.as_str(grant)?;
            if writer {
                root.lookup_name_for_writer(permit, epoch, name, grant)?
            } else {
                root.lookup_name(permit, epoch, name, grant)?
            }
        }
        ObjectRef::Handle(h) => {
            let found = if writer {
                root.lookup_id_for_writer(permit, epoch, h.id(), grant)?
            } else {
                root.lookup_id(permit, epoch, h.id(), grant)?
            };
            Some(found.ok_or_else(crate::denied)?)
        }
    };
    let Some(view) = view else { return Ok(None) };
    let desc = ModelDescriptor::project(view, grant, writer)?;
    if let ObjectRef::Handle(h) = object {
        h.check_descriptor(desc.view(), desc.kind())?;
    }
    Ok(Some(desc))
}

/// Project an existing owner Catalog view after the coordinator authorized
/// its exact observed reference. This inert model projection neither grants
/// object use nor starts a scan. It owns no Catalog lookup.
pub fn project_read_reference<'r, 'p, 'a>(
    view: samueldb_catalog::DescriptorView<'r, 'p, 'a>,
    grant: &mut RequestGrant<'a>,
) -> Result<ModelDescriptor<'r, 'p, 'a>> {
    ModelDescriptor::project(view, grant, false)
}

/// Caller must independently establish complete point lookup and visibility
/// from the original exact owner read attempt. This check only qualifies the
/// typed candidate result, not absence, MVCC coverage or publication.
pub fn validate_found<'p, 'a>(
    desc: &ModelDescriptor<'_, 'p, 'a>,
    request_key: &Key<'a>,
    key: Key<'a>,
    value: RowOrValue<'p, 'a>,
    visibility: Visibility,
    cut: ReadCut,
    g: &mut RequestGrant<'a>,
) -> Result<Entry<'p, 'a>> {
    desc.validate_cut(cut)?;
    cut.validate(visibility)?;
    desc.validate_key(request_key, g)?;
    desc.validate_value(&key, &value, g)?;
    if crate::compare_keys(desc.key_descriptor()?, request_key, &key, g)? != Ordering::Equal {
        return Err(crate::invalid());
    }
    Ok(Entry {
        key,
        row_or_value: value,
        visibility,
    })
}

/// The coordinator must supply real coverage from the exact retained scan
/// attempt. This enum is only its inert report; it cannot make a partial
/// provider result complete. More must also show a distinct next eligible key.
pub enum PageCoverage<'k, 'a, C> {
    Exhausted,
    More {
        continuation: C,
        next_key: &'k Key<'a>,
    },
}

/// One private ascending typed page. Reserve its complete effective capacity
/// before traversal. Never reorder provider output or infer completion from
/// vector length. Error destroys only the candidate page and its charges.
pub struct PageBuilder<'d, 'r, 'p, 'a> {
    descriptor: &'d ModelDescriptor<'r, 'p, 'a>,
    range: &'d Range<'a>,
    cut: ReadCut,
    limit: u64,
    entries: ChargedBuffer<'a, Vec<Entry<'p, 'a>>>,
}
impl<'d, 'r, 'p, 'a> PageBuilder<'d, 'r, 'p, 'a> {
    pub fn new(
        descriptor: &'d ModelDescriptor<'r, 'p, 'a>,
        range: &'d Range<'a>,
        cut: ReadCut,
        requested: u64,
        policy_capacity: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        descriptor.validate_cut(cut)?;
        if requested == 0 {
            return Err(crate::invalid());
        }
        range.validate(descriptor.key_descriptor()?, g)?;
        let limit = requested.min(policy_capacity);
        if limit == 0 {
            return Err(crate::exhausted());
        }
        let entries = g.try_retained_rows::<Entry<'p, 'a>>(limit)?;
        Ok(Self {
            descriptor,
            range,
            cut,
            limit,
            entries,
        })
    }
    pub const fn effective_capacity(&self) -> u64 {
        self.limit
    }
    pub fn len(&self) -> usize {
        self.entries.as_slice().len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn within(&self, key: &Key<'a>, g: &mut RequestGrant<'a>) -> Result<()> {
        self.descriptor.validate_key(key, g)?;
        let desc = self.descriptor.key_descriptor()?;
        if crate::compare_keys(desc, self.range.lower(), key, g)? == Ordering::Greater
            || crate::compare_keys(desc, key, self.range.upper(), g)? != Ordering::Less
        {
            return Err(crate::invalid());
        }
        if let Some(last) = self.entries.as_slice().last() {
            if crate::compare_keys(desc, last.key(), key, g)? != Ordering::Less {
                return Err(crate::invalid());
            }
        }
        Ok(())
    }
    /// Consumes and returns the builder on success, so any invalid candidate
    /// cannot subsequently be turned into a complete partial page.
    pub fn push(
        mut self,
        key: Key<'a>,
        value: RowOrValue<'p, 'a>,
        visibility: Visibility,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        let len = u64::try_from(self.len()).map_err(|_| crate::exhausted())?;
        if len >= self.limit {
            return Err(crate::exhausted());
        }
        if !self.entries.same_ledger(g) {
            return Err(crate::denied());
        }
        self.cut.validate(visibility)?;
        self.within(&key, g)?;
        self.descriptor.validate_value(&key, &value, g)?;
        self.entries
            .try_push_owned(Entry {
                key,
                row_or_value: value,
                visibility,
            })
            .map_err(|_| crate::exhausted())?;
        Ok(self)
    }
    pub fn finish<C>(
        self,
        coverage: PageCoverage<'_, 'a, C>,
        g: &mut RequestGrant<'a>,
    ) -> Result<Page<'p, 'a, C>> {
        if !self.entries.same_ledger(g) {
            return Err(crate::denied());
        }
        let terminal = match coverage {
            PageCoverage::Exhausted => PageTerminal::Complete,
            PageCoverage::More {
                continuation,
                next_key,
            } => {
                if !self.descriptor.admits_data() {
                    return Err(crate::denied());
                }
                if u64::try_from(self.len()).map_err(|_| crate::exhausted())? != self.limit {
                    return Err(crate::invalid());
                }
                self.within(next_key, g)?;
                PageTerminal::More(continuation)
            }
        };
        Ok(Page {
            entries: self.entries,
            terminal,
        })
    }
}
