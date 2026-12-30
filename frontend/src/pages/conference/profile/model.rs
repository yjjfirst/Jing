use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Profile {
    pub id: usize,
    pub name: String,
    pub description: String,
}

impl Profile {
    pub fn new() -> Self {
        Self {
            id: 0,
            name: String::new(),
            description: String::new(),
        }
    }
}