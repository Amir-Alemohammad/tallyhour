use std::collections::hash_map::Entry;
use std::collections::HashMap;

use crate::types::import_plan::CatalogRef;

/// Resolves project or tag names, case-insensitively, to an existing id or to a
/// new name. The first spelling of a new name wins.
pub struct CatalogNames<Id> {
    known: HashMap<String, CatalogRef<Id>>,
    new_names: Vec<String>,
}

impl<Id: Copy> CatalogNames<Id> {
    pub fn new<'n>(existing: impl IntoIterator<Item = (&'n str, Id)>) -> Self {
        let mut known = HashMap::new();
        for (name, id) in existing {
            known
                .entry(Self::key(name))
                .or_insert(CatalogRef::Existing(id));
        }
        Self {
            known,
            new_names: Vec::new(),
        }
    }

    pub fn resolve(&mut self, name: &str) -> CatalogRef<Id> {
        let next = CatalogRef::New(self.new_names.len());
        match self.known.entry(Self::key(name)) {
            Entry::Occupied(found) => *found.get(),
            Entry::Vacant(slot) => {
                self.new_names.push(name.to_string());
                *slot.insert(next)
            }
        }
    }

    /// The new names, in the order they were first seen.
    pub fn into_new_names(self) -> Vec<String> {
        self.new_names
    }

    /// Names match as `CatalogService::create_tag` matches them.
    fn key(name: &str) -> String {
        name.to_lowercase()
    }
}
