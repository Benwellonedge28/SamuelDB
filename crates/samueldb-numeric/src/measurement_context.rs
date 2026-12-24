//! UNIT-MEAS-LOCAL1 whole private measurement/uncertainty conversion.
//! Descriptor witnesses are borrowed, not re-looked-up or self-authorizing.
use crate::{
    interval::FiniteInterval,
    precision,
    units::{convert, validate_pair, Bundle, Converted, QuantityRole, Rat},
    Sign,
};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_resource::RequestGrant;
#[allow(clippy::large_enum_variant)] // fixed inline envelope; no uncharged Box
enum Uncertainty<'a> {
    Unknown,
    Absolute(FiniteInterval<'a>),
    Radius(Rat<'a>),
}
struct Measurement<'s, 'a> {
    point: Converted<'s, 'a>,
    uncertainty: Uncertainty<'a>,
}
impl Uncertainty<'_> {
    fn release_checked(self) -> Result<()> {
        match self {
            Self::Unknown => Ok(()),
            Self::Absolute(v) => v.release_checked(),
            Self::Radius(v) => v.release_checked(),
        }
    }
}
impl Measurement<'_, '_> {
    fn release_checked(self) -> Result<()> {
        self.point
            .release_checked()
            .and(self.uncertainty.release_checked())
    }
}
fn convert_measurement<'s, 'a>(
    value: &Rat<'_>,
    uncertainty: &Uncertainty<'a>,
    bundle: &Bundle<'s, 'a>,
    indices: [usize; 2],
    role: QuantityRole,
    g: &mut RequestGrant<'a>,
    ck: &mut impl FnMut() -> Result<()>,
) -> Result<Measurement<'s, 'a>> {
    ck()?;
    validate_pair(
        bundle.selected(indices[0])?,
        bundle.selected(indices[1])?,
        role,
        g,
    )?;
    g.consume_work(1)?;
    match uncertainty {
        Uncertainty::Absolute(FiniteInterval::Empty) => {
            return Err(G1vError::refusal(
                ErrorCode::Unsupported,
                OperationPhase::Scope,
            ))
        }
        Uncertainty::Absolute(i) => {
            if !i.contains(value, g, ck)? {
                return Err(precision::invalid());
            }
        }
        Uncertainty::Radius(r) => {
            g.consume_work(1)?;
            if r.numerator().sign() == Sign::Negative {
                return Err(precision::invalid());
            }
        }
        Uncertainty::Unknown => {}
    }
    let point = convert(value, bundle, indices[0], indices[1], role, g, ck)?;
    let uncertainty = (|| {
        ck()?;
        match uncertainty {
            Uncertainty::Unknown => Ok(Uncertainty::Unknown),
            Uncertainty::Radius(r) => Ok(Uncertainty::Radius(
                convert(
                    r,
                    bundle,
                    indices[0],
                    indices[1],
                    QuantityRole::Displacement,
                    g,
                    ck,
                )?
                .value,
            )),
            Uncertainty::Absolute(FiniteInterval::Bounds(b)) => {
                let low = convert(&b.lower, bundle, indices[0], indices[1], role, g, ck)?;
                let high = match ck()
                    .and_then(|()| convert(&b.upper, bundle, indices[0], indices[1], role, g, ck))
                {
                    Ok(v) => v,
                    Err(e) => {
                        low.release_checked()?;
                        return Err(e);
                    }
                };
                let interval = FiniteInterval::make(
                    &low.value,
                    &high.value,
                    b.include_lower,
                    b.include_upper,
                    g,
                    ck,
                );
                low.release_checked().and(high.release_checked())?;
                Ok(Uncertainty::Absolute(interval?))
            }
            Uncertainty::Absolute(FiniteInterval::Empty) => Err(precision::invalid()),
        }
    })();
    let uncertainty = match uncertainty {
        Ok(v) => v,
        Err(e) => {
            point.release_checked()?;
            return Err(e);
        }
    };
    let result = Measurement { point, uncertainty };
    if let Err(e) = ck() {
        result.release_checked()?;
        return Err(e);
    }
    Ok(result)
}
#[cfg(all(test, feature = "numeric-unit-meas-local1"))]
#[path = "../../../tests/integration/exact_intervals_and_units.rs"]
mod exact_intervals_and_units;
