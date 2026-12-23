//! Closed reference-only structural lowering. The selected scan strategy is
//! not a provider capability, admitted attempt, or permission to execute.
use crate::logical_plan::LogicalPlan;

pub(crate) struct ReferencePlan<'b, 'h, 'a> {
    logical: LogicalPlan<'b, 'h, 'a>,
}
impl<'b, 'h, 'a> ReferencePlan<'b, 'h, 'a> {
    pub(crate) fn select(logical: LogicalPlan<'b, 'h, 'a>) -> Self {
        Self { logical }
    }
    pub(crate) fn logical(&self) -> &LogicalPlan<'b, 'h, 'a> {
        &self.logical
    }
}
