use crate::error::{eq, step};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RouteKind {
    Direct,
    Remote,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Route {
    pub kind: RouteKind,
    pub profile: [u8; 32],
    pub scope: [u8; 16],
    pub endpoint: [u8; 16],
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RouteCandidate {
    pub route: Route,
    pub permitted: bool,
}
/// No fallback from Direct to Remote or discovery from target labels.
pub fn choose_route(
    request: Route,
    candidate: RouteCandidate,
    g: &mut RequestGrant<'_>,
) -> Result<Option<Route>> {
    let qualifies = eq(&request, &candidate.route, g)? && eq(&candidate.permitted, &true, g)?;
    step(g)?;
    Ok(qualifies.then_some(request))
}
