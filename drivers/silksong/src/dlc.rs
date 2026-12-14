//! The Sea of Sorrow expansion (Silksong 1.1): its region's rooms, bosses,
//! wishes, gear, relics, items, maps, places, the journal's new creatures,
//! fishing, its merchant and what lies in its rooms. The list is
//! `data/dlc.json`, read from the installed game by `tools/dlc.py`; names,
//! descriptions and pictures are the game's own.
//!
//! Everything here belongs to the `sea-of-sorrow` content pack of
//! `driver.toml`, so the reader can leave it out, and is a spoiler until the
//! save has reached the region.

use std::collections::HashMap;
use std::sync::OnceLock;

use hundo_sdk::{Item, Section, Spoiler, Status};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::Words;
use crate::tracker::{self, Tracker};

/// The pack's id, as `[[dlc]]` declares it.
pub const ID: &str = "sea-of-sorrow";

#[derive(Deserialize)]
pub struct Data {
    /// The map's ids for the region's areas, and the game's key for each name.
    pub areas: HashMap<String, String>,
    /// The groups of rooms the game shows on their own (an island), which
    /// the map lays apart, and the game's key for each name.
    #[serde(default)]
    pub groups: HashMap<String, String>,
    pub journal: Vec<Creature>,
    pub pickups: Vec<Pickup>,
    pub reelbugs: Vec<Reelbug>,
    pub wares: Vec<Ware>,
}

/// One of the journal's new entries.
#[derive(Deserialize)]
pub struct Creature {
    pub key: String,
    /// The language sheet's key, without its `NAME_`.
    pub text: String,
    pub image: String,
    pub kills: u32,
    pub required: bool,
    /// The map areas it lives in, the busiest first.
    pub areas: Vec<String>,
    /// Where one of it stands in its busiest room.
    pub spot: Option<(String, f32, f32)>,
}

/// Something lying in one of the region's rooms.
#[derive(Deserialize)]
pub struct Pickup {
    pub scene: String,
    pub id: String,
    /// `item`, `tool`, `rosary`, `rock`, `fossil`, `mask` or `spool`.
    pub kind: String,
    /// What picking it up gives, by the game's name.
    pub gives: String,
    pub text: String,
    /// Remembered as hits left rather than as taken.
    pub int: bool,
    pub x: f32,
    pub y: f32,
}

#[derive(Deserialize)]
pub struct Reelbug {
    pub name: String,
    pub text: Option<String>,
    pub desc: Option<String>,
    pub sprite: Option<String>,
    /// How rare it is: the board pays more for higher tiers.
    pub tier: u32,
    /// Where it bites, in the game's words (`Sheet/KEY`).
    pub region: Option<String>,
    /// The lure it takes: `basic` (the Linecaster's own), `lava` or `locket`.
    #[serde(default = "basic_lure")]
    pub lure: String,
    /// Every room it bites in, the likeliest first.
    #[serde(default)]
    pub spots: Vec<FishingSpot>,
}

fn basic_lure() -> String {
    "basic".into()
}

/// A room one fishes a reelbug in, from the game's scenes.
#[derive(Deserialize)]
pub struct FishingSpot {
    pub scene: String,
    /// Its share of the room's draw, by the game's weights, before the game
    /// favours what is not caught yet: a likelihood, not odds.
    pub share: f32,
    /// Where in the room one casts, as a share of its size (-1 when unsure).
    pub at: (f32, f32),
}

/// The lures, in the order one gets them: the pack's item for having each,
/// and its name in the game's words (with ours when the game has none).
pub const LURES: [(&str, &str, &str, &str, &str); 3] = [
    ("basic", "sos-tool-linecaster", "INV_NAME_LINECASTERLURE", "Leurre du Lancelignes", "Linecaster lure"),
    ("lava", "sos-flag-haslavalure", "INV_NAME_LAVA_LURE", "Leurre de lave", "Lava lure"),
    ("locket", "sos-flag-haslocketlure", "INV_NAME_LOCKET_LURE", "Leurre médaillon", "Locket lure"),
];

/// What one fishes with besides the lures: taken out of the sections they
/// are listed in, to stand with the reelbugs.
const GEAR: [&str; 1] = ["sos-item-fishing-hook"];

#[derive(Deserialize)]
pub struct Ware {
    pub merchant: String,
    pub scene: String,
    pub x: f32,
    pub y: f32,
    pub text: Option<String>,
    pub geo: u32,
    pub flag: String,
    pub gives: String,
    pub tool: bool,
    pub sprite: Option<String>,
}

const DATA: &str = include_str!("../data/dlc.json");

/// The pack's own data.
pub fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| serde_json::from_str(DATA).expect("data/dlc.json is checked by the tests"))
}

/// The pack's sections and rooms, in the tracker's format.
pub fn tracker() -> &'static Tracker {
    static T: OnceLock<Tracker> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(DATA).expect("data/dlc.json is checked by the tests"))
}

/// The game's key for one of the region's map areas.
pub fn zone_key(area: &str) -> Option<&'static str> {
    data().areas.get(area).map(|k| k.split_once('/').map_or(k.as_str(), |(_, k)| k))
}

/// The game's key for the name of a group the map lays apart (an island).
pub fn group_key(group: &str) -> Option<&'static str> {
    data().groups.get(group).map(|k| k.split_once('/').map_or(k.as_str(), |(_, k)| k))
}

/// Whether the save has reached the region: until then, all of it is a
/// spoiler.
pub fn reached(pd: &Map<String, Value>, visited: &dyn Fn(&str) -> bool) -> bool {
    let flag = |k: &str| pd.get(k) == Some(&Value::Bool(true));
    flag("visitedBayTown") || flag("bayIntroSequenceCompleted") || tracker().rooms_scenes().any(visited)
}

/// How the pack's things show: hidden until the region is reached.
pub fn spoiler(reached: bool) -> Spoiler {
    if reached { Spoiler::None } else { Spoiler::Major }
}

/// The journal's new creatures, as the journal shows them.
pub fn journal(pd: &Map<String, Value>, words: &Words, fr: bool, reached: bool) -> Vec<Item> {
    let kills = crate::journal::kills(pd);
    data()
        .journal
        .iter()
        .map(|e| {
            let name = words.get(&format!("NAME_{}", e.text)).unwrap_or_else(|| e.key.clone());
            let met = kills.get(e.key.as_str()).copied();
            let mut item = Item::count(format!("journal-{}", e.key), name, met.unwrap_or(0), e.kills)
                .areas(e.areas.iter().map(|a| words.zone(a)))
                .dlc(ID);
            if !e.image.is_empty() {
                item = item.image(format!("game:{}", e.image));
            }
            if met.is_some() && item.status == Status::Todo {
                item.status = Status::InProgress;
            }
            // Not yet met: hidden as the game hides it, and the region too.
            item = item.spoiler(if met.is_none() { Spoiler::Major } else { spoiler(reached) });
            if !e.required {
                item = item.hint(if fr { "Ne compte pas pour compléter le journal" } else { "Not needed to complete the journal" });
            }
            let mut details = Vec::new();
            if let Some(d) = words.get(&format!("DESC_{}", e.text)) {
                details.push(d);
            }
            if item.status == Status::Done
                && let Some(n) = words.get(&format!("NOTE_{}", e.text))
            {
                details.push(n);
            }
            if !details.is_empty() {
                item = item.details(details.join("\n\n"));
            }
            item
        })
        .collect()
}

/// The board's collection of reelbugs, caught with the Linecaster all over
/// Pharloom, one section per lure they take: caught once one is in the
/// inventory or was, done once hung on the board. Each says where it bites,
/// area by area, how likely, and stands on the map at its likeliest spot.
pub fn fishing(pd: &Map<String, Value>, words: &Words, fr: bool, reached: bool, area_of_scene: &dyn Fn(&str) -> Option<String>) -> Vec<Section> {
    let saved = |list: &str| pd.get(list).and_then(|l| l["savedData"].as_array()).into_iter().flatten();
    let deposited = |name: &str| saved("ReelbugsDeposited").any(|e| e["Name"] == name && e["Data"]["IsDeposited"] == true);
    let caught = |name: &str| saved("Collectables").any(|e| e["Name"] == name) || saved("ReelbugsDeposited").any(|e| e["Name"] == name);
    let t = |f: &'static str, e: &'static str| if fr { f } else { e };
    let fish = t("Poissons", "Fish");
    LURES
        .iter()
        .map(|&(lure, _, key, fr_name, en_name)| {
            let lure_name = words.get(key).unwrap_or_else(|| t(fr_name, en_name).to_string());
            let items = data()
                .reelbugs
                .iter()
                .filter(|r| r.lure == lure)
                .map(|r| {
                    let key = |k: &Option<String>| k.as_deref().map(|k| k.split_once('/').map_or(k, |(_, k)| k)).and_then(|k| words.get(k));
                    let title = key(&r.text).unwrap_or_else(|| r.name.trim_start_matches("Reelbug ").to_string());
                    let status = if deposited(&r.name) {
                        Status::Done
                    } else if caught(&r.name) {
                        Status::InProgress
                    } else {
                        Status::Todo
                    };
                    let mut item = Item::new(reelbug_id(r), title, status).spoiler(spoiler(reached)).dlc(ID);
                    let mut hint = Vec::new();
                    if let Some(region) = key(&r.region) {
                        hint.push(region);
                    }
                    hint.push(lure_name.clone());
                    if r.tier > 0 {
                        hint.push(format!("{} {}", t("Rareté", "Rarity"), "★".repeat(r.tier as usize)));
                    }
                    if status == Status::InProgress {
                        hint.push(t("Pêché, pas encore accroché au tableau", "Caught, not yet hung on the board").to_string());
                    }
                    item = item.hint(hint.join(" · "));
                    // Area by area: its best likelihood there, in how many rooms.
                    let mut areas: Vec<(String, f32, usize)> = Vec::new();
                    for spot in &r.spots {
                        let Some(area) = area_of_scene(&spot.scene) else { continue };
                        match areas.iter_mut().find(|a| a.0 == area) {
                            Some(a) => {
                                a.1 = a.1.max(spot.share);
                                a.2 += 1;
                            }
                            None => areas.push((area, spot.share, 1)),
                        }
                    }
                    let mut details = Vec::new();
                    if let Some(d) = key(&r.desc) {
                        details.push(d);
                    }
                    if !areas.is_empty() {
                        let lines: Vec<String> = areas
                            .iter()
                            .map(|(area, share, rooms)| {
                                let how = likelihood(*share, fr);
                                let rooms = match (rooms, fr) {
                                    (1, true) => "1 pièce".to_string(),
                                    (1, false) => "1 room".to_string(),
                                    (n, true) => format!("{n} pièces"),
                                    (n, false) => format!("{n} rooms"),
                                };
                                format!("• {area} — {how} ({rooms})")
                            })
                            .collect();
                        details.push(format!("{}\n{}", t("Où le pêcher, avec ce leurre :", "Where to fish it, with this lure:"), lines.join("\n")));
                        item = item.location(areas[0].0.clone()).areas(areas.iter().map(|a| a.0.clone()));
                    }
                    if !details.is_empty() {
                        item = item.details(details.join("\n\n"));
                    }
                    if let Some(s) = &r.sprite {
                        item = item.image(format!("game:{s}"));
                    }
                    item
                })
                .collect();
            Section::new(format!("sosFish-{lure}"), format!("{fish} · {lure_name}"), items).gallery()
        })
        .collect()
}

/// How likely a reelbug bites in a room, in words: the game's weights are
/// bent as one fishes, so a figure would promise too much.
fn likelihood(share: f32, fr: bool) -> &'static str {
    match (share, fr) {
        (s, true) if s >= 0.4 => "souvent",
        (s, false) if s >= 0.4 => "often",
        (s, true) if s >= 0.15 => "parfois",
        (s, false) if s >= 0.15 => "sometimes",
        (_, true) => "rarement",
        (_, false) => "rarely",
    }
}

/// The item a reelbug of the board stands for.
pub fn reelbug_id(r: &Reelbug) -> String {
    format!("sos-reelbug-{}", r.name.to_lowercase().replace(' ', "-"))
}

/// Where each reelbug stands on the map: its likeliest room, where one casts.
pub fn reelbug_spots() -> impl Iterator<Item = (String, &'static str, f32, f32)> {
    data().reelbugs.iter().filter_map(|r| r.spots.first().map(|s| (reelbug_id(r), s.scene.as_str(), s.at.0, s.at.1)))
}

/// The item a pickup stands for, by id.
pub fn pickup_id(p: &Pickup) -> String {
    format!("pick-{}-{}", p.scene, p.id)
}

/// Whether the save has a room's object taken or broken.
fn taken(scenes: Option<&Value>, p: &Pickup) -> bool {
    let list = |key: &str| scenes.and_then(|s| s[key]["serializedList"].as_array()).into_iter().flatten();
    let here = |r: &&Value| r["SceneName"].as_str().is_some_and(|s| s.eq_ignore_ascii_case(&p.scene)) && r["ID"] == p.id.as_str();
    match p.kind.as_str() {
        // Hits left: none once broken.
        "rock" => list("geoRocks").filter(here).any(|r| r["Value"].as_i64() == Some(0)),
        _ if p.int => list("persistentInts").filter(here).any(|r| r["Value"].as_i64() == Some(0)),
        _ => list("persistentBools").filter(here).any(|r| r["Value"] == true),
    }
}

/// What lies in the region's rooms, by kind: things to pick up, rosaries,
/// shell shard fossils.
pub fn pickups(kinds: &[&str], scenes: Option<&Value>, words: &Words, fr: bool, reached: bool, area_of_scene: &dyn Fn(&str) -> Option<String>) -> Vec<Item> {
    data()
        .pickups
        .iter()
        .filter(|p| kinds.contains(&p.kind.as_str()))
        .map(|p| {
            let label = |f: &'static str, e: &'static str| (if fr { f } else { e }).to_string();
            let what = words.get(&p.text).unwrap_or_else(|| match p.kind.as_str() {
                "rosary" => label("Cache de chapelets", "Rosary cache"),
                "rock" => label("Rocher de chapelets", "Rosary rock"),
                "fossil" => label("Fossile d'éclats", "Shell shard fossil"),
                "mask" => label("Fragment de masque", "Mask shard"),
                "spool" => label("Fragment de bobine", "Spool fragment"),
                _ => p.gives.replace('_', " "),
            });
            let area = area_of_scene(&p.scene);
            let title = match &area {
                Some(a) => format!("{what} · {a}"),
                None => what,
            };
            let mut item = Item::check(pickup_id(p), title, taken(scenes, p)).spoiler(spoiler(reached)).dlc(ID);
            let picture = match p.kind.as_str() {
                "rosary" => Some("I_rosary_icon_clean".to_string()),
                "rock" => Some("I_rosary_icon_big_clean".to_string()),
                "fossil" => Some("Shell_shard_icon".to_string()),
                "mask" => Some("Inv_0030_inv_health_backboard_mask_1".to_string()),
                "spool" => Some("Inv_Hornet_Spool_0000_1_half".to_string()),
                _ => crate::icons::of(&p.gives).map(str::to_string).or_else(|| item_sprite(&p.gives)),
            };
            if let Some(s) = picture {
                item = item.image(format!("game:{s}"));
            }
            if let Some(a) = area {
                item = item.location(a);
            }
            item
        })
        .collect()
}

/// A thing's picture as the pack's own sections have it, by the game's name.
fn item_sprite(gives: &str) -> Option<String> {
    let t = tracker();
    t.sprite_of(gives).map(str::to_string)
}

/// What the region's merchant sells, when the save can tell whether it was
/// bought.
pub fn wares(has: &dyn Fn(&str) -> bool, tool: &dyn Fn(&str) -> bool, words: &Words, fr: bool, reached: bool) -> Vec<Item> {
    data()
        .wares
        .iter()
        .enumerate()
        .filter(|(_, w)| !w.flag.is_empty() || w.tool)
        .map(|(n, w)| {
            let bought = if w.flag.is_empty() { tool(&w.gives) } else { has(&w.flag) };
            let title = w.text.as_deref().map(|k| k.split_once('/').map_or(k, |(_, k)| k)).and_then(|k| words.get(k)).unwrap_or_else(|| w.gives.clone());
            let price = if fr { format!("{} chapelets", w.geo) } else { format!("{} rosaries", w.geo) };
            let mut item = Item::check(ware_id(n, w), title, bought).hint(price).spoiler(spoiler(reached)).dlc(ID);
            if let Some(s) = &w.sprite {
                item = item.image(format!("game:{s}"));
            }
            item
        })
        .collect()
}

pub fn ware_id(n: usize, w: &Ware) -> String {
    format!("sos-shop-{}-{n}", w.merchant.to_lowercase().replace(' ', "-"))
}

/// The pack's tab: its sections in the order a player meets them.
pub fn order(id: &str) -> usize {
    [
        "sosBosses", "sosWishes", "sosGear", "sosRelics", "sosMaterium", "sosItems", "sosFishGear", "sosFish-basic", "sosFish-lava", "sosFish-locket", "sosShop", "sosJournal", "sosMaps", "sosPlaces", "sosRooms", "sosRoomsAll", "sosBenches",
        "sosGround", "sosRosaries", "sosFossils", "sosChests", "sosCocoons", "sosArenas", "sosWalls", "sosLevers",
    ]
    .iter()
    .position(|s| *s == id)
    .unwrap_or(99)
}

/// The sections of the pack, drawn with the tracker's code where it fits.
#[allow(clippy::too_many_arguments)]
pub fn sections(
    pd: &Map<String, Value>,
    scenes: Option<&Value>,
    index: &tracker::Save,
    words: &Words,
    fr: bool,
    steel: bool,
    area_of_scene: &dyn Fn(&str) -> Option<String>,
) -> (Vec<Section>, Vec<tracker::Placed>) {
    let reached = reached(pd, &|s| index.visited(s));
    let t = |f: &'static str, e: &'static str| if fr { f } else { e };
    let cx = tracker::Ctx {
        words,
        fr,
        max_act: 3,
        act_now: 3,
        steel,
        area_of_scene,
        pack: Some(tracker::Pack { id: ID, spoiler: spoiler(reached) }),
    };
    let (listed, placed) = tracker::sections(tracker(), index, &cx);
    let mut out: Vec<Section> = listed.into_iter().map(|(_, s)| s).collect();
    let gallery = |s: Section| s.gallery();
    // Named apart from the base game's, beside which it stands in the bestiary.
    out.push(gallery(Section::new("sosJournal", t("Journal de chasse · Sea of Sorrow", "Hunter's Journal · Sea of Sorrow"), journal(pd, words, fr, reached))));
    // Fishing: the lures and gear, taken from where they are listed, then the
    // reelbugs by the lure they take.
    let gear_ids: Vec<&str> = LURES.iter().map(|l| l.1).chain(GEAR).collect();
    let mut gear: Vec<Item> = Vec::new();
    for id in &gear_ids {
        for section in out.iter_mut() {
            if let Some(n) = section.items.iter().position(|i| i.id == *id) {
                gear.push(section.items.remove(n));
            }
        }
    }
    out.push(Section::new("sosFishGear", t("Matériel de pêche", "Fishing gear"), gear));
    out.extend(fishing(pd, words, fr, reached, area_of_scene));
    let has = |k: &str| pd.get(k) == Some(&Value::Bool(true));
    let tool = |n: &str| index.has_tool(n);
    out.push(Section::new("sosShop", t("Boutique", "Shop"), wares(&has, &tool, words, fr, reached)));
    out.push(Section::new("sosGround", t("Objets au sol", "Items on the ground"), pickups(&["item", "tool", "mask", "spool"], scenes, words, fr, reached, area_of_scene)));
    out.push(Section::new("sosRosaries", t("Chapelets", "Rosaries"), pickups(&["rosary", "rock"], scenes, words, fr, reached, area_of_scene)).optional());
    out.push(Section::new("sosFossils", t("Fossiles d'éclats", "Shell shard fossils"), pickups(&["fossil"], scenes, words, fr, reached, area_of_scene)).optional());
    out.retain(|s| !s.items.is_empty());
    out.sort_by_key(|s| order(&s.id));
    (out, placed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn words() -> Words {
        Words::from_pairs(&[])
    }

    fn sections_of(pd: &Value, scenes: Option<&Value>) -> Vec<Section> {
        let pd = pd.as_object().unwrap();
        let index = tracker::Save::new(pd, scenes);
        sections(pd, scenes, &index, &words(), false, false, &|_| None).0
    }

    fn item<'a>(sections: &'a [Section], id: &str) -> &'a Item {
        sections.iter().flat_map(|s| &s.items).find(|i| i.id == id).unwrap_or_else(|| panic!("no item {id}"))
    }

    #[test]
    fn the_data_reads() {
        let d = data();
        assert!(d.journal.len() >= 20);
        assert!(d.reelbugs.len() >= 50);
        assert!(!d.pickups.is_empty() && !d.wares.is_empty());
        assert!(tracker().rooms_scenes().count() >= 50);
    }

    /// The map lays apart what the game shows on its own: each such group is
    /// named, as the game names it.
    #[test]
    fn every_group_laid_apart_is_named() {
        assert!(data().groups.len() >= 5);
        assert!(data().groups.keys().all(|g| group_key(g).is_some_and(|k| !k.is_empty())));
    }

    /// Two things alike would be one counted twice, under one id; and an id
    /// of the pack's must not be one of the base game's.
    #[test]
    fn ids_are_unique() {
        let all = sections_of(&json!({}), None);
        let mut seen = std::collections::HashSet::new();
        for i in all.iter().flat_map(|s| &s.items) {
            assert!(seen.insert(i.id.clone()), "{} twice", i.id);
        }
        let base: Vec<&str> = crate::journal::ENTRY_KEYS.to_vec();
        for c in &data().journal {
            assert!(!base.contains(&c.key.as_str()), "{} is the base game's", c.key);
        }
    }

    /// Before the region is reached, everything of it is hidden; and all of
    /// it belongs to the pack.
    #[test]
    fn hidden_until_the_region_is_reached() {
        let before = sections_of(&json!({}), None);
        assert!(before.iter().flat_map(|s| &s.items).all(|i| i.spoiler == Spoiler::Major && i.dlc.as_deref() == Some(ID)));
        let after = sections_of(&json!({ "visitedBayTown": true }), None);
        let shown = after.iter().flat_map(|s| &s.items).filter(|i| i.spoiler == Spoiler::None).count();
        // The journal's creatures not yet met stay hidden, as the game hides them.
        let unmet = data().journal.len();
        assert_eq!(shown + unmet, after.iter().map(|s| s.items.len()).sum::<usize>());
        // A room of the region visited is reaching it too.
        let scene = tracker().rooms_scenes().next().unwrap().to_string();
        assert!(reached(json!({ "scenesVisited": [scene] }).as_object().unwrap(), &|s| s == scene));
    }

    #[test]
    fn a_reelbug_caught_then_hung_on_the_board() {
        let name = data().reelbugs[0].name.clone();
        let id = reelbug_id(&data().reelbugs[0]);
        let caught = json!({ "Collectables": { "savedData": [{ "Name": name, "Data": { "Amount": 1 } }] } });
        assert_eq!(item(&sections_of(&caught, None), &id).status, Status::InProgress);
        let hung = json!({ "ReelbugsDeposited": { "savedData": [{ "Name": name, "Data": { "IsDeposited": true } }] } });
        assert_eq!(item(&sections_of(&hung, None), &id).status, Status::Done);
        assert_eq!(item(&sections_of(&json!({}), None), &id).status, Status::Todo);
    }

    /// Every reelbug is caught somewhere, with a lure one can have; each lure
    /// stands with the gear, once, and its reelbugs in a section of its own.
    #[test]
    fn every_reelbug_has_a_lure_and_a_place() {
        for r in &data().reelbugs {
            assert!(LURES.iter().any(|l| l.0 == r.lure), "{}: lure {}", r.name, r.lure);
            assert!(!r.spots.is_empty(), "{} bites nowhere", r.name);
            assert!(r.spots.windows(2).all(|w| w[0].share >= w[1].share), "{}: likeliest first", r.name);
        }
        let all = sections_of(&json!({}), None);
        let gear = all.iter().find(|s| s.id == "sosFishGear").expect("the gear");
        for (lure, id, ..) in LURES {
            assert_eq!(all.iter().flat_map(|s| &s.items).filter(|i| i.id == id).count(), 1, "{id} once");
            assert!(gear.items.iter().any(|i| i.id == id), "{id} with the gear");
            let fish = all.iter().find(|s| s.id == format!("sosFish-{lure}")).unwrap_or_else(|| panic!("fish for the {lure} lure"));
            assert_eq!(fish.items.len(), data().reelbugs.iter().filter(|r| r.lure == lure).count());
        }
        assert_eq!(all.iter().filter(|s| s.id.starts_with("sosFish-")).map(|s| s.items.len()).sum::<usize>(), data().reelbugs.len());
    }

    /// Where a reelbug bites reads area by area, the likeliest first.
    #[test]
    fn a_reelbug_says_where_it_bites() {
        let r = data().reelbugs.iter().find(|r| r.spots.len() > 1).unwrap();
        let pd = json!({});
        let index = tracker::Save::new(pd.as_object().unwrap(), None);
        let area = |s: &str| Some(format!("area of {s}"));
        let all = sections(pd.as_object().unwrap(), None, &index, &words(), false, false, &area).0;
        let it = item(&all, &reelbug_id(r));
        assert_eq!(it.location.as_deref(), Some(format!("area of {}", r.spots[0].scene).as_str()));
        let details = it.details.as_deref().unwrap();
        assert!(details.contains("Where to fish it"), "{details}");
        assert!(details.contains(&format!("• area of {} — {}", r.spots[0].scene, likelihood(r.spots[0].share, false))), "{details}");
        assert!(reelbug_spots().any(|(id, scene, ..)| id == reelbug_id(r) && scene == r.spots[0].scene));
    }

    #[test]
    fn likelihood_in_words() {
        assert_eq!(likelihood(0.6, true), "souvent");
        assert_eq!(likelihood(0.2, false), "sometimes");
        assert_eq!(likelihood(0.01, false), "rarely");
    }

    /// A wish of several steps is begun with its first and done with its last.
    #[test]
    fn a_wish_of_several_steps() {
        let all = sections_of(&json!({}), None);
        let wishes = all.iter().find(|s| s.id == "sosWishes").unwrap();
        let t = tracker();
        let (id, names) = t.chains().next().expect("a wish of several steps");
        assert!(wishes.items.iter().any(|i| i.id == id));
        let step = |n: &str, done: bool| json!({ "Name": n, "Data": { "IsAccepted": true, "IsCompleted": done } });
        let begun = json!({ "QuestCompletionData": { "savedData": [step(&names[0], true)] } });
        assert_eq!(item(&sections_of(&begun, None), id).status, Status::InProgress);
        let done = json!({ "QuestCompletionData": { "savedData": [step(names.last().unwrap(), true)] } });
        assert_eq!(item(&sections_of(&done, None), id).status, Status::Done);
    }

    #[test]
    fn a_thing_taken_from_a_room() {
        let p = data().pickups.iter().find(|p| !p.int && p.kind != "rock").unwrap();
        let scenes = json!({ "persistentBools": { "serializedList": [{ "SceneName": p.scene, "ID": p.id, "Value": true }] } });
        assert_eq!(item(&sections_of(&json!({}), Some(&scenes)), &pickup_id(p)).status, Status::Done);
        assert_eq!(item(&sections_of(&json!({}), None), &pickup_id(p)).status, Status::Todo);
    }

    #[test]
    fn a_boss_beaten_and_a_ware_bought() {
        let boss = data().journal.iter().find(|c| c.kills == 1).unwrap();
        let id = format!("sos-boss-{}", boss.key.to_lowercase().replace(' ', "-"));
        let beaten = json!({ "EnemyJournalKillData": { "list": [{ "Name": boss.key, "Record": { "Kills": 1 } }] } });
        assert_eq!(item(&sections_of(&beaten, None), &id).status, Status::Done);
        let (n, w) = data().wares.iter().enumerate().find(|(_, w)| !w.flag.is_empty()).unwrap();
        let bought = json!({ w.flag.clone(): true });
        assert_eq!(item(&sections_of(&bought, None), &ware_id(n, w)).status, Status::Done);
    }
}
