#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    Hours,
    Pay,
    Settings,
    Groups,
    Weekly,
    Entries,
}
