//! Private synthetic evidence fixture. No authority to place, classify or erase.
use crate::*;
#[test]
fn restrictive_inheritance_and_unknown_copy_closure() {
    let b = Basis {
        scope: 1,
        cut: 2,
        revision: 3,
    };
    let f = |value| Fact { basis: b, value };
    let mut work = 3;
    let facts = [
        f(Known::Present(Label::Public)),
        f(Known::Present(Label::Restricted)),
        f(Known::Unknown),
    ];
    assert_eq!(
        reduce(b, EvidenceRequest::Classification(&facts), &mut work),
        Ok(EvidenceResult::Classification(EffectiveLabel {
            label: Some(Label::Restricted),
            complete: false
        }))
    );
    let copies = [
        Fact {
            basis: b,
            value: CopyState::Removed,
        },
        Fact {
            basis: b,
            value: CopyState::Unknown,
        },
    ];
    let mut work = 4;
    assert_eq!(
        reduce(
            b,
            EvidenceRequest::Retention(RetentionInput {
                copies: &copies,
                complete: true,
                hold: Fact {
                    basis: b,
                    value: Known::Present(false)
                },
                pin: Fact {
                    basis: b,
                    value: Known::Present(false)
                }
            }),
            &mut work
        ),
        Ok(EvidenceResult::Retention(RetentionResult::Unresolved))
    );
}
