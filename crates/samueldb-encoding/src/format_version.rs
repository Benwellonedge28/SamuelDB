//! Explicit native CV1 role/edition selection. Inert format decision, not
//! credential, storage format or provider qualification.
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum CodecRequest {
    G1vScalar,
    G1vDescriptorRow,
    WiderSequence,
    WiderMap,
    Extension,
    F1,
    Protected,
    Unknown(u64),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    Encode,
    Decode,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SelectedFormat {
    request: CodecRequest,
    direction: Direction,
}
impl SelectedFormat {
    pub const fn request(self) -> CodecRequest {
        self.request
    }
    pub const fn direction(self) -> Direction {
        self.direction
    }
}
pub(crate) fn unsupported() -> G1vError {
    G1vError::refusal(ErrorCode::Unsupported, OperationPhase::Scope)
}
pub fn select(request: CodecRequest, direction: Direction) -> Result<SelectedFormat> {
    match request {
        CodecRequest::G1vScalar | CodecRequest::G1vDescriptorRow => {
            Ok(SelectedFormat { request, direction })
        }
        _ => Err(unsupported()),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selected_layout_never_falls_back() {
        for request in [
            CodecRequest::WiderSequence,
            CodecRequest::WiderMap,
            CodecRequest::Extension,
            CodecRequest::F1,
            CodecRequest::Protected,
            CodecRequest::Unknown(0),
        ] {
            assert_eq!(
                select(request, Direction::Decode).unwrap_err().code(),
                ErrorCode::Unsupported
            );
            assert_eq!(
                select(request, Direction::Encode).unwrap_err().code(),
                ErrorCode::Unsupported
            );
        }
        assert_eq!(
            select(CodecRequest::G1vDescriptorRow, Direction::Decode)
                .unwrap()
                .request(),
            CodecRequest::G1vDescriptorRow
        );
    }
}
