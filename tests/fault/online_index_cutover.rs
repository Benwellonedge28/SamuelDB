//! Independent W4/W5/W6 fixture truth and actual immutable index stage comparison.
//! Not a live P071 publication, delta capture or pin qualification.
use super::*;
use samueldb_core::capability::{negotiate, Capability, CapabilityRequest};
use samueldb_encoding::{admit, BoundG1vEncoder, CodecRequest, Direction, ScopeStatus};
use samueldb_index_api::{Descriptor, Domain, FixtureRow, RowId, Scope};
use samueldb_platform::{HostDescriptor, HostIdentity, VolatileHost};
use samueldb_registry::{
    Descriptor as RegistryDescriptor, LocalScope, Registry, ReviewedStaticRecord, SemanticEvidence,
};
use samueldb_resource::{Dimension, Estimate, Quantities, RequestGrant, ResourceLedger};
use samueldb_types::{CheckedText, DeclaredType, TypeContext, TypeDescriptor, TypeRole, Value};
use std::sync::atomic::AtomicBool;
const R1: RowId = [1; 16];
const R2: RowId = [2; 16];
const R3: RowId = [3; 16];
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Truth {
    row: RowId,
    key: &'static str,
    version: u64,
}
const BASE: [Option<Truth>; 3] = [
    Some(Truth {
        row: R1,
        key: "b",
        version: 1,
    }),
    Some(Truth {
        row: R2,
        key: "b",
        version: 1,
    }),
    Some(Truth {
        row: R3,
        key: "c",
        version: 1,
    }),
];
const NEW: [Option<Truth>; 3] = [
    Some(Truth {
        row: R1,
        key: "d",
        version: 2,
    }),
    None,
    Some(Truth {
        row: R3,
        key: "c",
        version: 2,
    }),
];
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Terminal {
    cut: u64,
    changes: [Option<(Truth, Option<Truth>)>; 3],
}
const W5: Terminal = Terminal {
    cut: 5,
    changes: [
        Some((BASE[0].unwrap(), NEW[0])),
        Some((BASE[1].unwrap(), NEW[1])),
        Some((BASE[2].unwrap(), NEW[2])),
    ],
};
const W6: Terminal = Terminal {
    cut: 6,
    changes: [None; 3],
};
struct Oracle {
    rows: [Option<Truth>; 3],
    seen: [Option<Terminal>; 2],
    cut: u64,
}
impl Oracle {
    fn new() -> Self {
        Self {
            rows: BASE,
            seen: [None; 2],
            cut: 4,
        }
    }
    fn apply(&mut self, t: Terminal) -> bool {
        if !(5..=6).contains(&t.cut) {
            return false;
        }
        let i = usize::try_from(t.cut - 5).unwrap();
        if let Some(prior) = self.seen[i] {
            return prior == t;
        }
        if t.cut != self.cut + 1 || t != [W5, W6][i] {
            return false;
        }
        let mut next = self.rows;
        for (slot, change) in next.iter_mut().zip(t.changes) {
            if let Some((before, after)) = change {
                if *slot != Some(before)
                    || after.is_some_and(|x| x.row != before.row || x.version != before.version + 1)
                {
                    return false;
                }
                *slot = after;
            }
        }
        self.rows = next;
        self.seen[i] = Some(t);
        self.cut = t.cut;
        true
    }
    fn closed(&self) -> bool {
        self.cut == 6 && self.seen == [Some(W5), Some(W6)]
    }
}
fn budget() -> Quantities {
    Quantities::ZERO
        .with(Dimension::MemoryBytes, 1000000)
        .with(Dimension::RetainedBytes, 1000000)
        .with(Dimension::WorkUnits, 1000000)
        .with(Dimension::InputBytes, 1000000)
        .with(Dimension::OutputBytes, 1000000)
        .with(Dimension::NestingDepth, 4)
}
fn context() -> TypeContext {
    let q = budget();
    let ledger = ResourceLedger::new(q);
    let mut registry = Registry::new(
        ledger
            .admit(Estimate::known(
                Quantities::ZERO
                    .with(Dimension::MemoryBytes, 4096)
                    .with(Dimension::RetainedBytes, 4096)
                    .with(Dimension::WorkUnits, 10000),
            ))
            .unwrap(),
        1,
    )
    .unwrap();
    let mut owner = registry.bootstrap().unwrap();
    let scope = LocalScope::from_reviewed_label([7; 16]);
    let descriptor = RegistryDescriptor::local_g1v([1; 32], [2; 32]);
    let inert = ();
    let prepared = owner
        .prepare_static(
            &inert,
            descriptor,
            scope,
            ReviewedStaticRecord {
                descriptor,
                scope,
                semantic_evidence: SemanticEvidence {
                    read_semantics: true,
                    write_semantics: true,
                    key_order_semantics: true,
                },
            },
        )
        .unwrap();
    let _binding = owner.bind_approved_static(prepared, 0).unwrap();
    let mut g = ledger
        .admit(Estimate::known(
            Quantities::ZERO.with(Dimension::WorkUnits, 16),
        ))
        .unwrap();
    let caps = negotiate(
        CapabilityRequest::volatile(&[Capability::TypedRead, Capability::ExactKeys], &[]),
        scope,
        &owner.view().unwrap(),
        &mut g,
    )
    .unwrap();
    let ctx = TypeContext::from_effective(caps.effective()).unwrap();
    g.release_checked().unwrap();
    assert_eq!(owner.usage().unwrap().adopted, 0);
    owner.retire(1).unwrap();
    ctx
}
fn desc(cut: u64, generation: u64) -> Descriptor {
    Descriptor {
        domain: Domain::BtreeText,
        scope: Scope {
            source: [1; 16],
            tenant: [2; 16],
            relation: [3; 16],
            policy: [4; 16],
            catalog_epoch: 1,
            descriptor_epoch: 1,
            cut,
            generation,
        },
    }
}
fn value<'a>(s: &str, g: &mut RequestGrant<'a>) -> Value<'a> {
    Value::Text(CheckedText::from_str(s, g).unwrap())
}
fn rows<'a>(t: &[Option<Truth>; 3], g: &mut RequestGrant<'a>) -> Vec<FixtureRow<Value<'a>>> {
    t.iter()
        .flatten()
        .map(|x| FixtureRow {
            id: x.row,
            value: value(x.key, g),
        })
        .collect()
}
#[test]
fn independent_complete_w4_w6_order_and_stale_stage_refusal() {
    let mut truth = Oracle::new();
    assert!(!truth.apply(W6));
    assert!(truth.apply(W5));
    assert!(truth.apply(W5));
    assert!(!truth.closed());
    let mut divergent = W5;
    divergent.changes[0] = None;
    assert!(!truth.apply(divergent));
    assert!(truth.apply(W6));
    assert!(truth.closed());
    assert!(truth.apply(W6));
    assert_eq!(truth.rows, NEW);
    let q = budget();
    let ledger = ResourceLedger::new(q);
    let mut g = ledger.admit(Estimate::known(q)).unwrap();
    let key = TypeDescriptor::bind(context(), DeclaredType::Text, TypeRole::Key).unwrap();
    let hd = HostDescriptor::local_volatile(HostIdentity::new([5; 16], 1, [6; 32]).unwrap());
    let host =
        VolatileHost::qualify(hd, hd, &[samueldb_platform::Capability::VolatileMemory]).unwrap();
    let encoder = BoundG1vEncoder::new(host.memory_provider());
    let admission = admit(
        ScopeStatus::Admitted,
        CodecRequest::G1vScalar,
        Direction::Encode,
    )
    .unwrap();
    let codec = || {
        (
            2,
            Codec {
                encoder: &encoder,
                admission: &admission,
                key,
            },
        )
    };
    let old_rows = rows(&BASE, &mut g);
    let new_rows = rows(&truth.rows, &mut g);
    let old = desc(4, 1);
    let new = desc(6, 2);
    let stop = AtomicBool::new(false);
    let s4 = build(old, old, &[R1, R2, R3], &old_rows, codec(), &mut g, &stop).unwrap();
    let s6 = build(new, new, &[R1, R3], &new_rows, codec(), &mut g, &stop).unwrap();
    let lo = value("b", &mut g);
    let hi = value("e", &mut g);
    let c = value("c", &mut g);
    for (s, d, p, expected_ids) in [
        (
            &s4,
            old,
            Predicate::Range { lo: &lo, hi: &hi },
            &[R1, R2, R3][..],
        ),
        (
            &s6,
            new,
            Predicate::Range { lo: &lo, hi: &hi },
            &[R3, R1][..],
        ),
        (&s4, old, Predicate::Equal(&lo), &[R1, R2][..]),
        (&s6, new, Predicate::Equal(&lo), &[][..]),
        (&s6, new, Predicate::Equal(&c), &[R3][..]),
    ] {
        let result = s.seek(d, p, &mut g, &stop).unwrap();
        assert_eq!(result.descriptor(), d);
        assert_eq!(result.entries(), expected_ids);
        result.release_checked().unwrap();
    }
    assert!(s4.seek(new, Predicate::Equal(&lo), &mut g, &stop).is_err());
    assert!(s6
        .seek(desc(6, 3), Predicate::Equal(&c), &mut g, &stop)
        .is_err());
    assert!(build(new, new, &[R1, R3], &new_rows[..1], codec(), &mut g, &stop).is_err());
    assert!(s6
        .seek(new, Predicate::Equal(&c), &mut g, &AtomicBool::new(true))
        .is_err());
    let r = s4.seek(old, Predicate::Equal(&lo), &mut g, &stop).unwrap();
    assert_eq!(r.entries(), &[R1, R2]);
    r.release_checked().unwrap();
    s6.release_checked().unwrap();
    s4.release_checked().unwrap();
    lo.release_checked().unwrap();
    hi.release_checked().unwrap();
    c.release_checked().unwrap();
    for row in old_rows.into_iter().chain(new_rows) {
        row.value.release_checked().unwrap();
    }
    g.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
}
