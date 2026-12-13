/// The identity of a project or tag name: trimmed and Unicode-lowercased, so names that
/// differ only by outer blanks or letter case compare equal.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NameKey(String);

impl NameKey {
    pub fn of(name: &str) -> NameKey {
        NameKey(name.trim().to_lowercase())
    }
}
