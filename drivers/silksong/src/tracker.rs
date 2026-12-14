//! Everything of Pharloom a player can track beyond the 100 % list: bosses,
//! wishes, relics, materium, maps, benches, stations, arenas, walls, levers,
//! and the rooms seen, area by area. The list of what there is and how the
//! save records it is `data/tracker.json`, built by `tools/tracker.py` from
//! th3r3dfox/silksong-tracker (MIT); names, descriptions and pictures are the
//! game's own, by language key and sprite name.

use std::collections::{HashMap, HashSet};

use hundo_sdk::{Item, Section, Spoiler, Status};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::Words;

const DATA: &str = include_str!("../data/tracker.json");

#[derive(Deserialize)]
pub struct Tracker {
    sections: Vec<SectionDef>,
    rooms: Vec<AreaDef>,
    /// The act of each entry of the 100 % list, by its id.
    #[serde(default)]
    pub acts: HashMap<String, u8>,
    /// Where the tracker pins each entry of the 100 % list, by its id.
    #[serde(default)]
    pub places: HashMap<String, (f32, f32)>,
}

#[derive(Deserialize)]
struct SectionDef {
    id: String,
    title: Title,
    group: String,
    optional: bool,
    items: Vec<Entry>,
}

#[derive(Deserialize)]
struct Title {
    fr: String,
    en: String,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    label: String,
    /// 0 for a content pack's, which no act holds.
    act: u8,
    check: Check,
    /// The game's name for it, `Sheet/KEY`.
    text: Option<String>,
    desc: Option<String>,
    /// Where the game says it takes place (a wish's).
    loc: Option<String>,
    sprite: Option<String>,
    /// Where to find it, in the tracker's English.
    note: Option<String>,
    scene: Option<String>,
    /// Where the tracker pins it on its own map, as fractions of it.
    at: Option<(f32, f32)>,
    wiki: Option<String>,
    #[serde(default)]
    missable: bool,
    /// Only in a Steel Soul save (`steel`) or only in a normal one.
    mode: Option<String>,
    /// The kill's number, for a mini-boss met more than once.
    number: Option<u32>,
    /// What tells it from the others of its kind: where it is, who sells it.
    suffix: Option<String>,
    /// Its spot in its room, from the game's scene: fractions from the left
    /// and from the bottom, negative when the scene does not say.
    spot: Option<(f32, f32)>,
}

#[derive(Deserialize)]
struct AreaDef {
    area: String,
    rooms: Vec<RoomDef>,
}

#[derive(Deserialize)]
struct RoomDef {
    scene: String,
    #[serde(default)]
    secrets: Vec<String>,
}

/// How the save records one entry.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Check {
    Flag { keys: Vec<String> },
    IntAtLeast { key: String, value: i64 },
    /// An object of a room the save remembers as set (broken, opened, hit).
    SceneFlag { scene: String, id: String },
    SceneInt { scene: String, id: String, min: Option<i64>, max: Option<i64> },
    /// A rosary rock with no hit left.
    GeoRock { scene: String, id: String },
    Scene { scene: String },
    Tool { names: Vec<String> },
    Collectable { name: String },
    Quest { name: String },
    /// A wish of several steps: begun with its first, done with its last.
    QuestChain { names: Vec<String> },
    Journal { name: String, required: u32 },
    Relic { name: String },
    Materium { name: String },
    Device { scene: String, id: String, related: String },
    Any { checks: Vec<Check> },
}

pub fn load() -> Tracker {
    serde_json::from_str(DATA).expect("data/tracker.json is checked by the tests")
}

impl Tracker {
    /// Every room the list has, area by area.
    pub fn rooms_scenes(&self) -> impl Iterator<Item = &str> {
        self.rooms.iter().flat_map(|a| a.rooms.iter().map(|r| r.scene.as_str()))
    }

    /// The area of one of the list's rooms, by the map's id for it.
    pub fn area_of_room(&self, scene: &str) -> Option<&str> {
        self.rooms.iter().find(|a| a.rooms.iter().any(|r| r.scene.eq_ignore_ascii_case(scene))).map(|a| a.area.as_str())
    }

    /// A scene the list names, as the list spells it: borrowed from the list.
    pub fn scene(&self, scene: &str) -> Option<&str> {
        self.rooms_scenes().chain(self.sections.iter().flat_map(|s| &s.items).filter_map(|e| e.scene.as_deref())).find(|s| *s == scene)
    }

    /// The wishes of several steps: each one's id and its steps, in order.
    #[cfg(test)]
    pub fn chains(&self) -> impl Iterator<Item = (&str, &[String])> {
        self.sections.iter().flat_map(|s| &s.items).filter_map(|e| match &e.check {
            Check::QuestChain { names } => Some((e.id.as_str(), names.as_slice())),
            _ => None,
        })
    }

    /// The game's picture of a thing the list names, by the game's name.
    pub fn sprite_of(&self, name: &str) -> Option<&str> {
        self.sections.iter().flat_map(|s| &s.items).find(|e| e.label == name).and_then(|e| e.sprite.as_deref())
    }

    /// Whether the list has this collectable as a memento: one of a kind,
    /// wherever it was got.
    pub fn is_memento(&self, name: &str) -> bool {
        self.sections.iter().flat_map(|s| &s.items).any(|e| matches!(&e.check, Check::Relic { name: n } if n == name))
    }
}

/// A room or object's name as the save's flags are compared: spaces and
/// signs as underscores, as the tracker does.
fn norm(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join("_").chars().map(|c| if c.is_alphanumeric() || c == '_' || c == '.' { c } else { '_' }).collect()
}

/// The save, indexed once: each check is then a lookup.
pub struct Save<'a> {
    pd: &'a Map<String, Value>,
    flags: HashMap<(String, String), bool>,
    ints: HashMap<(&'a str, &'a str), i64>,
    visited: HashSet<&'a str>,
    quests: HashMap<String, (bool, bool)>,
    relics: HashMap<&'a str, (bool, bool)>,
    materium: HashMap<&'a str, (bool, bool)>,
    collectables: HashMap<&'a str, i64>,
    tools: HashSet<String>,
    kills: HashMap<&'a str, u32>,
}

impl<'a> Save<'a> {
    pub fn new(pd: &'a Map<String, Value>, scene_data: Option<&'a Value>) -> Self {
        let saved = |list: &str| -> Vec<&'a Value> { pd.get(list).and_then(|l| l["savedData"].as_array()).into_iter().flatten().collect() };
        let mut flags = HashMap::new();
        let mut ints = HashMap::new();
        for list in ["persistentBools", "persistentInts", "geoRocks"] {
            for e in scene_data.and_then(|s| s[list]["serializedList"].as_array()).into_iter().flatten() {
                let (Some(scene), Some(id)) = (e["SceneName"].as_str(), e["ID"].as_str()) else { continue };
                let on = match &e["Value"] {
                    Value::Bool(b) => *b,
                    Value::Number(n) => n.as_f64().is_some_and(|n| n != 0.0),
                    _ => continue,
                };
                flags.insert((norm(scene), norm(id)), on);
                if list == "persistentInts"
                    && let Some(v) = e["Value"].as_i64()
                {
                    ints.insert((scene, id), v);
                }
            }
        }
        let pair = |e: &&'a Value, a: &str, b: &str| (e["Data"][a] == true, e["Data"][b] == true);
        let mut relics = HashMap::new();
        for e in saved("Relics").iter().chain(saved("MementosDeposited").iter()) {
            if let Some(n) = e["Name"].as_str() {
                let (collected, deposited) = pair(e, "IsCollected", "IsDeposited");
                let seen = e["Data"]["HasSeenInRelicBoard"] == true;
                let old: &mut (bool, bool) = relics.entry(n).or_default();
                *old = (old.0 || collected || seen, old.1 || deposited);
            }
        }
        Save {
            pd,
            flags,
            ints,
            visited: pd.get("scenesVisited").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect(),
            quests: saved("QuestCompletionData")
                .iter()
                .filter_map(|e| Some((e["Name"].as_str()?.to_lowercase(), pair(e, "IsAccepted", "IsCompleted"))))
                .collect(),
            relics,
            materium: saved("MateriumCollected").iter().filter_map(|e| Some((e["Name"].as_str()?, pair(e, "IsCollected", "HasSeenInRelicBoard")))).collect(),
            collectables: saved("Collectables").iter().filter_map(|e| Some((e["Name"].as_str()?, e["Data"]["Amount"].as_i64().unwrap_or(0)))).collect(),
            tools: saved("Tools")
                .iter()
                .chain(saved("ToolEquips").iter())
                .filter(|e| e["Data"]["IsUnlocked"] == true)
                .filter_map(|e| Some(e["Name"].as_str()?.to_lowercase()))
                .collect(),
            kills: pd
                .get("EnemyJournalKillData")
                .and_then(|j| j["list"].as_array())
                .into_iter()
                .flatten()
                .filter_map(|e| Some((e["Name"].as_str()?, e["Record"]["Kills"].as_u64().unwrap_or(0) as u32)))
                .collect(),
        }
    }

    fn int(&self, key: &str) -> i64 {
        self.pd.get(key).and_then(Value::as_i64).unwrap_or(0)
    }

    fn flag(&self, key: &str) -> bool {
        self.pd.get(key) == Some(&Value::Bool(true))
    }

    pub fn visited(&self, scene: &str) -> bool {
        self.visited.contains(scene)
    }

    /// Whether a tool is unlocked.
    pub fn has_tool(&self, name: &str) -> bool {
        self.tools.contains(&name.to_lowercase())
    }

    /// Whether the inventory holds some of a collectable.
    pub fn holds(&self, name: &str) -> bool {
        self.collectables.get(name).is_some_and(|n| *n > 0)
    }

    fn scene_flag(&self, scene: &str, id: &str) -> Option<bool> {
        self.flags.get(&(norm(scene), norm(id))).copied()
    }

    fn status(&self, check: &Check) -> Status {
        let done = |b: bool| if b { Status::Done } else { Status::Todo };
        let two = |(started, done): (bool, bool)| match (started, done) {
            (_, true) => Status::Done,
            (true, false) => Status::InProgress,
            _ => Status::Todo,
        };
        match check {
            Check::Flag { keys } => done(keys.iter().any(|k| self.flag(k))),
            Check::IntAtLeast { key, value } => done(self.int(key) >= *value),
            Check::SceneFlag { scene, id } => done(self.scene_flag(scene, id) == Some(true)),
            Check::SceneInt { scene, id, min, max } => done(
                self.ints.get(&(scene.as_str(), id.as_str())).is_some_and(|v| min.is_none_or(|m| *v >= m) && max.is_none_or(|m| *v <= m)),
            ),
            Check::GeoRock { scene, id } => done(self.scene_flag(scene, id) == Some(false)),
            Check::Scene { scene } => done(self.visited(scene)),
            Check::Tool { names } => done(names.iter().any(|n| self.tools.contains(&n.to_lowercase()))),
            Check::Collectable { name } => done(self.holds(name)),
            Check::Quest { name } => two(self.quests.get(&name.to_lowercase()).copied().unwrap_or_default()),
            Check::QuestChain { names } => {
                let step = |n: &String| self.quests.get(&n.to_lowercase()).copied().unwrap_or_default();
                let done = names.last().is_some_and(|n| step(n).1);
                two((names.iter().any(|n| step(n).0 || step(n).1), done))
            }
            Check::Journal { name, required } => {
                let k = self.kills.get(name.as_str()).copied().unwrap_or(0);
                two((k > 0, k >= *required))
            }
            // A memento in hand is a collectable until it is put on the shelf:
            // having it is what counts, or the save's flag for having got it
            // (a heart handed over is neither held nor shelved). Relics never
            // are collectables.
            Check::Relic { name } if self.holds(name) || crate::pickups::key_flag(name).is_some_and(|f| self.flag(f)) => Status::Done,
            Check::Relic { name } => two(self.relics.get(name.as_str()).copied().unwrap_or_default()),
            Check::Materium { name } => two(self.materium.get(name.as_str()).copied().unwrap_or_default()),
            Check::Device { scene, id, related } => two((self.scene_flag(scene, id) == Some(true), self.flag(related))),
            Check::Any { checks } => {
                let all: Vec<Status> = checks.iter().map(|c| self.status(c)).collect();
                if all.contains(&Status::Done) {
                    Status::Done
                } else if all.contains(&Status::InProgress) {
                    Status::InProgress
                } else {
                    Status::Todo
                }
            }
        }
    }

    /// The act the save is in: 1, 2 once the Citadel is reached, 3 once the
    /// black thread has taken Pharloom.
    pub fn act(&self) -> u8 {
        if self.flag("blackThreadWorld") || self.flag("act3_wokeUp") {
            3
        } else if self.flag("act2Started") {
            2
        } else {
            1
        }
    }

    pub fn steel(&self) -> bool {
        self.int("permadeathMode") > 0 || self.pd.get("permadeathMode").and_then(Value::as_str).is_some_and(|s| s == "On" || s == "Dead")
    }
}

/// A content pack's sections: its id, as `[[dlc]]` declares it, and how
/// its things show to a reader who has not reached it.
pub struct Pack<'a> {
    pub id: &'a str,
    pub spoiler: Spoiler,
}

/// What the sections are drawn with.
pub struct Ctx<'a> {
    pub words: &'a Words,
    pub fr: bool,
    /// The last act the reader wants to see.
    pub max_act: u8,
    /// The act the save is in.
    pub act_now: u8,
    pub steel: bool,
    /// A scene's area, by the game's name, from the installed game's map.
    pub area_of_scene: &'a dyn Fn(&str) -> Option<String>,
    /// Set when the sections are a content pack's rather than the game's.
    pub pack: Option<Pack<'a>>,
}

/// Where an item is: its room when the tracker knows it, else the tracker's
/// own spot on its map.
pub struct Placed {
    pub id: String,
    pub scene: Option<String>,
    pub at: Option<(f32, f32)>,
    /// Its spot in its room, from the game's scene.
    pub spot: Option<(f32, f32)>,
}

/// The act of an entry, as the game's own numbers for it.
pub fn act_name(act: u8, fr: bool) -> String {
    let roman = ["I", "II", "III"].get(act as usize - 1).copied().unwrap_or("?");
    if fr { format!("Acte {roman}") } else { format!("Act {roman}") }
}

/// How an act shows: what comes after the act the save is in is a spoiler.
pub fn act_spoiler(act: u8, now: u8) -> Spoiler {
    match act {
        3 if now < 3 => Spoiler::Major,
        2 if now < 2 => Spoiler::Minor,
        _ => Spoiler::None,
    }
}

/// The kind of thing an entry of a world section is, in the reader's language.
fn kind_name(section: &str, label: &str, fr: bool) -> Option<&'static str> {
    let t = |f: &'static str, e: &'static str| Some(if fr { f } else { e });
    match section {
        "benches" => t("Banc", "Bench"),
        "arenas" => t("Arène", "Arena"),
        "chests" => t("Coffre", "Chest"),
        "cocoons" => t("Cocon", "Cocoon"),
        "walls" if label.starts_with("One-Way") => t("Mur à sens unique", "One-way wall"),
        "walls" => t("Mur cassable", "Breakable wall"),
        "coralWalls" => t("Mur de corail", "Coral wall"),
        "levers" => t("Levier", "Lever"),
        "voidMasses" => t("Masse du Vide", "Void Mass"),
        "bellways" => t("Clochevoie", "Bellway"),
        "ventricas" => t("Ventrica", "Ventrica"),
        // A content pack's, named by what the game's scene calls the object.
        "sosBenches" => t("Banc", "Bench"),
        "sosArenas" => t("Arène", "Arena"),
        "sosChests" => t("Coffre", "Chest"),
        "sosCocoons" => t("Cocon", "Cocoon"),
        "sosWalls" if label.to_lowercase().replace(' ', "").contains("oneway") => t("Mur à sens unique", "One-way wall"),
        "sosWalls" => t("Mur cassable", "Breakable wall"),
        "sosLevers" => t("Levier", "Lever"),
        _ => None,
    }
}

/// The tracker's sections, by group id, and where each item is.
pub fn sections(t: &Tracker, save: &Save, cx: &Ctx) -> (Vec<(String, Section)>, Vec<Placed>) {
    let words = cx.words;
    let key = |k: &str| k.split_once('/').map_or(k, |(_, k)| k).to_string();
    let mut out: Vec<(String, Section)> = Vec::new();
    let mut placed = Vec::new();
    for def in &t.sections {
        // The n-th of a kind in its area: "Banc · Grotte moussue 2".
        let mut numbered: HashMap<String, u32> = HashMap::new();
        let mut items = Vec::new();
        for e in &def.items {
            if e.act > cx.max_act {
                continue;
            }
            match e.mode.as_deref() {
                Some("steel") if !cx.steel => continue,
                Some("normal") if cx.steel => continue,
                _ => {}
            }
            let zone = e.scene.as_deref().and_then(cx.area_of_scene).or_else(|| {
                // The tracker's own words for the area: "Bench: Moss Grotto #1".
                let place = e.label.split_once(": ")?.1;
                Some(place.rsplit_once(" #").map_or(place, |(p, _)| p).to_string())
            });
            let game_name = e.text.as_deref().and_then(|k| words.get(&key(k)));
            let station = matches!(def.id.as_str(), "bellways" | "ventricas");
            let title = if let (true, Some(kind), Some(name)) = (station, kind_name(&def.id, &e.label, cx.fr), &game_name) {
                format!("{kind} · {name}")
            } else if let Some(kind) = kind_name(&def.id, &e.label, cx.fr) {
                let place = zone.clone().unwrap_or_default();
                let n = numbered.entry(format!("{kind}|{place}")).or_default();
                *n += 1;
                if place.is_empty() { format!("{kind} {n}") } else { format!("{kind} · {place} {n}") }
            } else if let (Some(name), Some(n)) = (&game_name, e.number) {
                format!("{name} · {n}")
            } else if let (Some(name), Some(place)) = (&game_name, &e.suffix) {
                format!("{name} · {place}")
            } else {
                game_name.clone().unwrap_or_else(|| e.label.clone())
            };
            let mut item = Item::new(e.id.clone(), title, save.status(&e.check));
            // A content pack's things belong to no act.
            let mut hint = if e.act == 0 { Vec::new() } else { vec![act_name(e.act, cx.fr)] };
            if let Some(l) = e.loc.as_deref().and_then(|k| words.get(&key(k))) {
                hint.push(l);
            }
            if e.missable {
                hint.push((if cx.fr { "⚠ peut être manqué" } else { "⚠ can be missed" }).to_string());
            }
            if !hint.is_empty() {
                item = item.hint(hint.join(" · "));
            }
            item = match &cx.pack {
                Some(p) => item.spoiler(p.spoiler).dlc(p.id),
                None => item.spoiler(act_spoiler(e.act, cx.act_now)),
            };
            let mut details = Vec::new();
            if let Some(d) = e.desc.as_deref().and_then(|k| words.get(&key(k))) {
                details.push(d);
            }
            if let Some(n) = &e.note {
                details.push(n.clone());
            }
            if !details.is_empty() {
                item = item.details(details.join("\n\n"));
            }
            if let Some(z) = &zone {
                item = item.areas([z.clone()]);
            }
            // The game's picture: its own, or the creature's portrait.
            let sprite = e.sprite.clone().or_else(|| e.text.as_deref().and_then(|k| crate::journal::portrait(&key(k))).map(str::to_string));
            if let Some(s) = sprite {
                item = item.image(format!("game:{s}"));
            }
            if let Some(w) = &e.wiki {
                item = item.link(w.clone());
            }
            placed.push(Placed { id: e.id.clone(), scene: e.scene.clone(), at: e.at, spot: e.spot });
            items.push(item);
        }
        if items.is_empty() {
            continue;
        }
        let title = if cx.fr { def.title.fr.clone() } else { def.title.en.clone() };
        // Several parts of the tracker make one section (mini-bosses).
        if let Some((_, s)) = out.iter_mut().find(|(_, s)| s.id == def.id) {
            s.items.extend(items);
            continue;
        }
        let mut section = Section::new(def.id.clone(), title, items);
        if def.optional {
            section = section.optional();
        }
        out.push((def.group.clone(), section));
    }
    // The rooms seen, area by area, and each room on demand.
    let mut areas = Vec::new();
    let mut rooms = Vec::new();
    for a in &t.rooms {
        let zone = a.rooms.iter().find_map(|r| (cx.area_of_scene)(&r.scene)).unwrap_or_else(|| a.area.clone());
        let mut seen = 0;
        let mut secrets = (0, 0);
        for r in &a.rooms {
            let visited = save.visited(&r.scene);
            seen += u32::from(visited);
            let found = r.secrets.iter().filter(|s| save.scene_flag(&r.scene, s) == Some(true)).count();
            secrets.0 += found;
            secrets.1 += r.secrets.len();
            let status = match (visited, found == r.secrets.len()) {
                (true, true) => Status::Done,
                (true, false) => Status::InProgress,
                _ => Status::Todo,
            };
            let id = format!("room-{}", r.scene);
            let mut item = Item::new(id.clone(), format!("{zone} · {}", r.scene), status).areas([zone.clone()]);
            if let Some(p) = &cx.pack {
                item = item.spoiler(p.spoiler).dlc(p.id);
            }
            if !r.secrets.is_empty() {
                item = item.hint(if cx.fr {
                    format!("Passages secrets : {found} / {}", r.secrets.len())
                } else {
                    format!("Secret passages: {found} / {}", r.secrets.len())
                });
            }
            placed.push(Placed { id, scene: Some(r.scene.clone()), at: None, spot: None });
            rooms.push(item);
        }
        let total = a.rooms.len() as u32;
        let mut item = Item::count(format!("area-{}", norm(&a.area).to_lowercase()), zone.clone(), seen, total).areas([zone.clone()]);
        if secrets.1 > 0 {
            item = item.hint(if cx.fr {
                format!("Passages secrets : {} / {}", secrets.0, secrets.1)
            } else {
                format!("Secret passages: {} / {}", secrets.0, secrets.1)
            });
            if seen == total && secrets.0 < secrets.1 {
                item.status = Status::InProgress;
            }
        }
        if let Some(p) = &cx.pack {
            item = item.spoiler(p.spoiler).dlc(p.id);
        }
        areas.push(item);
    }
    let fr = cx.fr;
    // A content pack's rooms are its own sections, in its own tab.
    let (group, ids) = if cx.pack.is_some() { ("dlc", ["sosRooms", "sosRoomsAll"]) } else { ("exploration", ["rooms", "roomsAll"]) };
    if !areas.is_empty() {
        out.push((group.into(), Section::new(ids[0], if fr { "Salles visitées" } else { "Rooms visited" }, areas)));
        out.push((group.into(), Section::new(ids[1], if fr { "Salles, une par une" } else { "Every room" }, rooms).optional()));
    }
    (out, placed)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_data_loads() {
        let t = super::load();
        assert!(t.sections.len() > 20);
        assert!(t.rooms.iter().map(|a| a.rooms.len()).sum::<usize>() > 500);
    }

    /// A heart handed over for The Old Hearts leaves the inventory and is
    /// never put on the shelf: the save's own flag still says it was got.
    #[test]
    fn a_heart_handed_over_stays_got() {
        use super::*;
        let pd = serde_json::json!({
            "CollectedHeartFlower": true,
            "Collectables": { "savedData": [{ "Name": "Flower Heart", "Data": { "Amount": 0 } }] },
        });
        let save = Save::new(pd.as_object().unwrap(), None);
        assert_eq!(save.status(&Check::Relic { name: "Flower Heart".into() }), Status::Done);
        assert_eq!(save.status(&Check::Relic { name: "Coral Heart".into() }), Status::Todo);
    }
}
