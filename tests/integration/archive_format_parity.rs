const HEX:&str="09ad030605636f64656306075344422d4356310608636f766572616765060d736e617073686f742d6f6e6c790611637269746963616c5f6665617475726573080006036375740302012a060664696765737406075348412d32353606076d656d6265727308ae0109ab0106066469676573740720b45d5063c11f1c7e73f45309b1e75d3195eea5d07ea2b4536f012a040eb719f606076672616d696e6706196376312d62797465732d73657175656e63652d64726166743106046b696e640609636f6d70616e696f6e06066c656e6774680302010506076f7264696e616c030201070606736368656d61071022222222222222222222222222222222060573636f706507101111111111111111111111111111111106066f726967696e0710333333333333333333333333333333330606706f6c696379061073796e7468657469632d7075626c6963060770726f66696c6506075344422d4150310606736368656d61071022222222222222222222222222222222060573636f7065071011111111111111111111111111111111060776657273696f6e06176170312d756e7369676e65642d64726166742d72313734";
// Independent literal U1-F corpus.
use super::*;
use samueldb_resource::{Estimate, ResourceLedger};
const NAME: &[u8] = b"objects/b45d5063c11f1c7e73f45309b1e75d3195eea5d07ea2b4536f012a040eb719f6";
fn manifest() -> Vec<u8> {
    (0..HEX.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&HEX[i..i + 2], 16).unwrap())
        .collect()
}
fn verify(bytes: &[u8], raw: &[u8], complete: bool, role: u64, admitted: bool) -> Terminal {
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, 100000)
        .with(Dimension::RetainedBytes, 100000)
        .with(Dimension::InputBytes, 100000)
        .with(Dimension::WorkUnits, 1000000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let s = capture(
        &[(b"manifest.cv1", Some(bytes)), (NAME, Some(raw))],
        complete,
        &mut g,
    )
    .unwrap();
    let r = run(
        s,
        [0x11; 16],
        &[role],
        admitted,
        &mut g,
        &AtomicBool::new(false),
        false,
    )
    .unwrap();
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
    r.terminal
}
#[test]
fn golden_and_exact_negative_controls() {
    let b = manifest();
    let raw = b"\x07\x03abc";
    assert_eq!(
        verify(&b, raw, true, 7, true),
        Terminal::Selected(Verdict::ValidUnauthenticated)
    );
    assert_eq!(
        verify(&b, b"\x07\x03abd", true, 7, true),
        Terminal::Selected(Verdict::Invalid)
    );
    assert_eq!(
        verify(&b, &raw[..4], true, 7, true),
        Terminal::Selected(Verdict::Invalid)
    );
    assert_eq!(
        verify(&b, raw, true, 8, true),
        Terminal::Selected(Verdict::Refused)
    );
    assert_eq!(
        verify(&b, raw, false, 7, true),
        Terminal::Selected(Verdict::Indeterminate)
    );
    assert_eq!(
        verify(&b, raw, true, 7, false),
        Terminal::Selected(Verdict::Refused)
    );
}
#[test]
fn phase_precedence_preserves_foreign_version() {
    let raw = b"\x07\x03abc";
    let mut b = manifest();
    b[431] = 0x35;
    b.push(0);
    assert_eq!(
        verify(&b, raw, true, 7, true),
        Terminal::Selected(Verdict::Invalid)
    );
    let mut b = manifest();
    b[431] = 0x35;
    b[103] = 8;
    assert_eq!(
        verify(&b, raw, true, 7, true),
        Terminal::Selected(Verdict::Unsupported)
    );
    let mut b = manifest();
    b[103] = 8;
    assert_eq!(
        verify(&b, raw, true, 7, true),
        Terminal::Selected(Verdict::Invalid)
    );
    let mut b = manifest();
    b[192] = 0x78;
    assert_eq!(
        verify(&b, raw, true, 7, true),
        Terminal::Selected(Verdict::Unsupported)
    );
    b[209] = 6;
    assert_eq!(
        verify(&b, raw, true, 7, true),
        Terminal::Selected(Verdict::Invalid)
    );
}
#[test]
fn terminal_first_wins() {
    let mut a = Terminal::Empty;
    a.cancel();
    a.select(Verdict::Invalid);
    assert_eq!(a, Terminal::Cancelled);
    let mut b = Terminal::Empty;
    b.select(Verdict::ValidUnauthenticated);
    b.cancel();
    b.select(Verdict::Invalid);
    assert_eq!(b, Terminal::Selected(Verdict::ValidUnauthenticated));
}
#[test]
fn duplicate_interruption_and_terminal_delivery() {
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, 100000)
        .with(Dimension::RetainedBytes, 100000)
        .with(Dimension::InputBytes, 100000)
        .with(Dimension::WorkUnits, 1000000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let b = manifest();
    let raw = b"\x07\x03abc";
    let slots: [(&[u8], Option<&[u8]>); 3] = [
        (b"manifest.cv1", Some(&b)),
        (NAME, Some(raw)),
        (b"manifest.cv1", Some(&b)),
    ];
    for (complete, status) in [(true, Verdict::Invalid), (false, Verdict::Indeterminate)] {
        let cap = capture(&slots, complete, &mut g).unwrap();
        assert_eq!(
            run(
                cap,
                [0x11; 16],
                &[7],
                true,
                &mut g,
                &AtomicBool::new(false),
                false
            )
            .unwrap()
            .terminal,
            Terminal::Selected(status)
        );
    }
    let cap = capture(&slots[..2], true, &mut g).unwrap();
    let report = run(
        cap,
        [0x11; 16],
        &[7],
        true,
        &mut g,
        &AtomicBool::new(false),
        true,
    )
    .unwrap();
    assert_eq!(
        report,
        Report {
            terminal: Terminal::Selected(Verdict::ValidUnauthenticated),
            delivered: false
        }
    );
    let cap = capture(&slots[..2], true, &mut g).unwrap();
    let report = run(
        cap,
        [0x11; 16],
        &[7],
        true,
        &mut g,
        &AtomicBool::new(true),
        false,
    )
    .unwrap();
    assert_eq!(
        report,
        Report {
            terminal: Terminal::Cancelled,
            delivered: false
        }
    );
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
#[test]
fn source_metadata_denial_is_not_corruption() {
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, 521)
        .with(Dimension::RetainedBytes, 521)
        .with(Dimension::InputBytes, 521)
        .with(Dimension::WorkUnits, 1000000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let b = manifest();
    let raw = b"\x07\x03abc";
    let slots: [(&[u8], Option<&[u8]>); 2] = [(b"manifest.cv1", Some(&b)), (NAME, Some(raw))];
    assert!(matches!(
        capture(&slots, true, &mut g),
        Err(Verdict::Indeterminate)
    ));
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
