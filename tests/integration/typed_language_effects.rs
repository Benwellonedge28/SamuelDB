//! W1 parser and neutral syntax only. No host, catalog, mutation or dispatch.
use crate::parse_w1_syntax;
use samueldb_language_api::{AtomKind, FieldConstraint, FieldType, Source, WriteExtra, WriteShape};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
const DELETE: &str = "TRANSACTION { DELETE FROM items WHERE id = INT \"1\"; };";
const CREATE: &str =
    "CREATE COLLECTION items AS RELATION { id INTEGER PRIMARY KEY, label TEXT NOT NULL };";
#[test]
fn exact_w1_delete_point_and_declaration_preserve_original_source() {
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, 1_000_000)
        .with(Dimension::RetainedBytes, 1_000_000)
        .with(Dimension::InputBytes, 100_000)
        .with(Dimension::WorkUnits, 100_000)
        .with(Dimension::NestingDepth, 100);
    let ledger = ResourceLedger::new(q);
    let mut g = ledger.admit(Estimate::known(q)).unwrap();
    let p = parse_w1_syntax(DELETE, &mut g).unwrap();
    let view = p.lower(&mut g).unwrap();
    assert!(view.source().same(Source::new(DELETE)));
    let WriteShape::Transaction { span } = view.shape() else {
        panic!("not transaction syntax")
    };
    assert_eq!(span.raw(), &DELETE[..DELETE.len() - 1]);
    let [WriteExtra::Delete {
        collection,
        key,
        guard_first: _,
        guard_count,
        span,
    }] = view.extra()
    else {
        panic!("not exactly one delete")
    };
    assert_eq!(collection.span.raw(), "items");
    assert!(!collection.quoted);
    assert_eq!(key.field.span.raw(), "id");
    assert!(!key.field.quoted);
    assert!(matches!(key.value.kind, AtomKind::Int));
    assert_eq!(key.value.span.raw(), "INT \"1\"");
    assert_eq!(key.value.body.unwrap().raw(), "1");
    assert_eq!(*guard_count, 0);
    assert_eq!(span.raw(), "DELETE FROM items WHERE id = INT \"1\";");
    assert!(view.projection().is_empty() && view.predicates().is_empty());
    p.release_checked().unwrap();

    let p = parse_w1_syntax(CREATE, &mut g).unwrap();
    let view = p.lower(&mut g).unwrap();
    assert!(view.source().same(Source::new(CREATE)));
    let WriteShape::Create { collection } = view.shape() else {
        panic!("not declaration")
    };
    assert_eq!(collection.span.raw(), "items");
    let [WriteExtra::Field(id), WriteExtra::Field(label)] = view.extra() else {
        panic!("not two exact fields")
    };
    assert_eq!(
        (id.name.span.raw(), id.field_type, id.constraint),
        ("id", FieldType::Integer, FieldConstraint::PrimaryKey)
    );
    assert_eq!(
        (label.name.span.raw(), label.field_type, label.constraint),
        ("label", FieldType::Text, FieldConstraint::NotNull)
    );
    assert!(view.projection().is_empty() && view.predicates().is_empty());
    p.release_checked().unwrap();

    let trailing = format!("{DELETE} {CREATE}");
    let broken = "TRANSACTION { DELETE FROM items WHERE id = INT \"1\";";
    let twice = format!("{CREATE} {CREATE}");
    for source in [trailing.as_str(), broken, twice.as_str()] {
        assert!(parse_w1_syntax(source, &mut g).is_err());
    }
    g.release_checked().unwrap();
    assert_eq!(ledger.snapshot().unwrap().held(), Quantities::ZERO);
}
