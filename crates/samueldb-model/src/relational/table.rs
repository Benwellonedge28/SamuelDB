//! Catalog-issued immutable relation view; no table identifier constructor.
use samueldb_catalog::DescriptorView;
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::RecordLayout;
pub struct Table<'r, 'p, 'a> {
    view: DescriptorView<'r, 'p, 'a>,
    layout: RecordLayout<'p, 'a, 'r>,
}
impl<'r, 'p, 'a> Table<'r, 'p, 'a> {
    pub(crate) fn project(
        view: DescriptorView<'r, 'p, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        let layout = view.relation_layout(grant)?.ok_or_else(crate::invalid)?;
        Ok(Self { view, layout })
    }
    pub fn view(&self) -> &DescriptorView<'r, 'p, 'a> {
        &self.view
    }
    pub fn layout(&self) -> &RecordLayout<'p, 'a, 'r> {
        &self.layout
    }
}
