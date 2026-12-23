//! W1 same-grant inert lowering, with no dispatch or typed effects.
use crate::ParsedWrite;
use samueldb_language_api::{Diagnostic, SyntaxView, WriteExtra, WriteShape};
use samueldb_resource::RequestGrant;
impl<'s, 'g> ParsedWrite<'s, 'g> {
    pub fn lower<'a>(
        &'a self,
        g: &mut RequestGrant<'g>,
    ) -> core::result::Result<SyntaxView<'a, 's, WriteShape<'s>, WriteExtra<'s>>, Diagnostic<'s>>
    {
        self.syntax.lower(g)
    }
}
#[cfg(all(test, feature = "sdl-w1-syntax"))]
#[path = "../../../../../tests/integration/typed_language_effects.rs"]
mod typed_language_effects;
