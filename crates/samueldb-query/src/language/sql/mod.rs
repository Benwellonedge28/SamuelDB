//! Selected SQL0-Q0 or SQL-J1 local syntax facade; not an executor or alternate
//! authorization path. All parsed metadata is inert.
mod ast;
mod lexer;
mod parser;
pub(crate) mod validation;
pub use ast::{Atom, AtomKind, Expr, ExprKind, Identifier, Span};
#[cfg(feature = "sqlj1-local")]
pub use ast::{JoinKind, JoinRole, ParsedJoin, QualifiedField};
#[cfg(feature = "sql0-q0")]
pub use ast::{ParsedSql, Projection};
#[cfg(feature = "sql0-q0")]
pub use parser::parse_sql0;
#[cfg(feature = "sqlj1-local")]
pub use parser::parse_sqlj1;

use samueldb_error::{ErrorCode, G1vError, OperationPhase};

/// Bounded diagnostic: original byte span only, never SQL or values.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SqlError {
    Syntax(Span),
    Unsupported(Span),
    Resource(G1vError),
}

impl From<G1vError> for SqlError {
    fn from(value: G1vError) -> Self {
        Self::Resource(value)
    }
}
impl From<SqlError> for G1vError {
    fn from(value: SqlError) -> Self {
        match value {
            SqlError::Syntax(_) => {
                G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
            }
            SqlError::Unsupported(_) => {
                G1vError::refusal(ErrorCode::Unsupported, OperationPhase::Validation)
            }
            SqlError::Resource(e) => e,
        }
    }
}
