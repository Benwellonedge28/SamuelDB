//! Private fixture verifies syntax only, never evaluates formals or procedure bodies.
use super::parse_procedure_fixture;
use crate::ast::ProcedureReturn;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn exact_boolean_procedure_descriptor() {
    let q = Quantities::ZERO
        .with(Dimension::InputBytes, 10000)
        .with(Dimension::MemoryBytes, 100000)
        .with(Dimension::RetainedBytes, 100000)
        .with(Dimension::WorkUnits, 100000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let source = "PROCEDURE main.echo(x: BOOLEAN) RETURNS BOOLEAN PURE { RETURN x; }";
    let out = parse_procedure_fixture(source, &mut g).unwrap();
    let r = &out.as_slice()[0];
    assert_eq!(r.source.text(), source);
    assert_eq!(r.namespace.span.raw(), "main");
    assert_eq!(r.name.span.raw(), "echo");
    assert_eq!(r.formal.span.raw(), "x");
    assert_eq!(r.formal_type.raw(), "BOOLEAN");
    assert_eq!(r.return_type.raw(), "BOOLEAN");
    assert!(matches!(r.returned,ProcedureReturn::Formal(x) if x.raw()=="x"));
    out.release_checked().unwrap();
    let out = parse_procedure_fixture(
        "PROCEDURE main.echo(x: BOOLEAN) RETURNS BOOLEAN PURE { RETURN TRUE; }",
        &mut g,
    )
    .unwrap();
    assert!(
        matches!(out.as_slice()[0].returned,ProcedureReturn::Literal(true,x) if x.raw()=="TRUE")
    );
    out.release_checked().unwrap();
    for bad in [
        "PROCEDURE main.echo(x: BOOLEAN) RETURNS BOOLEAN PURE { RETURN y; }",
        "PROCEDURE main.echo(x: BOOLEAN) RETURNS BOOLEAN PURE { RETURN x;",
        "PROCEDURE main.echo(x: BOOLEAN) RETURNS BOOLEAN PURE { RETURN x; };",
        "PROCEDURE main.echo(`x`: BOOLEAN) RETURNS BOOLEAN PURE { RETURN x; }",
    ] {
        assert!(parse_procedure_fixture(bad, &mut g).is_err());
    }
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
