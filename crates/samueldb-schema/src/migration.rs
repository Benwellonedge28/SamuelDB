//! Private exact SCHEMA-DRAFT1 target action recipe, never a row rewrite or DDL.
#![forbid(unsafe_code)]
use super::evolution::{exhausted, stop, Class, Classified, Consumer, Delta, Scope};
use crate::{FieldId, SchemaId};
use core::sync::atomic::AtomicBool;
use samueldb_core::{ChargedBuffer, RequestGrant};
use samueldb_error::Result;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    CopyExact { field: FieldId, old_ordinal: usize },
    ExplicitReadNull { field: FieldId },
}
pub struct Plan<'s, 'a> {
    pub old_schema: SchemaId,
    pub target_schema: SchemaId,
    pub relation: [u8; 16],
    pub epoch: u64,
    pub class: Class,
    pub scope: [u8; 16],
    pub consumers: &'s [Consumer<'s>],
    actions: ChargedBuffer<'a, Vec<Action>>,
}
impl<'a> Plan<'_, 'a> {
    pub fn actions(&self) -> &[Action] {
        self.actions.as_slice()
    }
    pub fn release_checked(self) -> Result<()> {
        self.actions.release_checked()
    }
}
pub fn build<'s, 'a>(
    draft: &Classified<'s, 'a>,
    current: Scope,
    g: &mut RequestGrant<'a>,
    cancel: &AtomicBool,
) -> Result<Plan<'s, 'a>> {
    stop(cancel)?;
    if !current.profile_admitted
        || !current.roster_complete
        || current.scope != draft.scope.scope
        || current.expected_scope != draft.scope.scope
        || current.expected_epoch != draft.scope.expected_epoch
        || !draft.target.same_ledger(g)
        || !draft.removed.same_ledger(g)
        || draft.class == Class::RequiresSeparateTransition
        || !draft.removed().is_empty()
        || draft.target().len() != draft.new.fields.len()
    {
        return Err(crate::denied());
    }
    let mut actions = g.try_retained_vector(crate::units(draft.target().len())?)?;
    let result = (|| {
        for (delta, target) in draft.target().iter().zip(draft.new.fields) {
            stop(cancel)?;
            g.consume_work(1)?;
            let action = match *delta {
                Delta::Retained { field, old_ordinal } => {
                    let prior = draft
                        .old
                        .fields
                        .get(old_ordinal)
                        .ok_or_else(crate::invalid)?;
                    if prior.id != field
                        || target.id != field
                        || prior.declaration.declared() != target.declaration.declared()
                        || prior.declaration.nullable() != target.declaration.nullable()
                        || prior.default_digest != target.default_digest
                    {
                        return Err(crate::denied());
                    }
                    Action::CopyExact { field, old_ordinal }
                }
                Delta::Added { field } => {
                    if target.id != field
                        || !target.declaration.nullable()
                        || target.declaration.primary()
                        || target.default_digest.is_some()
                    {
                        return Err(crate::denied());
                    }
                    Action::ExplicitReadNull { field }
                }
            };
            actions.try_push_owned(action).map_err(|_| exhausted())?;
        }
        stop(cancel)
    })();
    if let Err(e) = result {
        actions.release_checked()?;
        return Err(e);
    }
    Ok(Plan {
        old_schema: draft.old.schema,
        target_schema: draft.new.schema,
        relation: draft.old.relation,
        epoch: current.expected_epoch,
        class: draft.class,
        scope: current.scope,
        consumers: draft.consumers,
        actions,
    })
}
