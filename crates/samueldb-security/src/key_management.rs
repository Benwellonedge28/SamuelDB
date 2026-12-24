//! Exact original key custody intent/receipt metadata, never provider/key use.
use crate::{KeyRecord, KeyRef, KeyState};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyPurpose {
    Verify,
    Wrap,
    Unwrap,
    Rewrap,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyIntent {
    pub operation: u128,
    pub key: KeyRef,
    pub purpose: KeyPurpose,
    pub object: u128,
    pub context: [u8; 32],
    pub expected_authority: u64,
    pub expected_write_epoch: u64,
}
impl KeyIntent {
    fn valid(self) -> bool {
        self.operation != 0 && self.object != 0 && self.key.valid()
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyLookup {
    Missing,
    Pending(KeyIntent),
    Known {
        intent: KeyIntent,
        receipt_ref: u128,
    },
    Unavailable,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyFact {
    Unknown,
    Use { intent: KeyIntent, eligible: bool },
    Disclosure { intent: KeyIntent, eligible: bool },
}
/// Opaque local preparation proposal, not a real key or custody loan.
/// ```compile_fail
/// use samueldb_security::IntentPlan;
/// let _ = IntentPlan(unreachable!());
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IntentPlan(KeyIntent);
impl IntentPlan {
    pub fn original(&self) -> KeyIntent {
        self.0
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KeyDisposition {
    Conflict,
    Denied,
    Unresolved,
    ResolveOriginal,
    ObservedReceipt(u128),
    PrepareIntent(IntentPlan),
}
pub fn resolve_key_intent(
    intent: KeyIntent,
    lookup: KeyLookup,
    current: Option<KeyRecord>,
    grant: KeyFact,
    disclosure: KeyFact,
) -> KeyDisposition {
    use KeyDisposition::*;
    if !intent.valid() {
        return Denied;
    }
    match lookup {
        KeyLookup::Unavailable => Unresolved,
        KeyLookup::Pending(old) => {
            if old == intent {
                ResolveOriginal
            } else {
                Conflict
            }
        }
        KeyLookup::Known {
            intent: old,
            receipt_ref,
        } => {
            if old != intent {
                return Conflict;
            }
            if receipt_ref == 0 {
                return Unresolved;
            }
            match disclosure {
                KeyFact::Unknown => Unresolved,
                KeyFact::Disclosure {
                    intent: got,
                    eligible: true,
                } if got == intent => ObservedReceipt(receipt_ref),
                _ => Denied,
            }
        }
        KeyLookup::Missing => {
            let Some(record) = current else {
                return Unresolved;
            };
            if record.key != intent.key
                || record.authority_generation != intent.expected_authority
                || record.write_epoch != intent.expected_write_epoch
                || record.quarantine
            {
                return Denied;
            }
            match record.state {
                KeyState::ActiveWrite => {}
                KeyState::ReadOnly if intent.purpose != KeyPurpose::Wrap => {}
                _ => return Denied,
            }
            match grant {
                KeyFact::Unknown => Unresolved,
                KeyFact::Use {
                    intent: got,
                    eligible: true,
                } if got == intent => PrepareIntent(IntentPlan(intent)),
                _ => Denied,
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_resolution_never_renews_use() {
        let key = KeyRef {
            store: 1,
            scope: 2,
            domain: 3,
            provider: 4,
            immutable_key_id: 5,
            version: 1,
        };
        let intent = KeyIntent {
            operation: 6,
            key,
            purpose: KeyPurpose::Wrap,
            object: 7,
            context: [8; 32],
            expected_authority: 9,
            expected_write_epoch: 10,
        };
        let current = KeyRecord {
            key,
            state: KeyState::ActiveWrite,
            authority_generation: 9,
            write_epoch: 10,
            quarantine: false,
        };
        let yes = KeyFact::Use {
            intent,
            eligible: true,
        };
        let disclose = KeyFact::Disclosure {
            intent,
            eligible: true,
        };
        assert_eq!(
            resolve_key_intent(intent, KeyLookup::Pending(intent), None, yes, disclose),
            KeyDisposition::ResolveOriginal
        );
        assert_eq!(
            resolve_key_intent(
                KeyIntent {
                    purpose: KeyPurpose::Verify,
                    ..intent
                },
                KeyLookup::Pending(intent),
                None,
                yes,
                disclose
            ),
            KeyDisposition::Conflict
        );
        assert_eq!(
            resolve_key_intent(
                intent,
                KeyLookup::Known {
                    intent,
                    receipt_ref: 11
                },
                None,
                yes,
                disclose
            ),
            KeyDisposition::ObservedReceipt(11)
        );
        assert_eq!(
            resolve_key_intent(
                intent,
                KeyLookup::Known {
                    intent,
                    receipt_ref: 11
                },
                None,
                yes,
                yes
            ),
            KeyDisposition::Denied
        );
        assert!(
            matches!(resolve_key_intent(intent,KeyLookup::Missing,Some(current),yes,disclose),KeyDisposition::PrepareIntent(p) if p.original()==intent)
        );
        assert_eq!(
            resolve_key_intent(
                intent,
                KeyLookup::Missing,
                Some(KeyRecord {
                    state: KeyState::ReadOnly,
                    ..current
                }),
                yes,
                disclose
            ),
            KeyDisposition::Denied
        );
    }
}
