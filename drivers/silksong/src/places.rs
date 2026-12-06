//! Where the Hunter's Journal's creatures stand in their rooms, read from
//! the game's scenes by `tools/places.py`: as fractions of the room's size,
//! from its left and from its bottom, as `pickups.rs` places things.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Deserialize)]
struct Places {
    /// By journal entry, then room.
    spawns: HashMap<String, HashMap<String, (f32, f32)>>,
}

fn data() -> &'static Places {
    static DATA: OnceLock<Places> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../data/places.json")).expect("data/places.json is checked by the tests"))
}

/// Where a creature of a journal entry stands in a room.
pub fn creature(entry: &str, scene: &str) -> Option<(f32, f32)> {
    data().spawns.get(entry)?.get(scene).copied()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_data_loads() {
        assert!(super::data().spawns.len() > 100);
    }
}
