//! Fixed projection; omitted facts never become numeric zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection {
    None,
    Summary,
}
pub(crate) fn project<T>(p: Projection, value: T) -> Option<T> {
    match p {
        Projection::None => None,
        Projection::Summary => Some(value),
    }
}
