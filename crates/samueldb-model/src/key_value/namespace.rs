//! Borrowed catalog-issued namespace; never register a new namespace.
use samueldb_catalog::DescriptorView;
use samueldb_error::Result;
use samueldb_schema::KvSpec;
pub struct Namespace<'r, 'p, 'a> {
    view: DescriptorView<'r, 'p, 'a>,
    spec: KvSpec,
}
impl<'r, 'p, 'a> Namespace<'r, 'p, 'a> {
    pub(crate) fn project(view: DescriptorView<'r, 'p, 'a>) -> Result<Self> {
        let spec = view.kv_spec().ok_or_else(crate::invalid)?;
        Ok(Self { view, spec })
    }
    pub fn view(&self) -> &DescriptorView<'r, 'p, 'a> {
        &self.view
    }
    pub fn spec(&self) -> KvSpec {
        self.spec
    }
}
