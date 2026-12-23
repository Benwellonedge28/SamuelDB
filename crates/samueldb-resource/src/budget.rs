//! Exact orthogonal checked resource dimensions and profile-local monotonic deadlines.
//! No sentinel, floating conversion, allocation, policy default or ambient clock.

use crate::{exhausted, overflow};
use samueldb_error::Result;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dimension {
    MemoryBytes,
    RetainedBytes,
    InputBytes,
    OutputBytes,
    BufferedRows,
    WorkUnits,
    NestingDepth,
    DurationTicks,
}

impl Dimension {
    const fn index(self) -> usize {
        match self {
            Self::MemoryBytes => 0,
            Self::RetainedBytes => 1,
            Self::InputBytes => 2,
            Self::OutputBytes => 3,
            Self::BufferedRows => 4,
            Self::WorkUnits => 5,
            Self::NestingDepth => 6,
            Self::DurationTicks => 7,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Quantities([u64; 8]);

impl Quantities {
    pub const ZERO: Self = Self([0; 8]);
    pub const fn get(self, dimension: Dimension) -> u64 {
        self.0[dimension.index()]
    }

    pub const fn with(self, dimension: Dimension, quantity: u64) -> Self {
        let mut values = self.0;
        values[dimension.index()] = quantity;
        Self(values)
    }

    pub fn checked_add(self, other: Self) -> Result<Self> {
        let mut out = [0; 8];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.0[i].checked_add(other.0[i]).ok_or_else(overflow)?;
        }
        Ok(Self(out))
    }

    pub fn checked_sub(self, other: Self) -> Result<Self> {
        let mut out = [0; 8];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.0[i].checked_sub(other.0[i]).ok_or_else(exhausted)?;
        }
        Ok(Self(out))
    }

    pub fn fits(self, bound: Self) -> bool {
        self.0.iter().zip(bound.0).all(|(x, limit)| *x <= limit)
    }
}

pub fn checked_host_len(value: u64) -> Result<usize> {
    usize::try_from(value).map_err(|_| overflow())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Deadlines {
    operation: u64,
    lifetime: Option<u64>,
}

impl Deadlines {
    pub fn from_relative(now: u64, duration: u64, lifetime: Option<u64>) -> Result<Self> {
        Ok(Self {
            operation: now.checked_add(duration).ok_or_else(overflow)?,
            lifetime,
        })
    }
    pub const fn operation(self) -> u64 {
        self.operation
    }
    pub const fn lifetime(self) -> Option<u64> {
        self.lifetime
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overflow_and_dimensions() {
        let memory = Quantities::ZERO.with(Dimension::MemoryBytes, u64::MAX);
        assert!(memory
            .checked_add(Quantities::ZERO.with(Dimension::MemoryBytes, 1))
            .is_err());
        assert!(!Quantities::ZERO
            .with(Dimension::OutputBytes, 1)
            .fits(memory));
        assert_eq!(memory.checked_sub(memory).unwrap(), Quantities::ZERO);
        assert!(Deadlines::from_relative(u64::MAX - 1, 2, None).is_err());
    }
}
