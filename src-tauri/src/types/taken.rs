/// A value taken out of a `Staging`, with the staging's generation at the time, so that putting
/// it back can tell whether anything was picked or cancelled since.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Taken<T> {
    pub value: T,
    pub(crate) generation: u64,
}
