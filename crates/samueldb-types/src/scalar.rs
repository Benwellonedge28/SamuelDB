//! Checked immutable UTF-8 Text and arbitrary Bytes with distinct owned custody.
//! No mutable octets, uncharged owning clone, normalization or replacement.

use core::fmt;
use samueldb_core::{AttemptLineage, ChargedBuffer, RequestGrant};
use samueldb_error::Result;

/// Strict UTF-8 text; empty and NUL are valid scalar content.
/// ```compile_fail
/// fn require_clone<T: Clone>() {}
/// require_clone::<samueldb_types::CheckedText<'static>>();
/// ```
pub struct CheckedText<'a>(ChargedBuffer<'a, Vec<u8>>);
/// Arbitrary octets, including invalid UTF-8, remain a distinct domain.
pub struct CheckedBytes<'a>(ChargedBuffer<'a, Vec<u8>>);

fn copy_bytes<'a>(
    input: &[u8],
    grant: &mut RequestGrant<'a>,
    raw_input: bool,
) -> Result<ChargedBuffer<'a, Vec<u8>>> {
    let length = crate::units(input.len())?;
    if raw_input {
        grant.check_input_bytes(length)?;
    }
    grant.consume_work(length)?;
    let mut backing = grant.try_retained_vector::<u8>(length)?;
    for byte in input {
        backing.try_push(*byte)?;
    }
    Ok(backing)
}
/// One exact UTF-8 validation owner, shared by owned text construction and
/// the D1C borrowed CV1 atom verifier. No normalization or retained allocation.
fn validate_utf8_borrowed<'b>(input: &'b [u8], grant: &mut RequestGrant<'_>) -> Result<&'b str> {
    let length = crate::units(input.len())?;
    grant.check_input_bytes(length)?;
    grant.consume_work(length)?;
    core::str::from_utf8(input).map_err(|_| crate::invalid())
}

impl<'a> CheckedText<'a> {
    pub fn from_utf8(input: &[u8], grant: &mut RequestGrant<'a>) -> Result<Self> {
        validate_utf8_borrowed(input, grant)?;
        Ok(Self(copy_bytes(input, grant, false)?))
    }
    #[cfg(feature = "d1c-id1")]
    pub fn validate_borrowed<'b>(input: &'b [u8], grant: &mut RequestGrant<'_>) -> Result<&'b str> {
        validate_utf8_borrowed(input, grant)
    }
    pub fn from_str(input: &str, grant: &mut RequestGrant<'a>) -> Result<Self> {
        Self::from_utf8(input.as_bytes(), grant)
    }
    /// Explicit disposal of this exact retained Text backing. No data access
    /// or owner permission is created; failure preserves Resource fencing.
    /// Preserve exact accounting when the owner cannot prove disposal.
    /// The backing must never be published or used as new authorization.
    pub fn retain_unresolved(&mut self) {
        self.0.retain_unresolved();
    }
    pub fn release_checked(self) -> Result<()> {
        self.0.release_checked()
    }
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_slice()
    }
    /// Validated immutable storage makes this conversion infallible in normal
    /// execution; still use the safe checked conversion, never unsafe casting.
    pub fn as_str(&self, grant: &mut RequestGrant<'_>) -> Result<&str> {
        grant.consume_work(crate::units(self.as_bytes().len())?)?;
        core::str::from_utf8(self.as_bytes()).map_err(|_| {
            samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Corrupt,
                samueldb_error::OperationPhase::Validation,
            )
        })
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.0.same_ledger(grant)
    }
    /// The retained buffer ticket must prove exact attempt lineage, even
    /// for an empty, zero-capacity octet sequence. No copy or settlement.
    pub fn matches_attempt(&self, lineage: AttemptLineage<'a>) -> bool {
        lineage.matches_buffer(&self.0)
    }
    pub fn copy_charged<'b>(&self, grant: &mut RequestGrant<'b>) -> Result<CheckedText<'b>> {
        Ok(CheckedText(copy_bytes(self.as_bytes(), grant, false)?))
    }
}
impl<'a> CheckedBytes<'a> {
    pub fn from_bytes(input: &[u8], grant: &mut RequestGrant<'a>) -> Result<Self> {
        Ok(Self(copy_bytes(input, grant, true)?))
    }
    /// Preserve original Bytes backing charge after uncertain owner custody.
    pub fn retain_unresolved(&mut self) {
        self.0.retain_unresolved();
    }
    /// Dispose the exact retained Bytes backing, without reinterpretation.
    pub fn release_checked(self) -> Result<()> {
        self.0.release_checked()
    }
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_slice()
    }
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.0.same_ledger(grant)
    }
    /// The retained buffer ticket must prove exact attempt lineage, even
    /// for an empty, zero-capacity octet sequence. No copy or settlement.
    pub fn matches_attempt(&self, lineage: AttemptLineage<'a>) -> bool {
        lineage.matches_buffer(&self.0)
    }
    pub fn copy_charged<'b>(&self, grant: &mut RequestGrant<'b>) -> Result<CheckedBytes<'b>> {
        Ok(CheckedBytes(copy_bytes(self.as_bytes(), grant, false)?))
    }
}
impl fmt::Debug for CheckedText<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CheckedText(..)")
    }
}
impl fmt::Debug for CheckedBytes<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CheckedBytes(..)")
    }
}
