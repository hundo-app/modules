//! Where things are in their rooms, read from the game's scenes by
//! `tools/places.py`: as fractions of the room's size, from its left and
//! from its bottom, the way the game places its compass on the map.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Places {
    /// By item id: the room, and the spot in it.
    things: HashMap<String, Thing>,
    /// By journal entry, then room: where the first of its creatures stands.
    spawns: HashMap<String, HashMap<String, (f32, f32)>>,
}

#[derive(Deserialize)]
struct Thing {
    scene: String,
    /// None when the scene does not say its size.
    at: Option<(f32, f32)>,
}

fn data() -> &'static Places {
    static DATA: OnceLock<Places> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../data/places.json")).expect("data/places.json is checked by the tests"))
}

/// An item's room, and its spot in it when the scene says it.
pub fn thing(id: &str) -> Option<(&'static str, Option<(f32, f32)>)> {
    data().things.get(id).map(|t| (t.scene.as_str(), t.at))
}

/// Where a creature of a journal entry stands in a room.
pub fn creature(entry: &str, scene: &str) -> Option<(f32, f32)> {
    data().spawns.get(entry)?.get(scene).copied()
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_data_loads() {
        assert!(super::data().things.len() > 100);
        assert!(super::creature("Crawler", "Cliffs_01").is_some());
    }
}
