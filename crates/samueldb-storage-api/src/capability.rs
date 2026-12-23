//! Explicit storage operation selection against an already qualified volatile
//! local provider. This inert selection cannot qualify an instance.
#[cfg(feature = "g1-v")]
use crate::error::{denied, unsupported, Result};
#[cfg(feature = "g1-v")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageCapability {
    VolatileRead,
    VolatileWrite,
    Durable,
    Protected,
    Remote,
}
#[cfg(feature = "g1-v")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VolatileCapabilities {
    read: bool,
    write: bool,
}
#[cfg(feature = "g1-v")]
impl VolatileCapabilities {
    pub fn intersect(
        scope_admitted: bool,
        required: &[StorageCapability],
        optional: &[StorageCapability],
    ) -> Result<Self> {
        if !scope_admitted {
            return Err(denied());
        }
        let mut s = Self {
            read: false,
            write: false,
        };
        for c in required {
            match c {
                StorageCapability::VolatileRead => s.read = true,
                StorageCapability::VolatileWrite => s.write = true,
                _ => return Err(unsupported()),
            }
        }
        for c in optional {
            match c {
                StorageCapability::VolatileRead => s.read = true,
                StorageCapability::VolatileWrite => s.write = true,
                _ => {}
            }
        }
        Ok(s)
    }
    pub fn supports(self, c: StorageCapability) -> bool {
        match c {
            StorageCapability::VolatileRead => self.read,
            StorageCapability::VolatileWrite => self.write,
            _ => false,
        }
    }
}
#[cfg(feature = "g1-v")]
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn required_refuses_no_fallback() {
        let q = VolatileCapabilities::intersect(
            true,
            &[StorageCapability::VolatileRead],
            &[StorageCapability::Durable],
        )
        .unwrap();
        assert!(q.supports(StorageCapability::VolatileRead));
        assert!(!q.supports(StorageCapability::Durable));
        assert_eq!(
            VolatileCapabilities::intersect(false, &[StorageCapability::Durable], &[])
                .unwrap_err()
                .code(),
            crate::ErrorCode::Denied
        );
        assert_eq!(
            VolatileCapabilities::intersect(true, &[StorageCapability::Durable], &[])
                .unwrap_err()
                .code(),
            crate::ErrorCode::Unsupported
        );
    }
}

/// Exact inert comparison tuple for the selected synthetic native provider.
/// No value of this type is a host qualification or live fence.
#[cfg(feature = "d1c-id1")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MediaTuple {
    pub store: [u8; 16],
    pub incarnation: u64,
    pub provider: [u8; 32],
    pub generation: u64,
    pub fence: u64,
    pub namespace: u64,
}
#[cfg(feature = "d1c-id1")]
impl MediaTuple {
    pub fn valid(self) -> bool {
        self.store != [0; 16]
            && self.incarnation != 0
            && self.provider != [0; 32]
            && self.generation != 0
            && self.fence != 0
            && self.namespace != 0
    }
}
/// Independent evidence coordinates, supplied by the already selected owner.
/// Missing or differently scoped observations cannot be replaced by a mask.
#[cfg(feature = "d1c-id1")]
pub struct MediaFacts {
    pub file: Option<MediaTuple>,
    pub parent: Option<MediaTuple>,
    pub writer: Option<MediaTuple>,
    pub replacement: Option<MediaTuple>,
}
#[cfg(feature = "d1c-id1")]
pub struct MediaReview {
    expected: MediaTuple,
}
#[cfg(feature = "d1c-id1")]
impl MediaReview {
    /// Inert correspondence check; not actual physical/media certification.
    pub fn compare(expected: MediaTuple, facts: MediaFacts) -> crate::Result<Self> {
        if !expected.valid()
            || [facts.file, facts.parent, facts.writer, facts.replacement]
                .into_iter()
                .any(|fact| fact != Some(expected))
        {
            return Err(crate::error::denied());
        }
        Ok(Self { expected })
    }
    pub fn tuple(&self) -> MediaTuple {
        self.expected
    }
}

#[cfg(all(test, feature = "d1c-id1"))]
mod media_review_tests {
    use super::*;
    #[test]
    fn every_independent_coordinate_required() {
        let m = MediaTuple {
            store: [1; 16],
            incarnation: 1,
            provider: [2; 32],
            generation: 1,
            fence: 1,
            namespace: 1,
        };
        let facts = || MediaFacts {
            file: Some(m),
            parent: Some(m),
            writer: Some(m),
            replacement: Some(m),
        };
        assert!(MediaReview::compare(m, facts()).is_ok());
        for n in [
            MediaTuple {
                store: [3; 16],
                ..m
            },
            MediaTuple {
                incarnation: 2,
                ..m
            },
            MediaTuple {
                provider: [4; 32],
                ..m
            },
            MediaTuple { generation: 2, ..m },
            MediaTuple { fence: 2, ..m },
            MediaTuple { namespace: 2, ..m },
        ] {
            assert!(MediaReview::compare(
                m,
                MediaFacts {
                    file: Some(n),
                    ..facts()
                }
            )
            .is_err());
            assert!(MediaReview::compare(
                m,
                MediaFacts {
                    parent: Some(n),
                    ..facts()
                }
            )
            .is_err());
            assert!(MediaReview::compare(
                m,
                MediaFacts {
                    writer: Some(n),
                    ..facts()
                }
            )
            .is_err());
            assert!(MediaReview::compare(
                m,
                MediaFacts {
                    replacement: Some(n),
                    ..facts()
                }
            )
            .is_err());
        }
        assert!(MediaReview::compare(
            m,
            MediaFacts {
                writer: None,
                ..facts()
            }
        )
        .is_err());
    }
}
