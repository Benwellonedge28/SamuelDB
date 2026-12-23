//! Exact borrowed-layout provenance for the one local descriptor; never a
//! binding permission, policy closure, planner proof or new epoch.
use crate::{DescriptorView, ObjectId};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::FieldSpec;
pub struct DescriptorDependency<'r, 'p, 'a> {
    descriptor: &'r DescriptorView<'r, 'p, 'a>,
    field: Option<FieldSpec>,
}
impl<'r, 'p, 'a> DescriptorDependency<'r, 'p, 'a> {
    pub fn describe(
        descriptor: &'r DescriptorView<'r, 'p, 'a>,
        field_id: Option<[u8; 16]>,
        grant: &mut RequestGrant<'_>,
    ) -> Result<Option<Self>> {
        let field = match field_id {
            None => None,
            Some(id) => {
                let Some(layout) = descriptor.relation_layout(grant)? else {
                    return Ok(None);
                };
                let mut matched = None;
                for field in layout.fields() {
                    grant.consume_work(1)?;
                    if field.field_id() == id {
                        matched = Some(*field);
                        break;
                    }
                }
                let Some(field) = matched else {
                    return Ok(None);
                };
                Some(field)
            }
        };
        Ok(Some(Self { descriptor, field }))
    }
    pub fn object_id(&self) -> ObjectId {
        self.descriptor.id()
    }
    pub fn epoch(&self) -> u64 {
        self.descriptor.captured_epoch()
    }
    pub fn field(&self) -> Option<FieldSpec> {
        self.field
    }
}
