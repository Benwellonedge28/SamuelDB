//! Fixed registry shape and host-cap validation, prior to scalar composition.
use crate::{Entry, FieldSelector, HostCaps, Refusal};
pub(crate) type Slots = [Option<u64>; 2];
pub(crate) fn shape(entries: &[Entry]) -> Result<Slots, Refusal> {
    if entries.len() > 2 {
        return Err(Refusal::LayerShape);
    }
    let mut slots = [None, None];
    let mut unsupported = false;
    let mut duplicate = false;
    for entry in entries {
        let slot = match entry.field {
            FieldSelector::DataMemoryBytes => &mut slots[0],
            FieldSelector::ActiveOperationMemoryBytes => &mut slots[1],
            FieldSelector::Unsupported => {
                unsupported = true;
                continue;
            }
        };
        if slot.replace(entry.bytes).is_some() {
            duplicate = true;
        }
    }
    if unsupported {
        Err(Refusal::UnsupportedField)
    } else if duplicate {
        Err(Refusal::DuplicateField)
    } else {
        Ok(slots)
    }
}
pub(crate) fn caps(caps: HostCaps) -> Result<[u64; 2], Refusal> {
    match (caps.data, caps.operation) {
        (Some(data), Some(operation)) => Ok([data, operation]),
        _ => Err(Refusal::MissingHostCap),
    }
}
