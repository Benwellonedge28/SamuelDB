//! Immutable exact selected catalog view projected to a logical model role.
use crate::{key_value::Namespace, relational::Table, ModelKind, ObjectHandle, RowOrValue};
use samueldb_catalog::{CatalogRoot, DescriptorView, PreparedCreate};
use samueldb_core::{context::OperationPermit, RequestGrant};
use samueldb_error::Result;
use samueldb_types::{TypeDescriptor, Value};
enum Shape<'r, 'p, 'a> {
    Relation(Table<'r, 'p, 'a>),
    Kv(Namespace<'r, 'p, 'a>),
}
pub struct ModelDescriptor<'r, 'p, 'a> {
    shape: Shape<'r, 'p, 'a>,
    published: bool,
    writer: bool,
}
impl<'r, 'p, 'a> ModelDescriptor<'r, 'p, 'a> {
    pub(crate) fn project(
        view: DescriptorView<'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
        writer: bool,
    ) -> Result<Self> {
        Self::project_shape(view, g, true, writer)
    }
    fn project_shape(
        view: DescriptorView<'r, 'p, 'a>,
        g: &mut RequestGrant<'a>,
        published: bool,
        writer: bool,
    ) -> Result<Self> {
        let shape = if view.kv_spec().is_some() {
            Shape::Kv(Namespace::project(view)?)
        } else {
            Shape::Relation(Table::project(view, g)?)
        };
        Ok(Self {
            shape,
            published,
            writer,
        })
    }
    /// Exact private staged-create descriptor, only for original writer.
    /// It is never a published public object handle.
    pub fn for_prepared_writer(
        prepared: &'r PreparedCreate<'p, 'a>,
        permit: &OperationPermit<'_, 'a>,
        current: &CatalogRoot<'p, 'a>,
        frontier: u64,
        g: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        let view = prepared.descriptor_for_writer(permit, current, frontier, g)?;
        Self::project_shape(view, g, false, true)
    }
    pub fn relation(&self) -> Option<&Table<'r, 'p, 'a>> {
        match &self.shape {
            Shape::Relation(t) => Some(t),
            _ => None,
        }
    }
    pub fn kv(&self) -> Option<&Namespace<'r, 'p, 'a>> {
        match &self.shape {
            Shape::Kv(n) => Some(n),
            _ => None,
        }
    }
    pub fn kind(&self) -> ModelKind {
        match &self.shape {
            Shape::Relation(_) => ModelKind::Relation,
            Shape::Kv(_) => ModelKind::Kv,
        }
    }
    pub fn view(&self) -> &DescriptorView<'r, 'p, 'a> {
        match &self.shape {
            Shape::Relation(t) => t.view(),
            Shape::Kv(n) => n.view(),
        }
    }
    /// Catalog supplied exact immutable descriptor; no raw authority issuance.
    pub fn object_handle(&self) -> Result<ObjectHandle<'p, 'a>> {
        if !self.published {
            return Err(crate::denied());
        }
        Ok(ObjectHandle::from_descriptor(self.view(), self.kind()))
    }
    pub fn key_descriptor(&self) -> Result<TypeDescriptor> {
        match &self.shape {
            Shape::Relation(t) => t.layout().key_descriptor(),
            Shape::Kv(n) => Ok(n.spec().key()),
        }
    }
    pub(crate) fn validate_cut(&self, cut: crate::ReadCut) -> Result<()> {
        match (self.writer, cut) {
            (true, crate::ReadCut::Writer { .. }) | (false, crate::ReadCut::Reader { .. }) => {
                Ok(())
            }
            _ => Err(crate::denied()),
        }
    }
    pub(crate) fn admits_data(&self) -> bool {
        self.published
    }
    pub fn validate_key(&self, k: &Value<'a>, g: &mut RequestGrant<'a>) -> Result<()> {
        g.consume_work(1)?;
        if !k.same_ledger(g) {
            return Err(crate::invalid());
        }
        samueldb_types::validate_key(self.key_descriptor()?, k)
    }
    pub fn validate_value(
        &self,
        k: &Value<'a>,
        v: &RowOrValue<'p, 'a>,
        g: &mut RequestGrant<'a>,
    ) -> Result<()> {
        if !self.published {
            return Err(crate::denied());
        }
        self.validate_key(k, g)?;
        match (&self.shape, v) {
            (Shape::Relation(t), RowOrValue::Row(r)) => {
                crate::relational::validate_row(t.layout(), r, k, g)
            }
            (Shape::Kv(n), RowOrValue::Value(v)) => {
                crate::key_value::validate_entry(n.spec(), k, v, g)
            }
            _ => Err(crate::invalid()),
        }
    }
}
