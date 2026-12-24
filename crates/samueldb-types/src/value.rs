//! One closed native scalar carrier. Canonical numerics retain Numeric owner
//! backing; explicit Null differs from Missing and from transaction visibility.

use crate::{CheckedBytes, CheckedText, DeclaredType, Presence};
use samueldb_core::{AttemptLineage, RequestGrant};
use samueldb_error::Result;
use samueldb_numeric::{BigDecimal, BigInt, BigRational};

/// No uncharged owning copies or recursive composite values in G1-V.
/// ```compile_fail
/// fn require_copy<T: Copy>() {}
/// require_copy::<samueldb_types::Value<'static>>();
/// ```
pub enum Value<'a> {
    Null,
    Boolean(bool),
    Integer(BigInt<'a>),
    Decimal(BigDecimal<'a>),
    Rational(BigRational<'a>),
    Text(CheckedText<'a>),
    Bytes(CheckedBytes<'a>),
}
impl<'a> Value<'a> {
    pub const fn declared_type(&self) -> Option<DeclaredType> {
        match self {
            Self::Null => None,
            Self::Boolean(_) => Some(DeclaredType::Boolean),
            Self::Integer(_) => Some(DeclaredType::Integer),
            Self::Decimal(_) => Some(DeclaredType::Decimal),
            Self::Rational(_) => Some(DeclaredType::Rational),
            Self::Text(_) => Some(DeclaredType::Text),
            Self::Bytes(_) => Some(DeclaredType::Bytes),
        }
    }
    pub const fn presence(&self) -> Presence<&Self> {
        match self {
            Self::Null => Presence::Null,
            _ => Presence::Present(self),
        }
    }
    /// Exact backing owner comparison; allocation-free scalars carry no ticket.
    pub fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        match self {
            Self::Null | Self::Boolean(_) => true,
            Self::Integer(v) => v.same_ledger(grant),
            Self::Decimal(v) => v.same_ledger(grant),
            Self::Rational(v) => v.same_ledger(grant),
            Self::Text(v) => v.same_ledger(grant),
            Self::Bytes(v) => v.same_ledger(grant),
        }
    }
    /// Every nested retained scalar backing must prove exact attempt
    /// lineage. Null/Boolean contain no backing, and Numeric handles its
    /// own canonical zero cases. This is not ownership of the containing
    /// result row or permission to transfer that row.
    pub fn matches_attempt(&self, lineage: AttemptLineage<'a>) -> bool {
        match self {
            Self::Null | Self::Boolean(_) => true,
            Self::Integer(v) => v.matches_attempt(lineage),
            Self::Decimal(v) => v.matches_attempt(lineage),
            Self::Rational(v) => v.matches_attempt(lineage),
            Self::Text(v) => v.matches_attempt(lineage),
            Self::Bytes(v) => v.matches_attempt(lineage),
        }
    }
    /// Preserve all exact nested owner charges when custody is uncertain.
    /// Allocation-free Null and Boolean require no backing reservation.
    pub fn retain_unresolved(&mut self) {
        match self {
            Self::Null | Self::Boolean(_) => {}
            Self::Integer(v) => v.retain_unresolved(),
            Self::Decimal(v) => v.retain_unresolved(),
            Self::Rational(v) => v.retain_unresolved(),
            Self::Text(v) => v.retain_unresolved(),
            Self::Bytes(v) => v.retain_unresolved(),
        }
    }
    /// Explicit disposal of the original scalar owner charges. Empty/boolean
    /// values have no backing; compound numeric custody stays Numeric-owned.
    pub fn release_checked(self) -> Result<()> {
        match self {
            Self::Null | Self::Boolean(_) => Ok(()),
            Self::Integer(v) => v.release_checked(),
            Self::Decimal(v) => v.release_checked(),
            Self::Rational(v) => v.release_checked(),
            Self::Text(v) => v.release_checked(),
            Self::Bytes(v) => v.release_checked(),
        }
    }
    pub fn copy_charged<'b>(&self, grant: &mut RequestGrant<'b>) -> Result<Value<'b>> {
        grant.consume_work(1)?;
        Ok(match self {
            Self::Null => Value::Null,
            Self::Boolean(v) => Value::Boolean(*v),
            Self::Integer(v) => Value::Integer(v.copy_charged(grant)?),
            Self::Decimal(v) => {
                Value::Decimal(BigDecimal::new(v.coefficient(), v.exponent(), grant)?)
            }
            Self::Rational(v) => {
                Value::Rational(BigRational::new(v.numerator(), v.denominator(), grant)?)
            }
            Self::Text(v) => Value::Text(v.copy_charged(grant)?),
            Self::Bytes(v) => Value::Bytes(v.copy_charged(grant)?),
        })
    }
}
impl core::fmt::Debug for Value<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // Never expose actual protected scalar values through diagnostics.
        f.debug_struct("Value")
            .field("declared_type", &self.declared_type())
            .finish_non_exhaustive()
    }
}
