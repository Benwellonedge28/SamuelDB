//! Selected private AP1-S1 fixture vectors, not independent reader.
use super::*;
use crate::ap1::{capture, Expected, Profile, SlotInput};
use samueldb_resource::{Dimension, Estimate, Quantities, ResourceLedger};
const HEX:&str="09f0040605636f64656306075344422d4356310608636f766572616765060b6e6f742d636c61696d65640611637269746963616c5f6665617475726573080006036375740302012a060664696765737406075348412d32353606136571756976616c656e63655f76657273696f6e060b6e6f742d636c61696d65640610686973746f72795f636f766572616765060b6e6f742d636c61696d6564060c6c6f676963616c5f726f6f74000006076d656d6265727308aa0109a70106066469676573740720b45d5063c11f1c7e73f45309b1e75d3195eea5d07ea2b4536f012a040eb719f606076672616d696e6706156376312d62797465732d73657175656e63652d763106046b696e640609636f6d70616e696f6e06066c656e6774680302010506076f7264696e616c030201070606736368656d61071022222222222222222222222222222222060573636f706507101111111111111111111111111111111106066f726967696e0710333333333333333333333333333333330611706172656e745f70726f76656e616e636500000606706f6c6963790616756e70726f7465637465642d617574686f72697a6564060770726f66696c6506075344422d4150310610726563656970745f636f766572616765060b6e6f742d636c61696d65640606736368656d61093206066669656c6473080006076f626a6563747308000609736368656d615f6964071022222222222222222222222222222222060573636f7065071011111111111111111111111111111111060f7369676e61747572655f737569746506046e6f6e65060776657273696f6e061c6170312d73312d756e7369676e65642d636f6d70616e696f6e2d7631";
#[test]
fn independent_literal_manifest_yes_and_refusal() {
    let bytes = HEX
        .as_bytes()
        .chunks_exact(2)
        .map(|n| u8::from_str_radix(core::str::from_utf8(n).unwrap(), 16).unwrap())
        .collect::<Vec<_>>();
    let object = [7, 3, 97, 98, 99];
    let name = b"objects/b45d5063c11f1c7e73f45309b1e75d3195eea5d07ea2b4536f012a040eb719f6";
    let q = Quantities::ZERO
        .with(Dimension::MemoryBytes, 100000)
        .with(Dimension::RetainedBytes, 100000)
        .with(Dimension::InputBytes, 100000)
        .with(Dimension::WorkUnits, 1000000);
    let l = ResourceLedger::new(q);
    let mut g = l.admit(Estimate::known(q)).unwrap();
    let c = AtomicBool::new(false);
    let expected = || Expected {
        profile: Profile::Ap1S1,
        admitted: true,
        scope: [0x11; 16],
        origin: [0x33; 16],
        schema: [0x22; 16],
        cut: 42,
        roles: &[7],
    };
    let entries = [
        SlotInput {
            name: b"manifest.cv1",
            payload: Some(&bytes),
        },
        SlotInput {
            name,
            payload: Some(&object),
        },
    ];
    let s = capture(&entries, true, &mut g, &c).unwrap();
    assert_eq!(
        verify_archive(s, expected(), &mut g, &c).unwrap().status,
        Status::StructurallyValidUnauthenticated
    );
    let s = capture(&entries, false, &mut g, &c).unwrap();
    assert_eq!(
        verify_archive(s, expected(), &mut g, &c).unwrap().status,
        Status::Indeterminate
    );
    let s = capture(&entries, true, &mut g, &c).unwrap();
    assert_eq!(
        verify_archive(
            s,
            Expected {
                scope: [0x44; 16],
                ..expected()
            },
            &mut g,
            &c
        )
        .unwrap()
        .status,
        Status::Refused
    );
    let bad = [
        SlotInput {
            name: b"manifest.cv1",
            payload: Some(&bytes),
        },
        SlotInput {
            name,
            payload: Some(&[7, 3, 97, 98, 100]),
        },
    ];
    let s = capture(&bad, true, &mut g, &c).unwrap();
    assert_eq!(
        verify_archive(s, expected(), &mut g, &c).unwrap().status,
        Status::Invalid
    );
    let s = capture(&entries[..1], true, &mut g, &c).unwrap();
    assert_eq!(
        verify_archive(s, expected(), &mut g, &c).unwrap().status,
        Status::Invalid
    );
    let s = capture(&entries, true, &mut g, &c).unwrap();
    assert_eq!(
        verify_archive(
            s,
            Expected {
                admitted: false,
                ..expected()
            },
            &mut g,
            &c
        )
        .unwrap()
        .status,
        Status::Refused
    );
    g.release_checked().unwrap();
    assert_eq!(l.snapshot().unwrap().held(), Quantities::ZERO);
}
