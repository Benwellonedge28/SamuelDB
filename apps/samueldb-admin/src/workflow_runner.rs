//! Pure offline preview on unverified scalar inputs; never dispatches work.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    NotSubmitted,
    Pending,
    Committed,
    Aborted,
    Unknown,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WorkflowInput {
    pub job: u64,
    pub step: u64,
    pub expected_cursor: u64,
    pub observed_cursor: u64,
    pub expected_lease: u64,
    pub observed_lease: u64,
    pub original_operation: u64,
    pub observed_operation: u64,
    pub effect: Effect,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    ProposedDispatch(u64),
    ResolveOriginal(u64),
    AdvanceProposal { old: u64, next: u64, operation: u64 },
    KnownAborted,
    Refused,
}
impl Outcome {
    pub const fn tag(self) -> &'static [u8] {
        match self {
            Self::ProposedDispatch(_) => b"proposed-dispatch",
            Self::ResolveOriginal(_) => b"resolve-original",
            Self::AdvanceProposal { .. } => b"advance-proposal",
            Self::KnownAborted => b"known-aborted",
            Self::Refused => b"refused",
        }
    }
}
pub fn preview(i: WorkflowInput) -> Outcome {
    if i.job == 0
        || i.step == 0
        || i.expected_lease == 0
        || i.observed_lease == 0
        || i.original_operation == 0
        || i.observed_operation == 0
        || i.step != i.expected_cursor
        || i.expected_cursor != i.observed_cursor
        || i.expected_lease != i.observed_lease
        || i.original_operation != i.observed_operation
    {
        return Outcome::Refused;
    }
    match i.effect {
        Effect::NotSubmitted => Outcome::ProposedDispatch(i.original_operation),
        Effect::Pending | Effect::Unknown => Outcome::ResolveOriginal(i.original_operation),
        Effect::Committed => match i.expected_cursor.checked_add(1) {
            Some(next) => Outcome::AdvanceProposal {
                old: i.expected_cursor,
                next,
                operation: i.original_operation,
            },
            None => Outcome::Refused,
        },
        Effect::Aborted => Outcome::KnownAborted,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_original_and_checked_cursor() {
        let i = WorkflowInput {
            job: 1,
            step: 4,
            expected_cursor: 4,
            observed_cursor: 4,
            expected_lease: 8,
            observed_lease: 8,
            original_operation: 9,
            observed_operation: 9,
            effect: Effect::Committed,
        };
        assert_eq!(
            preview(i),
            Outcome::AdvanceProposal {
                old: 4,
                next: 5,
                operation: 9
            }
        );
        for effect in [Effect::Pending, Effect::Unknown] {
            assert_eq!(
                preview(WorkflowInput { effect, ..i }),
                Outcome::ResolveOriginal(9)
            );
        }
        assert_eq!(
            preview(WorkflowInput {
                observed_lease: 7,
                ..i
            }),
            Outcome::Refused
        );
        assert_eq!(
            preview(WorkflowInput {
                step: u64::MAX,
                expected_cursor: u64::MAX,
                observed_cursor: u64::MAX,
                ..i
            }),
            Outcome::Refused
        );
    }
}
