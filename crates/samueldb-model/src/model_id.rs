//! Exact root-qualified catalog identity projection; no allocated ModelID.
//! Object handles are inert lookup operands, never live permission.
use samueldb_catalog::{DescriptorView, ObjectId};
use samueldb_core::database_id::InstanceIdentity;
use samueldb_error::Result;
use samueldb_types::CheckedText;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelKind {
    Relation,
    Kv,
}
pub struct ObjectHandle<'p, 'a> {
    instance: InstanceIdentity<'p, 'a>,
    id: ObjectId,
    kind: ModelKind,
    creation_epoch: u64,
    captured_epoch: u64,
}
impl<'p, 'a> ObjectHandle<'p, 'a> {
    pub(crate) fn from_descriptor(view: &DescriptorView<'_, 'p, 'a>, kind: ModelKind) -> Self {
        Self {
            instance: view.instance_identity().project_same_instance(),
            id: view.id(),
            kind,
            creation_epoch: view.creation_epoch(),
            captured_epoch: view.captured_epoch(),
        }
    }
    pub fn kind(&self) -> ModelKind {
        self.kind
    }
    pub fn id(&self) -> ObjectId {
        self.id
    }
    pub fn captured_epoch(&self) -> u64 {
        self.captured_epoch
    }
    pub(crate) fn check_scope(
        &self,
        identity: &InstanceIdentity<'_, 'a>,
        epoch: u64,
    ) -> Result<()> {
        if !self.instance.same_instance(identity) || self.captured_epoch != epoch {
            return Err(crate::denied());
        }
        Ok(())
    }
    pub(crate) fn check_descriptor(
        &self,
        view: &DescriptorView<'_, 'p, 'a>,
        kind: ModelKind,
    ) -> Result<()> {
        self.check_scope(view.instance_identity(), view.captured_epoch())?;
        if self.id != view.id() || self.kind != kind || self.creation_epoch != view.creation_epoch()
        {
            return Err(crate::denied());
        }
        Ok(())
    }
}
pub enum ObjectRef<'p, 'a> {
    ExactName(CheckedText<'a>),
    Handle(ObjectHandle<'p, 'a>),
}
