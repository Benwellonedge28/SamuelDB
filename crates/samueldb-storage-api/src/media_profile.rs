//! Physical content and namespace observations are separate, synthetic
//! comparison inputs. This module never opens a filesystem or issues a receipt.
use crate::{MediaTuple, ObjectExtent, Result};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BarrierFact {
    pub media: MediaTuple,
    pub extent: ObjectExtent,
    pub sequence: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NamespaceFact {
    pub media: MediaTuple,
    pub object: [u8; 16],
    pub same_parent: bool,
    pub slot_published: bool,
    pub parent_barrier: bool,
    pub sequence: u64,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reachability {
    Existing {
        media: MediaTuple,
        object: [u8; 16],
        sequence: u64,
    },
    Changed(NamespaceFact),
}
impl Reachability {
    /// A namespace change needs a separate fresh parent barrier and publication
    /// before the original writer can use the new active name.
    pub fn check(self, media: MediaTuple, object: [u8; 16], sequence: u64) -> Result<()> {
        let ok = match self {
            Self::Existing {
                media: m,
                object: o,
                sequence: s,
            } => m == media && o == object && s != 0 && s <= sequence,
            Self::Changed(n) => {
                n.media == media
                    && n.object == object
                    && n.same_parent
                    && n.slot_published
                    && n.parent_barrier
                    && n.sequence != 0
                    && n.sequence <= sequence
            }
        };
        if !ok {
            return Err(crate::error::denied());
        }
        Ok(())
    }
}
impl BarrierFact {
    pub fn check(self, media: MediaTuple, extent: ObjectExtent, sequence: u64) -> Result<()> {
        if self.media != media || self.extent != extent || self.sequence != sequence {
            return Err(crate::error::denied());
        }
        Ok(())
    }
}
/// Read-only borrowed reopened materialization comparison port. A public trait
/// implementation is not a qualified provider, proof of current native media,
/// trusted publication, write authority, or a receipt. Actual provider owns
/// the retained handles and recheck; consumers independently parse and bind
/// exact returned bytes to their original candidate and retain this borrow.
pub trait ReopenedMaterialization {
    fn media(&self) -> MediaTuple;
    fn selected_manifest(&self) -> &[u8];
    /// Original retained Store.meta bytes, if this observation owner exposes them.
    /// Absence is not proof of an empty or valid bootstrap; never synthesize.
    fn store_meta_bytes(&self) -> Option<&[u8]> {
        None
    }
    /// Original retained selected CURRENT parity slot bytes, not a reconstructed descriptor.
    fn current_descriptor_bytes(&self) -> Option<&[u8]> {
        None
    }
    /// Members in exact selected manifest descriptor order, including
    /// outcome and sealed WAL objects, excluding manifest and active WAL.
    fn required_count(&self) -> usize;
    fn required_bytes(&self, index: usize) -> Option<&[u8]>;
    fn active_bytes(&self) -> &[u8];
    /// Concrete owner compares live fence, exact file identities, names,
    /// selected parity slots, and all retained bytes. Errors or missing
    /// provider verification must fail closed in the consumer.
    fn recheck(&self, grant: &mut samueldb_resource::RequestGrant<'_>) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn m() -> MediaTuple {
        MediaTuple {
            store: [1; 16],
            incarnation: 1,
            provider: [2; 32],
            generation: 1,
            fence: 3,
            namespace: 4,
        }
    }
    #[test]
    fn independent_parent_proof_required() {
        let t = m();
        let object = [7; 16];
        let extent = ObjectExtent::checked(object, 64, 64).unwrap();
        let file = BarrierFact {
            media: t,
            extent,
            sequence: 9,
        };
        assert!(file.check(t, extent, 9).is_ok());
        assert!(Reachability::Existing {
            media: t,
            object,
            sequence: 8
        }
        .check(t, object, 9)
        .is_ok());
        let missing = NamespaceFact {
            media: t,
            object,
            same_parent: true,
            slot_published: true,
            parent_barrier: false,
            sequence: 8,
        };
        assert!(Reachability::Changed(missing).check(t, object, 9).is_err());
        let good = NamespaceFact {
            parent_barrier: true,
            ..missing
        };
        assert!(Reachability::Changed(good).check(t, object, 9).is_ok());
        assert!(Reachability::Changed(good)
            .check(MediaTuple { namespace: 5, ..t }, object, 9)
            .is_err());
        assert!(file
            .check(t, ObjectExtent::checked(object, 64, 16).unwrap(), 9)
            .is_err());
    }
}
