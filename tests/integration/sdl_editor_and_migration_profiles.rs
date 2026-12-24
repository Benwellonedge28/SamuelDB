//! Private selected formatter witness, not an integration target or editor.
use super::format_sdl_q0;
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
#[test]
fn exact_approved_editor_bytes_and_stale_location() {
    let q = Quantities::ZERO
        .with(Dimension::InputBytes, 10000)
        .with(Dimension::MemoryBytes, 100000)
        .with(Dimension::RetainedBytes, 100000)
        .with(Dimension::WorkUnits, 100000)
        .with(Dimension::NestingDepth, 100);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let source = String::from("FROM  items WHERE price=DEC \"1.2300\" SELECT label,id;");
    let stale = source.clone();
    let expected = "FROM items WHERE price = DEC \"1.2300\" SELECT label, id;\n";
    let r = format_sdl_q0(&source, &mut g).unwrap();
    assert_eq!(r.text(), expected);
    assert!(r.source().same(samueldb_language_api::Source::new(&source)));
    assert!(!r.source().same(samueldb_language_api::Source::new(&stale)));
    assert!(r
        .map()
        .iter()
        .any(|m| &source[m.source.0..m.source.1] == "\"1.2300\""));
    let second = format_sdl_q0(r.text(), &mut g).unwrap();
    assert_eq!(second.text(), expected);
    second.release_checked().unwrap();
    r.release_checked().unwrap();
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    let low = Quantities::ZERO
        .with(Dimension::InputBytes, 10000)
        .with(Dimension::WorkUnits, 10000);
    let l = ResourceLedger::new(low);
    let mut g = l.admit(Estimate::known(low)).unwrap();
    assert!(format_sdl_q0(&source, &mut g).is_err());
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
