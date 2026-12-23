//! Read-only potential retirement advice from exact complete use and fallback evidence.
use crate::{invalid, Context, Eligibility, Id, Scope};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy)]
pub(crate) struct UseWindow {
    pub scope: Scope,
    pub complete: bool,
    pub opens: Option<u64>,
    pub rows: Option<u64>,
}
#[derive(Clone, Copy)]
pub(crate) struct Dependencies {
    pub scope: Scope,
    pub complete: bool,
    pub constraint: bool,
    pub uniqueness: bool,
    pub replication: bool,
    pub control: bool,
}
#[derive(Clone, Copy)]
pub(crate) struct Fallback {
    pub scope: Scope,
    pub profile: Id,
    pub qualified: bool,
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn advise<'a>(
    c: &Context<'_, 'a>,
    expected_windows: &[u64],
    windows: &[UseWindow],
    deps: Dependencies,
    expected_profiles: &[Id],
    fallback: &[Fallback],
    g: &mut RequestGrant<'a>,
) -> Result<Eligibility> {
    c.advice(g)?;
    c.check(deps.scope, g)?;
    crate::input_total(
        &[
            crate::input_bytes::<u64>(expected_windows.len())?,
            crate::input_bytes::<UseWindow>(windows.len())?,
            crate::input_bytes::<Id>(expected_profiles.len())?,
            crate::input_bytes::<Fallback>(fallback.len())?,
        ],
        g,
    )?;
    if expected_windows.is_empty()
        || windows.len() != expected_windows.len()
        || fallback.len() != expected_profiles.len()
        || !deps.complete
    {
        c.advice(g)?;
        return Ok(Eligibility::Unknown);
    }
    let mut eligible = !(deps.constraint || deps.uniqueness || deps.replication || deps.control);
    let mut known = true;
    for (i, (id, w)) in expected_windows.iter().zip(windows).enumerate() {
        c.series(w.scope, g)?;
        if i > 0 && expected_windows[i - 1] >= *id || w.scope.window != *id {
            return Err(invalid());
        }
        if !w.complete || w.opens.is_none() || w.rows.is_none() {
            known = false;
        } else {
            eligible &= w.opens == Some(0);
        }
    }
    for (i, (id, f)) in expected_profiles.iter().zip(fallback).enumerate() {
        c.check(f.scope, g)?;
        for prior in &expected_profiles[..i] {
            g.consume_work(1)?;
            if prior == id {
                return Err(invalid());
            }
        }
        if *id != f.profile || *id == [0; 16] {
            return Err(invalid());
        }
        eligible &= f.qualified;
    }
    c.advice(g)?;
    Ok(if !known {
        Eligibility::Unknown
    } else if eligible {
        Eligibility::Eligible
    } else {
        Eligibility::Retain
    })
}
#[cfg(test)]
#[test]
fn al07_opens_not_rows() {
    crate::fixture::run(3, |c, g| {
        let expected = [1, 2, 3];
        let mut windows = expected.map(|window| UseWindow {
            scope: crate::fixture::scope(window),
            complete: true,
            opens: Some(0),
            rows: Some(0),
        });
        let mut deps = Dependencies {
            scope: c.scope(),
            complete: true,
            constraint: false,
            uniqueness: false,
            replication: false,
            control: false,
        };
        let ids = [crate::fixture::id(8)];
        let f = [Fallback {
            scope: c.scope(),
            profile: ids[0],
            qualified: true,
        }];
        assert_eq!(
            advise(c, &expected, &windows, deps, &ids, &f, g).unwrap(),
            Eligibility::Eligible
        );
        windows[1].complete = false;
        assert_eq!(
            advise(c, &expected, &windows, deps, &ids, &f, g).unwrap(),
            Eligibility::Unknown
        );
        windows[1].complete = true;
        windows[1].opens = Some(1);
        assert_eq!(
            advise(c, &expected, &windows, deps, &ids, &f, g).unwrap(),
            Eligibility::Retain
        );
        windows[1].opens = Some(0);
        deps.uniqueness = true;
        assert_eq!(
            advise(c, &expected, &windows, deps, &ids, &f, g).unwrap(),
            Eligibility::Retain
        );
    });
}
