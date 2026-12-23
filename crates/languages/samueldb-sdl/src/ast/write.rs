//! Private sealed write AST envelope maintains the Resource-owned backing.
use crate::ParsedSyntax;
use samueldb_language_api::{WriteExtra, WriteShape};
pub struct ParsedWrite<'s, 'g> {
    pub(crate) syntax: ParsedSyntax<'s, 'g, WriteShape<'s>, WriteExtra<'s>>,
}
impl ParsedWrite<'_, '_> {
    pub fn release_checked(self) -> samueldb_error::Result<()> {
        self.syntax.release_checked()
    }
}
