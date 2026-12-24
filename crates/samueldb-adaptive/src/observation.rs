//! Immutable synthetic cohort sealing; expected ordinal slots, not live telemetry.
use crate::{exhausted, invalid, sort_exact, units, Context, Evidence, Id, Scope};
use samueldb_error::Result;
use samueldb_resource::{ChargedBuffer, RequestGrant};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Observed {
    Terminal { success: bool, metric: Option<u64> },
    Skipped { reason: Id },
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Slot {
    Missing,
    Received(Observed),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct SlotRecord {
    pub id: Id,
    pub state: Slot,
}
#[derive(Clone, Copy)]
pub(crate) struct Sample {
    pub scope: Scope,
    pub id: Id,
    pub status: Observed,
}
pub(crate) struct Window<'a> {
    pub scope: Scope,
    slots: ChargedBuffer<'a, Vec<SlotRecord>>,
}
impl<'a> Window<'a> {
    pub(crate) fn slots(&self) -> &[SlotRecord] {
        self.slots.as_slice()
    }
    pub(crate) fn current(&self, c: &Context<'_, 'a>, g: &mut RequestGrant<'a>) -> Result<()> {
        c.check(self.scope, g)?;
        if !c.matches_buffer(&self.slots) {
            return Err(crate::denied());
        }
        Ok(())
    }
    pub(crate) fn release_checked(self) -> Result<()> {
        self.slots.release_checked()
    }
}
pub(crate) fn seal<'a>(
    c: &Context<'_, 'a>,
    expected: &[Id],
    received: &[Sample],
    complete: bool,
    g: &mut RequestGrant<'a>,
) -> Result<Evidence<Window<'a>>> {
    c.check(c.scope(), g)?;
    crate::input_total(
        &[
            crate::input_bytes::<Id>(expected.len())?,
            crate::input_bytes::<Sample>(received.len())?,
        ],
        g,
    )?;
    if !complete {
        c.check(c.scope(), g)?;
        return Ok(Evidence::Unknown);
    }
    let mut map = g.try_retained_vector::<(Id, usize)>(units(expected.len())?)?;
    let mut slots = match g.try_retained_vector::<SlotRecord>(units(expected.len())?) {
        Ok(s) => s,
        Err(e) => {
            map.release_checked()?;
            return Err(e);
        }
    };
    let result = (|| -> Result<()> {
        for (i, id) in expected.iter().enumerate() {
            c.check(c.scope(), g)?;
            if *id == [0; 16] {
                return Err(invalid());
            }
            map.try_push((*id, i))?;
            slots.try_push(SlotRecord {
                id: *id,
                state: Slot::Missing,
            })?;
        }
        sort_exact(map.as_mut_slice(), c, g)?;
        for pair in map.as_slice().windows(2) {
            c.check(c.scope(), g)?;
            if pair[0].0 == pair[1].0 {
                return Err(invalid());
            }
        }
        for s in received {
            c.check(s.scope, g)?;
            let mut l = 0;
            let mut h = map.as_slice().len();
            let ordinal = loop {
                if l == h {
                    return Err(invalid());
                }
                c.check(s.scope, g)?;
                let m = l + (h - l) / 2;
                match map.as_slice()[m].0.cmp(&s.id) {
                    core::cmp::Ordering::Less => l = m + 1,
                    core::cmp::Ordering::Greater => h = m,
                    core::cmp::Ordering::Equal => break map.as_slice()[m].1,
                }
            };
            let slot = slots
                .as_mut_slice()
                .get_mut(ordinal)
                .ok_or_else(exhausted)?;
            match slot.state {
                Slot::Missing => slot.state = Slot::Received(s.status),
                Slot::Received(old) if old == s.status => (),
                _ => return Err(invalid()),
            }
        }
        c.check(c.scope(), g)
    })();
    let map_release = map.release_checked();
    if let Err(e) = result.and(map_release) {
        slots.release_checked()?;
        return Err(e);
    }
    if let Err(e) = c.check(c.scope(), g) {
        slots.release_checked()?;
        return Err(e);
    }
    Ok(Evidence::Qualified(Window {
        scope: c.scope(),
        slots,
    }))
}
#[cfg(test)]
#[test]
fn al01_zero_missing_skipped_replay() {
    crate::fixture::run(1, |c, g| {
        let ids = [
            crate::fixture::id(7),
            crate::fixture::id(8),
            crate::fixture::id(9),
            crate::fixture::id(10),
        ];
        let a = Sample {
            scope: c.scope(),
            id: ids[0],
            status: Observed::Terminal {
                success: true,
                metric: Some(0),
            },
        };
        let b = Sample {
            scope: c.scope(),
            id: ids[1],
            status: Observed::Terminal {
                success: true,
                metric: Some(12),
            },
        };
        let d = Sample {
            scope: c.scope(),
            id: ids[2],
            status: Observed::Skipped {
                reason: crate::fixture::id(11),
            },
        };
        let Evidence::Qualified(w) = seal(c, &ids, &[a, b, d, b], true, g).unwrap() else {
            panic!()
        };
        assert_eq!(
            w.slots(),
            &[
                SlotRecord {
                    id: ids[0],
                    state: Slot::Received(a.status)
                },
                SlotRecord {
                    id: ids[1],
                    state: Slot::Received(b.status)
                },
                SlotRecord {
                    id: ids[2],
                    state: Slot::Received(d.status)
                },
                SlotRecord {
                    id: ids[3],
                    state: Slot::Missing
                },
            ]
        );
        w.release_checked().unwrap();
        let mut conflict = b;
        conflict.status = Observed::Terminal {
            success: true,
            metric: Some(13),
        };
        assert!(seal(c, &ids, &[b, conflict], true, g).is_err());
    });
}
