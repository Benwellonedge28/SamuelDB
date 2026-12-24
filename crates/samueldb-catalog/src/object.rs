//! Immutable typed descriptor body; owns its charged exact name and field map.
use crate::ObjectId;
use samueldb_core::{ChargedBuffer, RequestGrant};
use samueldb_error::Result;
use samueldb_schema::{FieldDeclaration, KvSpec};
use samueldb_types::{CheckedText, DeclaredType, FieldSpec};

/// Caller declarations never supply an authoritative ObjectID or FieldID.
pub enum CreationSpec<'s> {
    Relation {
        name: &'s str,
        fields: &'s [FieldDeclaration<'s>],
    },
    Kv {
        name: &'s str,
        key: DeclaredType,
        value: DeclaredType,
    },
}
impl<'s> CreationSpec<'s> {
    pub(crate) fn name(&self) -> &'s str {
        match self {
            Self::Relation { name, .. } | Self::Kv { name, .. } => name,
        }
    }
}

pub(crate) enum Shape<'a> {
    Relation {
        names: ChargedBuffer<'a, Vec<CheckedText<'a>>>,
        fields: ChargedBuffer<'a, Vec<FieldSpec>>,
    },
    Kv(KvSpec),
}
pub(crate) struct Descriptor<'a> {
    pub(crate) id: ObjectId,
    pub(crate) name: CheckedText<'a>,
    pub(crate) creation_epoch: u64,
    pub(crate) shape: Shape<'a>,
}
impl<'a> Descriptor<'a> {
    /// Preserve exactly this descriptor's original accounting when the
    /// coordinator loses custody evidence. Independent fields remain fenced.
    pub(crate) fn retain_unresolved(&mut self) {
        self.name.retain_unresolved();
        if let Shape::Relation { names, fields } = &mut self.shape {
            for value in names.as_mut_slice() {
                value.retain_unresolved();
            }
            names.retain_unresolved();
            fields.retain_unresolved();
        }
    }
    /// Dispose every charged descriptor member, recording the first refusal
    /// while attempting all independently owned backing releases.
    pub(crate) fn release_checked(self) -> Result<()> {
        let Self { name, shape, .. } = self;
        let mut outcome = name.release_checked();
        if let Shape::Relation { mut names, fields } = shape {
            while let Some(value) = names.swap_remove_owned(0) {
                let observed = value.release_checked();
                if outcome.is_ok() {
                    outcome = observed;
                }
            }
            let observed = names.release_checked();
            if outcome.is_ok() {
                outcome = observed;
            }
            let observed = fields.release_checked();
            if outcome.is_ok() {
                outcome = observed;
            }
        }
        outcome
    }
    pub(crate) fn copy_charged(&self, grant: &mut RequestGrant<'a>) -> Result<Self> {
        let shape = match &self.shape {
            Shape::Kv(spec) => Shape::Kv(*spec),
            Shape::Relation { names, fields } => {
                let mut out_names =
                    grant.try_retained_vector(crate::units(names.as_slice().len())?)?;
                let mut out_fields =
                    grant.try_retained_vector(crate::units(fields.as_slice().len())?)?;
                for name in names.as_slice() {
                    out_names
                        .try_push_owned(name.copy_charged(grant)?)
                        .map_err(|_| crate::overflow())?;
                }
                grant.consume_work(crate::units(fields.as_slice().len())?)?;
                for field in fields.as_slice() {
                    out_fields.try_push(*field)?;
                }
                Shape::Relation {
                    names: out_names,
                    fields: out_fields,
                }
            }
        };
        Ok(Self {
            id: self.id,
            name: self.name.copy_charged(grant)?,
            creation_epoch: self.creation_epoch,
            shape,
        })
    }
}
