//! Inert exact directional CV1 role compatibility. No conversion, type-map,
//! opaque carrier, or fallback inferred from valid byte framing.
use crate::format_version::{select, unsupported, CodecRequest, Direction, SelectedFormat};
use samueldb_error::Result;
/// Only exact same-role G1-V CV1 in the explicit requested direction.
/// Descriptor/type equality remains the actual typed owner's responsibility.
pub fn check_directional(
    source: CodecRequest,
    target: CodecRequest,
    direction: Direction,
) -> Result<SelectedFormat> {
    let _ = select(source, direction)?;
    if source != target {
        return Err(unsupported());
    }
    select(target, direction)
}
#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_error::ErrorCode;
    #[test]
    fn exact_direction_not_conversion_or_opaque() {
        let a = check_directional(
            CodecRequest::G1vScalar,
            CodecRequest::G1vScalar,
            Direction::Encode,
        )
        .unwrap();
        assert_eq!(a.direction(), Direction::Encode);
        assert_eq!(
            check_directional(
                CodecRequest::G1vDescriptorRow,
                CodecRequest::G1vScalar,
                Direction::Decode
            )
            .unwrap_err()
            .code(),
            ErrorCode::Unsupported
        );
        assert_eq!(
            check_directional(
                CodecRequest::Extension,
                CodecRequest::Extension,
                Direction::Decode
            )
            .unwrap_err()
            .code(),
            ErrorCode::Unsupported
        );
    }
}
