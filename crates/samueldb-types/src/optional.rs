//! Presence is distinct from the canonical scalar carrier. Omission is not a
//! nullable cell or an implicit default.

/// Missing remains a separate state for inspection; the first-profile full
/// row constructor requires an explicit value in every declared field.
#[derive(Debug)]
pub enum Presence<T> {
    Missing,
    Null,
    Present(T),
}
impl<T> Presence<T> {
    pub const fn is_missing(&self) -> bool {
        matches!(self, Self::Missing)
    }
    pub const fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }
    pub const fn as_ref(&self) -> Presence<&T> {
        match self {
            Self::Missing => Presence::Missing,
            Self::Null => Presence::Null,
            Self::Present(v) => Presence::Present(v),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_null_and_present_are_independent() {
        assert!(Presence::<bool>::Missing.is_missing());
        assert!(!Presence::<bool>::Null.is_missing());
        assert!(Presence::<bool>::Null.is_null());
        assert!(matches!(
            Presence::Present(false).as_ref(),
            Presence::Present(false)
        ));
    }
}
