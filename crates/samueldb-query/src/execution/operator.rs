//! Private ordered projected-row preparation. Rows entering this module must
//! already be authorized in the original attempt. The output remains private.
use crate::{
    expression::{invalid, FieldBinding},
    parameter::count,
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::{ChargedBuffer, RequestGrant};
use samueldb_transaction::release_q0_row as release_row;
use samueldb_types::Value;

#[derive(Clone, Copy)]
pub(crate) struct InputCell<'r, 'a> {
    pub(crate) field: [u8; 16],
    pub(crate) value: &'r Value<'a>,
}

/// Independent charged copies; no source borrow or public output capability.
pub(crate) struct StagedProjection<'a> {
    cells: ChargedBuffer<'a, Vec<Value<'a>>>,
}
impl<'a> StagedProjection<'a> {
    /// Check the complete ordered input before copying the first value.
    /// Input carries only permitted projection cells, not a full source row
    /// and not a general serialization of hidden source fields.
    pub(crate) fn stage(
        projection: &[FieldBinding],
        input: &[InputCell<'_, 'a>],
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if projection.is_empty() || input.len() != projection.len() {
            return Err(invalid());
        }
        for (index, (binding, cell)) in projection.iter().zip(input).enumerate() {
            grant.consume_work(1)?;
            if binding.id == [0; 16] {
                return Err(invalid());
            }
            for prior in &projection[..index] {
                grant.consume_work(1)?;
                if prior.id == binding.id {
                    return Err(invalid());
                }
            }
            if binding.id != cell.field || !cell.value.same_ledger(grant) {
                return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
            }
            binding.domain.validate(cell.value)?;
        }
        let mut cells = grant.try_retained_vector(count(projection.len())?)?;
        let fill = (|| {
            for cell in input {
                grant.consume_work(1)?;
                let copied = cell.value.copy_charged(grant)?;
                if let Err(value) = cells.try_push_owned(copied) {
                    value.release_checked()?;
                    return Err(G1vError::budget_exceeded(OperationPhase::Admission));
                }
            }
            Ok(())
        })();
        if let Err(e) = fill {
            release_row(cells)?;
            return Err(e);
        }
        Ok(Self { cells })
    }

    /// Borrow for private staging only, not an application result.
    pub(crate) fn into_cells(self) -> ChargedBuffer<'a, Vec<Value<'a>>> {
        self.cells
    }
    #[cfg(test)]
    pub(crate) fn cells(&self) -> &[Value<'a>] {
        self.cells.as_slice()
    }
    pub(crate) fn release_checked(self) -> Result<()> {
        release_row(self.cells)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parameter::Domain;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::{CheckedText, DeclaredType};
    #[test]
    fn projected_nested_partial_copy_refusal_restores_original_ledger() {
        let total = Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::WorkUnits, 1000)
            .with(Dimension::InputBytes, 100);
        let owner = ResourceLedger::new(total);
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 500)
            .with(Dimension::RetainedBytes, 500)
            .with(Dimension::WorkUnits, 100)
            .with(Dimension::InputBytes, 100);
        let mut initial = owner.admit(Estimate::known(q)).unwrap();
        let first = Value::Text(CheckedText::from_str("x", &mut initial).unwrap());
        let second = Value::Text(CheckedText::from_str("longer", &mut initial).unwrap());
        let d = Domain {
            declared: DeclaredType::Text,
            nullable: false,
        };
        let fields = [
            FieldBinding {
                id: [1; 16],
                domain: d,
            },
            FieldBinding {
                id: [2; 16],
                domain: d,
            },
        ];
        let input = [
            InputCell {
                field: [1; 16],
                value: &first,
            },
            InputCell {
                field: [2; 16],
                value: &second,
            },
        ];
        let bytes = count(2 * core::mem::size_of::<Value<'_>>() + 1).unwrap();
        let before = owner.snapshot().unwrap().held();
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, bytes)
            .with(Dimension::RetainedBytes, bytes)
            .with(Dimension::WorkUnits, 100);
        let mut short = owner.admit(Estimate::known(q)).unwrap();
        assert!(
            matches!(StagedProjection::stage(&fields,&input,&mut short),Err(e) if e.code()==ErrorCode::ResourceExhausted)
        );
        short.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), before);
        let mut sufficient = owner
            .admit(Estimate::known(
                q.with(Dimension::MemoryBytes, bytes + 6)
                    .with(Dimension::RetainedBytes, bytes + 6),
            ))
            .unwrap();
        let staged = StagedProjection::stage(&fields, &input, &mut sufficient).unwrap();
        assert_eq!(staged.cells().len(), 2);
        staged.release_checked().unwrap();
        sufficient.release_checked().unwrap();
        assert_eq!(owner.snapshot().unwrap().held(), before);
    }
}
