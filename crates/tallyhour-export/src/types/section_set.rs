/// The sections a document contains. Settings go with `statement`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectionSet {
    pub statement: bool,
    pub groups: bool,
    pub weekly: bool,
    pub entries: bool,
    pub signature: bool,
}
