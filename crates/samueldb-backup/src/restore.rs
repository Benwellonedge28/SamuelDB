//! Private inert inspection matching a distinct independently expected cut.
//! This result is expressly not a restored data handle or a writer capability.
use crate::*;
pub struct StructuralInspection {
    cut: StructuralCut,
}
impl StructuralInspection {
    pub fn cut(&self) -> StructuralCut {
        self.cut
    }
}
pub fn inspect_exact_target<'a>(
    archive: &H1Archive<'_, 'a>,
    target: StructuralTarget,
    expected: StructuralCut,
    g: &mut RequestGrant<'a>,
    c: &AtomicBool,
) -> Result<StructuralInspection> {
    let actual = select_structural_cut(archive, target, g, c)?;
    if actual != expected {
        return Err(error(ErrorCode::Denied));
    }
    step(g, c, 1)?;
    Ok(StructuralInspection { cut: actual })
}
