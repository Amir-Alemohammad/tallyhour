use serde::{Deserialize, Serialize};

use super::ids::TagId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tag {
    pub id: TagId,
    pub name: String,
}
