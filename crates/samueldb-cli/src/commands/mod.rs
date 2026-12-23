//! Exact closed two-token catalogue routing.
use crate::output::{CommandShape, ParseError};
mod backup;
mod cluster;
mod database;
mod diagnostics;
mod query;
mod restore;
mod schema;
mod status;
mod user;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Group {
    Backup,
    Cluster,
    Database,
    Diagnostics,
    Query,
    Restore,
    Schema,
    Status,
    User,
}
impl Group {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Backup => "backup",
            Self::Cluster => "cluster",
            Self::Database => "database",
            Self::Diagnostics => "diagnostics",
            Self::Query => "query",
            Self::Restore => "restore",
            Self::Schema => "schema",
            Self::Status => "status",
            Self::User => "user",
        }
    }
}
pub fn parse(tokens: &[&str]) -> Result<CommandShape, ParseError> {
    if tokens.len() != 2 {
        return Err(ParseError::WrongArity);
    }
    if tokens[0].len() > 11 {
        return Err(ParseError::UnknownGroup);
    }
    let group = match tokens[0].as_bytes() {
        b"backup" => Group::Backup,
        b"cluster" => Group::Cluster,
        b"database" => Group::Database,
        b"diagnostics" => Group::Diagnostics,
        b"query" => Group::Query,
        b"restore" => Group::Restore,
        b"schema" => Group::Schema,
        b"status" => Group::Status,
        b"user" => Group::User,
        _ => return Err(ParseError::UnknownGroup),
    };
    if tokens[1].len() != 8 || tokens[1].as_bytes() != b"describe" {
        return Err(ParseError::UnsupportedVerb);
    }
    Ok(match group {
        Group::Backup => backup::describe(),
        Group::Cluster => cluster::describe(),
        Group::Database => database::describe(),
        Group::Diagnostics => diagnostics::describe(),
        Group::Query => query::describe(),
        Group::Restore => restore::describe(),
        Group::Schema => schema::describe(),
        Group::Status => status::describe(),
        Group::User => user::describe(),
    })
}
