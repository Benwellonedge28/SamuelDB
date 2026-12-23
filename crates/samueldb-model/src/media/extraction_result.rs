//! Complete single-page synthetic OCR envelope; immutable literal text scalar spans.
use super::{check, extent, units, valid, Derivation, Id, Scope};
use samueldb_core::RequestGrant;
use samueldb_error::Result;
use samueldb_types::{compare_keys, DeclaredType, TypeDescriptor, TypeRole, Value};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coverage {
    Observed,
    Unreadable,
    Unsupported,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Raster {
    pub scope: Scope,
    pub asset: Id,
    pub revision: Id,
    pub page: Id,
    pub width: u128,
    pub height: u128,
    pub orientation: Id,
    pub raster_profile: Id,
}
#[derive(Clone, Copy)]
pub struct ConfidenceContext<'v, 'a> {
    pub calibration: Id,
    pub integer_descriptor: TypeDescriptor,
    pub zero: &'v Value<'a>,
}
pub struct Confidence<'v, 'a> {
    pub calibration: Id,
    pub value: &'v Value<'a>,
}
pub struct Segment<'v, 'a> {
    pub ordinal: u64,
    pub page: Id,
    pub text_start: u64,
    pub text_end: u64,
    pub x0: u128,
    pub x1: u128,
    pub y0: u128,
    pub y1: u128,
    pub confidence: Option<Confidence<'v, 'a>>,
}
pub struct ExtractionInput<'v, 'a> {
    pub derivation: Derivation,
    pub raster: Raster,
    pub text_identity: Id,
    pub text_version: u64,
    pub literal_utf8_profile: Id,
    pub text: &'v str,
    pub coverage: Coverage,
    pub segments: &'v [Segment<'v, 'a>],
}
pub struct Extraction<'v, 'a> {
    input: ExtractionInput<'v, 'a>,
    scalar_count: u64,
}
impl<'v, 'a> Extraction<'v, 'a> {
    pub fn input(&self) -> &ExtractionInput<'v, 'a> {
        &self.input
    }
    pub fn scalar_count(&self) -> u64 {
        self.scalar_count
    }
}
fn confidence<'a>(
    p: &Confidence<'_, 'a>,
    context: ConfidenceContext<'_, 'a>,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<()> {
    check(c, g)?;
    if !valid(p.calibration)
        || p.calibration != context.calibration
        || context.integer_descriptor.declared() != DeclaredType::Integer
        || context.integer_descriptor.role() != TypeRole::Key
        || !matches!(context.zero,Value::Integer(n) if n.is_zero())
        || !context.zero.same_ledger(g)
        || !p.value.same_ledger(g)
    {
        return Err(crate::invalid());
    }
    let Value::Rational(r) = p.value else {
        return Err(crate::invalid());
    };
    let num = Value::Integer(r.numerator().copy_charged(g)?);
    let den = match r.denominator().copy_charged(g) {
        Ok(v) => Value::Integer(v),
        Err(e) => {
            num.release_checked()?;
            return Err(e);
        }
    };
    let result = (|| -> Result<()> {
        check(c, g)?;
        if compare_keys(context.integer_descriptor, &num, context.zero, g)?.is_lt()
            || compare_keys(context.integer_descriptor, &num, &den, g)?.is_gt()
        {
            return Err(crate::invalid());
        }
        check(c, g)
    })();
    result
        .and(num.release_checked())
        .and(den.release_checked())?;
    check(c, g)
}
#[allow(clippy::too_many_arguments)] // Separate exact source, raster, text and confidence identities.
pub fn validate_extraction<'v, 'a>(
    expected: Derivation,
    expected_raster: Raster,
    expected_text: Id,
    expected_text_version: u64,
    literal_profile: Id,
    confidence_context: Option<ConfidenceContext<'v, 'a>>,
    input: ExtractionInput<'v, 'a>,
    g: &mut RequestGrant<'a>,
    c: &core::sync::atomic::AtomicBool,
) -> Result<Extraction<'v, 'a>> {
    check(c, g)?;
    let source = expected.source().source();
    if input.derivation != expected
        || input.raster != expected_raster
        || input.raster.scope != source.scope
        || input.raster.asset != source.asset
        || input.raster.revision != source.revision
        || input.raster.width == 0
        || input.raster.height == 0
        || ![
            input.raster.page,
            input.raster.orientation,
            input.raster.raster_profile,
            expected_text,
            literal_profile,
        ]
        .into_iter()
        .all(valid)
        || input.text_identity != expected_text
        || input.text_version != expected_text_version
        || input.literal_utf8_profile != literal_profile
    {
        return Err(crate::invalid());
    }
    extent::<Segment<'_, '_>>(input.segments.len(), g)?;
    g.check_input_bytes(units(input.text.len())?)?;
    let mut count = 0u64;
    for _ in input.text.chars() {
        check(c, g)?;
        count = count.checked_add(1).ok_or_else(crate::exhausted)?;
    }
    if input.coverage != Coverage::Observed && !input.segments.is_empty() {
        return Err(crate::invalid());
    }
    for (i, s) in input.segments.iter().enumerate() {
        check(c, g)?;
        if s.ordinal != units(i)?.checked_add(1).ok_or_else(crate::exhausted)?
            || s.page != input.raster.page
            || s.text_start >= s.text_end
            || s.text_end > count
            || s.x0 >= s.x1
            || s.y0 >= s.y1
            || s.x1 > input.raster.width
            || s.y1 > input.raster.height
        {
            return Err(crate::invalid());
        }
        if let Some(p) = &s.confidence {
            confidence(p, confidence_context.ok_or_else(crate::invalid)?, g, c)?;
        }
    }
    check(c, g)?;
    Ok(Extraction {
        input,
        scalar_count: count,
    })
}

#[cfg(all(
    test,
    feature = "model-fixture-verification",
    feature = "model-media-lineage1-fixture"
))]
#[path = "../../../../tests/integration/media_extraction.rs"]
mod verification;
