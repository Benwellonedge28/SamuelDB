use crate::{Rights, ServerState, Session, SessionIdentity};
pub(crate) fn bind(state: &mut ServerState, session: Session) -> bool {
    if state.session.is_some()
        || state.connection != Some(session.identity.parent)
        || state.next_session != Some(session.identity.generation)
    {
        return false;
    }
    state.next_session = session.identity.generation.checked_add(1);
    state.session = Some(session);
    true
}
pub(crate) fn narrow(state: &mut ServerState, identity: SessionIdentity, rights: Rights) -> bool {
    let Some(s) = state.session.as_mut() else {
        return false;
    };
    if s.identity != identity {
        return false;
    }
    s.rights = s.rights.intersection(rights);
    true
}
pub(crate) fn retire(state: &mut ServerState, identity: SessionIdentity) -> bool {
    if state.session.map(|x| x.identity) != Some(identity) || state.exchange.is_some() {
        return false;
    }
    state.session = None;
    true
}
