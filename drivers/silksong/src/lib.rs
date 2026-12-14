//! Hollow Knight: Silksong: same save format as Hollow Knight, checked
//! against the 100 % list in `data/checks.json`.

mod dlc;
mod gear;
mod hints;
mod icons;
mod journal;
mod pickups;
mod places;
mod save;
mod shops;
mod spawns;
mod tracker;

use hundo_sdk::{Completion, DriverError, GameMap, Input, Item, MapMarker, Report, Section, Stat};
use serde::Deserialize;
use std::collections::HashMap;

use serde_json::{Map, Value};

struct Silksong;

impl hundo_sdk::Guest for Silksong {
    fn analyze(input: Input) -> Result<Report, DriverError> {
        analyze(&input)
    }
}

hundo_sdk::export!(Silksong);

#[derive(Deserialize)]
struct Data {
    sections: Vec<SectionDef>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SectionDef {
    id: String,
    title: String,
    group: String,
    /// How many of these make one percent (4 mask shards, 2 spool fragments).
    per_percent: u32,
    items: Vec<ItemDef>,
}

#[derive(Deserialize)]
struct ItemDef {
    id: String,
    name: String,
    location: String,
    wiki: Option<String>,
    check: Check,
}

/// How the save records one entry.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Check {
    /// Any of these playerData booleans is true.
    Flag { keys: Vec<String> },
    /// Any of these tools is unlocked.
    Tool { names: Vec<String> },
    Needle { level: i64 },
    /// A scene the player has been to.
    Scene { scene: String },
    /// A playerData string that is set.
    Text { key: String },
    #[serde(rename_all = "camelCase")]
    IntAtLeast { key: String, value: i64 },
    /// A wish (quest) completed.
    Quest { name: String },
    /// A persistent object of a scene, picked up or opened.
    #[serde(rename_all = "camelCase")]
    World { scene: String, id: String, or_int_at_least: Option<(String, i64)> },
}

const CHECKS: &str = include_str!("../data/checks.json");

pub fn analyze(input: &Input) -> Result<Report, DriverError> {
    let file = input.files.first().ok_or_else(|| DriverError::MissingFile("userN.dat".into()))?;
    let save = save::decode(&file.bytes)?;
    let pd = save.get("playerData").and_then(Value::as_object).ok_or_else(|| DriverError::Corrupt("playerData absent".into()))?;
    let world = save["sceneData"]["persistentBools"]["serializedList"].as_array().map(Vec::as_slice).unwrap_or_default();
    let data: Data = serde_json::from_str(CHECKS).expect("data/checks.json is checked by the tests");
    let scene_data = save.get("sceneData");
    // The map Hundo drew from the installed game, when there is one.
    let map_world: Option<World> = input.file("@maps/pharloom.json").ok().and_then(|f| serde_json::from_slice::<World>(&f.bytes).ok());
    // Where each item lies, when the game's scenes say: item id → pickup.
    // Where each item lies or is sold: item id → (scene, fraction from the
    // left, from the bottom; negative when unknown).
    let mut spots: Vec<(String, &'static str, f32, f32)> = Vec::new();
    // The wares already listed by the 100 % list.
    let mut sold: Vec<(&'static str, &'static str, &'static str)> = Vec::new();
    let fr = input.is_french();
    let t = |f: &'static str, e: &'static str| if fr { f } else { e };
    let s = State { pd, world };
    // The game's own words, in the reader's language, English filling the gaps.
    let mut text = HashMap::new();
    for l in ["EN", if fr { "FR" } else { "EN" }] {
        for sheet in ["Journal", "Map Zones", "Tools", "UI", "Quests", "Belltown", "Inspect", "Titles", "Wanderers", "Prompts", "Fast Travel", "Bay"] {
            if let Ok(f) = input.file(&format!("@texts/{l}_{sheet}")) {
                text.extend(save::sheet(&f.bytes));
            }
        }
    }
    let words = Words { text };
    let tracked = tracker::load();
    let index = tracker::Save::new(pd, scene_data);
    let act_now = index.act();
    // The acts the reader wants to see: the rest is left out, everywhere.
    let max_act: u8 = match input.option("acts") {
        Some("1") => 1,
        Some("2") => 2,
        _ => 3,
    };

    let mut report = Report::empty();
    report.game_version = pd.get("version").and_then(Value::as_str).map(str::to_string);
    report.completion = Some(Completion {
        label: t("Complétion du jeu", "Game completion").into(),
        value: s.num("completionPercentage"),
        max: 100.0,
    });
    report.stats = vec![
        Stat::new("playTime", t("Temps de jeu", "Play time"), hundo_sdk::format_duration(s.num("playTime"))),
        Stat::new("rosaries", t("Chapelets", "Rosaries"), s.int("geo").to_string()),
        Stat::new("shards", t("Éclats de coquille", "Shell Shards"), s.int("ShellShards").to_string()),
        Stat::new("masks", t("Masques", "Masks"), s.int("maxHealthBase").to_string()),
        Stat::new("silk", t("Soie", "Silk"), s.int("silkMax").to_string()),
    ];
    if s.int("permadeathMode") > 0 {
        report.warnings.push(t("Partie en mode Acier (Steel Soul).", "Steel Soul save.").into());
    }

    let complete = t("Complétion 100 %", "100 % completion");
    let beyond = t("Collection", "Collection");
    for def in data.sections {
        let mut seen: Vec<(String, u32)> = Vec::new();
        let items = def
            .items
            .iter()
            .enumerate()
            .filter(|(_, it)| tracked.acts.get(&it.id).is_none_or(|a| *a <= max_act))
            .map(|(index, it)| {
                // Entries sharing a name ("Mask Shards") get a number; a
                // numbered collection counts all its pieces as one.
                let stem = |n: &str| n.split(" #").next().unwrap_or(n).to_string();
                let shared = def.items.iter().filter(|o| stem(&o.name) == stem(&it.name)).count() > 1;
                // Loose names of the list ("Upgrades"): the game's own, and its picture.
                let look = match &it.check {
                    Check::Needle { level } => Some(icons::needle(*level)),
                    _ => icons::entry(&def.id, &it.name).map(|(k, s)| (k.to_string(), s.to_string())),
                };
                let name = look.as_ref().and_then(|(key, _)| words.get(key)).unwrap_or_else(|| it.name.clone());
                let title = if let Some(name) = collection_name(&def.id, fr) {
                    format!("{name} {}", index + 1)
                } else if shared {
                    let n = match seen.iter_mut().find(|(seen, _)| *seen == stem(&it.name)) {
                        Some((_, n)) => {
                            *n += 1;
                            *n
                        }
                        None => {
                            seen.push((stem(&it.name), 1));
                            1
                        }
                    };
                    format!("{name} {n}")
                } else {
                    name
                };
                let mut item = Item::check(it.id.clone(), title, s.passes(&it.check)).hint(it.location.clone());
                if let Some(act) = tracked.acts.get(&it.id) {
                    item = item.spoiler(tracker::act_spoiler(*act, act_now));
                }
                let spot = match &it.check {
                    Check::World { scene, id, .. } => pickups::spot(scene, id),
                    Check::Tool { names } => pickups::tool_spot(names),
                    _ => None,
                };
                if let Some(p) = spot {
                    spots.push((it.id.clone(), p.scene, p.x, p.y));
                }
                // Bought: from whom, for how much, and where they stand.
                let (flags, tools) = match &it.check {
                    Check::Flag { keys } => (keys.clone(), Vec::new()),
                    Check::Tool { names } => (Vec::new(), names.clone()),
                    _ => (Vec::new(), Vec::new()),
                };
                if let Some(w) = shops::ware_for(&flags, &tools) {
                    item.hint = Some(shops::price(w, fr, &words));
                    if spot.is_none() {
                        spots.push((it.id.clone(), w.scene, w.x, w.y));
                    }
                    sold.push((w.merchant, w.flag, w.gives));
                }
                if let Some((_, sprite)) = &look {
                    item = item.image(format!("game:{sprite}"));
                }
                if let Some(w) = &it.wiki {
                    item = item.link(w.clone());
                }
                // Fleas at their pin, spool fragments: the game's own pictures.
                match def.id.as_str() {
                    "flea" => item = item.image("game:pin_flea"),
                    "spoolFragments" => item = item.image("game:Inv_Hornet_Spool_0000_1_half"),
                    "maskShards" => item = item.image("game:Inv_0030_inv_health_backboard_mask_1"),
                    "silkHeart" => item = item.image("game:silk_heart_inv_icon"),
                    _ => {}
                }
                // A tool or a crest: the game's own name, words and picture.
                let gear = match &it.check {
                    Check::Tool { names } => names.first().and_then(|n| gear::find(n)),
                    _ if def.id == "crests" => {
                        gear::CRESTS.iter().find(|(name, _)| *name == it.name).and_then(|(_, c)| gear::find(&format!("crest:{c}")))
                    }
                    _ => None,
                };
                if let Some((_, name, desc, sprite)) = gear {
                    if let Some(n) = words.get(name) {
                        item.title = n;
                    }
                    if let Some(d) = words.get(desc) {
                        item = item.details(d);
                    }
                    if !sprite.is_empty() {
                        item = item.image(format!("game:{sprite}"));
                    }
                }
                item
            })
            .collect();
        let base = if fr { french_title(&def.id).unwrap_or(&def.title).to_string() } else { def.title.clone() };
        let title = match def.per_percent {
            1 => base,
            n => format!("{base} ({n} = 1 %)"),
        };
        let group = if def.group == "complete" { complete } else { beyond };
        let section = Section::new(def.id.clone(), title, items).group(group);
        // Collections whose pictures say more than their names.
        let gallery = matches!(def.id.as_str(), "crests" | "redTools" | "blueTools" | "yellowTools");
        report.sections.push(if gallery { section.gallery() } else { section });
    }
    // The journal in two: what completing it asks for, and the rest, on request.
    let (needed, extra) = journal::items(pd, &words, fr);
    let bestiary = t("Bestiaire", "Bestiary");
    report.sections.push(Section::new("journal", t("Journal de chasse", "Hunter's Journal"), needed).group(bestiary).gallery());
    if !extra.is_empty() {
        report.sections.push(
            Section::new("journal-optional", t("Journal de chasse · facultatif", "Hunter's Journal · optional"), extra).group(bestiary).gallery().optional(),
        );
    }
    // Each item's area, by the game's name, from where the 100 % list says it is.
    for item in report.sections.iter_mut().flat_map(|s| s.items.iter_mut()) {
        if item.areas.is_empty()
            && let Some(hint) = &item.hint
            && let Some((_, area)) = PLACES.iter().find(|(place, _)| hint.starts_with(place))
        {
            item.areas.push(words.zone(area));
        }
    }
    // The map Hundo drew from the installed game, when there is one.
    // What the merchants sell that the 100 % list does not name, when the
    // save can tell whether it was bought.
    let wares: Vec<Item> = shops::WARES
        .iter()
        .filter(|w| (!w.flag.is_empty() || w.tool) && !sold.contains(&(w.merchant, w.flag, w.gives)))
        .enumerate()
        .map(|(n, w)| {
            let bought = if w.flag.is_empty() { s.passes(&Check::Tool { names: vec![w.gives.to_string()] }) } else { s.passes(&Check::Flag { keys: vec![w.flag.to_string()] }) };
            // A key got elsewhere needs no buying.
            let bought = bought || pickups::key_flag(w.gives).is_some_and(|flag| s.passes(&Check::Flag { keys: vec![flag.to_string()] }));
            let id = format!("shop-{}-{n}", w.merchant);
            spots.push((id.clone(), w.scene, w.x, w.y));
            let title = words.get(w.text).unwrap_or_else(|| w.gives.to_string());
            let mut item = Item::check(id, title, bought).hint(shops::price(w, fr, &words));
            // The picture of what it gives: the tool's own, or a shard's.
            let picture = match w.gives {
                "Heart Piece" => Some("Inv_0030_inv_health_backboard_mask_1"),
                "Silk Spool" => Some("Inv_Hornet_Spool_0000_1_half"),
                "" => icons::of(w.text),
                g => gear::find(g).map(|g| g.3).filter(|s| !s.is_empty()).or_else(|| icons::of(g)),
            };
            if let Some(p) = picture {
                item = item.image(format!("game:{p}"));
            }
            item
        })
        .collect();
    if !wares.is_empty() {
        report.sections.push(Section::new("shops", t("Boutiques", "Shops"), wares).group(beyond));
    }
    // Each scene's area, by the game's name, from the map Hundo drew.
    let scene_areas: HashMap<String, String> =
        map_world.iter().flat_map(|w| w.rooms.iter()).map(|r| (r.scene.to_ascii_lowercase(), r.area.clone())).collect();
    let scene_area = |scene: &str| -> Option<String> {
        // A room the map does not draw stands in the one it is entered from.
        let lower = scene.to_ascii_lowercase();
        let mut sc = spawns::ENTRANCES.iter().find(|(from, _)| lower.starts_with(&from.to_ascii_lowercase())).map_or(lower, |e| e.1.to_ascii_lowercase());
        if let Some(a) = scene_areas.get(&sc) {
            return Some(words.zone(a));
        }
        // A scene the map draws only in parts (`_Main`, `_Left`); not an
        // area's bare name (`Hang`), which every room of it would match.
        if let Some(r) = map_world.iter().flat_map(|w| &w.rooms).find(|r| sc.contains('_') && part_of(&r.scene, &sc)) {
            return Some(words.zone(&r.area));
        }
        // One of the Sea of Sorrow's rooms, by the pack's own list.
        if let Some(a) = dlc::tracker().area_of_room(scene) {
            return Some(words.zone(a));
        }
        // A variant of a room (`_boss`, `_Festival`) is in the room's area.
        loop {
            sc = sc.rsplit_once('_')?.0.to_string();
            if let Some(a) = scene_areas.get(&sc) {
                return Some(words.zone(a));
            }
        }
    };
    // Bosses, wishes, relics, maps, benches, rooms…: what the tracker adds.
    let (extra, placed) = tracker::sections(
        &tracked,
        &index,
        &tracker::Ctx { words: &words, fr, max_act, act_now, steel: index.steel(), area_of_scene: &scene_area, pack: None },
    );
    for (group, section) in extra {
        let group = match group.as_str() {
            "bosses" => t("Boss", "Bosses"),
            "wishes" => t("Vœux", "Wishes"),
            "exploration" => t("Exploration", "Exploration"),
            "world" => t("Trouvailles", "Finds"),
            _ => beyond,
        };
        report.sections.push(section.group(group));
    }
    // The Sea of Sorrow expansion: a tab of its own.
    let sea = t("Sea of Sorrow", "Sea of Sorrow");
    let (pack, pack_placed) = dlc::sections(pd, scene_data, &index, &words, fr, index.steel(), &scene_area);
    // Its fishing, a tab of its own: the gear, then the reelbugs by lure.
    let fishing = t("Pêche", "Fishing");
    // Its new creatures stand in the bestiary, beside the base game's.
    report.sections.extend(pack.into_iter().map(|s| match s.id.as_str() {
        id if id.starts_with("sosFish") => s.group(fishing),
        "sosJournal" => s.group(bestiary),
        _ => s.group(sea),
    }));
    let dlc_data = dlc::data();
    for p in &pack_placed {
        if let (Some(scene), Some((x, y))) = (&p.scene, p.spot) {
            spots.push((p.id.clone(), dlc_scene(scene), x, y));
        }
    }
    for c in &dlc_data.journal {
        if let Some((scene, x, y)) = &c.spot {
            spots.push((format!("journal-{}", c.key), scene.as_str(), *x, *y));
        }
    }
    spots.extend(dlc_data.pickups.iter().map(|p| (dlc::pickup_id(p), p.scene.as_str(), p.x, p.y)));
    spots.extend(dlc::reelbug_spots());
    spots.extend(dlc_data.wares.iter().enumerate().filter(|(_, w)| !w.scene.is_empty()).map(|(n, w)| (dlc::ware_id(n, w), w.scene.as_str(), w.x, w.y)));
    let mut placed = placed;
    placed.extend(pack_placed);
    if let Some(w) = &map_world {
        // Everything else lying in the rooms, on the map for completeness.
        let area_of_scene = |scene: &str| w.rooms.iter().find(|r| r.scene.eq_ignore_ascii_case(scene)).map(|r| words.zone(&r.area));
        // Lost fleas named as the game names them, with the area they wait
        // in, by the room their flag is named after (a variant, `_Church`,
        // is drawn as its room).
        let flea = words.get("KEY_FLEA").unwrap_or_else(|| t("Puce perdue", "Lost flea").to_string());
        for item in report.sections.iter_mut().filter(|s| s.id == "flea").flat_map(|s| s.items.iter_mut()) {
            let mut scene = item.id.strip_prefix("SavedFlea_");
            let zone = loop {
                let Some(sc) = scene else { break None };
                if let Some(z) = area_of_scene(sc) {
                    break Some(z);
                }
                scene = sc.rsplit_once('_').map(|(head, _)| head);
            };
            // Fleas met rather than saved keep the list's words for who they are.
            let who = item.title.split_once(" (").map(|(_, w)| format!(" ({w}"));
            let zone = zone.or_else(|| PLACES.iter().find(|(place, _)| item.title.starts_with(place)).map(|(_, area)| words.zone(area)));
            if let Some(zone) = zone {
                item.title = format!("{flea} · {zone}{}", who.unwrap_or_default());
                item.location.get_or_insert(zone);
            }
        }
        let finds = t("Trouvailles", "Finds");
        for (id, kind, title) in [
            ("items", pickups::Kind::Item, t("Objets au sol", "Items on the ground")),
            ("rosaries", pickups::Kind::Rosary, t("Caches de chapelets", "Rosary caches")),
            ("rocks", pickups::Kind::Rock, t("Rochers de chapelets", "Rosary rocks")),
            ("fossils", pickups::Kind::Fossil, t("Fossiles d'éclats", "Shell shard fossils")),
        ] {
            let items = pickups::items(kind, scene_data, &|flag| s.passes(&Check::Flag { keys: vec![flag.to_string()] }), &|g| tracked.is_memento(g) && index.holds(g), &words, fr, &area_of_scene);
            spots.extend(pickups::PICKUPS.iter().filter(|p| p.kind == kind).map(|p| (pickups::item_id(p), p.scene, p.x, p.y)));
            // Rosaries and shell shards: needed for nothing, shown on demand.
            let section = Section::new(id, title, items).group(finds);
            report.sections.push(if kind == pickups::Kind::Item { section } else { section.optional() });
        }
        let scenes: Vec<(String, String)> = serde_json::from_str::<Data>(CHECKS)
            .expect("checked by the tests")
            .sections
            .into_iter()
            .flat_map(|s| s.items)
            .filter_map(|i| match i.check {
                Check::World { scene, .. } => Some((i.id, scene)),
                _ => None,
            })
            .collect();
        let mut scenes = scenes;
        scenes.extend(placed.iter().filter_map(|p| Some((p.id.clone(), p.scene.clone()?))));
        let mut ats: Vec<(String, (f32, f32))> = placed.iter().filter_map(|p| Some((p.id.clone(), p.at?))).collect();
        // The 100 % list's own things, where the tracker pins them.
        ats.extend(tracked.places.iter().map(|(id, at)| (id.clone(), *at)));
        report.maps.push(pharloom(w, &report.sections, &scenes, &ats, &spots, journal::act3(pd), input.is_french(), &words));
        // What has a spot but no area yet takes the area of the room it lies in.
        let marks: HashMap<&str, (f32, f32)> =
            report.maps[0].markers.iter().filter(|m| !m.approximate).filter_map(|m| Some((m.item.as_deref()?, (m.x, m.y)))).collect();
        let marks: HashMap<String, (f32, f32)> = marks.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        for item in report.sections.iter_mut().flat_map(|s| s.items.iter_mut()).filter(|i| i.areas.is_empty()) {
            let Some((x, y)) = marks.get(&item.id) else { continue };
            // The smallest room drawn there: rooms overlap where the map is not to scale.
            let room = w.rooms.iter().filter(|r| (r.x..=r.x + r.w).contains(x) && (r.y..=r.y + r.h).contains(y)).min_by(|a, b| (a.w * a.h).total_cmp(&(b.w * b.h)));
            if let Some(r) = room {
                item.areas.push(words.zone(&r.area));
            }
        }
    }
    // What can no longer be had, and was not, is left out, markers and all.
    let gone = |i: &Item| i.status != hundo_sdk::Status::Done && journal::gone(&i.id, pd);
    let left: Vec<String> = report.sections.iter().flat_map(|s| &s.items).filter(|i| gone(i)).map(|i| i.id.clone()).collect();
    for section in &mut report.sections {
        section.items.retain(|i| !gone(i));
    }
    report.sections.retain(|s| !s.items.is_empty());
    for map in &mut report.maps {
        map.markers.retain(|m| m.item.as_ref().is_none_or(|id| !left.contains(id)));
    }
    // The parts of the game in the order a player meets them: the tabs follow.
    let rank = |g: Option<&str>| {
        [complete, t("Boss", "Bosses"), t("Vœux", "Wishes"), beyond, t("Exploration", "Exploration"), bestiary, t("Trouvailles", "Finds"), sea]
            .iter()
            .position(|x| Some(*x) == g)
            .unwrap_or(99)
    };
    report.sections.sort_by_key(|s| rank(s.group.as_deref()));
    // The list's hints, in French: last, once the English ones placed each item.
    if fr {
        let table = hints::table();
        for item in report.sections.iter_mut().flat_map(|s| s.items.iter_mut()) {
            if let Some(french) = item.hint.as_deref().and_then(|h| hints::french(h, &words, &table)) {
                item.hint = Some(french);
            }
        }
    }
    Ok(report)
}

/// A room of the Sea of Sorrow, as the pack's data has it for all time.
fn dlc_scene(scene: &str) -> &'static str {
    dlc::tracker().scene(scene).unwrap_or("")
}

#[derive(Deserialize)]
struct World {
    width: f32,
    height: f32,
    rooms: Vec<Room>,
    #[serde(default)]
    pins: Vec<Pin>,
}

#[derive(Deserialize)]
struct Room {
    area: String,
    scene: String,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    /// The group the game shows on its own (an island), laid out apart.
    #[serde(default)]
    group: Option<String>,
}

#[derive(Deserialize)]
struct Pin {
    sprite: String,
    /// The map area of the room it is pinned in.
    #[serde(default)]
    area: String,
    scene: String,
    x: f32,
    y: f32,
}

/// The game's map pins that are places: what each is called and its layer.
fn point_of_interest(sprite: &str, fr: bool) -> Option<(&'static str, &'static str)> {
    let t = |f: &'static str, e: &'static str| if fr { f } else { e };
    let kind = sprite.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ' || c == '(' || c == ')' || c == '_');
    Some(match kind {
        "pin_bench" => (t("Banc", "Bench"), t("Bancs", "Benches")),
        "pin_stag_station" => (t("Clochevoie", "Bellway"), t("Clochevoies", "Bellways")),
        "pin_tube_station" => ("Ventrica", "Ventrica"),
        "pin_shop" => (t("Marchand", "Merchant"), t("Marchands", "Merchants")),
        "pin_flea" => (t("Caravane des puces", "Flea caravan"), t("Lieux", "Places")),
        _ => return None,
    })
}

/// Stations named otherwise than the area their pin is in, by item id.
const STATION_AREAS: [(&str, &str); 5] =
    [("station-city", "Song"), ("station-aqueduct", "Aqueduct"), ("tube-citybellway", "Song"), ("tube-song", "Song"), ("tube-enclave", "Song")];

/// The map legend's names for the game's pins, by pin sprite and text key.
const LEGEND: [(&str, &str); 5] = [
    ("pin_bench", "KEY_BENCH"),
    ("pin_stag_station", "KEY_BELLWAY"),
    ("pin_tube_station", "KEY_TUBE"),
    ("pin_shop", "KEY_SHOP"),
    ("pin_flea", "KEY_CARAVAN"),
];

/// The game's own text by key (`NAME_MOSSBONE_CRAWLER`), when the host could
/// read it from the installed game.
pub struct Words {
    text: HashMap<String, String>,
}

impl Words {
    /// For tests: a few lines of the game's text.
    #[cfg(test)]
    pub fn from_pairs(pairs: &[(&str, &str)]) -> Self {
        Words { text: pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect() }
    }

    /// A line of the game's text, on one line.
    pub fn get(&self, key: &str) -> Option<String> {
        let t = self.text.get(key)?.replace("<br>", " ");
        let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
        (!t.is_empty()).then_some(t)
    }

    /// A character's title as the game shows it on meeting them: its parts
    /// above, on and under the line (`ARCHITECT_SUPER`, `_MAIN`, `_SUB`).
    pub fn title(&self, key: &str) -> Option<String> {
        let parts: Vec<String> = ["SUPER", "MAIN", "SUB"].iter().filter_map(|p| self.get(&format!("{key}_{p}"))).collect();
        (!parts.is_empty()).then(|| parts.join(" "))
    }

    /// A group's name as the game words it (an island), else its area's.
    pub fn group(&self, group: &str, area: &str) -> String {
        dlc::group_key(group).and_then(|k| self.get(k)).unwrap_or_else(|| self.zone(area))
    }

    /// A map area's name as the game words it, from its id (`Bone`).
    pub fn zone(&self, area: &str) -> String {
        ZONE_KEYS
            .iter()
            .find(|(a, _)| *a == area)
            .map(|(_, k)| *k)
            .or_else(|| dlc::zone_key(area))
            .and_then(|k| self.get(k))
            .unwrap_or_else(|| area.replace('_', " "))
    }
}

/// The language sheet's key for each map area of the game.
const ZONE_KEYS: [(&str, &str); 30] = [
    ("Abyss", "ABYSS"),
    ("Ant", "HUNTERS_NEST"),
    ("Aqueduct", "AQUEDUCT"),
    ("Arborium", "ARBORIUM"),
    ("Belltown", "BELLTOWN"),
    ("Blasted_Steps", "JUDGE_STEPS"),
    ("Bone", "PATH_OF_BONE"),
    ("Bonetown", "BONETOWN"),
    ("Clover", "CLOVER"),
    ("Cog", "COG_CORE"),
    ("Coral_Caves", "RED_CORAL_GORGE"),
    ("Cradle", "CRADLE"),
    ("Crawl", "CRAWLSPACE"),
    ("Dock", "DOCKS"),
    ("Dust", "DUSTPENS"),
    ("Greymoor", "GREYMOOR"),
    ("Hang", "HANG"),
    ("Library", "LIBRARY"),
    ("Peak", "PEAK"),
    ("Shellwood", "SHELLWOOD_THICKET"),
    ("Slab", "THE_SLAB"),
    ("Song", "CITY_OF_SONG"),
    ("Song_Gate", "FRONT_GATE"),
    ("Swamp", "SWAMP"),
    ("Tut", "MOSS_CAVE"),
    ("Under", "UNDERSTORE"),
    ("Ward", "WARD"),
    ("Weavehome", "WEAVER_SHRINE"),
    ("Wilds", "WILDS"),
    ("Wisp", "WISP"),
];

/// The game's map areas for the region names the 100 % list uses, where the
/// match is sure; other places are left off the map rather than guessed.
const PLACES: [(&str, &str); 32] = [
    ("The Marrow", "Bone"),
    ("Marrow", "Bone"),
    ("Bone Bottom", "Bonetown"),
    ("Mosshome", "Bonetown"),
    ("Deep Docks", "Dock"),
    ("Greymoor", "Greymoor"),
    ("Shellwood", "Shellwood"),
    ("The Slab", "Slab"),
    ("Mount Fay", "Peak"),
    ("Whiteward", "Ward"),
    ("Underworks", "Under"),
    ("Wormways", "Crawl"),
    ("Cogwork Core", "Cog"),
    ("The Cradle", "Cradle"),
    ("Bellhart", "Belltown"),
    ("Bilewater", "Swamp"),
    ("Sinner's Road", "Dust"),
    ("Hunter's March", "Ant"),
    ("Blasted Steps", "Blasted_Steps"),
    // The game's own English names for its areas, sure matches too.
    ("Putrified Ducts", "Aqueduct"),
    ("Memorium", "Arborium"),
    ("Sands of Karak", "Coral_Caves"),
    ("Far Fields", "Wilds"),
    ("Whispering Vaults", "Library"),
    ("High Halls", "Hang"),
    ("Wisp Thicket", "Wisp"),
    ("Verdania", "Clover"),
    ("Grand Gate", "Song_Gate"),
    ("Moss Grotto", "Tut"),
    ("The Abyss", "Abyss"),
    ("Weavenest Atla", "Weavehome"),
    ("The Citadel", "Song"),
];

/// Pharloom from the game's files: areas named, each item at its pin or
/// room when the save says where, else spread over its area.
#[allow(clippy::too_many_arguments)]
fn pharloom(
    w: &World,
    sections: &[Section],
    scenes: &[(String, String)],
    ats: &[(String, (f32, f32))],
    spots: &[(String, &str, f32, f32)],
    act3: bool,
    fr: bool,
    words: &Words,
) -> GameMap {
    let mut map = GameMap::new("pharloom", "Pharloom", w.width, w.height);
    // An area, or a group of it laid apart (an island): each its region.
    let mut areas: Vec<(&str, Option<&str>)> = w.rooms.iter().map(|r| (r.area.as_str(), r.group.as_deref())).collect();
    areas.sort();
    areas.dedup();
    for (area, group) in &areas {
        let rooms: Vec<&Room> = w.rooms.iter().filter(|r| r.area == *area && r.group.as_deref() == *group).collect();
        let x0 = rooms.iter().map(|r| r.x).fold(f32::MAX, f32::min);
        let y0 = rooms.iter().map(|r| r.y).fold(f32::MAX, f32::min);
        let x1 = rooms.iter().map(|r| r.x + r.w).fold(f32::MIN, f32::max);
        let y1 = rooms.iter().map(|r| r.y + r.h).fold(f32::MIN, f32::max);
        // The game's own name for the area or the group, as it spells it.
        let (id, name) = match group {
            Some(g) => (format!("area:{area}:{g}"), words.group(g, area)),
            None => (format!("area:{area}"), words.zone(area)),
        };
        map = map.region(&id, name, &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]);
    }
    // A scene's whole box: some rooms are drawn in several pieces.
    let scene_box = |scene: &str| -> Option<(f32, f32, f32, f32)> {
        // A room the map does not draw (Voltnest) stands in the one it is
        // entered from; a variant of a room (`_Festival`, `_boss`) is drawn
        // as the room itself.
        let mut scene = spawns::ENTRANCES.iter().find(|(from, _)| scene.to_ascii_lowercase().starts_with(&from.to_ascii_lowercase())).map_or(scene, |e| e.1);
        let rooms: Vec<&Room> = loop {
            let rooms: Vec<&Room> = w.rooms.iter().filter(|r| r.scene.eq_ignore_ascii_case(scene)).collect();
            if !rooms.is_empty() {
                break rooms;
            }
            // A scene the map draws only in parts (`_Left`, `_Right`).
            let parts: Vec<&Room> = w.rooms.iter().filter(|r| part_of(&r.scene, scene)).collect();
            if !parts.is_empty() {
                break parts;
            }
            scene = scene.rsplit_once('_')?.0;
        };
        let x0 = rooms.iter().map(|r| r.x).fold(f32::MAX, f32::min);
        let y0 = rooms.iter().map(|r| r.y).fold(f32::MAX, f32::min);
        let x1 = rooms.iter().map(|r| r.x + r.w).fold(f32::MIN, f32::max);
        let y1 = rooms.iter().map(|r| r.y + r.h).fold(f32::MIN, f32::max);
        Some((x0, y0, x1 - x0, y1 - y0))
    };
    // The room the map draws for a scene: the scene itself, the room it is
    // a variant of (`_boss`), or the one it is entered from.
    let drawn = |scene: &'static str| -> Option<&str> {
        let mut s = spawns::ENTRANCES.iter().find(|(from, _)| scene.to_ascii_lowercase().starts_with(&from.to_ascii_lowercase())).map_or(scene, |e| e.1);
        loop {
            if let Some(r) = w.rooms.iter().find(|r| r.scene.eq_ignore_ascii_case(s)).or_else(|| w.rooms.iter().find(|r| part_of(&r.scene, s))) {
                return Some(r.scene.as_str());
            }
            s = s.rsplit_once('_')?.0;
        }
    };
    // Looked up once per item: by id.
    let pins: HashMap<&str, &Pin> = w.pins.iter().map(|p| (p.scene.as_str(), p)).collect();
    let spots: HashMap<&str, &(String, &str, f32, f32)> = spots.iter().rev().map(|s| (s.0.as_str(), s)).collect();
    let scenes: HashMap<&str, &str> = scenes.iter().map(|(id, s)| (id.as_str(), s.as_str())).collect();
    let ats: HashMap<&str, (f32, f32)> = ats.iter().map(|(id, at)| (id.as_str(), *at)).collect();
    // The tracker pins things on a map of its own: the same Pharloom, framed
    // otherwise. Its pins of things whose room is known line the two up.
    let frame = calibrate(&ats, &scenes, &scene_box);
    let mut used_pins: Vec<usize> = Vec::new();
    for section in sections {
        let category = layer(section);
        for item in &section.items {
            let marker = |x: f32, y: f32| MapMarker::at(format!("m-{}", item.id), item.title.clone(), x, y).item(item.id.clone()).category(category.clone());
            // A station: the game's own pin for it, in the area it is named after.
            if let Some(kind) = match section.id.as_str() {
                "bellways" => Some("pin_stag_station"),
                "ventricas" => Some("pin_tube_station"),
                _ => None,
            } {
                let place = item.title.split(" · ").nth(1).unwrap_or_default();
                // Named after the station rather than the area: the Citadel's.
                let area = STATION_AREAS.iter().find(|(id, _)| *id == item.id).map(|(_, a)| *a);
                let found = w.pins.iter().enumerate().filter(|(i, p)| p.sprite.starts_with(kind) && !used_pins.contains(i)).find(|(_, p)| match area {
                    Some(a) => p.area == a,
                    None => words.zone(&p.area) == place,
                });
                if let Some((i, p)) = found {
                    used_pins.push(i);
                    map = map.marker(marker(p.x, p.y));
                    continue;
                }
            }
            if let Some(p) = pins.get(item.id.as_str()) {
                map = map.marker(marker(p.x, p.y));
                continue;
            }

            // Its very spot in its room, from the game's scenes.
            if let Some((_, scene, px, py)) = spots.get(item.id.as_str())
                && let Some((x, y, bw, bh)) = scene_box(scene)
            {
                // Its room is sure even when its spot in it is not.
                let (fx, fy) = if *px >= 0.0 { (*px, *py) } else { (0.5, 0.5) };
                let at = (x + fx * bw, y + (1.0 - fy) * bh);
                map = map.marker(marker(at.0, at.1));
                continue;
            }
            // Its room, when that is all that is known: the tracker's pin
            // inside it when it falls there, else the room's middle.
            if let Some((x, y, bw, bh)) = scenes.get(item.id.as_str()).and_then(|s| scene_box(s)) {
                let inside = ats.get(item.id.as_str()).and_then(|at| frame.map(|f| f.apply(*at))).filter(|(px, py)| (x..=x + bw).contains(px) && (y..=y + bh).contains(py));
                let (px, py) = inside.unwrap_or((x + bw / 2.0, y + bh / 2.0));
                map = map.marker(marker(px, py));
                continue;
            }
            // Only the tracker's pin: brought onto this map.
            if let (Some(at), Some(f)) = (ats.get(item.id.as_str()), frame) {
                let (x, y) = f.apply(*at);
                map = map.marker(marker(x, y));
                continue;
            }
            // A creature: the room that holds the most of it as things are
            // now; or where it is met at another time.
            if section.id.starts_with("journal") {
                let key = item.id.strip_prefix("journal-").unwrap_or(&item.id);
                // The busiest drawn room, and its busiest scene of that creature.
                let busiest = |now: bool| {
                    let mut rooms: Vec<(&str, u32, &'static str, u8)> = Vec::new();
                    for s in spawns::of(key).filter(|s| !now || spawns::present(s.when, act3)) {
                        let Some(room) = drawn(s.scene) else { continue };
                        match rooms.iter_mut().find(|r| r.0 == room) {
                            Some(r) => {
                                r.1 += u32::from(s.count);
                                if s.count > r.3 {
                                    (r.2, r.3) = (s.scene, s.count);
                                }
                            }
                            None => rooms.push((room, u32::from(s.count), s.scene, s.count)),
                        }
                    }
                    // The first of the busiest: the table lists them busiest first.
                    rooms.iter().fold(None, |best: Option<(&str, u32, &'static str, u8)>, r| match best {
                        Some(b) if b.1 >= r.1 => best,
                        _ => Some(*r),
                    })
                };
                if let Some((room, _, scene, _)) = busiest(true).or_else(|| busiest(false)) {
                    // Where one of it stands, when the room is drawn as itself;
                    // else the room one enters it from.
                    let spot = places::creature(key, scene)
                        .filter(|_| room.eq_ignore_ascii_case(scene))
                        .and_then(|(fx, fy)| scene_box(scene).map(|(x, y, bw, bh)| (x + fx * bw, y + (1.0 - fy) * bh)));
                    if let Some((x, y)) = spot.or_else(|| scene_box(room).map(|(x, y, bw, bh)| (x + bw / 2.0, y + bh / 2.0))) {
                        map = map.marker(marker(x, y));
                    }
                }
                continue;
            }
            // Nothing says where it is in its area: no marker rather than a guess.
        }
    }
    // On the map for completeness, shown on demand.
    for section in sections.iter().filter(|s| {
        [
            "items", "rosaries", "rocks", "fossils", "journal", "journal-optional", "walls", "coralWalls", "levers", "roomsAll", "benches", "arenas", "voidMasses",
            // The Sea of Sorrow's, likewise.
            "sosJournal", "sosRosaries", "sosFossils", "sosWalls", "sosLevers", "sosRoomsAll", "sosBenches", "sosArenas", "sosChests", "sosCocoons",
        ]
        .contains(&s.id.as_str())
    }) {
        map = map.hide_layer(layer(section));
    }
    // The game's own places: benches, Bellways, merchants. They never count.
    for (i, p) in w.pins.iter().enumerate() {
        if let Some((label, layer)) = point_of_interest(&p.sprite, fr) {
            // Named as the game's map legend names it, when it does.
            let kind = p.sprite.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ' || c == '(' || c == ')' || c == '_');
            let label = LEGEND.iter().find(|(s, _)| *s == kind).and_then(|(_, key)| words.get(key)).unwrap_or_else(|| label.to_string());
            // The game's own pin for it.
            map = map.marker(MapMarker::at(format!("poi-{i}"), label, p.x, p.y).category(layer).icon(format!("game:{}", p.sprite)));
        }
    }
    map
}

/// Whether the map's room `room` is a part of scene `scene` (`Bay_01_Main`
/// of `Bay_01`): the game draws some rooms only in parts.
fn part_of(room: &str, scene: &str) -> bool {
    room.len() > scene.len() + 1 && room.as_bytes()[scene.len()] == b'_' && room[..scene.len()].eq_ignore_ascii_case(scene)
}

/// A section's layer on the map: its title, and for the Sea of Sorrow's the
/// pack's name before it, so that its bosses or benches are not the base
/// game's.
fn layer(section: &Section) -> String {
    match &section.group {
        Some(g) if section.id.starts_with("sos") => format!("{g} · {}", section.title),
        _ => section.title.clone(),
    }
}

/// The name of one piece of a numbered collection, in the reader's language.
fn collection_name(section: &str, fr: bool) -> Option<&'static str> {
    Some(match (section, fr) {
        ("maskShards", true) => "Fragment de masque",
        ("maskShards", false) => "Mask shard",
        ("spoolFragments", true) => "Fragment de bobine",
        ("spoolFragments", false) => "Spool fragment",
        ("silkHeart", true) => "Cœur de soie",
        ("silkHeart", false) => "Silk heart",
        _ => return None,
    })
}

fn french_title(section: &str) -> Option<&'static str> {
    Some(match section {
        "crests" => "Emblèmes",
        "NeedleUpgrades" => "Améliorations de l'aiguille",
        "silkHeart" => "Cœurs de soie",
        "redTools" => "Outils rouges",
        "blueTools" => "Outils bleus",
        "yellowTools" => "Outils jaunes",
        "equipment" => "Compétences de soie",
        "skills" => "Capacités",
        "miscellaneous" => "Divers",
        "maskShards" => "Fragments de masque",
        "spoolFragments" => "Fragments de bobine",
        "craftingKitUpgrades" => "Améliorations du kit d'artisan",
        "toolPouchUpgrades" => "Améliorations de la sacoche",
        "essentialsMemoryLocket" => "Médaillons de mémoire",
        "essentialsCraftmetal" => "Métal d'artisan",
        "essentialsKeys" => "Clés",
        "flea" => "Puces perdues",
        _ => return None,
    })
}

struct State<'a> {
    pd: &'a Map<String, Value>,
    world: &'a [Value],
}

impl State<'_> {
    fn num(&self, key: &str) -> f64 {
        self.pd.get(key).and_then(Value::as_f64).unwrap_or(0.0)
    }

    fn int(&self, key: &str) -> i64 {
        self.pd.get(key).and_then(Value::as_i64).unwrap_or(0)
    }

    fn saved<'b>(&'b self, list: &str) -> impl Iterator<Item = &'b Value> {
        self.pd.get(list).and_then(|l| l["savedData"].as_array()).into_iter().flatten()
    }

    fn passes(&self, check: &Check) -> bool {
        match check {
            Check::Flag { keys } => keys.iter().any(|k| self.pd.get(k) == Some(&Value::Bool(true))),
            Check::Tool { names } => self.saved("Tools").any(|t| names.iter().any(|n| t["Name"] == **n) && t["Data"]["IsUnlocked"] == true),
            Check::Needle { level } => self.int("nailUpgrades") >= *level,
            Check::Scene { scene } => self.pd.get("scenesVisited").and_then(Value::as_array).is_some_and(|v| v.iter().any(|s| s == scene)),
            Check::Text { key } => self.pd.get(key).and_then(Value::as_str).is_some_and(|s| !s.is_empty()),
            Check::IntAtLeast { key, value } => self.int(key) >= *value,
            Check::Quest { name } => self.saved("QuestCompletionData").any(|q| q["Name"] == **name && q["Data"]["IsCompleted"] == true),
            Check::World { scene, id, or_int_at_least } => {
                self.world.iter().any(|w| w["SceneName"] == **scene && w["ID"] == **id && w["Value"] == true)
                    || or_int_at_least.as_ref().is_some_and(|(k, v)| self.int(k) >= *v)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_scene_drawn_in_parts() {
        assert!(super::part_of("Bay_01_Main", "Bay_01"));
        assert!(super::part_of("bay_island_twins_left", "Bay_Island_Twins"));
        assert!(!super::part_of("Bay_01", "Bay_01"));
        assert!(!super::part_of("Bay_01b", "Bay_01"));
        assert!(!super::part_of("Bay_0", "Bay_01"));
    }

    #[test]
    fn checks_add_up_to_one_hundred() {
        let data: super::Data = serde_json::from_str(super::CHECKS).unwrap();
        let percent: usize =
            data.sections.iter().filter(|s| s.group == "complete").map(|s| s.items.len() / s.per_percent as usize).sum();
        assert_eq!(percent, 100);
    }
}

/// A linear map from the tracker's map (fractions of its picture) onto this
/// one, axis by axis, fitted by least squares; `error` is its mean miss.
#[derive(Clone, Copy)]
struct Frame {
    ax: f32,
    bx: f32,
    ay: f32,
    by: f32,
    error: f32,
}

impl Frame {
    fn apply(&self, (fx, fy): (f32, f32)) -> (f32, f32) {
        (self.ax * fx + self.bx, self.ay * fy + self.by)
    }
}

/// A room's box on the map: x, y, width, height.
type SceneBox<'a> = &'a dyn Fn(&str) -> Option<(f32, f32, f32, f32)>;
/// A place as the tracker gives it, and where its room is on the map.
type Pair = ((f32, f32), (f32, f32));

fn calibrate(ats: &HashMap<&str, (f32, f32)>, scenes: &HashMap<&str, &str>, scene_box: SceneBox) -> Option<Frame> {
    let pairs: Vec<Pair> = ats
        .iter()
        .filter_map(|(id, at)| {
            let (x, y, w, h) = scene_box(scenes.get(id)?)?;
            Some((*at, (x + w / 2.0, y + h / 2.0)))
        })
        .collect();
    if pairs.len() < 10 {
        return None;
    }
    let fit = |f: &dyn Fn(&Pair) -> (f64, f64)| {
        let n = pairs.len() as f64;
        let (mut sx, mut sy, mut sxx, mut sxy) = (0.0, 0.0, 0.0, 0.0);
        for p in &pairs {
            let (x, y) = f(p);
            sx += x;
            sy += y;
            sxx += x * x;
            sxy += x * y;
        }
        let a = (n * sxy - sx * sy) / (n * sxx - sx * sx);
        (a, (sy - a * sx) / n)
    };
    let (ax, bx) = fit(&|p| (f64::from(p.0.0), f64::from(p.1.0)));
    let (ay, by) = fit(&|p| (f64::from(p.0.1), f64::from(p.1.1)));
    let mut frame = Frame { ax: ax as f32, bx: bx as f32, ay: ay as f32, by: by as f32, error: 0.0 };
    frame.error = pairs
        .iter()
        .map(|(at, room)| {
            let (x, y) = frame.apply(*at);
            ((x - room.0).powi(2) + (y - room.1).powi(2)).sqrt()
        })
        .sum::<f32>()
        / pairs.len() as f32;
    Some(frame)
}
