// Independent private expression leaf draft for existing
// crates/samueldb-query/src/expression.rs, R164 Q0 only. Not repository source,
// graph activation, executable Query, binding, authorization or release proof.
// All fields and branches MUST already have been bound/authorized before this
// helper is invoked. These functions neither expose a callback API nor mint
// a validated expression: the final private evaluator owns invocation.

use core::{borrow::Borrow, cmp::Ordering};
use samueldb_error::{ErrorCode, G1vError, OperationPhase, Result};
use samueldb_numeric::{decimal_cmp, integer_cmp, rational_cmp};
use samueldb_resource::RequestGrant;
use samueldb_types::{DeclaredType, Value};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Truth {
    True,
    False,
    Unknown,
}
impl Truth {
    fn from_bool(v: bool) -> Self {
        if v {
            Self::True
        } else {
            Self::False
        }
    }
    pub(crate) fn not(self) -> Self {
        match self {
            Self::True => Self::False,
            Self::False => Self::True,
            Self::Unknown => Self::Unknown,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompareOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

pub(crate) fn invalid() -> G1vError {
    G1vError::refusal(ErrorCode::InvalidValue, OperationPhase::Validation)
}

// The caller supplies the *bound* exact declared domain, including typed Null.
// Public raw operands do not supply executable type/field authority.
fn validate(ty: DeclaredType, value: &Value<'_>) -> Result<()> {
    if value.declared_type().is_some_and(|observed| observed != ty) {
        return Err(invalid());
    }
    Ok(())
}
pub(crate) fn compare(
    ty: DeclaredType,
    op: CompareOp,
    a: &Value<'_>,
    b: &Value<'_>,
    g: &mut RequestGrant<'_>,
) -> Result<Truth> {
    g.consume_work(1)?;
    // Check compatibility BEFORE Null produces Unknown. This is an independent
    // internal guard, not a replacement for full pre-scan binding.
    validate(ty, a)?;
    validate(ty, b)?;
    if ty == DeclaredType::Boolean && !matches!(op, CompareOp::Eq | CompareOp::Ne) {
        return Err(invalid());
    }
    if matches!(a, Value::Null) || matches!(b, Value::Null) {
        return Ok(Truth::Unknown);
    }
    let order = match (a, b) {
        (Value::Boolean(a), Value::Boolean(b)) => a.cmp(b),
        (Value::Integer(a), Value::Integer(b)) => integer_cmp(a, b, g)?,
        (Value::Decimal(a), Value::Decimal(b)) => decimal_cmp(a, b, g)?,
        (Value::Rational(a), Value::Rational(b)) => rational_cmp(a, b, g)?,
        (Value::Text(a), Value::Text(b)) => compare_octets(a.as_bytes(), b.as_bytes(), g)?,
        (Value::Bytes(a), Value::Bytes(b)) => compare_octets(a.as_bytes(), b.as_bytes(), g)?,
        _ => return Err(invalid()),
    };
    Ok(Truth::from_bool(match op {
        CompareOp::Eq => order == Ordering::Equal,
        CompareOp::Ne => order != Ordering::Equal,
        CompareOp::Lt => order == Ordering::Less,
        CompareOp::Le => order != Ordering::Greater,
        CompareOp::Gt => order == Ordering::Greater,
        CompareOp::Ge => order != Ordering::Less,
    }))
}
fn compare_octets(a: &[u8], b: &[u8], g: &mut RequestGrant<'_>) -> Result<Ordering> {
    let n = u64::try_from(a.len().min(b.len()))
        .map_err(|_| G1vError::checked_bound_overflow(OperationPhase::Admission))?;
    g.consume_work(n)?;
    Ok(a.cmp(b))
}
pub(crate) fn bool_value(value: &Value<'_>, g: &mut RequestGrant<'_>) -> Result<Truth> {
    g.consume_work(1)?;
    match value {
        Value::Boolean(v) => Ok(Truth::from_bool(*v)),
        Value::Null => Ok(Truth::Unknown),
        _ => Err(invalid()),
    }
}
pub(crate) fn is_null(value: &Value<'_>, negate: bool, g: &mut RequestGrant<'_>) -> Result<Truth> {
    g.consume_work(1)?;
    Ok(Truth::from_bool(matches!(value, Value::Null) != negate))
}
// These private scheduling helpers are for executor-internal frozen evaluation
// only; no external functions/comparator/term may be supplied to Query.
pub(crate) fn and(left: Truth, right: impl FnOnce() -> Result<Truth>) -> Result<Truth> {
    match left {
        Truth::False => Ok(Truth::False),
        Truth::True => right(),
        Truth::Unknown => match right()? {
            Truth::False => Ok(Truth::False),
            _ => Ok(Truth::Unknown),
        },
    }
}
pub(crate) fn or(left: Truth, right: impl FnOnce() -> Result<Truth>) -> Result<Truth> {
    match left {
        Truth::True => Ok(Truth::True),
        Truth::False => right(),
        Truth::Unknown => match right()? {
            Truth::True => Ok(Truth::True),
            _ => Ok(Truth::Unknown),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use samueldb_numeric::{BigDecimal, BigInt, BigRational};
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::{CheckedBytes, CheckedText};
    fn bound() -> Quantities {
        Quantities::ZERO
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::InputBytes, 10000)
            .with(Dimension::WorkUnits, 100000)
    }
    #[test]
    fn independent_truth_table_and_reachable_error() {
        use Truth::*;
        let vals = [True, False, Unknown];
        let and_expected = [
            [True, False, Unknown],
            [False, False, False],
            [Unknown, False, Unknown],
        ];
        let or_expected = [
            [True, True, True],
            [True, False, Unknown],
            [True, Unknown, Unknown],
        ];
        let not_expected = [False, True, Unknown];
        for (i, &a) in vals.iter().enumerate() {
            assert_eq!(a.not(), not_expected[i]);
            for (j, &b) in vals.iter().enumerate() {
                assert_eq!(and(a, || Ok(b)).unwrap(), and_expected[i][j]);
                assert_eq!(or(a, || Ok(b)).unwrap(), or_expected[i][j]);
            }
        }
        // Error-producing closures are TEST ONLY internal instrumentation. No
        // externally callable synthetic function is added to Q0's expression set.
        assert_eq!(and(False, || panic!("unreachable RHS")).unwrap(), False);
        assert_eq!(or(True, || panic!("unreachable RHS")).unwrap(), True);
        assert_eq!(
            and(Unknown, || Err(invalid())).unwrap_err().code(),
            ErrorCode::InvalidValue
        );
        assert_eq!(
            or(Unknown, || Err(invalid())).unwrap_err().code(),
            ErrorCode::InvalidValue
        );
    }
    #[test]
    fn exact_values_null_and_refused_type_mismatch() {
        let owner = ResourceLedger::new(bound());
        let mut g = owner.admit(Estimate::known(bound())).unwrap();
        let a = Value::Integer(BigInt::from_i64(9007199254740993, &mut g).unwrap());
        let b = Value::Integer(BigInt::from_i64(9007199254740992, &mut g).unwrap());
        for (op, expected) in [
            (CompareOp::Eq, false),
            (CompareOp::Ne, true),
            (CompareOp::Lt, false),
            (CompareOp::Le, false),
            (CompareOp::Gt, true),
            (CompareOp::Ge, true),
        ] {
            assert_eq!(
                compare(DeclaredType::Integer, op, &a, &b, &mut g).unwrap(),
                Truth::from_bool(expected)
            );
        }
        let n = Value::Null;
        assert_eq!(
            compare(DeclaredType::Integer, CompareOp::Eq, &a, &n, &mut g).unwrap(),
            Truth::Unknown
        );
        assert!(compare(
            DeclaredType::Integer,
            CompareOp::Eq,
            &Value::Boolean(true),
            &n,
            &mut g
        )
        .is_err());
        assert!(compare(DeclaredType::Boolean, CompareOp::Lt, &n, &n, &mut g).is_err());
        assert_eq!(bool_value(&n, &mut g).unwrap(), Truth::Unknown);
        assert_eq!(is_null(&n, false, &mut g).unwrap(), Truth::True);
        assert_eq!(is_null(&a, true, &mut g).unwrap(), Truth::True);
        let t = Value::Text(CheckedText::from_str("é", &mut g).unwrap());
        let t2 = Value::Text(CheckedText::from_str("e\u{301}", &mut g).unwrap());
        let bytes = Value::Bytes(CheckedBytes::from_bytes(b"\xc3\xa9", &mut g).unwrap());
        assert_eq!(
            compare(DeclaredType::Text, CompareOp::Gt, &t, &t2, &mut g).unwrap(),
            Truth::True
        );
        assert!(compare(DeclaredType::Text, CompareOp::Eq, &t, &bytes, &mut g).is_err());
        let b2 = Value::Bytes(CheckedBytes::from_bytes(b"\xff", &mut g).unwrap());
        assert_eq!(
            compare(DeclaredType::Bytes, CompareOp::Lt, &bytes, &b2, &mut g).unwrap(),
            Truth::True
        );
        let one = BigInt::from_i64(1, &mut g).unwrap();
        let two = BigInt::from_i64(2, &mut g).unwrap();
        let three = BigInt::from_i64(3, &mut g).unwrap();
        let r1 = Value::Rational(BigRational::new(&one, &three, &mut g).unwrap());
        let r2 = Value::Rational(BigRational::new(&one, &two, &mut g).unwrap());
        assert_eq!(
            compare(DeclaredType::Rational, CompareOp::Lt, &r1, &r2, &mut g).unwrap(),
            Truth::True
        );
        let ten = BigInt::from_i64(10, &mut g).unwrap();
        let exp = BigInt::from_i64(-1, &mut g).unwrap();
        let zero = BigInt::zero();
        let d1 = Value::Decimal(BigDecimal::new(&ten, &exp, &mut g).unwrap());
        let d2 = Value::Decimal(BigDecimal::new(&one, &zero, &mut g).unwrap());
        assert_eq!(
            compare(DeclaredType::Decimal, CompareOp::Eq, &d1, &d2, &mut g).unwrap(),
            Truth::True
        );
        let mut no_work = owner.admit(Estimate::known(Quantities::ZERO)).unwrap();
        assert_eq!(
            compare(DeclaredType::Integer, CompareOp::Eq, &a, &b, &mut no_work)
                .unwrap_err()
                .code(),
            ErrorCode::ResourceExhausted
        );
    }
}

// Borrowed immutable input syntax: postorder predicate tree. Every child must
// be the immediately preceding subtree(s), so no cycles or shared subtrees.
// Field roles are inert stable IDs from a previously checked projection of
// the owner descriptor; this module does not authorize those slots.
use crate::parameter::{count, Domain, FrozenParameters};
use samueldb_resource::{ChargedBuffer, Dimension};
#[derive(Clone, Copy)]
pub enum Operand<'v, 'a> {
    Field([u8; 16]),
    Parameter(u64),
    Literal(Domain, &'v Value<'a>),
}
#[derive(Clone, Copy)]
pub enum Predicate<'v, 'a> {
    Bool(Operand<'v, 'a>),
    Compare(CompareOp, Operand<'v, 'a>, Operand<'v, 'a>),
    IsNull(Operand<'v, 'a>, bool),
    Not(usize),
    And(usize, usize),
    Or(usize, usize),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FieldBinding {
    pub(crate) id: [u8; 16],
    pub(crate) domain: Domain,
}
#[derive(Clone, Copy)]
struct Subtree {
    root: usize,
    depth: u64,
}
pub(crate) struct CheckedExpression<'v, 'a> {
    nodes: &'v [Predicate<'v, 'a>],
    fields: &'v [FieldBinding],
    parameters: FrozenParameters<'v, 'a>,
    depth: u64,
}
fn exhausted() -> G1vError {
    G1vError::budget_exceeded(OperationPhase::Admission)
}
impl<'v, 'a> CheckedExpression<'v, 'a> {
    pub(crate) fn check(
        nodes: &'v [Predicate<'v, 'a>],
        fields: &'v [FieldBinding],
        parameters: FrozenParameters<'v, 'a>,
        grant: &mut RequestGrant<'a>,
    ) -> Result<Self> {
        if nodes.is_empty() {
            return Err(invalid());
        }
        for (i, field) in fields.iter().enumerate() {
            grant.consume_work(1)?;
            if field.id == [0; 16] {
                return Err(invalid());
            }
            for prev in &fields[..i] {
                grant.consume_work(1)?;
                if prev.id == field.id {
                    return Err(invalid());
                }
            }
        }
        let mut stack: ChargedBuffer<Vec<Subtree>> =
            grant.try_retained_vector(count(nodes.len())?)?;
        let mut seen = grant.try_retained_vector::<bool>(count(parameters.len())?)?;
        for _ in 0..parameters.len() {
            grant.consume_work(1)?;
            seen.try_push(false)?;
        }
        for (i, node) in nodes.iter().enumerate() {
            grant.consume_work(1)?;
            let mut domain = |op: Operand<'v, 'a>| -> Result<Domain> {
                grant.consume_work(1)?;
                match op {
                    Operand::Field(id) => {
                        for f in fields {
                            grant.consume_work(1)?;
                            if f.id == id {
                                return Ok(f.domain);
                            }
                        }
                        Err(invalid())
                    }
                    Operand::Literal(d, v) => {
                        if !v.same_ledger(grant) {
                            return Err(G1vError::refusal(
                                ErrorCode::Denied,
                                OperationPhase::Scope,
                            ));
                        }
                        d.validate(v)?;
                        Ok(d)
                    }
                    Operand::Parameter(slot) => {
                        let (d, _) = parameters.get(slot)?;
                        let i = usize::try_from(slot - 1).map_err(|_| invalid())?;
                        *seen.as_mut_slice().get_mut(i).ok_or_else(invalid)? = true;
                        Ok(d)
                    }
                }
            };
            let depth = match *node {
                Predicate::Bool(a) => {
                    if domain(a)?.declared != DeclaredType::Boolean {
                        return Err(invalid());
                    }
                    1
                }
                Predicate::Compare(op, a, b) => {
                    let a = domain(a)?;
                    let b = domain(b)?;
                    if a.declared != b.declared
                        || (a.declared == DeclaredType::Boolean
                            && !matches!(op, CompareOp::Eq | CompareOp::Ne))
                    {
                        return Err(invalid());
                    }
                    1
                }
                Predicate::IsNull(a, _) => {
                    domain(a)?;
                    1
                }
                Predicate::Not(a) => {
                    let x = stack.as_slice().last().ok_or_else(invalid)?;
                    if x.root != a {
                        return Err(invalid());
                    }
                    let d = x.depth.checked_add(1).ok_or_else(exhausted)?;
                    stack.truncate(stack.as_slice().len() - 1);
                    d
                }
                Predicate::And(a, b) | Predicate::Or(a, b) => {
                    let n = stack.as_slice().len();
                    if n < 2 {
                        return Err(invalid());
                    }
                    let l = &stack.as_slice()[n - 2];
                    let r = &stack.as_slice()[n - 1];
                    if l.root != a || r.root != b {
                        return Err(invalid());
                    }
                    let d = l.depth.max(r.depth).checked_add(1).ok_or_else(exhausted)?;
                    stack.truncate(n - 2);
                    d
                }
            };
            if depth > grant.held().get(Dimension::NestingDepth) {
                return Err(exhausted());
            }
            stack.try_push(Subtree { root: i, depth })?;
        }
        if stack.as_slice().len() != 1 {
            return Err(invalid());
        }
        for used in seen.as_slice() {
            grant.consume_work(1)?;
            if !used {
                return Err(invalid());
            }
        }
        let depth = stack.as_slice()[0].depth;
        stack.release_checked().and(seen.release_checked())?;
        Ok(Self {
            nodes,
            fields,
            parameters,
            depth,
        })
    }
    /// Complete stable field-use inventory, lexical (left-before-right)
    /// occurrence order. The structural binding is not Security authority.
    pub(crate) fn referenced_fields(
        &self,
        grant: &mut RequestGrant<'a>,
    ) -> Result<ChargedBuffer<'a, Vec<[u8; 16]>>> {
        let mut out = grant.try_retained_vector(count(self.fields.len())?)?;
        for node in self.nodes {
            grant.consume_work(1)?;
            let mut observe = |operand: Operand<'v, 'a>| -> Result<()> {
                if let Operand::Field(id) = operand {
                    for prev in out.as_slice() {
                        grant.consume_work(1)?;
                        if *prev == id {
                            return Ok(());
                        }
                    }
                    out.try_push(id)?;
                }
                Ok(())
            };
            match *node {
                Predicate::Bool(a) | Predicate::IsNull(a, _) => observe(a)?,
                Predicate::Compare(_, a, b) => {
                    observe(a)?;
                    observe(b)?;
                }
                _ => {}
            }
        }
        Ok(out)
    }
    fn resolve<'r, R: Borrow<Value<'a>>>(
        &'r self,
        op: Operand<'v, 'a>,
        row: &'r [R],
        grant: &mut RequestGrant<'a>,
    ) -> Result<(Domain, &'r Value<'a>)> {
        match op {
            Operand::Field(id) => {
                for (i, f) in self.fields.iter().enumerate() {
                    grant.consume_work(1)?;
                    if f.id == id {
                        return Ok((f.domain, row.get(i).ok_or_else(invalid)?.borrow()));
                    }
                }
                Err(invalid())
            }
            Operand::Literal(d, v) => Ok((d, v)),
            Operand::Parameter(s) => self.parameters.get(s),
        }
    }
    // Exact iterative DFS, using original grant-charged frame stack, no recursion.
    pub(crate) fn evaluate<R: Borrow<Value<'a>>>(
        &self,
        row: &[R],
        grant: &mut RequestGrant<'a>,
    ) -> Result<Truth> {
        if row.len() != self.fields.len() {
            return Err(invalid());
        }
        for (d, v) in self.fields.iter().zip(row) {
            let v = v.borrow();
            grant.consume_work(1)?;
            d.domain.validate(v)?;
            if !v.same_ledger(grant) {
                return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
            }
        }
        #[derive(Clone, Copy)]
        enum Frame {
            Enter(usize),
            Not,
            LeftAnd(usize),
            LeftOr(usize),
            RightAnd(Truth),
            RightOr(Truth),
        }
        if self.depth > grant.held().get(Dimension::NestingDepth) {
            return Err(exhausted());
        }
        // Original parameter/literal owners still have to match the evaluation grant.
        self.parameters.check_owners(grant)?;
        for node in self.nodes {
            grant.consume_work(1)?;
            let check = |op: Operand<'v, 'a>| -> Result<()> {
                if let Operand::Literal(_, v) = op {
                    if !v.same_ledger(grant) {
                        return Err(G1vError::refusal(ErrorCode::Denied, OperationPhase::Scope));
                    }
                }
                Ok(())
            };
            match *node {
                Predicate::Bool(a) | Predicate::IsNull(a, _) => check(a)?,
                Predicate::Compare(_, a, b) => {
                    check(a)?;
                    check(b)?;
                }
                _ => {}
            }
        }
        let mut stack = grant.try_retained_vector::<Frame>(self.depth)?;
        stack.try_push(Frame::Enter(self.nodes.len() - 1))?;
        let mut value = Truth::Unknown;
        while let Some(frame) = stack.as_mut_slice().last_mut() {
            grant.consume_work(1)?;
            let frame = core::mem::replace(frame, Frame::Not);
            stack.truncate(stack.as_slice().len() - 1);
            match frame {
                Frame::Enter(i) => match self.nodes[i] {
                    Predicate::Bool(a) => {
                        value = bool_value(self.resolve(a, row, grant)?.1, grant)?
                    }
                    Predicate::Compare(op, a, b) => {
                        let (d, a) = self.resolve(a, row, grant)?;
                        let (_, b) = self.resolve(b, row, grant)?;
                        value = compare(d.declared, op, a, b, grant)?;
                    }
                    Predicate::IsNull(a, n) => {
                        value = is_null(self.resolve(a, row, grant)?.1, n, grant)?
                    }
                    Predicate::Not(a) => {
                        stack.try_push(Frame::Not)?;
                        stack.try_push(Frame::Enter(a))?;
                    }
                    Predicate::And(a, b) => {
                        stack.try_push(Frame::LeftAnd(b))?;
                        stack.try_push(Frame::Enter(a))?;
                    }
                    Predicate::Or(a, b) => {
                        stack.try_push(Frame::LeftOr(b))?;
                        stack.try_push(Frame::Enter(a))?;
                    }
                },
                Frame::Not => value = value.not(),
                Frame::LeftAnd(b) => {
                    if value != Truth::False {
                        stack.try_push(Frame::RightAnd(value))?;
                        stack.try_push(Frame::Enter(b))?;
                    }
                }
                Frame::LeftOr(b) => {
                    if value != Truth::True {
                        stack.try_push(Frame::RightOr(value))?;
                        stack.try_push(Frame::Enter(b))?;
                    }
                }
                Frame::RightAnd(a) => value = and(a, || Ok(value))?,
                Frame::RightOr(a) => value = or(a, || Ok(value))?,
            }
        }
        stack.release_checked()?;
        Ok(value)
    }
}

#[cfg(test)]
mod ast_tests {
    use super::*;
    use crate::parameter::Argument;
    use samueldb_resource::{Estimate, Quantities, ResourceLedger};
    fn limits() -> Quantities {
        Quantities::ZERO
            .with(Dimension::WorkUnits, 10000)
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::NestingDepth, 100)
    }
    const BOOL: Domain = Domain {
        declared: DeclaredType::Boolean,
        nullable: true,
    };
    #[test]
    fn typed_tree_and_slots_preflight_every_branch() {
        let owner = ResourceLedger::new(limits());
        let mut g = owner.admit(Estimate::known(limits())).unwrap();
        let value = Value::Boolean(true);
        let false_value = Value::Boolean(false);
        let null = Value::Null;
        let args = [Argument {
            slot: 1,
            domain: BOOL,
            value: &value,
        }];
        let fields = [FieldBinding {
            id: [1; 16],
            domain: BOOL,
        }];
        let ast = [
            Predicate::Bool(Operand::Field([1; 16])),
            Predicate::Compare(
                CompareOp::Eq,
                Operand::Parameter(1),
                Operand::Literal(BOOL, &value),
            ),
            Predicate::And(0, 1),
            Predicate::IsNull(Operand::Literal(BOOL, &null), false),
            Predicate::Not(3),
            Predicate::Or(2, 4),
        ];
        let frozen = FrozenParameters::bind(&[BOOL], &args, &mut g).unwrap();
        let checked = CheckedExpression::check(&ast, &fields, frozen, &mut g).unwrap();
        assert_eq!(
            checked.referenced_fields(&mut g).unwrap().as_slice(),
            &[[1; 16]]
        );
        assert_eq!(
            checked.evaluate(&[Value::Boolean(true)], &mut g).unwrap(),
            Truth::True
        );
        assert_eq!(
            checked.evaluate(&[false_value], &mut g).unwrap(),
            Truth::False
        );
        assert_eq!(
            checked.evaluate(&[Value::Null], &mut g).unwrap(),
            Truth::Unknown
        );
        assert!(checked.evaluate::<Value<'_>>(&[], &mut g).is_err());
        let ast = [
            Predicate::Bool(Operand::Literal(BOOL, &value)),
            Predicate::Bool(Operand::Field([2; 16])),
            Predicate::Or(0, 1),
        ];
        let frozen = FrozenParameters::bind(&[], &[], &mut g).unwrap();
        assert!(CheckedExpression::check(&ast, &fields, frozen, &mut g).is_err());
    }
    #[test]
    fn malformed_tree_extra_parameter_and_null_domain_refused() {
        let owner = ResourceLedger::new(limits());
        let mut g = owner.admit(Estimate::known(limits())).unwrap();
        let t = Value::Null;
        let args = [Argument {
            slot: 2,
            domain: BOOL,
            value: &t,
        }];
        assert!(FrozenParameters::bind(&[BOOL], &args, &mut g).is_err());
        let nonnullable = Domain {
            nullable: false,
            ..BOOL
        };
        let args = [Argument {
            slot: 1,
            domain: nonnullable,
            value: &t,
        }];
        assert!(FrozenParameters::bind(&[nonnullable], &args, &mut g).is_err());
        let args = [Argument {
            slot: 1,
            domain: BOOL,
            value: &t,
        }];
        let frozen = FrozenParameters::bind(&[BOOL], &args, &mut g).unwrap();
        let ast = [Predicate::Bool(Operand::Literal(BOOL, &t))];
        assert!(CheckedExpression::check(&ast, &[], frozen, &mut g).is_err());
        let frozen = FrozenParameters::bind(&[], &[], &mut g).unwrap();
        let ast = [
            Predicate::Bool(Operand::Literal(BOOL, &t)),
            Predicate::Not(1),
        ];
        assert!(CheckedExpression::check(&ast, &[], frozen, &mut g).is_err());
    }
}

#[cfg(test)]
mod branch_budget_tests {
    use super::*;
    use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
    use samueldb_types::CheckedBytes;
    #[test]
    fn depth_and_reached_work_refuse_without_skipped_comparison() {
        let q = Quantities::ZERO
            .with(Dimension::WorkUnits, 100000)
            .with(Dimension::MemoryBytes, 100000)
            .with(Dimension::RetainedBytes, 100000)
            .with(Dimension::NestingDepth, 100)
            .with(Dimension::InputBytes, 2000);
        let ledger = ResourceLedger::new(q);
        let half = q
            .with(Dimension::WorkUnits, 50000)
            .with(Dimension::MemoryBytes, 50000)
            .with(Dimension::RetainedBytes, 50000)
            .with(Dimension::NestingDepth, 50)
            .with(Dimension::InputBytes, 1000);
        let mut g = ledger.admit(Estimate::known(half)).unwrap();
        let d = Domain {
            declared: DeclaredType::Boolean,
            nullable: true,
        };
        let bytes = Domain {
            declared: DeclaredType::Bytes,
            nullable: false,
        };
        let literal = Value::Bytes(CheckedBytes::from_bytes(&[1; 1000], &mut g).unwrap());
        let ast = [
            Predicate::Bool(Operand::Field([1; 16])),
            Predicate::Compare(
                CompareOp::Eq,
                Operand::Literal(bytes, &literal),
                Operand::Literal(bytes, &literal),
            ),
            Predicate::And(0, 1),
        ];
        let fields = [FieldBinding {
            id: [1; 16],
            domain: d,
        }];
        let checked = CheckedExpression::check(
            &ast,
            &fields,
            FrozenParameters::bind(&[], &[], &mut g).unwrap(),
            &mut g,
        )
        .unwrap();
        let small = Quantities::ZERO
            .with(Dimension::WorkUnits, 100)
            .with(Dimension::NestingDepth, 2)
            .with(Dimension::MemoryBytes, 1000)
            .with(Dimension::RetainedBytes, 1000);
        let mut skip = ledger.admit(Estimate::known(small)).unwrap();
        assert_eq!(
            checked
                .evaluate(&[Value::Boolean(false)], &mut skip)
                .unwrap(),
            Truth::False
        );
        let mut reached = ledger.admit(Estimate::known(small)).unwrap();
        assert_eq!(
            checked
                .evaluate(&[Value::Null], &mut reached)
                .unwrap_err()
                .code(),
            ErrorCode::ResourceExhausted
        );
        let mut shallow = ledger
            .admit(Estimate::known(small.with(Dimension::NestingDepth, 1)))
            .unwrap();
        assert_eq!(
            checked
                .evaluate(&[Value::Boolean(false)], &mut shallow)
                .unwrap_err()
                .code(),
            ErrorCode::ResourceExhausted
        );
    }
}
