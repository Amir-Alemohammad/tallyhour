#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    Statement,
    Settings,
    Groups,
    Weekly,
    Entries,
}
