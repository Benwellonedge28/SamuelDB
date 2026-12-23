//! Narrow structural plan, not an executable handle or an owner authorization.
use crate::{
    expression::{CheckedExpression, FieldBinding},
    validation::StructuralBinding,
};
use samueldb_error::Result;
use samueldb_resource::RequestGrant;
use samueldb_types::{FieldSpec, LayoutIdentity};

pub(crate) struct LogicalPlan<'b, 'h, 'a> {
    projection: &'b [FieldBinding],
    layout: &'b LayoutIdentity<'h, 'a>,
    primary: FieldSpec,
    predicate: Option<CheckedExpression<'b, 'a>>,
}
impl<'b, 'h, 'a> LogicalPlan<'b, 'h, 'a> {
    pub(crate) fn one_relation(
        bindings: &'b StructuralBinding<'_, '_, '_, '_, 'a, '_, 'h>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        Ok(Self {
            projection: bindings.projection(),
            layout: bindings.layout.identity(),
            primary: bindings.primary(),
            predicate: bindings.check_expression(grant)?,
        })
    }
    pub(crate) fn layout(&self) -> &LayoutIdentity<'h, 'a> {
        self.layout
    }
    pub(crate) fn projection(&self) -> &[FieldBinding] {
        self.projection
    }
    pub(crate) fn primary(&self) -> FieldSpec {
        self.primary
    }
    pub(crate) fn predicate(&self) -> Option<&CheckedExpression<'b, 'a>> {
        self.predicate.as_ref()
    }
}
