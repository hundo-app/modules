//! Everything lying in Hallownest's rooms: mask shards and vessel fragments
//! on the ground, geo chests and rocks, and the other shiny things. The save
//! remembers each by its room and its object's name (`persistentBoolItems`,
//! `geoRocks`); its place in the room comes from the game's scenes, as a
//! fraction of the room's size (from the left, from the bottom), the way the
//! game itself places the compass on the map.

use hundo_sdk::{Item, Status};

use crate::Analysis;

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Mask,
    Vessel,
    Chest,
    Rock,
    Shiny,
}

pub struct P {
    pub scene: &'static str,
    pub id: &'static str,
    pub kind: Kind,
    pub x: f32,
    pub y: f32,
}

/// Identifiers and positions only, taken from the game's scenes (1.5). One
/// entry per room and name, as the save keeps them. Left out, as the game
/// never hands them out: Dirtmouth's two charm notches (its eight notches
/// come from Salubra, the Shrumal Ogres, Fog Canyon, the Colosseum and Grimm)
/// and the Pale Ore in the Trial of the Fool's arena (that trial pays in geo).
// Fractions of a room, not π.
#[allow(clippy::approx_constant)]
pub const PICKUPS: &[P] = &[
    P { scene: "Abyss_01", id: "Geo Rock 1", kind: Kind::Rock, x: 0.592, y: 0.56 },
    P { scene: "Abyss_01", id: "Geo Rock 2", kind: Kind::Rock, x: 0.553, y: 0.521 },
    P { scene: "Abyss_01", id: "Geo Rock 2 (1)", kind: Kind::Rock, x: 0.135, y: 0.306 },
    P { scene: "Abyss_02", id: "Geo Rock Deepnest", kind: Kind::Rock, x: 0.383, y: 0.829 },
    P { scene: "Abyss_02", id: "Geo Rock Deepnest (1)", kind: Kind::Rock, x: 0.242, y: 0.117 },
    P { scene: "Abyss_02", id: "Geo Rock Deepnest (2)", kind: Kind::Rock, x: 0.256, y: 0.119 },
    P { scene: "Abyss_02", id: "Shiny Item", kind: Kind::Shiny, x: 0.945, y: 0.125 },
    P { scene: "Abyss_04", id: "Vessel Fragment", kind: Kind::Vessel, x: 0.643, y: 0.688 },
    P { scene: "Abyss_06_Core", id: "Geo Rock Abyss", kind: Kind::Rock, x: 0.637, y: 0.63 },
    P { scene: "Abyss_06_Core", id: "Geo Rock Abyss (1)", kind: Kind::Rock, x: 0.42, y: 0.282 },
    P { scene: "Abyss_08", id: "Shiny Item", kind: Kind::Shiny, x: 0.715, y: 0.241 },
    P { scene: "Abyss_08", id: "Shiny Item (1)", kind: Kind::Shiny, x: 0.737, y: 0.045 },
    P { scene: "Abyss_10", id: "Shiny Item", kind: Kind::Shiny, x: 0.579, y: 0.165 },
    P { scene: "Abyss_15", id: "Shiny Item", kind: Kind::Shiny, x: 0.102, y: 0.039 },
    P { scene: "Abyss_17", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.087, y: 0.253 },
    P { scene: "Abyss_18", id: "Geo Rock Abyss", kind: Kind::Rock, x: 0.291, y: 0.421 },
    P { scene: "Abyss_19", id: "Geo Rock Abyss", kind: Kind::Rock, x: 0.898, y: 0.744 },
    P { scene: "Abyss_19", id: "Geo Rock Abyss (1)", kind: Kind::Rock, x: 0.736, y: 0.106 },
    P { scene: "Abyss_19", id: "Shiny Item", kind: Kind::Shiny, x: 0.159, y: 0.29 },
    P { scene: "Abyss_20", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.317, y: 0.117 },
    P { scene: "Abyss_21", id: "Shiny Item DJ", kind: Kind::Shiny, x: 0.39, y: 0.878 },
    P { scene: "Cliffs_01", id: "Geo Rock 2 (1)", kind: Kind::Rock, x: 0.317, y: 0.638 },
    P { scene: "Cliffs_01", id: "Geo Rock 2 (2)", kind: Kind::Rock, x: 0.363, y: 0.4 },
    P { scene: "Cliffs_01", id: "Geo Rock 2 (3)", kind: Kind::Rock, x: 0.529, y: 0.216 },
    P { scene: "Cliffs_01", id: "Geo Rock 2 (4)", kind: Kind::Rock, x: 0.888, y: 0.428 },
    P { scene: "Cliffs_01", id: "Shiny Item", kind: Kind::Shiny, x: 0.258, y: 0.019 },
    P { scene: "Cliffs_01", id: "Shiny Item (1)", kind: Kind::Shiny, x: 0.86, y: 0.178 },
    // Side by side under Gorb's grave, where a player found them: the room's
    // drawing is not to scale there, its scene's place lands in another room.
    P { scene: "Cliffs_02", id: "Geo Rock 1", kind: Kind::Rock, x: 0.264, y: 0.67 },
    P { scene: "Cliffs_02", id: "Geo Rock 1 (1)", kind: Kind::Rock, x: 0.314, y: 0.67 },
    P { scene: "Cliffs_03", id: "Vessel Fragment Stagnest (1)", kind: Kind::Vessel, x: 0.448, y: 0.107 },
    P { scene: "Cliffs_05", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.832, y: 0.108 },
    P { scene: "Crossroads_01", id: "Geo Rock 2", kind: Kind::Rock, x: 0.468, y: 0.037 },
    P { scene: "Crossroads_01", id: "Shiny Item", kind: Kind::Shiny, x: 0.406, y: 0.719 },
    P { scene: "Crossroads_05", id: "Geo Rock 1", kind: Kind::Rock, x: 0.266, y: 0.487 },
    P { scene: "Crossroads_07", id: "Geo Rock 1", kind: Kind::Rock, x: 0.518, y: 0.937 },
    P { scene: "Crossroads_07", id: "Geo Rock 1 (1)", kind: Kind::Rock, x: 0.44, y: 0.892 },
    P { scene: "Crossroads_07", id: "Geo Rock 1 (2)", kind: Kind::Rock, x: 0.493, y: 0.893 },
    P { scene: "Crossroads_08", id: "Geo Rock 1", kind: Kind::Rock, x: 0.741, y: 0.782 },
    P { scene: "Crossroads_08", id: "Geo Rock 1 (1)", kind: Kind::Rock, x: 0.174, y: 0.9 },
    P { scene: "Crossroads_08", id: "Geo Rock 1 (2)", kind: Kind::Rock, x: 0.238, y: 0.88 },
    P { scene: "Crossroads_08", id: "Geo Rock 1 (3)", kind: Kind::Rock, x: 0.308, y: 0.759 },
    P { scene: "Crossroads_09", id: "Heart Piece", kind: Kind::Mask, x: 0.714, y: 0.38 },
    P { scene: "Crossroads_10", id: "Chest", kind: Kind::Chest, x: 0.089, y: 0.188 },
    P { scene: "Crossroads_10", id: "Geo Rock 1", kind: Kind::Rock, x: 0.862, y: 0.876 },
    P { scene: "Crossroads_10", id: "Shiny Item", kind: Kind::Shiny, x: 0.515, y: 0.043 },
    P { scene: "Crossroads_12", id: "Geo Rock 2", kind: Kind::Rock, x: 0.587, y: 0.611 },
    P { scene: "Crossroads_13", id: "Geo Rock 1", kind: Kind::Rock, x: 0.871, y: 0.054 },
    P { scene: "Crossroads_13", id: "Geo Rock 2", kind: Kind::Rock, x: 0.253, y: 0.056 },
    P { scene: "Crossroads_13", id: "Heart Piece", kind: Kind::Mask, x: 0.08, y: 0.514 },
    P { scene: "Crossroads_16", id: "Geo Rock 2", kind: Kind::Rock, x: 0.75, y: 0.54 },
    P { scene: "Crossroads_18", id: "Geo Rock 1", kind: Kind::Rock, x: 0.835, y: 0.386 },
    P { scene: "Crossroads_18", id: "Geo Rock 2", kind: Kind::Rock, x: 0.783, y: 0.372 },
    P { scene: "Crossroads_18", id: "Geo Rock 3", kind: Kind::Rock, x: 0.878, y: 0.466 },
    P { scene: "Crossroads_19", id: "Geo Rock 1", kind: Kind::Rock, x: 0.792, y: 0.881 },
    P { scene: "Crossroads_21", id: "Geo Rock 1", kind: Kind::Rock, x: 0.287, y: 0.468 },
    P { scene: "Crossroads_22", id: "Shiny Item", kind: Kind::Shiny, x: 0.894, y: 0.578 },
    P { scene: "Crossroads_27", id: "Geo Rock 1", kind: Kind::Rock, x: 0.817, y: 0.897 },
    P { scene: "Crossroads_36", id: "Geo Rock 1", kind: Kind::Rock, x: 0.889, y: 0.907 },
    P { scene: "Crossroads_37", id: "Geo Rock 2", kind: Kind::Rock, x: 0.819, y: 0.878 },
    P { scene: "Crossroads_37", id: "Vessel Fragment", kind: Kind::Vessel, x: 0.136, y: 0.19 },
    P { scene: "Crossroads_38", id: "Heart Piece", kind: Kind::Mask, x: 0.449, y: 0.208 },
    P { scene: "Crossroads_38", id: "Shiny Item Grubberfly", kind: Kind::Shiny, x: 0.547, y: 0.566 },
    P { scene: "Crossroads_38", id: "Shiny Item Grubsong", kind: Kind::Shiny, x: 0.547, y: 0.566 },
    P { scene: "Crossroads_38", id: "Shiny Item Ore", kind: Kind::Shiny, x: 0.547, y: 0.566 },
    P { scene: "Crossroads_38", id: "Shiny Item Rancid Egg", kind: Kind::Shiny, x: 0.547, y: 0.566 },
    P { scene: "Crossroads_38", id: "Shiny Item Relic2", kind: Kind::Shiny, x: 0.547, y: 0.566 },
    P { scene: "Crossroads_38", id: "Shiny Item Relic3", kind: Kind::Shiny, x: 0.547, y: 0.566 },
    P { scene: "Crossroads_42", id: "Geo Rock 1", kind: Kind::Rock, x: 0.919, y: 0.757 },
    P { scene: "Crossroads_42", id: "Geo Rock 2", kind: Kind::Rock, x: 0.48, y: 0.424 },
    P { scene: "Crossroads_46", id: "Geo Rock 1", kind: Kind::Rock, x: 0.351, y: 0.138 },
    P { scene: "Crossroads_52", id: "Geo Rock 1", kind: Kind::Rock, x: 0.566, y: 0.34 },
    P { scene: "Crossroads_52", id: "Geo Rock 2", kind: Kind::Rock, x: 0.551, y: 0.383 },
    P { scene: "Crossroads_ShamanTemple", id: "Geo Rock 1", kind: Kind::Rock, x: 0.206, y: 0.607 },
    P { scene: "Crossroads_ShamanTemple", id: "Geo Rock 2", kind: Kind::Rock, x: 0.199, y: 0.796 },
    P { scene: "Crossroads_ShamanTemple", id: "Geo Rock 2 (1)", kind: Kind::Rock, x: 0.182, y: 0.795 },
    P { scene: "Crossroads_ShamanTemple", id: "Shiny Item", kind: Kind::Shiny, x: 0.266, y: 0.271 },
    P { scene: "Deepnest_01", id: "Geo Rock 1", kind: Kind::Rock, x: 0.375, y: 0.228 },
    P { scene: "Deepnest_01", id: "Geo Rock 2", kind: Kind::Rock, x: 0.363, y: 0.15 },
    P { scene: "Deepnest_02", id: "Geo Rock Deepnest", kind: Kind::Rock, x: 0.628, y: 0.182 },
    P { scene: "Deepnest_02", id: "Geo Rock Deepnest (1)", kind: Kind::Rock, x: 0.559, y: 0.182 },
    P { scene: "Deepnest_03", id: "Geo Rock Deepnest", kind: Kind::Rock, x: 0.077, y: 0.653 },
    P { scene: "Deepnest_03", id: "Geo Rock Deepnest (1)", kind: Kind::Rock, x: 0.075, y: 0.679 },
    P { scene: "Deepnest_03", id: "Geo Rock Deepnest (2)", kind: Kind::Rock, x: 0.903, y: 0.95 },
    P { scene: "Deepnest_16", id: "Geo Rock Deepnest", kind: Kind::Rock, x: 0.339, y: 0.196 },
    P { scene: "Deepnest_16", id: "Geo Rock Deepnest (1)", kind: Kind::Rock, x: 0.625, y: 0.582 },
    P { scene: "Deepnest_16", id: "Geo Rock Deepnest (2)", kind: Kind::Rock, x: 0.837, y: 0.399 },
    P { scene: "Deepnest_16", id: "Geo Rock Deepnest (3)", kind: Kind::Rock, x: 0.2, y: 0.096 },
    P { scene: "Deepnest_16", id: "Geo Rock Deepnest (4)", kind: Kind::Rock, x: 0.867, y: 0.399 },
    P { scene: "Deepnest_16", id: "Shiny Item", kind: Kind::Shiny, x: 0.797, y: 0.503 },
    P { scene: "Deepnest_26b", id: "Shiny Item", kind: Kind::Shiny, x: 0.223, y: 0.067 },
    P { scene: "Deepnest_31", id: "Geo Rock Deepnest", kind: Kind::Rock, x: 0.365, y: 0.497 },
    P { scene: "Deepnest_31", id: "Geo Rock Deepnest (1)", kind: Kind::Rock, x: 0.396, y: 0.264 },
    P { scene: "Deepnest_31", id: "Geo Rock Deepnest (2)", kind: Kind::Rock, x: 0.24, y: 0.048 },
    P { scene: "Deepnest_32", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.919, y: 0.125 },
    P { scene: "Deepnest_33", id: "Shiny Item", kind: Kind::Shiny, x: 0.064, y: 0.207 },
    P { scene: "Deepnest_35", id: "Geo Rock Deepnest", kind: Kind::Rock, x: 0.525, y: 0.272 },
    P { scene: "Deepnest_35", id: "Geo Rock Deepnest (1)", kind: Kind::Rock, x: 0.086, y: 0.718 },
    P { scene: "Deepnest_37", id: "Geo Rock Deepnest", kind: Kind::Rock, x: 0.59, y: 0.495 },
    P { scene: "Deepnest_37", id: "Geo Rock Deepnest (1)", kind: Kind::Rock, x: 0.4, y: 0.837 },
    P { scene: "Deepnest_38", id: "Vessel Fragment", kind: Kind::Vessel, x: 0.656, y: 0.649 },
    P { scene: "Deepnest_39", id: "Geo Rock Deepnest", kind: Kind::Rock, x: 0.618, y: 0.87 },
    P { scene: "Deepnest_39", id: "Geo Rock Deepnest (1)", kind: Kind::Rock, x: 0.474, y: 0.711 },
    P { scene: "Deepnest_39", id: "Geo Rock Deepnest (2)", kind: Kind::Rock, x: 0.343, y: 0.071 },
    P { scene: "Deepnest_43", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.14, y: 0.375 },
    P { scene: "Deepnest_43", id: "Geo Rock Green Path 01 (1)", kind: Kind::Rock, x: 0.557, y: 0.316 },
    P { scene: "Deepnest_44", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.381, y: 0.084 },
    P { scene: "Deepnest_45_v02", id: "Chest", kind: Kind::Chest, x: 0.291, y: 0.73 },
    P { scene: "Deepnest_45_v02", id: "Shiny Item", kind: Kind::Shiny, x: 0.071, y: 0.051 },
    P { scene: "Deepnest_45_v02", id: "Shiny Item (1)", kind: Kind::Shiny, x: 0.546, y: 0.464 },
    P { scene: "Deepnest_East_01", id: "Geo Rock Deepnest", kind: Kind::Rock, x: 0.162, y: 0.798 },
    P { scene: "Deepnest_East_01", id: "Geo Rock Deepnest (1)", kind: Kind::Rock, x: 0.196, y: 0.282 },
    P { scene: "Deepnest_East_02", id: "Geo Rock Deepnest", kind: Kind::Rock, x: 0.946, y: 0.182 },
    P { scene: "Deepnest_East_02", id: "Geo Rock Deepnest (1)", kind: Kind::Rock, x: 0.148, y: 0.368 },
    P { scene: "Deepnest_East_04", id: "Geo Rock Outskirts", kind: Kind::Rock, x: 0.181, y: 0.223 },
    P { scene: "Deepnest_East_06", id: "Geo Rock Outskirts", kind: Kind::Rock, x: 0.041, y: 0.756 },
    P { scene: "Deepnest_East_06", id: "Geo Rock Outskirts (1)", kind: Kind::Rock, x: 0.351, y: 0.712 },
    P { scene: "Deepnest_East_07", id: "Geo Rock Outskirts", kind: Kind::Rock, x: 0.863, y: 0.156 },
    P { scene: "Deepnest_East_07", id: "Geo Rock Outskirts (1)", kind: Kind::Rock, x: 0.075, y: 0.303 },
    P { scene: "Deepnest_East_07", id: "Shiny Item", kind: Kind::Shiny, x: 0.164, y: 0.012 },
    P { scene: "Deepnest_East_07", id: "Shiny Item (1)", kind: Kind::Shiny, x: 0.686, y: 0.738 },
    P { scene: "Deepnest_East_08", id: "Geo Rock Outskirts", kind: Kind::Rock, x: 0.905, y: 0.764 },
    P { scene: "Deepnest_East_08", id: "Shiny Item", kind: Kind::Shiny, x: 0.056, y: 0.105 },
    P { scene: "Deepnest_East_13", id: "Shiny Item", kind: Kind::Shiny, x: 0.455, y: 0.074 },
    P { scene: "Deepnest_East_14b", id: "Shiny Item", kind: Kind::Shiny, x: 0.636, y: 0.495 },
    P { scene: "Deepnest_East_17", id: "Geo Rock Outskirts", kind: Kind::Rock, x: 0.487, y: 0.824 },
    P { scene: "Deepnest_East_18", id: "Shiny Item", kind: Kind::Shiny, x: 0.519, y: 0.617 },
    P { scene: "Deepnest_Spider_Town", id: "Geo Rock Deepnest", kind: Kind::Rock, x: 0.794, y: 0.845 },
    P { scene: "Deepnest_Spider_Town", id: "Geo Rock Deepnest (1)", kind: Kind::Rock, x: 0.892, y: 0.411 },
    P { scene: "Deepnest_Spider_Town", id: "Geo Rock Deepnest (2)", kind: Kind::Rock, x: 0.908, y: 0.41 },
    P { scene: "Deepnest_Spider_Town", id: "Geo Rock Deepnest (3)", kind: Kind::Rock, x: 0.85, y: 0.023 },
    P { scene: "Deepnest_Spider_Town", id: "Geo Rock Deepnest (4)", kind: Kind::Rock, x: 0.873, y: 0.022 },
    P { scene: "Deepnest_Spider_Town", id: "Geo Rock Deepnest (5)", kind: Kind::Rock, x: 0.237, y: 0.711 },
    P { scene: "Deepnest_Spider_Town", id: "Geo Rock Deepnest (6)", kind: Kind::Rock, x: 0.216, y: 0.711 },
    P { scene: "Deepnest_Spider_Town", id: "Geo Rock Deepnest (7)", kind: Kind::Rock, x: 0.784, y: 0.893 },
    P { scene: "Deepnest_Spider_Town", id: "Shiny Item", kind: Kind::Shiny, x: 0.324, y: 0.032 },
    P { scene: "Fungus1_01", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.251, y: 0.691 },
    P { scene: "Fungus1_01b", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.103, y: 0.492 },
    P { scene: "Fungus1_02", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.896, y: 0.63 },
    P { scene: "Fungus1_02", id: "Geo Rock Green Path 01 (1)", kind: Kind::Rock, x: 0.628, y: 0.308 },
    P { scene: "Fungus1_03", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.778, y: 0.082 },
    P { scene: "Fungus1_03", id: "Geo Rock Green Path 01 (1)", kind: Kind::Rock, x: 0.848, y: 0.733 },
    P { scene: "Fungus1_03", id: "Geo Rock Green Path 01 (2)", kind: Kind::Rock, x: 0.886, y: 0.733 },
    P { scene: "Fungus1_04", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.424, y: 0.415 },
    P { scene: "Fungus1_04", id: "Shiny Item", kind: Kind::Shiny, x: 0.244, y: 0.545 },
    P { scene: "Fungus1_05", id: "Geo Rock 2", kind: Kind::Rock, x: 0.32, y: 0.763 },
    P { scene: "Fungus1_07", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.038, y: 0.603 },
    P { scene: "Fungus1_08", id: "Shiny Item", kind: Kind::Shiny, x: 0.602, y: 0.7 },
    P { scene: "Fungus1_08", id: "Shiny Item HunterMark", kind: Kind::Shiny, x: 0.495, y: 0.18 },
    P { scene: "Fungus1_10", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.757, y: 0.883 },
    P { scene: "Fungus1_10", id: "Shiny Item", kind: Kind::Shiny, x: 0.022, y: 0.21 },
    P { scene: "Fungus1_11", id: "Shiny Item", kind: Kind::Shiny, x: 0.807, y: 0.452 },
    P { scene: "Fungus1_12", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.601, y: 0.296 },
    P { scene: "Fungus1_12", id: "Geo Rock Green Path 01 (1)", kind: Kind::Rock, x: 0.527, y: 0.325 },
    P { scene: "Fungus1_12", id: "Geo Rock Green Path 02", kind: Kind::Rock, x: 0.757, y: 0.861 },
    P { scene: "Fungus1_13", id: "Chest", kind: Kind::Chest, x: 0.799, y: 0.592 },
    P { scene: "Fungus1_13", id: "Vessel Fragment", kind: Kind::Vessel, x: 0.459, y: 0.821 },
    P { scene: "Fungus1_14", id: "Shiny Item", kind: Kind::Shiny, x: 0.85, y: 0.484 },
    P { scene: "Fungus1_15", id: "Shiny Item", kind: Kind::Shiny, x: 0.052, y: 0.126 },
    P { scene: "Fungus1_19", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.106, y: 0.326 },
    P { scene: "Fungus1_21", id: "Geo Rock Green Path 02", kind: Kind::Rock, x: 0.135, y: 0.495 },
    P { scene: "Fungus1_21", id: "Geo Rock Green Path 02 (1)", kind: Kind::Rock, x: 0.051, y: 0.588 },
    P { scene: "Fungus1_21", id: "Geo Rock Green Path 02 (2)", kind: Kind::Rock, x: 0.032, y: 0.498 },
    P { scene: "Fungus1_22", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.105, y: 0.041 },
    P { scene: "Fungus1_22", id: "Geo Rock Green Path 01 (1)", kind: Kind::Rock, x: 0.367, y: 0.473 },
    P { scene: "Fungus1_22", id: "Shiny Item", kind: Kind::Shiny, x: 0.608, y: 0.903 },
    P { scene: "Fungus1_28", id: "Chest", kind: Kind::Chest, x: 0.52, y: 0.438 },
    P { scene: "Fungus1_28", id: "Geo Rock 1 (2)", kind: Kind::Rock, x: 0.041, y: 0.49 },
    P { scene: "Fungus1_28", id: "Geo Rock 2", kind: Kind::Rock, x: 0.268, y: 0.316 },
    P { scene: "Fungus1_28", id: "Shiny Item", kind: Kind::Shiny, x: 0.847, y: 0.03 },
    P { scene: "Fungus1_29", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.059, y: 0.202 },
    P { scene: "Fungus1_31", id: "Geo Rock 1 (1)", kind: Kind::Rock, x: 0.19, y: 0.651 },
    P { scene: "Fungus1_31", id: "Geo Rock 2 (1)", kind: Kind::Rock, x: 0.103, y: 0.622 },
    P { scene: "Fungus1_31", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.258, y: 0.073 },
    P { scene: "Fungus1_36", id: "Heart Piece", kind: Kind::Mask, x: 0.565, y: 0.251 },
    P { scene: "Fungus1_Slug", id: "Shiny Item", kind: Kind::Shiny, x: 0.343, y: 0.152 },
    P { scene: "Fungus1_Slug", id: "Shiny Item Return Gen", kind: Kind::Shiny, x: 0.294, y: 0.16 },
    P { scene: "Fungus2_01", id: "Heart Piece", kind: Kind::Mask, x: 0.742, y: 0.611 },
    P { scene: "Fungus2_03", id: "Shiny Item", kind: Kind::Shiny, x: 0.805, y: 0.878 },
    P { scene: "Fungus2_04", id: "Geo Rock Fung 01", kind: Kind::Rock, x: 0.825, y: 0.831 },
    P { scene: "Fungus2_04", id: "Shiny Item", kind: Kind::Shiny, x: 0.61, y: 0.412 },
    P { scene: "Fungus2_05", id: "Shiny Item", kind: Kind::Shiny, x: 0.4, y: 0.747 },
    P { scene: "Fungus2_08", id: "Geo Rock Fung 01", kind: Kind::Rock, x: 0.123, y: 0.468 },
    P { scene: "Fungus2_10", id: "Geo Rock Fung 01", kind: Kind::Rock, x: 0.949, y: 0.891 },
    P { scene: "Fungus2_11", id: "Geo Rock Fung 01", kind: Kind::Rock, x: 0.857, y: 0.885 },
    P { scene: "Fungus2_11", id: "Geo Rock Fung 02", kind: Kind::Rock, x: 0.78, y: 0.885 },
    P { scene: "Fungus2_13", id: "Geo Rock Fung 01", kind: Kind::Rock, x: 0.143, y: 0.387 },
    P { scene: "Fungus2_13", id: "Geo Rock Fung 01 (1)", kind: Kind::Rock, x: 0.52, y: 0.309 },
    P { scene: "Fungus2_13", id: "Geo Rock Fung 02", kind: Kind::Rock, x: 0.191, y: 0.386 },
    P { scene: "Fungus2_14", id: "Geo Rock 1", kind: Kind::Rock, x: 0.358, y: 0.525 },
    P { scene: "Fungus2_14", id: "Geo Rock 2", kind: Kind::Rock, x: 0.475, y: 0.771 },
    P { scene: "Fungus2_14", id: "Geo Rock 2 (1)", kind: Kind::Rock, x: 0.249, y: 0.527 },
    P { scene: "Fungus2_14", id: "Geo Rock 2 (2)", kind: Kind::Rock, x: 0.168, y: 0.821 },
    P { scene: "Fungus2_14", id: "Geo Rock 2 (3)", kind: Kind::Rock, x: 0.111, y: 0.822 },
    P { scene: "Fungus2_14", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.105, y: 0.495 },
    P { scene: "Fungus2_15", id: "Geo Rock 1", kind: Kind::Rock, x: 0.42, y: 0.422 },
    P { scene: "Fungus2_15", id: "Geo Rock 1 (1)", kind: Kind::Rock, x: 0.034, y: 0.304 },
    P { scene: "Fungus2_17", id: "Shiny Item", kind: Kind::Shiny, x: 0.745, y: 0.56 },
    P { scene: "Fungus2_18", id: "Geo Rock Fung 01", kind: Kind::Rock, x: 0.616, y: 0.581 },
    P { scene: "Fungus2_18", id: "Geo Rock Fung 01 (1)", kind: Kind::Rock, x: 0.5, y: 0.781 },
    P { scene: "Fungus2_18", id: "Geo Rock Fung 02 (1)", kind: Kind::Rock, x: 0.437, y: 0.083 },
    P { scene: "Fungus2_18", id: "Geo Rock Fung 02 (2)", kind: Kind::Rock, x: 0.629, y: 0.58 },
    P { scene: "Fungus2_20", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.765, y: 0.155 },
    P { scene: "Fungus2_21", id: "Geo Rock 1", kind: Kind::Rock, x: 0.67, y: 0.742 },
    P { scene: "Fungus2_23", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.601, y: 0.056 },
    P { scene: "Fungus2_25", id: "Geo Rock Deepnest", kind: Kind::Rock, x: 0.204, y: 0.711 },
    P { scene: "Fungus2_25", id: "Geo Rock Deepnest (1)", kind: Kind::Rock, x: 0.424, y: 0.513 },
    P { scene: "Fungus2_25", id: "Geo Rock Deepnest (2)", kind: Kind::Rock, x: 0.025, y: 0.71 },
    P { scene: "Fungus2_25", id: "Heart Piece", kind: Kind::Mask, x: 0.539, y: 0.416 },
    P { scene: "Fungus2_29", id: "Geo Rock Fung 01", kind: Kind::Rock, x: 0.656, y: 0.542 },
    P { scene: "Fungus2_29", id: "Shiny Item", kind: Kind::Shiny, x: 0.142, y: 0.535 },
    P { scene: "Fungus2_30", id: "Geo Rock Fung 01", kind: Kind::Rock, x: 0.576, y: 0.729 },
    P { scene: "Fungus2_30", id: "Geo Rock Fung 01 (1)", kind: Kind::Rock, x: 0.685, y: 0.336 },
    P { scene: "Fungus2_31", id: "Shiny Item", kind: Kind::Shiny, x: 0.398, y: 0.707 },
    P { scene: "Fungus2_31", id: "Shiny Item Charm", kind: Kind::Shiny, x: 0.437, y: 0.457 },
    P { scene: "Fungus2_34", id: "Shiny Item", kind: Kind::Shiny, x: 0.748, y: 0.574 },
    P { scene: "Fungus3_03", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.947, y: 0.675 },
    P { scene: "Fungus3_10", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.272, y: 0.791 },
    P { scene: "Fungus3_26", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.903, y: 0.561 },
    P { scene: "Fungus3_26", id: "Shiny Item", kind: Kind::Shiny, x: 0.257, y: 0.767 },
    P { scene: "Fungus3_28", id: "Shiny Item", kind: Kind::Shiny, x: 0.174, y: 0.212 },
    P { scene: "Fungus3_30", id: "Shiny Item", kind: Kind::Shiny, x: 0.537, y: 0.586 },
    P { scene: "Fungus3_39", id: "Geo Rock Green Path 01", kind: Kind::Rock, x: 0.032, y: 0.106 },
    P { scene: "Fungus3_39", id: "Geo Rock Green Path 01 (1)", kind: Kind::Rock, x: 0.316, y: 0.564 },
    P { scene: "Fungus3_39", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.944, y: 0.653 },
    P { scene: "Fungus3_48", id: "Geo Rock Green Path 02", kind: Kind::Rock, x: 0.441, y: 0.141 },
    P { scene: "Fungus3_48", id: "Shiny Item", kind: Kind::Shiny, x: 0.065, y: 0.197 },
    // The save knows it by its persistence id, not by its object's name.
    P { scene: "Grimm_Main_Tent", id: "Grimm Chest", kind: Kind::Chest, x: 0.416, y: 0.048 },
    P { scene: "Grimm_Main_Tent", id: "Shiny Item", kind: Kind::Shiny, x: 0.416, y: 0.115 },
    P { scene: "Hive_01", id: "Geo Rock Hive", kind: Kind::Rock, x: 0.83, y: 0.584 },
    P { scene: "Hive_02", id: "Geo Rock Hive", kind: Kind::Rock, x: 0.608, y: 0.301 },
    P { scene: "Hive_02", id: "Geo Rock Hive (1)", kind: Kind::Rock, x: 0.929, y: 0.207 },
    P { scene: "Hive_02", id: "Geo Rock Hive (2)", kind: Kind::Rock, x: 0.671, y: 0.851 },
    P { scene: "Hive_03", id: "Geo Rock Hive", kind: Kind::Rock, x: 0.364, y: 0.874 },
    P { scene: "Hive_03", id: "Geo Rock Hive (1)", kind: Kind::Rock, x: 0.756, y: 0.748 },
    P { scene: "Hive_03", id: "Geo Rock Hive (2)", kind: Kind::Rock, x: 0.418, y: 0.867 },
    P { scene: "Hive_04", id: "Geo Rock Hive", kind: Kind::Rock, x: 0.546, y: 0.79 },
    P { scene: "Hive_04", id: "Geo Rock Hive (1)", kind: Kind::Rock, x: 0.787, y: 0.797 },
    P { scene: "Hive_04", id: "Heart Piece", kind: Kind::Mask, x: 0.595, y: 0.634 },
    P { scene: "Hive_05", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.315, y: 0.216 },
    P { scene: "Mines_02", id: "Geo Rock 1", kind: Kind::Rock, x: 0.563, y: 0.157 },
    P { scene: "Mines_02", id: "Geo Rock Mine", kind: Kind::Rock, x: 0.424, y: 0.266 },
    P { scene: "Mines_02", id: "Geo Rock Mine (1)", kind: Kind::Rock, x: 0.83, y: 0.716 },
    P { scene: "Mines_04", id: "Geo Rock Mine", kind: Kind::Rock, x: 0.825, y: 0.393 },
    P { scene: "Mines_04", id: "Geo Rock Mine (1)", kind: Kind::Rock, x: 0.884, y: 0.406 },
    P { scene: "Mines_05", id: "Geo Rock Mine", kind: Kind::Rock, x: 0.243, y: 0.184 },
    P { scene: "Mines_11", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.809, y: 0.623 },
    P { scene: "Mines_16", id: "Geo Rock Mine", kind: Kind::Rock, x: 0.567, y: 0.581 },
    P { scene: "Mines_20", id: "Geo Rock Mine (2)", kind: Kind::Rock, x: 0.11, y: 0.742 },
    P { scene: "Mines_20", id: "Geo Rock Mine (3)", kind: Kind::Rock, x: 0.316, y: 0.781 },
    P { scene: "Mines_20", id: "Geo Rock Mine (4)", kind: Kind::Rock, x: 0.799, y: 0.813 },
    P { scene: "Mines_20", id: "Shiny Item (1)", kind: Kind::Shiny, x: 0.628, y: 0.867 },
    P { scene: "Mines_25", id: "Geo Rock Mine", kind: Kind::Rock, x: 0.2, y: 0.405 },
    P { scene: "Mines_25", id: "Geo Rock Mine (1)", kind: Kind::Rock, x: 0.233, y: 0.397 },
    P { scene: "Mines_25", id: "Geo Rock Mine (2)", kind: Kind::Rock, x: 0.318, y: 0.77 },
    P { scene: "Mines_25", id: "Geo Rock Mine (3)", kind: Kind::Rock, x: 0.367, y: 0.735 },
    P { scene: "Mines_25", id: "Geo Rock Mine (4)", kind: Kind::Rock, x: 0.508, y: 0.735 },
    P { scene: "Mines_29", id: "Shiny Item", kind: Kind::Shiny, x: 0.085, y: 0.607 },
    P { scene: "Mines_30", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.837, y: 0.526 },
    P { scene: "Mines_31", id: "Geo Rock Mine", kind: Kind::Rock, x: 0.148, y: 0.175 },
    P { scene: "Mines_32", id: "Heart Piece", kind: Kind::Mask, x: 0.135, y: 0.437 },
    P { scene: "Mines_33", id: "Geo Rock 2", kind: Kind::Rock, x: 0.332, y: 0.081 },
    P { scene: "Mines_33", id: "Geo Rock 2 (1)", kind: Kind::Rock, x: 0.306, y: 0.081 },
    P { scene: "Mines_33", id: "Geo Rock 2 (2)", kind: Kind::Rock, x: 0.552, y: 0.081 },
    P { scene: "Mines_34", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.226, y: 0.675 },
    P { scene: "Mines_36", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.373, y: 0.145 },
    P { scene: "Mines_37", id: "Chest", kind: Kind::Chest, x: 0.385, y: 0.243 },
    P { scene: "Mines_37", id: "Geo Rock Mine", kind: Kind::Rock, x: 0.275, y: 0.364 },
    P { scene: "Mines_37", id: "Geo Rock Mine (1)", kind: Kind::Rock, x: 0.285, y: 0.714 },
    P { scene: "RestingGrounds_08", id: "Shiny Item", kind: Kind::Shiny, x: 0.893, y: 0.329 },
    P { scene: "RestingGrounds_10", id: "Chest", kind: Kind::Chest, x: 0.622, y: 0.294 },
    P { scene: "RestingGrounds_10", id: "Geo Rock Grave 01", kind: Kind::Rock, x: 0.202, y: 0.487 },
    P { scene: "RestingGrounds_10", id: "Geo Rock Grave 02", kind: Kind::Rock, x: 0.421, y: 0.588 },
    P { scene: "RestingGrounds_10", id: "Geo Rock Grave 02 (1)", kind: Kind::Rock, x: 0.146, y: 0.487 },
    P { scene: "RestingGrounds_10", id: "Shiny Item", kind: Kind::Shiny, x: 0.96, y: 0.11 },
    P { scene: "RestingGrounds_10", id: "Shiny Item (1)", kind: Kind::Shiny, x: 0.271, y: 0.439 },
    P { scene: "RestingGrounds_10", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.939, y: 0.604 },
    P { scene: "RestingGrounds_17", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.225, y: 0.301 },
    P { scene: "Room_Bretta", id: "Heart Piece", kind: Kind::Mask, x: 0.565, y: 0.307 },
    P { scene: "Room_Colosseum_Bronze", id: "Shiny Item", kind: Kind::Shiny, x: 0.698, y: 0.66 },
    P { scene: "Room_Colosseum_Silver", id: "Shiny Item", kind: Kind::Shiny, x: 0.698, y: 0.66 },
    P { scene: "Room_Fungus_Shaman", id: "Geo Rock Green Path 02", kind: Kind::Rock, x: 0.846, y: 0.741 },
    P { scene: "Room_GG_Shortcut", id: "Geo Rock Fung 01", kind: Kind::Rock, x: 0.07, y: 0.788 },
    P { scene: "Room_GG_Shortcut", id: "Geo Rock Fung 02 (1)", kind: Kind::Rock, x: 0.074, y: 0.686 },
    P { scene: "Room_Mansion", id: "Heart Piece", kind: Kind::Mask, x: 0.459, y: 0.389 },
    P { scene: "Room_Mender_House", id: "Shiny Item", kind: Kind::Shiny, x: 0.625, y: 0.26 },
    P { scene: "Room_Queen", id: "Shiny Item RoyalCharm", kind: Kind::Shiny, x: 0.749, y: 0.224 },
    P { scene: "Room_Wyrm", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.144, y: 0.198 },
    P { scene: "Ruins1_03", id: "Geo Rock City 1", kind: Kind::Rock, x: 0.245, y: 0.606 },
    P { scene: "Ruins1_03", id: "Shiny Item", kind: Kind::Shiny, x: 0.538, y: 0.818 },
    P { scene: "Ruins1_05b", id: "Geo Rock City 1 (1)", kind: Kind::Rock, x: 0.137, y: 0.84 },
    P { scene: "Ruins1_05c", id: "Geo Rock City 1", kind: Kind::Rock, x: 0.525, y: 0.416 },
    P { scene: "Ruins1_05c", id: "Shiny Item", kind: Kind::Shiny, x: 0.523, y: 0.552 },
    P { scene: "Ruins1_17", id: "Shiny Item", kind: Kind::Shiny, x: 0.879, y: 0.702 },
    P { scene: "Ruins1_28", id: "Shiny Item", kind: Kind::Shiny, x: 0.501, y: 0.055 },
    P { scene: "Ruins1_30", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.894, y: 0.773 },
    P { scene: "Ruins1_32", id: "Chest", kind: Kind::Chest, x: 0.179, y: 0.907 },
    P { scene: "Ruins1_32", id: "Geo Rock City 1", kind: Kind::Rock, x: 0.621, y: 0.804 },
    P { scene: "Ruins1_32", id: "Shiny Item", kind: Kind::Shiny, x: 0.639, y: 0.293 },
    P { scene: "Ruins2_01", id: "Geo Rock City 1", kind: Kind::Rock, x: 0.064, y: 0.816 },
    P { scene: "Ruins2_03", id: "Chest", kind: Kind::Chest, x: 0.148, y: 0.861 },
    P { scene: "Ruins2_03", id: "Shiny Item", kind: Kind::Shiny, x: 0.327, y: 0.913 },
    P { scene: "Ruins2_05", id: "Geo Rock City 1", kind: Kind::Rock, x: 0.57, y: 0.529 },
    P { scene: "Ruins2_05", id: "Shiny Item", kind: Kind::Shiny, x: 0.838, y: 0.241 },
    P { scene: "Ruins2_06", id: "Geo Rock City 1", kind: Kind::Rock, x: 0.79, y: 0.47 },
    P { scene: "Ruins2_08", id: "Shiny Item", kind: Kind::Shiny, x: 0.109, y: 0.715 },
    P { scene: "Ruins2_09", id: "Vessel Fragment", kind: Kind::Vessel, x: 0.884, y: 0.186 },
    P { scene: "Ruins2_11", id: "Shiny Item CollectorMap", kind: Kind::Shiny, x: 0.289, y: 0.795 },
    P { scene: "Ruins_Elevator", id: "Geo Rock City 1", kind: Kind::Rock, x: 0.248, y: 0.327 },
    P { scene: "Ruins_Elevator", id: "Shiny Item", kind: Kind::Shiny, x: 0.589, y: 0.594 },
    P { scene: "Ruins_Elevator", id: "Shiny Item (1)", kind: Kind::Shiny, x: 0.487, y: 0.032 },
    P { scene: "Tutorial_01", id: "Chest", kind: Kind::Chest, x: 0.892, y: 0.222 },
    P { scene: "Tutorial_01", id: "Geo Rock 1", kind: Kind::Rock, x: 0.81, y: 0.071 },
    P { scene: "Tutorial_01", id: "Geo Rock 2", kind: Kind::Rock, x: 0.296, y: 0.57 },
    P { scene: "Tutorial_01", id: "Geo Rock 3", kind: Kind::Rock, x: 0.046, y: 0.132 },
    P { scene: "Tutorial_01", id: "Geo Rock 4", kind: Kind::Rock, x: 0.537, y: 0.684 },
    P { scene: "Tutorial_01", id: "Geo Rock 5", kind: Kind::Rock, x: 0.818, y: 0.446 },
    P { scene: "Tutorial_01", id: "Shiny Item (1)", kind: Kind::Shiny, x: 0.893, y: 0.212 },
    P { scene: "Waterways_01", id: "Geo Rock City 1", kind: Kind::Rock, x: 0.716, y: 0.457 },
    P { scene: "Waterways_01", id: "Geo Rock City 1 (1)", kind: Kind::Rock, x: 0.97, y: 0.86 },
    P { scene: "Waterways_03", id: "Shiny Item", kind: Kind::Shiny, x: 0.864, y: 0.126 },
    P { scene: "Waterways_04b", id: "Geo Rock City 1", kind: Kind::Rock, x: 0.346, y: 0.507 },
    P { scene: "Waterways_04b", id: "Heart Piece", kind: Kind::Mask, x: 0.089, y: 0.225 },
    P { scene: "Waterways_04b", id: "Shiny Item", kind: Kind::Shiny, x: 0.301, y: 0.864 },
    P { scene: "Waterways_05", id: "Shiny Item", kind: Kind::Shiny, x: 0.69, y: 0.431 },
    P { scene: "Waterways_05", id: "Shiny Item R", kind: Kind::Shiny, x: 0.674, y: 0.133 },
    P { scene: "Waterways_07", id: "Geo Rock City 1", kind: Kind::Rock, x: 0.12, y: 0.466 },
    P { scene: "Waterways_08", id: "Geo Rock City 1", kind: Kind::Rock, x: 0.209, y: 0.324 },
    P { scene: "Waterways_12", id: "Shiny Item", kind: Kind::Shiny, x: 0.157, y: 0.863 },
    P { scene: "Waterways_13", id: "Shiny Item Acid", kind: Kind::Shiny, x: 0.752, y: 0.17 },
    P { scene: "Waterways_15", id: "Shiny Item Stand", kind: Kind::Shiny, x: 0.875, y: 0.152 },
    P { scene: "White_Palace_09", id: "Shiny Item RoyalCharm", kind: Kind::Shiny, x: 0.405, y: 0.649 },
];

/// Where an item that lies on the ground is: a charm (`gotCharm_5`) or an
/// ability (`hasDash`), from the shiny thing that gives it.
pub fn item_spot(key: &str) -> Option<(&'static str, f32, f32)> {
    let shiny = SHINIES.iter().find(|x| {
        x.4 == key || key.strip_prefix("gotCharm_").and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| x.3 == n && x.2 == 0)
    })?;
    PICKUPS.iter().find(|p| p.scene == shiny.0 && p.id == shiny.1).map(|p| (p.scene, p.x, p.y))
}

impl Kind {
    pub fn label(self, fr: bool) -> &'static str {
        match (self, fr) {
            (Kind::Mask, true) => "Fragment de masque",
            (Kind::Mask, false) => "Mask shard",
            (Kind::Vessel, true) => "Fragment de réceptacle",
            (Kind::Vessel, false) => "Vessel fragment",
            (Kind::Chest, true) => "Coffre de géo",
            (Kind::Chest, false) => "Geo chest",
            (Kind::Rock, true) => "Rocher de géo",
            (Kind::Rock, false) => "Geo rock",
            (Kind::Shiny, true) => "Objet au sol",
            (Kind::Shiny, false) => "Item on the ground",
        }
    }

}

/// What each shiny thing on the ground is: its scene, its object, the
/// game's number for it (the `Trinket Num` of its `Shiny Control`, 0 for a
/// charm or an ability), the charm it gives (its `Charm ID`), and what it
/// is when the scene says so (an ability, a key item). A shiny thing none of
/// these name is not listed: Hundo does not show what it cannot name.
const SHINIES: &[(&str, &str, u8, u8, &str)] = &[
    ("Tutorial_01", "Shiny Item (1)", 0, 6, ""),
    ("Room_Colosseum_Bronze", "Shiny Item", 13, 0, ""),
    ("Room_Colosseum_Silver", "Shiny Item", 14, 0, ""),
    ("Crossroads_01", "Shiny Item", 2, 0, ""),
    ("Crossroads_10", "Shiny Item", 9, 0, ""),
    ("Crossroads_22", "Shiny Item", 0, 22, ""),
    ("Crossroads_38", "Shiny Item Rancid Egg", 11, 0, ""),
    ("Crossroads_38", "Shiny Item Grubsong", 0, 3, ""),
    ("Crossroads_38", "Shiny Item Relic2", 2, 0, ""),
    ("Crossroads_38", "Shiny Item Ore", 14, 0, ""),
    ("Crossroads_38", "Shiny Item Grubberfly", 0, 35, ""),
    ("Crossroads_38", "Shiny Item Relic3", 3, 0, ""),
    ("Crossroads_ShamanTemple", "Shiny Item", 0, 20, ""),
    ("Ruins_Elevator", "Shiny Item", 11, 0, ""),
    ("Ruins_Elevator", "Shiny Item (1)", 1, 0, ""),
    ("Ruins1_03", "Shiny Item", 2, 0, ""),
    ("Ruins1_05c", "Shiny Item", 11, 0, ""),
    ("Ruins1_17", "Shiny Item", 12, 0, ""),
    ("Ruins1_30", "Shiny Item Stand", 0, 33, ""),
    ("Ruins1_28", "Shiny Item", 1, 0, ""),
    ("Ruins1_32", "Shiny Item", 2, 0, ""),
    ("Ruins2_03", "Shiny Item", 2, 0, ""),
    ("Ruins2_05", "Shiny Item", 1, 0, ""),
    ("Ruins2_08", "Shiny Item", 2, 0, ""),
    ("Ruins2_11", "Shiny Item CollectorMap", 0, 0, "collectorMap"),
    ("Fungus1_04", "Shiny Item", 0, 0, "hasDash"),
    ("Fungus1_08", "Shiny Item", 0, 0, "hunterJournal"),
    ("Fungus1_08", "Shiny Item HunterMark", 0, 0, "huntersMark"),
    ("Fungus1_10", "Shiny Item", 2, 0, ""),
    ("Fungus1_11", "Shiny Item", 1, 0, ""),
    ("Fungus1_14", "Shiny Item", 0, 12, ""),
    ("Fungus1_15", "Shiny Item", 11, 0, ""),
    ("Fungus1_22", "Shiny Item", 1, 0, ""),
    ("Fungus1_28", "Shiny Item", 0, 5, ""),
    ("Fungus1_Slug", "Shiny Item", 0, 28, ""),
    ("Fungus1_Slug", "Shiny Item Return", 0, 28, ""),
    ("Fungus2_03", "Shiny Item", 2, 0, ""),
    ("Fungus2_04", "Shiny Item", 1, 0, ""),
    ("Fungus2_05", "Shiny Item", 13, 0, ""),
    ("Fungus2_14", "Shiny Item Stand", 0, 0, "hasWalljump"),
    ("Fungus2_17", "Shiny Item", 1, 0, ""),
    ("Fungus2_20", "Shiny Item Stand", 0, 17, ""),
    ("Fungus2_23", "Shiny Item Stand", 0, 31, ""),
    ("Fungus2_29", "Shiny Item", 11, 0, ""),
    ("Fungus2_31", "Shiny Item Charm", 0, 13, ""),
    ("Fungus2_31", "Shiny Item", 2, 0, ""),
    ("Fungus2_34", "Shiny Item", 2, 0, ""),
    ("Fungus3_26", "Shiny Item", 2, 0, ""),
    ("Fungus3_28", "Shiny Item", 13, 0, ""),
    ("Fungus3_30", "Shiny Item", 2, 0, ""),
    ("Fungus3_39", "Shiny Item Stand", 10, 0, ""),
    ("Fungus3_48", "Shiny Item", 2, 0, ""),
    ("Cliffs_01", "Shiny Item", 3, 0, ""),
    ("Cliffs_01", "Shiny Item (1)", 1, 0, ""),
    ("Cliffs_05", "Shiny Item Stand", 0, 27, ""),
    ("RestingGrounds_08", "Shiny Item", 3, 0, ""),
    ("RestingGrounds_10", "Shiny Item Stand", 0, 21, ""),
    ("RestingGrounds_10", "Shiny Item", 1, 0, ""),
    ("RestingGrounds_10", "Shiny Item (1)", 2, 0, ""),
    ("RestingGrounds_17", "Shiny Item Stand", 0, 38, ""),
    ("Mines_11", "Shiny Item Stand", 8, 0, ""),
    ("Mines_20", "Shiny Item (1)", 1, 0, ""),
    ("Mines_29", "Shiny Item", 11, 0, ""),
    ("Mines_30", "Shiny Item Stand", 3, 0, ""),
    ("Mines_34", "Shiny Item Stand", 14, 0, ""),
    ("Mines_36", "Shiny Item Stand", 0, 34, ""),
    ("Deepnest_16", "Shiny Item", 2, 0, ""),
    ("Deepnest_26b", "Shiny Item", 6, 0, ""),
    ("Deepnest_32", "Shiny Item Stand", 14, 0, ""),
    ("Deepnest_33", "Shiny Item", 3, 0, ""),
    ("Deepnest_44", "Shiny Item Stand", 0, 16, ""),
    ("Deepnest_45_v02", "Shiny Item (1)", 0, 39, ""),
    ("Deepnest_45_v02", "Shiny Item", 11, 0, ""),
    ("Deepnest_Spider_Town", "Shiny Item", 2, 0, ""),
    ("Deepnest_East_07", "Shiny Item (1)", 11, 0, ""),
    ("Deepnest_East_07", "Shiny Item", 1, 0, ""),
    ("Deepnest_East_08", "Shiny Item", 3, 0, ""),
    ("Deepnest_East_13", "Shiny Item", 1, 0, ""),
    ("Deepnest_East_14b", "Shiny Item", 0, 32, ""),
    ("Deepnest_East_18", "Shiny Item", 1, 0, ""),
    ("Room_Wyrm", "Shiny Item Stand", 0, 0, "hasKingsBrand"),
    ("Abyss_02", "Shiny Item", 1, 0, ""),
    ("Abyss_08", "Shiny Item (1)", 4, 0, ""),
    ("Abyss_08", "Shiny Item", 0, 9, ""),
    ("Abyss_10", "Shiny Item", 4, 0, ""),
    ("Abyss_15", "Shiny Item", 4, 0, ""),
    ("Abyss_17", "Shiny Item Stand", 14, 0, ""),
    ("Abyss_19", "Shiny Item", 0, 0, "hasDoubleJump"),
    ("Abyss_20", "Shiny Item Stand", 12, 0, ""),
    ("Waterways_03", "Shiny Item", 11, 0, ""),
    ("Waterways_04b", "Shiny Item", 11, 0, ""),
    ("Waterways_05", "Shiny Item R", 0, 10, ""),
    ("Waterways_05", "Shiny Item", 0, 10, ""),
    ("Waterways_12", "Shiny Item", 0, 11, ""),
    ("Waterways_15", "Shiny Item Stand", 3, 0, ""),
    ("Hive_05", "Shiny Item Stand", 0, 29, ""),
    ("Grimm_Main_Tent", "Shiny Item", 13, 0, ""),
    ("GG_False_Knight", "Shiny Item", 9, 0, ""),
    ("GG_Lurker", "Shiny Item Key", 12, 0, ""),
    ("GG_Lurker", "Shiny Item", 3, 0, ""),
];

/// The game's text key for a shiny thing's name, by its number or what its
/// scene says it is.
fn shiny_text(n: u8, special: &str) -> Option<&'static str> {
    Some(match (n, special) {
        (_, "huntersMark") => "NAME_HUNTERMARK",
        (_, "hunterJournal") => "INV_NAME_JOURNAL",
        (_, s) if !s.is_empty() => return None,
        (1, _) => "INV_NAME_TRINKET1",
        (2, _) => "INV_NAME_TRINKET2",
        (3, _) => "INV_NAME_TRINKET3",
        (4, _) => "INV_NAME_TRINKET4",
        (6, _) => "INV_NAME_TRAM_PASS",
        (8, _) => "INV_NAME_STOREKEY",
        (9, _) => "INV_NAME_CITYKEY",
        (10, _) => "INV_NAME_LOVEKEY",
        (11, _) => "INV_NAME_RANCIDEGG",
        (12, _) => "INV_NAME_SIMPLEKEY",
        (13, _) => "INV_NAME_NOTCH",
        (14, _) => "INV_NAME_ORE",
        _ => return None,
    })
}

/// The save's flag for having a key item, by the game's number for it or
/// what its scene says it is.
fn key_item_flag(n: u8, special: &str) -> Option<&'static str> {
    Some(match (n, special) {
        (_, "huntersMark") => "hasHuntersMark",
        (_, "hunterJournal") => "hasJournal",
        (6, _) => "hasTramPass",
        (8, _) => "hasSlykey",
        (9, _) => "hasCityKey",
        (10, _) => "hasLoveKey",
        _ => return None,
    })
}

/// A shiny thing's name and inventory picture, by the game's number for it,
/// or by what its scene says it is.
fn shiny(n: u8, special: &str, fr: bool) -> Option<(&'static str, &'static str)> {
    let t = |f: &'static str, e: &'static str| if fr { f } else { e };
    match special {
        "collectorMap" => return Some((t("Carte du Collectionneur", "Collector's Map"), "inv_item__0008_jar_col_map")),
        "huntersMark" => return Some((t("Marque du Chasseur", "Hunter's Mark"), "bestiary_hunter_mark")),
        "hunterJournal" => return Some((t("Journal du Chasseur", "Hunter's Journal"), "pin_shop_hunter")),
        _ => {}
    }
    Some(match n {
        1 => (t("Journal du vagabond", "Wanderer's Journal"), "inv_item__0013_wanderers-journal"),
        2 => (t("Sceau d'Hallownest", "Hallownest Seal"), "inv_item__0012_hallownest-seal"),
        3 => (t("Idole du roi", "King's Idol"), "inv_item__0010_Kings_idol"),
        4 => (t("Œuf arcanique", "Arcane Egg"), "inv_item__0011_arcane-egg"),
        6 => (t("Passe du tramway", "Tram Pass"), "inv_item__0001_tram_pass"),
        8 => (t("Clé du boutiquier", "Shopkeeper's Key"), "inv_item__0002_storeroom_key"),
        9 => (t("Blason de la cité", "City Crest"), "inv_item_city_key"),
        10 => (t("Clé de l'amour", "Love Key"), "inv_Love_Key"),
        11 => (t("Œuf rance", "Rancid Egg"), "inv_rancid_egg"),
        12 => (t("Clé simple", "Simple Key"), "inv_Waterways_Key"),
        13 => (t("Encoche de charme", "Charm Notch"), "Charm_Notch"),
        14 => (t("Minerai pâle", "Pale Ore"), "inv_item__0009_ore"),
        15 => (t("Cœur incassable", "Unbreakable Heart"), "_0002_charm_glass_heal_full"),
        16 => (t("Avarice incassable", "Unbreakable Greed"), "_0003_charm_glass_geo_full"),
        17 => (t("Force incassable", "Unbreakable Strength"), "_0002_charm_glass_attack_up_full"),
        _ => return None,
    })
}

/// How to reach a pickup that is hard to find, by room and object.
const HINTS: &[(&str, &str, &str, &str)] = &[
    ("Cliffs_02", "Geo Rock 1 (1)", "Derrière le décor.", "Behind the scenery."),
    ("Grimm_Main_Tent", "Grimm Chest", "Dans la tente de la Troupe Grimm, une fois la troupe arrivée à Dirtmouth.", "In the Grimm Troupe's tent, once the troupe has come to Dirtmouth."),
];

/// Rooms the game's map does not draw, by the room on the map whose door
/// leads to them (from the scenes' transitions).
pub const DOORS: &[(&str, &str)] = &[
    ("Cliffs_03", "Cliffs_02"),
    ("Crossroads_ShamanTemple", "Crossroads_06"),
    ("Deepnest_45_v02", "Deepnest_39"),
    ("Deepnest_East_17", "Deepnest_East_14"),
    ("Deepnest_Spider_Town", "Deepnest_10"),
    ("Grimm_Main_Tent", "Town"),
    ("Room_Bretta", "Town"),
    ("Room_Colosseum_Bronze", "Deepnest_East_09"),
    ("Room_Colosseum_Gold", "Deepnest_East_09"),
    ("Room_Colosseum_Silver", "Deepnest_East_09"),
    ("Room_Fungus_Shaman", "Fungus3_44"),
    ("Room_Mansion", "RestingGrounds_12"),
    ("Room_Mender_House", "Crossroads_04"),
    // Read from the doors of the game's scenes (tools/places.py).
    ("Room_ruinhouse", "Crossroads_04"),
    ("Room_nailmaster", "Cliffs_02"),
    ("Room_nailmaster_02", "Fungus1_15"),
    ("Room_nailmaster_03", "Deepnest_East_06"),
    ("Room_shop", "Town"),
    ("Room_Sly_Storeroom", "Town"),
    ("Room_mapper", "Town"),
    ("Room_Bretta_Basement", "Town"),
    ("Room_Queen", "Fungus3_48"),
    ("Ruins_House_03", "Ruins2_04"),
    ("RestingGrounds_07", "RestingGrounds_05"),
    ("Fungus1_36", "Fungus1_34"),
    ("Abyss_15", "Abyss_06_Core"),
    ("Room_GG_Shortcut", "GG_Waterways"),
    ("Room_Colosseum_Spectate", "Deepnest_East_09"),
    ("Room_Final_Boss_Atrium", "Crossroads_02"),
    ("Mines_35", "Mines_28"),
    ("Room_Colosseum_02", "Deepnest_East_09"),
];

/// The item a pickup stands for, by id.
pub fn item_id(p: &P) -> String {
    format!("pick-{}-{}", p.scene, p.id)
}

impl Analysis<'_> {
    /// Whether the save has a room's object taken, opened or broken.
    fn taken(&self, p: &P) -> bool {
        // Every shard found: the save keeps no trace of some of them (the
        // stag nest's fragment), but the totals say they are all taken.
        match p.kind {
            Kind::Mask if self.int("maxHealthBase") >= 9 => return true,
            Kind::Vessel if self.int("MPReserveMax") >= 99 => return true,
            _ => {}
        }
        // A key item: the game's own flag for having it says it is taken,
        // whichever room the save files its object under (the Tram Pass lies
        // in Deepnest_26b, the save remembers it in Deepnest_26).
        if p.kind == Kind::Shiny
            && let Some(flag) = SHINIES.iter().find(|x| x.0 == p.scene && x.1 == p.id).and_then(|x| key_item_flag(x.2, x.4))
            && self.bool(flag) == Some(true)
        {
            return true;
        }
        let list = |key: &str| self.save_scene_data(key).into_iter().flatten();
        if p.kind == Kind::Rock {
            return list("geoRocks").any(|r| r["sceneName"] == p.scene && r["id"] == p.id && r["hitsLeft"].as_i64() == Some(0));
        }
        list("persistentBoolItems").any(|r| r["sceneName"] == p.scene && r["id"] == p.id && r["activated"] == true)
    }

    /// Every pickup of one kind, each with its room's area.
    pub(crate) fn pickups(&self, kind: Kind, area_of_scene: &dyn Fn(&str) -> Option<String>) -> Vec<Item> {
        PICKUPS
            .iter()
            .filter(|p| p.kind == kind)
            // A shiny thing is listed only when it is known and not already an
            // item of its own (a charm, an ability: those take its spot).
            .filter(|p| kind != Kind::Shiny || SHINIES.iter().any(|x| x.0 == p.scene && x.1 == p.id && x.3 == 0 && !x.4.starts_with("has")))
            .map(|p| {
                let area = area_of_scene(p.scene);
                // A shiny thing by what it is, when the game says.
                let what = SHINIES.iter().find(|x| x.0 == p.scene && x.1 == p.id).and_then(|x| shiny(x.2, x.4, self.fr));
                // Named as the game's inventory names it, when it does.
                let label = SHINIES
                    .iter()
                    .find(|x| x.0 == p.scene && x.1 == p.id)
                    .and_then(|x| shiny_text(x.2, x.4))
                    .and_then(|key| self.text(key))
                    .unwrap_or_else(|| what.map_or(kind.label(self.fr), |w| w.0).to_string());
                let title = match &area {
                    Some(a) => format!("{label} · {}", self.zone(a)),
                    None => label.to_string(),
                };
                let mut item = Item::new(item_id(p), title, if self.taken(p) { Status::Done } else { Status::Todo });
                if let Some(&(_, _, fr, en)) = HINTS.iter().find(|h| h.0 == p.scene && h.1 == p.id) {
                    item = item.hint(self.t(fr, en));
                }
                if let Some((_, picture)) = what {
                    item = item.image(format!("game:{picture}"));
                }
                match kind {
                    Kind::Chest => item = item.image("game:chest0000"),
                    Kind::Rock => item = item.image("game:InventoryCoin"),
                    Kind::Mask => item = item.image("game:select_game_HUD_0001_health"),
                    Kind::Vessel => item = item.image("game:Inv_0031_inv_soul_piece_full"),
                    _ => {}
                }
                if let Some(a) = area {
                    item = item.location(a);
                }
                item
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The save knows a pickup by its room and name only: two entries alike
    /// would be one thing counted twice, under one item id.
    #[test]
    fn pickups_are_unique() {
        for (i, p) in PICKUPS.iter().enumerate() {
            assert!(!PICKUPS[..i].iter().any(|q| q.scene == p.scene && q.id == p.id), "{} {}", p.scene, p.id);
        }
    }
}
