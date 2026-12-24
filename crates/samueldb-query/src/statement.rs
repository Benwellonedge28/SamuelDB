//! Inert, borrowed native Q0 request and complete field-use inventory.
//! Never owns authority, source access, or result release.
use crate::{
    expression::{invalid, Operand, Predicate},
    parameter::{count, Argument, Domain},
    profile::Q0Intent,
};
use samueldb_error::Result;
use samueldb_model::{ModelKind, ObjectRef};
use samueldb_resource::{ChargedBuffer, RequestGrant};

pub struct Statement<'v, 'p, 'a> {
    pub(crate) object: &'v ObjectRef<'p, 'a>,
    pub(crate) projection: &'v [[u8; 16]],
    pub(crate) predicate: Option<&'v [Predicate<'v, 'a>]>,
    pub(crate) domains: &'v [Domain],
    pub(crate) arguments: &'v [Argument<'v, 'a>],
    _intent: Q0Intent,
    #[cfg(feature = "sql0-q0")]
    pub(crate) sql: Option<&'v crate::language::sql::ParsedSql<'v, 'a>>,
    #[cfg(feature = "sql0-q0")]
    pub(crate) sql_relation: Option<[u8; 16]>,
    #[cfg(feature = "sdl0-q0")]
    pub(crate) sdl: Option<&'v samueldb_language_api::LocalRead<'v, 'v>>,
    #[cfg(feature = "sdl0-q0")]
    pub(crate) sdl_relation: Option<[u8; 16]>,
    #[cfg(feature = "sdl0-q0")]
    pub(crate) named_arguments: &'v [crate::parameter::NamedArgument<'v, 'a>],
}

impl<'v, 'p, 'a> Statement<'v, 'p, 'a> {
    pub fn new(
        intent: Q0Intent,
        object: &'v ObjectRef<'p, 'a>,
        projection: &'v [[u8; 16]],
        predicate: Option<&'v [Predicate<'v, 'a>]>,
        domains: &'v [Domain],
        arguments: &'v [Argument<'v, 'a>],
    ) -> Result<Self> {
        if matches!(object, ObjectRef::Handle(h) if h.kind() != ModelKind::Relation)
            || projection.is_empty()
            || predicate.is_some_and(|nodes| nodes.is_empty())
            || (predicate.is_none() && (!domains.is_empty() || !arguments.is_empty()))
        {
            return Err(invalid());
        }
        Ok(Self {
            object,
            projection,
            predicate,
            domains,
            arguments,
            _intent: intent,
            #[cfg(feature = "sql0-q0")]
            sql: None,
            #[cfg(feature = "sql0-q0")]
            sql_relation: None,
            #[cfg(feature = "sdl0-q0")]
            sdl: None,
            #[cfg(feature = "sdl0-q0")]
            sdl_relation: None,
            #[cfg(feature = "sdl0-q0")]
            named_arguments: &[],
        })
    }

    /// Explicit narrow SQL bridge. The separate inert object selector and
    /// expected stable identity cannot authorize anything by themselves.
    /// They select a single owner-resolved descriptor on the original read;
    /// parsed FROM is never a catalog lookup key.
    #[cfg(feature = "sql0-q0")]
    pub fn from_sql0(
        object: &'v ObjectRef<'p, 'a>,
        expected_relation: [u8; 16],
        parsed: &'v crate::language::sql::ParsedSql<'v, 'a>,
        arguments: &'v [Argument<'v, 'a>],
    ) -> Result<Self> {
        if cfg!(any(
            feature = "sdl-k1-local",
            feature = "sqlj1-local",
            feature = "agg0-global",
            feature = "agg0-grouped",
            feature = "q0-order1",
            feature = "sdl0-q0"
        )) {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Unsupported,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        parsed
            .eligible_q0()
            .map_err(samueldb_error::G1vError::from)?;
        if expected_relation == [0; 16]
            || matches!(object, ObjectRef::Handle(h) if h.kind()!=ModelKind::Relation || h.id().bytes()!=expected_relation)
        {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        Ok(Self {
            object,
            projection: &[],
            predicate: None,
            domains: &[],
            arguments,
            _intent: Q0Intent::from_selector("q0-reference")?,
            sql: Some(parsed),
            sql_relation: Some(expected_relation),
            #[cfg(feature = "sdl0-q0")]
            sdl: None,
            #[cfg(feature = "sdl0-q0")]
            sdl_relation: None,
            #[cfg(feature = "sdl0-q0")]
            named_arguments: &[],
        })
    }

    /// Data-only SDL neutral ingress. A caller-created neutral record does
    /// not attest text parsing or operation authority. Query rechecks syntax
    /// ranges under its own attempt and authenticates the original descriptor.
    #[cfg(feature = "sdl0-q0")]
    pub fn from_sdl0_neutral(
        object: &'v ObjectRef<'p, 'a>,
        expected_relation: [u8; 16],
        neutral: &'v samueldb_language_api::LocalRead<'v, 'v>,
        named_arguments: &'v [crate::parameter::NamedArgument<'v, 'a>],
    ) -> Result<Self> {
        if cfg!(any(
            feature = "sdl-k1-local",
            feature = "sqlj1-local",
            feature = "agg0-global",
            feature = "agg0-grouped",
            feature = "q0-order1",
            feature = "sql0-q0"
        )) {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Unsupported,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        if expected_relation == [0; 16]
            || matches!(object,ObjectRef::Handle(h) if h.kind()!=ModelKind::Relation || h.id().bytes()!=expected_relation)
        {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        Ok(Self {
            object,
            projection: &[],
            predicate: None,
            domains: &[],
            arguments: &[],
            _intent: Q0Intent::from_selector("q0-reference")?,
            #[cfg(feature = "sql0-q0")]
            sql: None,
            #[cfg(feature = "sql0-q0")]
            sql_relation: None,
            sdl: Some(neutral),
            sdl_relation: Some(expected_relation),
            named_arguments,
        })
    }

    /// Syntax-only collection, without looking up a single descriptor field.
    /// Security will authorize all of these purposes before structural
    /// resolution; a false runtime branch cannot hide a field-use request.
    pub(crate) fn field_uses(
        &self,
        grant: &mut RequestGrant<'a>,
    ) -> Result<FieldManifest<'_, 'v, 'p, 'a>> {
        for (i, id) in self.projection.iter().enumerate() {
            grant.consume_work(1)?;
            if *id == [0; 16] {
                return Err(invalid());
            }
            for prior in &self.projection[..i] {
                grant.consume_work(1)?;
                if prior == id {
                    return Err(invalid());
                }
            }
        }
        // First pass counts occurrences as a checked structural upper bound.
        // Second pass retains each distinct field once, in encounter order.
        let nodes = self.predicate.unwrap_or_default();
        let mut bound = 0u64;
        for n in nodes {
            grant.consume_work(1)?;
            for op in operands(*n).into_iter().flatten() {
                if matches!(op, Operand::Field(_)) {
                    bound = bound.checked_add(1).ok_or_else(|| {
                        samueldb_error::G1vError::checked_bound_overflow(
                            samueldb_error::OperationPhase::Admission,
                        )
                    })?;
                }
            }
        }
        let mut predicate = grant.try_retained_vector::<[u8; 16]>(bound)?;
        for n in nodes {
            grant.consume_work(1)?;
            for op in operands(*n).into_iter().flatten() {
                if let Operand::Field(id) = op {
                    if id == [0; 16] {
                        return Err(invalid());
                    }
                    let mut seen = false;
                    for prior in predicate.as_slice() {
                        grant.consume_work(1)?;
                        seen |= *prior == id;
                    }
                    if !seen {
                        predicate.try_push(id)?;
                    }
                }
            }
        }
        Ok(FieldManifest {
            statement: self,
            predicate,
        })
    }
}
fn operands<'v, 'a>(node: Predicate<'v, 'a>) -> [Option<Operand<'v, 'a>>; 2] {
    match node {
        Predicate::Bool(a) | Predicate::IsNull(a, _) => [Some(a), None],
        Predicate::Compare(_, a, b) => [Some(a), Some(b)],
        _ => [None, None],
    }
}

/// Structural role inventory; independent of all Security permission objects.
pub(crate) struct FieldManifest<'s, 'v, 'p, 'a> {
    pub(crate) statement: &'s Statement<'v, 'p, 'a>,
    predicate: ChargedBuffer<'a, Vec<[u8; 16]>>,
}

impl<'v, 'a> FieldManifest<'_, 'v, '_, 'a> {
    pub(crate) fn projection(&self) -> &'v [[u8; 16]] {
        self.statement.projection
    }
    pub(crate) fn predicate(&self) -> &[[u8; 16]] {
        self.predicate.as_slice()
    }
    pub(crate) fn into_predicate_fields(self) -> ChargedBuffer<'a, Vec<[u8; 16]>> {
        self.predicate
    }
    pub(crate) fn release_checked(self) -> Result<()> {
        self.predicate.release_checked()
    }
    pub(crate) fn projection_len(&self) -> Result<u64> {
        count(self.projection().len())
    }
    pub(crate) fn same_ledger(&self, grant: &RequestGrant<'a>) -> bool {
        self.predicate.same_ledger(grant)
    }
}

/// Inert single-relation typed ordered request. Exact Integer ascending,
/// Null last, stable encounter ties; no alternate comparator or LIMIT.
/// A finite capacity is an admitted physical resource hint, never semantic
/// truncation. Output entitlement transfers existing charge, not new quota.
#[cfg(feature = "q0-order1")]
pub struct Order1Statement<'q, 'h, 'a> {
    pub(crate) typed: Statement<'q, 'h, 'a>,
    pub(crate) ranking: [u8; 16],
    pub(crate) stage_capacity: u64,
    pub(crate) output_entitlement: samueldb_resource::Quantities,
    _intent: crate::Order1Intent,
}
#[cfg(feature = "q0-order1")]
impl<'q, 'h, 'a> Order1Statement<'q, 'h, 'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        intent: crate::Order1Intent,
        object: &'q ObjectRef<'h, 'a>,
        ranking: [u8; 16],
        projection: &'q [[u8; 16]],
        predicate: Option<&'q [Predicate<'q, 'a>]>,
        domains: &'q [Domain],
        arguments: &'q [Argument<'q, 'a>],
        stage_capacity: u64,
        output_entitlement: samueldb_resource::Quantities,
    ) -> Result<Self> {
        if cfg!(any(
            feature = "sdl-k1-local",
            feature = "sqlj1-local",
            feature = "agg0-global",
            feature = "agg0-grouped",
            feature = "sdl0-q0",
            feature = "sql0-q0"
        )) {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Unsupported,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        if ranking == [0; 16] {
            return Err(invalid());
        }
        let typed = Statement::new(
            Q0Intent::from_selector("q0-reference")?,
            object,
            projection,
            predicate,
            domains,
            arguments,
        )?;
        Ok(Self {
            typed,
            ranking,
            stage_capacity,
            output_entitlement,
            _intent: intent,
        })
    }
}

/// An explicit positional reducer, never a source field projection or callable.
#[cfg(any(feature = "agg0-global", feature = "agg0-grouped"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agg0Reducer {
    CountRows,
    CountField([u8; 16]),
    SumInteger([u8; 16]),
}

#[cfg(any(feature = "agg0-global", feature = "agg0-grouped"))]
impl Agg0Reducer {
    pub(crate) fn field(self) -> Option<[u8; 16]> {
        match self {
            Self::CountRows => None,
            Self::CountField(id) | Self::SumInteger(id) => Some(id),
        }
    }
}

/// New inert typed request; no predicate, ordinary projection, SQL/SDL or
/// implicit permission. Repeated reducers remain distinct ordered outputs.
#[cfg(feature = "agg0-global")]
pub struct Agg0Statement<'q, 'h, 'a> {
    pub(crate) object: &'q ObjectRef<'h, 'a>,
    pub(crate) reducers: &'q [Agg0Reducer],
    _intent: crate::Agg0Intent,
}
#[cfg(feature = "agg0-global")]
impl<'q, 'h, 'a> Agg0Statement<'q, 'h, 'a> {
    pub fn new(
        intent: crate::Agg0Intent,
        object: &'q ObjectRef<'h, 'a>,
        reducers: &'q [Agg0Reducer],
    ) -> Result<Self> {
        if cfg!(any(
            feature = "sdl-k1-local",
            feature = "sqlj1-local",
            feature = "agg0-grouped",
            feature = "q0-order1",
            feature = "sdl0-q0",
            feature = "sql0-q0"
        )) {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Unsupported,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        if reducers.is_empty()
            || matches!(object,ObjectRef::Handle(h) if h.kind()!=ModelKind::Relation)
        {
            return Err(invalid());
        }
        Ok(Self {
            object,
            reducers,
            _intent: intent,
        })
    }

    /// Collect unique operand IDs without examining owner metadata. CountRows
    /// requests zero operands. Every nonzero ID is still untrusted until the
    /// owner preauthorizes its exact aggregate purpose.
    pub(crate) fn operands(
        &self,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<[u8; 16]>>> {
        aggregate_operands(self.reducers, g)
    }
}

#[cfg(any(feature = "agg0-global", feature = "agg0-grouped"))]
fn aggregate_operands<'a>(
    reducers: &[Agg0Reducer],
    g: &mut RequestGrant<'a>,
) -> Result<ChargedBuffer<'a, Vec<[u8; 16]>>> {
    let mut bound = 0usize;
    for reducer in reducers {
        g.consume_work(1)?;
        if let Some(id) = reducer.field() {
            if id == [0; 16] {
                return Err(invalid());
            }
            bound = bound.checked_add(1).ok_or_else(|| {
                samueldb_error::G1vError::checked_bound_overflow(
                    samueldb_error::OperationPhase::Admission,
                )
            })?;
        }
    }
    let mut fields = g.try_retained_vector(count(bound)?)?;
    let populated = (|| {
        for reducer in reducers {
            g.consume_work(1)?;
            if let Some(id) = reducer.field() {
                let mut seen = false;
                for prior in fields.as_slice() {
                    g.consume_work(1)?;
                    if *prior == id {
                        seen = true;
                        break;
                    }
                }
                if !seen {
                    fields.try_push(id)?;
                }
            }
        }
        Ok(())
    })();
    match populated {
        Ok(()) => Ok(fields),
        Err(e) => fields.release_checked().and(Err(e)),
    }
}

/// Inert grouped request. The explicit capacity is a per-attempt resource
/// hint, not a database limit, and must be measured/reserved before scan.
#[cfg(feature = "agg0-grouped")]
pub struct Group0Statement<'q, 'h, 'a> {
    pub(crate) object: &'q ObjectRef<'h, 'a>,
    pub(crate) key: [u8; 16],
    pub(crate) reducers: &'q [Agg0Reducer],
    pub(crate) group_capacity: u64,
    _intent: crate::Group0Intent,
}
#[cfg(feature = "agg0-grouped")]
impl<'q, 'h, 'a> Group0Statement<'q, 'h, 'a> {
    pub fn new(
        intent: crate::Group0Intent,
        object: &'q ObjectRef<'h, 'a>,
        key: [u8; 16],
        reducers: &'q [Agg0Reducer],
        group_capacity: u64,
    ) -> Result<Self> {
        if cfg!(any(
            feature = "sdl-k1-local",
            feature = "sqlj1-local",
            feature = "agg0-global",
            feature = "q0-order1",
            feature = "sdl0-q0",
            feature = "sql0-q0"
        )) {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Unsupported,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        if key == [0; 16]
            || reducers.is_empty()
            || matches!(object,ObjectRef::Handle(h) if h.kind()!=ModelKind::Relation)
        {
            return Err(invalid());
        }
        Ok(Self {
            object,
            key,
            reducers,
            group_capacity,
            _intent: intent,
        })
    }
    pub(crate) fn operands(
        &self,
        g: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<[u8; 16]>>> {
        aggregate_operands(self.reducers, g)
    }
}

/// Explicit two owner selectors and stable logical identities, paired with
/// the inert complete SQL-J1 grammar. Neither parsed FROM nor an alias
/// authorizes or performs namespace lookup. Same object IDs in two roles
/// remain distinct even when handles/descriptor bytes agree.
#[cfg(feature = "sqlj1-local")]
pub struct SqlJ1Statement<'q, 'h, 'a> {
    pub(crate) left: &'q ObjectRef<'h, 'a>,
    pub(crate) right: &'q ObjectRef<'h, 'a>,
    pub(crate) left_expected: [u8; 16],
    pub(crate) right_expected: [u8; 16],
    pub(crate) parsed: &'q crate::language::sql::ParsedJoin<'q, 'a>,
    pub(crate) arguments: &'q [Argument<'q, 'a>],
}
#[cfg(feature = "sqlj1-local")]
impl<'q, 'h, 'a> SqlJ1Statement<'q, 'h, 'a> {
    pub fn new(
        left: &'q ObjectRef<'h, 'a>,
        left_expected: [u8; 16],
        right: &'q ObjectRef<'h, 'a>,
        right_expected: [u8; 16],
        parsed: &'q crate::language::sql::ParsedJoin<'q, 'a>,
        arguments: &'q [Argument<'q, 'a>],
    ) -> Result<Self> {
        if cfg!(any(
            feature = "sdl-k1-local",
            feature = "sql0-q0",
            feature = "sdl0-q0",
            feature = "agg0-global",
            feature = "agg0-grouped",
            feature = "q0-order1"
        )) {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Unsupported,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        parsed
            .eligible_local()
            .map_err(samueldb_error::G1vError::from)?;
        if left_expected == [0; 16]
            || right_expected == [0; 16]
            || matches!(left,ObjectRef::Handle(h) if h.kind()!=ModelKind::Relation || h.id().bytes()!=left_expected)
            || matches!(right,ObjectRef::Handle(h) if h.kind()!=ModelKind::Relation || h.id().bytes()!=right_expected)
        {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        Ok(Self {
            left,
            right,
            left_expected,
            right_expected,
            parsed,
            arguments,
        })
    }
}

/// Inert exact one-point request. The host's independent selector and
/// expected stable ID constrain the owner but never authorize any data.
#[cfg(feature = "sdl-k1-local")]
pub struct K1Statement<'v, 'a> {
    pub(crate) expected_id: [u8; 16],
    pub(crate) lookup: &'v samueldb_language_api::LocalLookup<'v>,
    pub(crate) arguments: &'v [crate::parameter::NamedArgument<'v, 'a>],
    _intent: crate::profile::K1Intent,
}
#[cfg(feature = "sdl-k1-local")]
impl<'v, 'a> K1Statement<'v, 'a> {
    pub fn from_sdl_k1_neutral(
        intent: crate::profile::K1Intent,
        expected_id: [u8; 16],
        lookup: &'v samueldb_language_api::LocalLookup<'v>,
        arguments: &'v [crate::parameter::NamedArgument<'v, 'a>],
    ) -> Result<Self> {
        if cfg!(any(
            feature = "sql0-q0",
            feature = "sdl0-q0",
            feature = "agg0-global",
            feature = "agg0-grouped",
            feature = "q0-order1",
            feature = "sqlj1-local"
        )) {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Unsupported,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        if expected_id == [0; 16] || expected_id == 1_u128.to_be_bytes() {
            return Err(samueldb_error::G1vError::refusal(
                samueldb_error::ErrorCode::Denied,
                samueldb_error::OperationPhase::Scope,
            ));
        }
        Ok(Self {
            expected_id,
            lookup,
            arguments,
            _intent: intent,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::expression::CompareOp;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::{CheckedText, DeclaredType, Value};
    #[test]
    fn collects_all_roles_before_binding_guarded_or_repeated_references() {
        let q = Quantities::ZERO
            .with(Dimension::MemoryBytes, 10000)
            .with(Dimension::RetainedBytes, 10000)
            .with(Dimension::WorkUnits, 1000)
            .with(Dimension::InputBytes, 1000);
        let owner = ResourceLedger::new(q);
        let mut grant = owner.admit(Estimate::known(q)).unwrap();
        let object = ObjectRef::ExactName(CheckedText::from_str("one", &mut grant).unwrap());
        let projection = [[4; 16], [2; 16]];
        let d = Domain {
            declared: DeclaredType::Boolean,
            nullable: false,
        };
        let no = Value::Boolean(false);
        let predicate = [
            Predicate::Bool(Operand::Literal(d, &no)),
            Predicate::Compare(
                CompareOp::Eq,
                Operand::Field([3; 16]),
                Operand::Field([1; 16]),
            ),
            Predicate::And(0, 1),
            Predicate::IsNull(Operand::Field([3; 16]), false),
            Predicate::Or(2, 3),
        ];
        let intent = Q0Intent::from_selector("q0-reference").unwrap();
        let s = Statement::new(intent, &object, &projection, Some(&predicate), &[], &[]).unwrap();
        let m = s.field_uses(&mut grant).unwrap();
        assert_eq!(m.projection(), &projection);
        assert_eq!(m.predicate(), &[[3; 16], [1; 16]]);
        m.release_checked().unwrap();
        let duplicate = [[4; 16], [4; 16]];
        let s = Statement::new(intent, &object, &duplicate, None, &[], &[]).unwrap();
        assert!(s.field_uses(&mut grant).is_err());
        let bad = [[0; 16]];
        let s = Statement::new(intent, &object, &bad, None, &[], &[]).unwrap();
        assert!(s.field_uses(&mut grant).is_err());
        assert!(Statement::new(intent, &object, &[], None, &[], &[]).is_err());
        assert!(Statement::new(intent, &object, &projection, None, &[d], &[]).is_err());
    }
}
