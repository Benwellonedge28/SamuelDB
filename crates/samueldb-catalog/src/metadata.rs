//! Borrowed inert catalog projection. It is neither a pin nor use permission.
use crate::object::{Descriptor, Shape};
use crate::ObjectId;
use samueldb_core::{database_id::InstanceIdentity, RequestGrant};
use samueldb_error::Result;
use samueldb_schema::{KvSpec, Schema};
use samueldb_types::{LayoutIdentity, RecordLayout, TypeContext};

pub struct DescriptorView<'r, 'p, 'a> {
    pub(crate) instance: &'r InstanceIdentity<'p, 'a>,
    pub(crate) context: TypeContext,
    pub(crate) descriptor: &'r Descriptor<'a>,
    pub(crate) epoch: u64,
}
impl<'r, 'p, 'a> DescriptorView<'r, 'p, 'a> {
    /// Original borrowed Catalog root identity, for exact same-instance checks.
    /// This inert projection neither pins the root nor grants object use.
    pub const fn instance_identity(&self) -> &InstanceIdentity<'p, 'a> {
        self.instance
    }
    /// Structural profile-local type context, not a current authorization.
    pub const fn context(&self) -> TypeContext {
        self.context
    }
    pub fn id(&self) -> ObjectId {
        self.descriptor.id
    }
    pub fn name_bytes(&self) -> &[u8] {
        self.descriptor.name.as_bytes()
    }
    pub fn creation_epoch(&self) -> u64 {
        self.descriptor.creation_epoch
    }
    pub fn captured_epoch(&self) -> u64 {
        self.epoch
    }
    pub fn field_name(&self, index: usize) -> Option<&[u8]> {
        match &self.descriptor.shape {
            Shape::Relation { names, .. } => names.as_slice().get(index).map(|n| n.as_bytes()),
            Shape::Kv(_) => None,
        }
    }
    pub fn relation_layout(
        &self,
        grant: &mut RequestGrant<'_>,
    ) -> Result<Option<RecordLayout<'p, 'a, 'r>>> {
        match &self.descriptor.shape {
            Shape::Relation { fields, .. } => {
                let layout = LayoutIdentity::projected(
                    self.instance,
                    self.context,
                    self.id().bytes(),
                    self.epoch,
                )?;
                Ok(Some(Schema::validate_layout(
                    &layout,
                    fields.as_slice(),
                    grant,
                )?))
            }
            Shape::Kv(_) => Ok(None),
        }
    }
    pub fn kv_spec(&self) -> Option<KvSpec> {
        match &self.descriptor.shape {
            Shape::Kv(spec) => Some(*spec),
            _ => None,
        }
    }
}
