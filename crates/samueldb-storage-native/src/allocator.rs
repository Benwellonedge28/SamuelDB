//! Physical names only; no logical identity or allocation issuance.
use samueldb_error::Result;
use samueldb_platform::{Name, Parent};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FilePair {
    pub writer: [u8; 16],
    pub object: u64,
}
impl FilePair {
    pub(crate) fn validate(self) -> Result<()> {
        if self.writer == [0; 16] || self.object == 0 {
            return Err(crate::invalid());
        }
        Ok(())
    }
}
/// Exact fixed-width name buffer derives capacity from 16-byte ID and u64 textual domain.
pub struct PhysicalName {
    bytes: [u8; 57],
    len: usize,
    parent: Parent,
}
fn decimal(mut n: u64, out: &mut [u8]) -> usize {
    let mut tmp = [0_u8; 20];
    let mut i = 20;
    loop {
        i -= 1;
        tmp[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    let count = 20 - i;
    out[..count].copy_from_slice(&tmp[i..]);
    count
}
impl PhysicalName {
    fn pair(pair: FilePair, parent: Parent, prefix: &[u8; 4]) -> Result<Self> {
        pair.validate()?;
        let mut bytes = [0_u8; 57];
        bytes[..4].copy_from_slice(prefix);
        let digits = b"0123456789abcdef";
        for (i, b) in pair.writer.iter().enumerate() {
            bytes[4 + i * 2] = digits[(b >> 4) as usize];
            bytes[5 + i * 2] = digits[(b & 15) as usize]
        }
        bytes[36] = b'-';
        let len = 37 + decimal(pair.object, &mut bytes[37..]);
        Ok(Self { bytes, len, parent })
    }
    pub fn wal(pair: FilePair) -> Result<Self> {
        Self::pair(pair, Parent::Wal, b"log-")
    }
    pub fn object(pair: FilePair) -> Result<Self> {
        Self::pair(pair, Parent::Data, b"obj-")
    }
    pub fn manifest(generation: u64) -> Self {
        let mut bytes = [0; 57];
        bytes[..4].copy_from_slice(b"man-");
        let len = 4 + decimal(generation, &mut bytes[4..]);
        Self {
            bytes,
            len,
            parent: Parent::Manifests,
        }
    }
    pub fn text(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).expect("private ASCII construction")
    }
    pub(crate) fn name(&self) -> Result<Name<'_>> {
        Name::immutable(self.parent, self.text())
    }
}
#[cfg(test)]
#[test]
fn exact_physical_names_no_logical_issuance() {
    let p = FilePair {
        writer: [0xab; 16],
        object: u64::MAX,
    };
    let n = PhysicalName::wal(p).unwrap();
    assert_eq!(
        n.text(),
        "log-abababababababababababababababab-18446744073709551615"
    );
    assert_eq!(PhysicalName::manifest(0).text(), "man-0");
    assert!(PhysicalName::object(FilePair {
        writer: [0; 16],
        object: 1
    })
    .is_err());
}
