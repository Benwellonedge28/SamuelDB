//! Whole frozen synthetic row selection, no live negotiation or Chosen.
use crate::{
    error::{invalid, unsupported},
    Version,
};
use core::cmp::Ordering;
use samueldb_error::Result;
use samueldb_resource::RequestGrant;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct FeatureKey(pub u32);
#[derive(Clone, Copy)]
pub struct Offer<'a> {
    pub lo: Version,
    pub hi: Version,
    pub max_payload: u32,
    pub required: &'a [FeatureKey],
    pub optional: &'a [FeatureKey],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bundle<'a> {
    pub version: Version,
    pub features: &'a [FeatureKey],
    pub max_payload: u32,
}
/// Whole selected inert row, borrowing its immutable registry.
/// ```compile_fail
/// fn fake<'a>(row: &'a samueldb_protocol::Bundle<'a>) {
///     let _ = samueldb_protocol::Selection { index: 0, row, cap: 0 };
/// }
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Selection<'a> {
    index: usize,
    row: &'a Bundle<'a>,
    cap: u32,
}
impl<'a> Selection<'a> {
    pub fn index(self) -> usize {
        self.index
    }
    pub fn version(self) -> Version {
        self.row.version
    }
    pub fn features(self) -> &'a [FeatureKey] {
        self.row.features
    }
    pub fn payload_cap(self) -> u32 {
        self.cap
    }
}
fn strict(xs: &[FeatureKey], g: &mut RequestGrant<'_>) -> Result<()> {
    for i in 1..xs.len() {
        g.consume_work(1)?;
        if xs[i - 1] >= xs[i] {
            return Err(invalid());
        }
    }
    Ok(())
}
fn validate_offer(o: &Offer<'_>, g: &mut RequestGrant<'_>) -> Result<(usize, usize)> {
    g.consume_work(1)?; // row observation
    g.consume_work(1)?;
    if o.lo > o.hi {
        return Err(invalid());
    }
    g.consume_work(1)?;
    let nr = o.required.len();
    g.consume_work(1)?;
    let no = o.optional.len();
    strict(o.required, g)?;
    strict(o.optional, g)?;
    let (mut i, mut j) = (0, 0);
    while i < nr && j < no {
        g.consume_work(1)?;
        match o.required[i].cmp(&o.optional[j]) {
            Ordering::Less => i += 1,
            Ordering::Greater => j += 1,
            Ordering::Equal => return Err(invalid()),
        }
    }
    Ok((nr, no))
}
fn subset(
    req: &[FeatureKey],
    n: usize,
    fs: &[FeatureKey],
    g: &mut RequestGrant<'_>,
) -> Result<bool> {
    let (mut i, mut j) = (0, 0);
    while i < n && j < fs.len() {
        g.consume_work(1)?;
        match req[i].cmp(&fs[j]) {
            Ordering::Less => return Ok(false),
            Ordering::Equal => {
                i += 1;
                j += 1
            }
            Ordering::Greater => j += 1,
        }
    }
    Ok(i == n)
}
fn member(
    xs: &[FeatureKey],
    n: usize,
    i: &mut usize,
    f: &FeatureKey,
    g: &mut RequestGrant<'_>,
) -> Result<bool> {
    while *i < n {
        g.consume_work(1)?;
        match xs[*i].cmp(f) {
            Ordering::Less => *i += 1,
            Ordering::Equal => return Ok(true),
            Ordering::Greater => return Ok(false),
        }
    }
    Ok(false)
}
struct Cursors {
    req: usize,
    opt: usize,
}
fn union_member(
    o: &Offer<'_>,
    lengths: (usize, usize),
    cursors: &mut Cursors,
    f: &FeatureKey,
    g: &mut RequestGrant<'_>,
) -> Result<bool> {
    if member(o.required, lengths.0, &mut cursors.req, f, g)? {
        return Ok(true);
    }
    member(o.optional, lengths.1, &mut cursors.opt, f, g)
}
fn eligible(
    row: &Bundle<'_>,
    local: &Offer<'_>,
    peer: &Offer<'_>,
    nl: (usize, usize),
    np: (usize, usize),
    g: &mut RequestGrant<'_>,
) -> Result<bool> {
    g.consume_work(1)?;
    if row.version < local.lo {
        return Ok(false);
    }
    g.consume_work(1)?;
    if row.version > local.hi {
        return Ok(false);
    }
    g.consume_work(1)?;
    if row.version < peer.lo {
        return Ok(false);
    }
    g.consume_work(1)?;
    if row.version > peer.hi {
        return Ok(false);
    }

    if !subset(local.required, nl.0, row.features, g)?
        || !subset(peer.required, np.0, row.features, g)?
    {
        return Ok(false);
    }
    let mut l = Cursors { req: 0, opt: 0 };
    let mut p = Cursors { req: 0, opt: 0 };
    for f in row.features {
        if !union_member(local, nl, &mut l, f, g)? || !union_member(peer, np, &mut p, f, g)? {
            return Ok(false);
        }
    }
    Ok(true)
}
pub fn choose_fixture_bundle<'a>(
    local: &Offer<'_>,
    peer: &Offer<'_>,
    registry: &'a [Bundle<'a>],
    host_cap: u32,
    g: &mut RequestGrant<'_>,
) -> Result<Selection<'a>> {
    let nl = validate_offer(local, g)?;
    let np = validate_offer(peer, g)?;
    g.consume_work(1)?;
    let count = registry.len();
    for i in 0..count {
        g.consume_work(1)?;
        let row = &registry[i];
        if i > 0 {
            g.consume_work(1)?;
            if registry[i - 1].version >= row.version {
                return Err(invalid());
            }
        }
        g.consume_work(1)?;
        strict(row.features, g)?;
    }
    let mut selected = None;
    for (i, row) in registry.iter().enumerate() {
        g.consume_work(1)?;
        if eligible(row, local, peer, nl, np, g)? {
            selected = Some((i, row));
        }
    }
    let (index, row) = selected.ok_or_else(unsupported)?;
    g.consume_work(1)?;
    let cap = local.max_payload.min(peer.max_payload);
    g.consume_work(1)?;
    let cap = cap.min(row.max_payload);
    g.consume_work(1)?;
    let cap = cap.min(host_cap);
    Ok(Selection { index, row, cap })
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_error::ErrorCode;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    const V0: Version = Version { major: 1, minor: 0 };
    const V1: Version = Version { major: 1, minor: 1 };
    const V2: Version = Version { major: 1, minor: 2 };
    const F7: FeatureKey = FeatureKey(7);
    const F8: FeatureKey = FeatureKey(8);
    const F9: FeatureKey = FeatureKey(9);
    const LOCAL: Offer<'static> = Offer {
        lo: V0,
        hi: V2,
        max_payload: 80,
        required: &[F7],
        optional: &[F8, F9],
    };
    const PEER: Offer<'static> = Offer {
        lo: V0,
        hi: V2,
        max_payload: 64,
        required: &[F8],
        optional: &[F7, F9],
    };
    const ROWS: [Bundle<'static>; 3] = [
        Bundle {
            version: V0,
            features: &[F7, F8],
            max_payload: 96,
        },
        Bundle {
            version: V1,
            features: &[F7, F8, F9],
            max_payload: 40,
        },
        Bundle {
            version: V2,
            features: &[F7],
            max_payload: 128,
        },
    ];
    fn run<'a>(
        local: &Offer<'_>,
        peer: &Offer<'_>,
        rows: &'a [Bundle<'a>],
        work: u64,
    ) -> (Result<Selection<'a>>, u64) {
        let q = Quantities::ZERO.with(Dimension::WorkUnits, work);
        let ledger = ResourceLedger::new(q);
        let mut g = ledger.admit(Estimate::known(q)).unwrap();
        let result = choose_fixture_bundle(local, peer, rows, 48, &mut g);
        g.release_checked().unwrap();
        let snap = ledger.snapshot().unwrap();
        assert_eq!(snap.held(), Quantities::ZERO);
        (result, snap.consumed().get(Dimension::WorkUnits))
    }
    #[test]
    fn wi04_exact_whole_row_and_work_oracle() {
        let (res, work) = run(&LOCAL, &PEER, &ROWS, 68);
        let r = res.unwrap();
        assert_eq!(
            (r.index(), r.version(), r.features(), r.payload_cap()),
            (1, V1, &[F7, F8, F9][..], 40)
        );
        assert_eq!(work, 68);
        let (res, work) = run(&LOCAL, &PEER, &ROWS, 58);
        assert_eq!(res.unwrap_err().code(), ErrorCode::ResourceExhausted);
        assert_eq!(work, 58);
    }
    #[test]
    fn wi05_validate_before_selection_and_no_union_across_rows() {
        let separate = [
            Bundle {
                version: V0,
                features: &[F7],
                max_payload: 80,
            },
            Bundle {
                version: V1,
                features: &[F8],
                max_payload: 70,
            },
        ];
        assert_eq!(
            run(&LOCAL, &PEER, &separate, 100).0.unwrap_err().code(),
            ErrorCode::Unsupported
        );
        for invalid_rows in [
            [ROWS[0], ROWS[0]],
            [ROWS[1], ROWS[0]],
            [
                Bundle {
                    features: &[F7, F7],
                    ..ROWS[0]
                },
                ROWS[1],
            ],
        ] {
            assert_eq!(
                run(&LOCAL, &PEER, &invalid_rows, 100).0.unwrap_err().code(),
                ErrorCode::InvalidValue
            );
        }
        for invalid_offer in [
            Offer {
                lo: V2,
                hi: V0,
                ..LOCAL
            },
            Offer {
                optional: &[F7, F8],
                ..LOCAL
            },
            Offer {
                required: &[F8, F7],
                ..LOCAL
            },
        ] {
            assert_eq!(
                run(&invalid_offer, &PEER, &ROWS, 100).0.unwrap_err().code(),
                ErrorCode::InvalidValue
            );
        }
        let opt = Offer {
            optional: &[F8, F9, FeatureKey(99)],
            ..LOCAL
        };
        assert_eq!(
            run(&opt, &PEER, &ROWS, 100).0.unwrap().features(),
            &[F7, F8, F9]
        );
        assert_eq!(
            run(&LOCAL, &PEER, &[], 100).0.unwrap_err().code(),
            ErrorCode::Unsupported
        );
    }
}
