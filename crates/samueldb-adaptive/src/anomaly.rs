//! Immutable synthetic anomaly episode fold; never an alert/repair dispatcher.
use crate::{exhausted, invalid, Context, Id, Ratio, Scope};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rule {
    pub id: Id,
    pub threshold: u64,
    pub coverage: Ratio,
    pub highs: u64,
    pub healthy: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExpiryEvidence {
    pub scope: Scope,
    pub rule: Id,
    pub qualified: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Signal {
    pub scope: Scope,
    pub metric: Option<u64>,
    pub coverage: Option<Ratio>,
    pub acknowledged: bool,
    pub expiry: Option<ExpiryEvidence>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Transition {
    None,
    Confirmed(u64),
    Closed(u64),
    Expired(u64),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Episode {
    pub rule: Rule,
    pub last: Option<Signal>,
    pub high: u64,
    pub healthy: u64,
    pub first_high: Option<u64>,
    pub active: Option<u64>,
}
impl Episode {
    pub(crate) fn new(rule: Rule) -> Result<Self> {
        if rule.id == [0; 16]
            || rule.highs == 0
            || rule.healthy == 0
            || rule.coverage.parts().0 > rule.coverage.parts().1
        {
            return Err(invalid());
        }
        Ok(Self {
            rule,
            last: None,
            high: 0,
            healthy: 0,
            first_high: None,
            active: None,
        })
    }
}
pub(crate) fn fold<'a>(
    c: &Context<'_, 'a>,
    old: Episode,
    signal: Signal,
    rule: Rule,
    g: &mut RequestGrant<'a>,
) -> Result<(Episode, Transition)> {
    c.advice(g)?;
    c.check(signal.scope, g)?;
    if old.rule != rule {
        return Err(invalid());
    }
    let mut next = old;
    if let Some(last) = old.last {
        c.series(last.scope, g)?;
        if signal.scope.window < last.scope.window {
            return Err(invalid());
        }
        if signal.scope.window == last.scope.window {
            return if signal == last {
                c.advice(g)?;
                Ok((old, Transition::None))
            } else {
                Err(invalid())
            };
        }
        if last.scope.window.checked_add(1) != Some(signal.scope.window) {
            next.high = 0;
            next.healthy = 0;
            next.first_high = None;
        }
    }
    next.last = Some(signal);
    let qualified = signal.metric.filter(|_| {
        signal
            .coverage
            .is_some_and(|r| r.parts().0 <= r.parts().1 && !r.cmp_exact(rule.coverage).is_lt())
    });
    let mut transition = Transition::None;
    if let Some(expiry) = signal.expiry {
        c.check(expiry.scope, g)?;
        if expiry.rule != rule.id || !expiry.qualified {
            return Err(invalid());
        }
        if let Some(id) = next.active.take() {
            transition = Transition::Expired(id);
        }
        next.high = 0;
        next.healthy = 0;
        next.first_high = None;
    } else {
        match qualified {
            None => {
                next.high = 0;
                next.healthy = 0;
                next.first_high = None;
            }
            Some(m) if m >= rule.threshold => {
                next.healthy = 0;
                if next.high == 0 {
                    next.first_high = Some(signal.scope.window);
                }
                next.high = next.high.checked_add(1).ok_or_else(exhausted)?;
                if next.active.is_none() && next.high >= rule.highs {
                    let id = next.first_high.ok_or_else(invalid)?;
                    next.active = Some(id);
                    transition = Transition::Confirmed(id);
                }
            }
            Some(_) => {
                next.high = 0;
                next.first_high = None;
                next.healthy = next.healthy.checked_add(1).ok_or_else(exhausted)?;
                if next.healthy >= rule.healthy {
                    if let Some(id) = next.active.take() {
                        transition = Transition::Closed(id);
                    }
                }
            }
        }
    }
    c.advice(g)?;
    Ok((next, transition))
}
#[cfg(test)]
#[test]
fn al04_unknown_breaks_streak() {
    let rule = Rule {
        id: crate::fixture::id(9),
        threshold: 10,
        coverage: Ratio::probability(1, 1).unwrap(),
        highs: 2,
        healthy: 2,
    };
    let mut state = Episode::new(rule).unwrap();
    let mut seen = [Transition::None; 8];
    for (i, m) in [
        Some(10),
        None,
        Some(10),
        Some(11),
        Some(0),
        None,
        Some(0),
        Some(0),
    ]
    .into_iter()
    .enumerate()
    {
        let window = (i + 1) as u64;
        let (s, t) = crate::fixture::run(window, |c, g| {
            fold(
                c,
                state,
                Signal {
                    scope: c.scope(),
                    metric: m,
                    coverage: Some(rule.coverage),
                    acknowledged: i == 4,
                    expiry: None,
                },
                rule,
                g,
            )
            .unwrap()
        });
        state = s;
        seen[i] = t;
    }
    assert_eq!(seen[3], Transition::Confirmed(3));
    assert_eq!(seen[7], Transition::Closed(3));
    assert_eq!(seen.iter().filter(|t| **t != Transition::None).count(), 2);
}
