//! Exact two-field, profile-scoped inert seed table.
use crate::{ProfileSelector, Refusal, RegistrySelector};
pub(crate) fn seed(
    profile: ProfileSelector,
    registry: RegistrySelector,
) -> Result<[u64; 2], Refusal> {
    match (profile, registry) {
        (ProfileSelector::EmbeddedDev, RegistrySelector::Cfg0BudgetR1) => {
            Ok([67_108_864, 16_777_216])
        }
        _ => Err(Refusal::UnsupportedSelector),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_seed_and_no_fallback() {
        assert_eq!(
            seed(ProfileSelector::EmbeddedDev, RegistrySelector::Cfg0BudgetR1),
            Ok([67_108_864, 16_777_216])
        );
        assert_eq!(
            seed(ProfileSelector::Unsupported, RegistrySelector::Cfg0BudgetR1),
            Err(Refusal::UnsupportedSelector)
        );
        assert_eq!(
            seed(ProfileSelector::EmbeddedDev, RegistrySelector::Unsupported),
            Err(Refusal::UnsupportedSelector)
        );
    }
}
