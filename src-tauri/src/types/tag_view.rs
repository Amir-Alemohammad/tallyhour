use serde::{Deserialize, Serialize};
use ts_rs::TS;

use tallyhour_core::types::tag::Tag;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TagView {
    pub id: i64,
    pub name: String,
}

impl From<&Tag> for TagView {
    fn from(tag: &Tag) -> Self {
        TagView {
            id: tag.id.0,
            name: tag.name.clone(),
        }
    }
}
