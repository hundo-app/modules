//! What Hollow Knight's save records beyond the driver's own lists: mask
//! shards, vessel fragments and notches place by place, stag stations, maps,
//! tools and pins, Cornifer's notes, secret rooms, world interactions,
//! secondary bosses, the pantheons' feats and the Hall of Gods. The list is
//! `data/extras.json`, built by `tools/extras.mjs` from
//! ReznoRMichael/hollow-knight-completion-check (GPL-3.0).

use std::sync::OnceLock;

use hundo_sdk::{Item, Section, Status};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::{journal, pickups};

#[derive(Deserialize)]
pub struct Extras {
    sections: Vec<SectionDef>,
    pantheons: Vec<Pantheon>,
    statues: Vec<Statue>,
}

#[derive(Deserialize)]
struct SectionDef {
    id: String,
    group: String,
    items: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    id: String,
    name: String,
    /// Where it is or how it is got, in the reference's English.
    #[serde(rename = "where")]
    place: String,
    check: Check,
    /// How the item is named in the reader's language: "masks" → "Fragment de masque 3".
    naming: Option<String>,
    /// The area the name gives ("Map: Greenpath").
    area: Option<String>,
    wiki: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Check {
    Flag { key: String },
    Count { key: String, max: i64 },
    IntAtLeast { key: String, value: i64 },
    /// An object of a room the save remembers as activated.
    World { scene: String, id: String },
}

#[derive(Deserialize)]
struct Pantheon {
    tier: u8,
    key: String,
    feats: Vec<String>,
}

#[derive(Deserialize)]
struct Statue {
    id: String,
    name: String,
    wiki: Option<String>,
}

pub fn data() -> &'static Extras {
    static DATA: OnceLock<Extras> = OnceLock::new();
    DATA.get_or_init(|| serde_json::from_str(include_str!("../data/extras.json")).expect("data/extras.json is checked by the tests"))
}

/// The id an entry is reported under: the driver's own for a thing lying in a
/// room (`pick-<scene>-<object>`), so it keeps its notes and its exact spot.
fn item_id(e: &Entry) -> String {
    match &e.check {
        Check::World { scene, id } if pickups::PICKUPS.iter().any(|p| p.scene == scene && p.id == id) => format!("pick-{scene}-{id}"),
        _ => e.id.clone(),
    }
}

/// The room of an entry the save checks in a room, by its reported id.
pub fn scene(item: &str) -> Option<&'static str> {
    data().sections.iter().flat_map(|s| &s.items).find(|e| e.id == item || item_id(e) == item).and_then(|e| match &e.check {
        Check::World { scene, .. } => Some(scene.as_str()),
        _ => None,
    })
}

/// The journal entry a boss of these lists is, for its game name and portrait.
const BOSS_JOURNAL: &[(&str, &str)] = &[
    ("killedMegaMossCharger", "MegaMossCharger"),
    ("pantheonSoulWarrior", "MageKnight"),
    ("pantheonCrystalGuardian", "MegaBeamMiner"),
    ("killedBigBuzzer", "BigBuzzer"),
    ("killedOblobble", "Oblobble"),
    ("killedLobsterLancer", "LobsterLancer"),
    ("killedFlukeMother", "FlukeMother"),
    ("killedNailBros", "NailBros"),
    ("killedPaintmaster", "Paintmaster"),
    ("killedNailsage", "Nailsage"),
    ("killedHollowKnightPrime", "HollowKnightPrime"),
    // Statues of the Hall of Gods named as their journal entry.
    ("GruzMother", "BigFly"),
    ("Vengefly", "BigBuzzer"),
    ("BroodingMawlek", "Mawlek"),
    ("FalseKnight", "FalseKnight"),
    ("MegaMossCharger", "MegaMossCharger"),
    ("Flukemarm", "FlukeMother"),
    ("MantisLords", "MantisLord"),
    ("Oblobbles", "Oblobble"),
    ("HiveKnight", "HiveKnight"),
    ("BrokenVessel", "InfectedKnight"),
    ("Nosk", "MimicSpider"),
    ("Collector", "JarCollector"),
    ("GodTamer", "LobsterLancer"),
    ("CrystalGuardian1", "MegaBeamMiner"),
    ("Uumuu", "MegaJellyfish"),
    ("TraitorLord", "TraitorLord"),
    ("GreyPrince", "GreyPrince"),
    ("MageKnight", "MageKnight"),
    ("SoulMaster", "MageLord"),
    ("DungDefender", "DungDefender"),
    ("WhiteDefender", "WhiteDefender"),
    ("WatcherKnights", "BlackKnight"),
    ("NoEyes", "GhostNoEyes"),
    ("Marmu", "GhostMarmu"),
    ("Galien", "GhostGalien"),
    ("Markoth", "GhostMarkoth"),
    ("Xero", "GhostXero"),
    ("Gorb", "GhostAladar"),
    ("ElderHu", "GhostHu"),
    ("Nailmasters", "NailBros"),
    ("Paintmaster", "Paintmaster"),
    ("Sly", "Nailsage"),
    ("HollowKnight", "HollowKnightPrime"),
    ("Grimm", "Grimm"),
    ("NightmareGrimm", "NightmareGrimm"),
];

/// Portraits for the statues and bosses the journal shows under another name.
const PORTRAITS: &[(&str, &str)] = &[
    ("Hornet1", "Hornet"),
    ("Hornet2", "Hornet"),
    ("FailedChampion", "FalseKnight"),
    ("falseKnightDreamDefeated", "FalseKnight"),
    ("MantisLordsExtra", "MantisLord"),
    ("LostKin", "InfectedKnight"),
    ("infectedKnightDreamDefeated", "InfectedKnight"),
    ("NoskHornet", "MimicSpider"),
    ("CrystalGuardian2", "MegaBeamMiner"),
    ("pantheonEnragedGuardian", "MegaBeamMiner"),
    ("shadeSoulWarrior", "MageKnight"),
    ("SoulTyrant", "MageLord"),
    ("mageLordDreamDefeated", "MageLord"),
    ("Radiance", "FinalBoss"),
];

/// French names of what the game's sheets do not name.
const FRENCH: &[(&str, &str)] = &[
    ("falseKnightDreamDefeated", "Champion déchu"),
    ("mageLordDreamDefeated", "Tyran des âmes"),
    ("infectedKnightDreamDefeated", "Parent perdu"),
    ("shadeSoulWarrior", "Guerrier des âmes (Âme des ombres)"),
    ("pantheonEnragedGuardian", "Gardien enragé"),
    ("hasQuill", "Plume"),
    ("hasPinBench", "Épingle : bancs"),
    ("hasPinShop", "Épingle : marchands"),
    ("hasPinCocoon", "Épingle : cocons de vie"),
    ("hasPinSpa", "Épingle : sources chaudes"),
    ("hasPinStag", "Épingle : stations"),
    ("hasPinGhost", "Épingle : tombes de guerriers"),
    ("hasPinDreamPlant", "Épingle : racines murmurantes"),
    ("hasPinTram", "Épingle : tramway"),
    ("hasMarker_r", "Marqueur coquille"),
    ("hasMarker_b", "Marqueur scarabée"),
    ("hasMarker_y", "Marqueur jeton"),
    ("hasMarker_w", "Marqueur scintillant"),
    ("hasPinDreamers", "Épingle : Rêveurs"),
    ("hasPinBlackEgg", "Épingle : Temple de l'Œuf noir"),
    ("hasCityKey", "Blason de la cité"),
    ("hasWhiteKey", "Clé élégante"),
    ("collectorMapPurchased", "Carte du Collectionneur"),
    ("hasDreamGate", "Porte des rêves"),
    ("fragileGreed_unbreakable", "Avarice incassable"),
    ("fragileHealth_unbreakable", "Cœur incassable"),
    ("fragileStrength_unbreakable", "Force incassable"),
    ("grimmTentSecretRoom", "Tente de Grimm : salle secrète (manquable)"),
    ("towerOfLoveSecretRoom", "Tour de l'amour : salle secrète"),
    ("weaversDenSecretRoom1", "Antre des tisseuses : salle secrète 1"),
    ("weaversDenSecretRoom2", "Antre des tisseuses : salle secrète 2"),
    ("pathOfPainEntrance", "Palais blanc : entrée du Sentier de la douleur"),
    ("whitePalaceSecretRoomVisited", "Palais blanc : salle secrète 1"),
    ("whiteLadyRoom", "Palais blanc : salle secrète 2"),
    ("throneRoomLoreTablet", "Palais blanc : salle secrète 3"),
    ("hasPinGuardian", "Épingle : gardiens"),
    ("hasPinGrub", "Épingle : larves"),
    ("cityCrest", "Blason de la cité"),
    ("slyRescued", "Sly secouru"),
    ("brettaRescued", "Bretta secourue"),
    ("paidLegEater", "Payer pour voir quelque chose de joli"),
    ("gaveSlykey", "Clé du boutiquier rendue à Sly"),
    ("xunFlowerGiven", "Fleur délicate acceptée"),
    ("waterwaysAcidDrained", "Acide drainé"),
    ("openedMageDoor_v2", "Porte élégante ouverte"),
    ("openedLoveDoor", "Porte de la Tour de l'amour ouverte"),
    ("abyssGateOpened", "Porte de l'Abîme ouverte"),
    ("blueVineDoor", "Porte de sang de vie ouverte"),
    ("nightmareLanternLit", "Lanterne du cauchemar allumée"),
    ("paleLurkerRetreat", "Retraite du Rôdeur pâle"),
    ("godseekerUnlocked", "Cocon de la Chercheuse de dieux ouvert"),
    ("fountainGeo", "Géo dans la fontaine"),
    ("quirrelEpilogueCompleted", "Quirrel : témoin"),
    ("xunRewardGiven", "Endeuillée grise : réconfort"),
    ("unlockedCompletionRate", "Sens du monde"),
    ("spaBugsEncountered", "Insectes bavards"),
    ("jijiDoorUnlocked", "Grotte de Jiji ouverte"),
    ("bathHouseOpened", "Porte de la maison des plaisirs ouverte"),
    ("openedWaterwaysManhole", "Bouche d'égout des Égouts royaux ouverte"),
    ("gladeDoorOpened", "Porte de la Clairière des esprits ouverte"),
    ("openedCityGate", "Porte de la Cité des Larmes ouverte"),
    ("brokeMinersWall", "Raccourci du Sanctuaire des âmes"),
    ("waterwaysGate", "Porte des Égouts royaux ouverte"),
    ("brokenChandelier", "Lustre décroché"),
    ("visitedHiddenSpa", "Source chaude cachée"),
    ("nestEgg", "Œuf du Nid du Cerf inspecté"),
    ("deepnestBridgeCollapsed", "Pont de Deepnest effondré"),
    ("maskmakerUnmasked1", "Fabricante de masques démasquée"),
    ("bankerAccountPurchased", "Compte en banque ouvert"),
    ("metBanker", "Millibelle rencontrée et écoutée"),
];

/// The game's sprite for a tool, a pin or a key.
const IMAGES: &[(&str, &str)] = &[
    ("hasPinBench", "pin_bench"),
    ("hasPinShop", "pin_shop_sly"),
    ("hasPinCocoon", "pin_blue_health"),
    ("hasPinSpa", "pin_spa"),
    ("hasPinStag", "pin_stag_station"),
    ("hasPinGhost", "bestiary_ghosts__0001_xero"),
    ("hasPinDreamPlant", "pin_dream_tree"),
    ("hasPinTram", "pin_tram_location"),
    ("hasPinBlackEgg", "Pin_Black_Egg"),
    ("hasPinGrub", "pin_grub_location"),
    ("hasPinDreamers", "bestiary_dreamer_01_f"),
    ("hasQuill", "pin_shop_mapper"),
    ("collectorMapPurchased", "inv_item__0008_jar_col_map"),
    ("cityCrest", "inv_item_city_key"),
    ("hasDreamGate", "dream_nail_0000_4"),
    ("fragileGreed_unbreakable", "_0007_charm_greed"),
    ("openedLoveDoor", "inv_Love_Key"),
    ("openedWaterwaysManhole", "inv_Waterways_Key"),
    ("gaveSlykey", "inv_item__0002_storeroom_key"),
    ("openedMageDoor_v2", "inv_item_city_key"),
    ("godseekerUnlocked", "pin_god_seeker"),
    ("bankerAccountPurchased", "pin_shop_banker"),
    ("metBanker", "pin_shop_banker"),
    ("paidLegEater", "pin_shop_leg_eater"),
    ("visitedHiddenSpa", "pin_spa"),
    ("slyRescued", "pin_shop_sly"),
];

const TIERS_FR: [&str; 3] = ["Harmonisé", "Ascendant", "Radieux"];
const TIERS_EN: [&str; 3] = ["Attuned", "Ascended", "Radiant"];

pub struct Ctx<'a> {
    pub pd: &'a Map<String, Value>,
    pub scenes: Option<&'a Map<String, Value>>,
    pub fr: bool,
    pub text: &'a dyn Fn(&str) -> Option<String>,
    /// The game's name for an area, from its English one.
    pub zone: &'a dyn Fn(&str) -> String,
    /// The English areas the reference starts its places with.
    pub areas: &'a [&'a str],
    /// The English area of a room, from the game's map.
    pub scene_area: &'a dyn Fn(&str) -> Option<String>,
}

impl Ctx<'_> {
    fn status(&self, c: &Check) -> Status {
        let done = |b| if b { Status::Done } else { Status::Todo };
        let int = |k: &str| self.pd.get(k).and_then(Value::as_i64).unwrap_or(0);
        match c {
            Check::Flag { key } => done(match self.pd.get(key) {
                Some(Value::Bool(b)) => *b,
                Some(Value::Number(n)) => n.as_i64().unwrap_or(0) > 0,
                _ => false,
            }),
            Check::Count { key, max } => match int(key) {
                n if n >= *max => Status::Done,
                0 => Status::Todo,
                _ => Status::InProgress,
            },
            Check::IntAtLeast { key, value } => done(int(key) >= *value),
            Check::World { scene, id } => done(
                self.scenes
                    .and_then(|s| s.get("persistentBoolItems"))
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .any(|r| r["sceneName"] == **scene && r["id"] == **id && r["activated"] == true),
            ),
        }
    }

    /// A boss's name and portrait from its journal entry.
    fn boss(&self, key: &str) -> (Option<String>, Option<&'static str>) {
        let journal_key = BOSS_JOURNAL.iter().find(|(k, _)| *k == key).map(|(_, j)| *j);
        let entry = journal_key.and_then(journal::entry);
        let name = entry.and_then(|(text, _)| (self.text)(&format!("NAME_{text}")));
        let portrait = entry
            .map(|(_, image)| image)
            .or_else(|| PORTRAITS.iter().find(|(k, _)| *k == key).and_then(|(_, j)| journal::entry(j)).map(|(_, image)| image));
        (name, portrait)
    }

    fn french(&self, key: &str) -> Option<String> {
        self.fr.then(|| FRENCH.iter().find(|(k, _)| *k == key).map(|(_, n)| n.to_string())).flatten()
    }

    /// The reference's place, with its area in the game's words: "Greenpath: …".
    fn place(&self, e: &Entry) -> (String, Option<String>) {
        let in_room = match &e.check {
            Check::World { scene, .. } => (self.scene_area)(scene),
            _ => None,
        };
        // "Greenpath: …" or "Greenpath, …": the area first.
        let split = e.place.find([':', ',']).map(|i| (e.place[..i].trim(), &e.place[i..]));
        let head = split.map(|(h, _)| h).filter(|h| self.areas.contains(h));
        let area = in_room.or_else(|| e.area.clone()).or_else(|| head.map(str::to_string));
        let hint = match (head, split) {
            (Some(h), Some((_, rest))) => format!("{}{}{rest}", (self.zone)(h), if self.fr && rest.starts_with(':') { " " } else { "" }),
            _ => e.place.clone(),
        };
        (hint, area)
    }
}

/// The extra sections, by group id ("pct", "bosses", "godhome"…).
pub fn sections(cx: &Ctx) -> Vec<(String, Section)> {
    let t = |f: &'static str, e: &'static str| if cx.fr { f } else { e };
    let mut out = Vec::new();
    for def in &data().sections {
        let mut n = 0;
        let items: Vec<Item> = def
            .items
            .iter()
            .filter(|e| match &e.check {
                // A key an older save does not have leaves the line out.
                Check::Flag { key } | Check::Count { key, .. } => cx.pd.contains_key(key),
                _ => true,
            })
            .map(|e| {
                n += 1;
                let (hint, area) = cx.place(e);
                let (boss_name, portrait) = cx.boss(&e.id);
                let title = match e.naming.as_deref() {
                    Some("masks") => format!("{} {n}", t("Fragment de masque", "Mask shard")),
                    Some("vessels") => format!("{} {n}", t("Fragment de réceptacle", "Vessel fragment")),
                    Some("notches") => format!("{} {n}", t("Encoche de charme", "Charm notch")),
                    Some("map") => format!("{} · {}", t("Carte", "Map"), (cx.zone)(area.as_deref().unwrap_or_default())),
                    Some("stag") => format!("{} · {}", t("Station", "Stag station"), (cx.zone)(area.as_deref().unwrap_or_default())),
                    Some("note") => format!("{} · {}", t("Note de Cornifer", "Cornifer's note"), (cx.zone)(area.as_deref().unwrap_or_default())),
                    _ => boss_name.or_else(|| cx.french(&e.id)).unwrap_or_else(|| e.name.clone()),
                };
                let mut item = Item::new(item_id(e), title, cx.status(&e.check)).hint(hint);
                if let Some(a) = area {
                    item = item.location(a);
                }
                if let Some(w) = &e.wiki {
                    item = item.link(format!("{}{w}", crate::WIKI));
                }
                let image = portrait.map(str::to_string).or_else(|| match e.naming.as_deref() {
                    Some("masks") => Some("select_game_HUD_0001_health".into()),
                    Some("vessels") => Some("Inventory_soul_vessel_full".into()),
                    Some("notches") => Some("Charm_Notch".into()),
                    Some("stag") => Some("pin_stag_station".into()),
                    Some("map" | "note") => Some("pin_shop_mapper".into()),
                    _ => IMAGES.iter().find(|(k, _)| *k == e.id).map(|(_, i)| i.to_string()),
                });
                if let Some(i) = image {
                    item = item.image(format!("game:{i}"));
                }
                item
            })
            .collect();
        if items.is_empty() {
            continue;
        }
        let title = match def.id.as_str() {
            "maskShards" => t("Fragments de masque", "Mask shards"),
            "vesselFragments" => t("Fragments de réceptacle", "Vessel fragments"),
            "charmNotches" => t("Encoches de charme", "Charm notches"),
            "minorBosses" => t("Boss secondaires", "Other bosses"),
            "dreamBosses" => t("Variantes de rêve", "Dream variants"),
            "stags" => t("Stations du Cerf", "Stag stations"),
            "maps" => t("Cartes de Cornifer", "Cornifer's maps"),
            "tools" => t("Outils et épingles de carte", "Map tools and pins"),
            "corniferNotes" => t("Notes de Cornifer", "Cornifer's notes"),
            "secretRooms" => t("Salles secrètes", "Secret rooms"),
            "interactions" => t("Rencontres et interactions", "Encounters and interactions"),
            other => other,
        }
        .to_string();
        out.push((def.group.clone(), Section::new(def.id.clone(), title, items)));
    }
    // The pantheons' feats: without a hit, with each binding, with them all.
    let feat = |f: &str| -> Option<&'static str> {
        Some(match f {
            "noHits" => t("Sans dégât", "No damage"),
            "boundNail" => t("Lien de l'aiguillon", "Nail binding"),
            "boundShell" => t("Lien de la carapace", "Shell binding"),
            "boundCharms" => t("Lien des charmes", "Charms binding"),
            "boundSoul" => t("Lien de l'âme", "Soul binding"),
            "allBindings" => t("Tous les liens", "All bindings"),
            _ => return None,
        })
    };
    let mut feats = Vec::new();
    for p in &data().pantheons {
        let Some(state) = cx.pd.get(&p.key) else { continue };
        for f in &p.feats {
            let Some(name) = feat(f) else { continue };
            let item = Item::check(format!("pantheon{}-{f}", p.tier), format!("P{} · {name}", p.tier), state[f] == true)
                .link(format!("{}Pantheons#Bindings", crate::WIKI))
                .image("game:pin_god_seeker")
                .location("Godhome");
            feats.push(if state["unlocked"] == true { item } else { item.hint(t("Panthéon pas encore ouvert", "Pantheon not open yet")) });
        }
    }
    if !feats.is_empty() {
        out.push(("godhome".into(), Section::new("pantheonFeats", t("Exploits des panthéons", "Pantheon feats"), feats).optional()));
    }
    // The Hall of Gods: each statue, its three trials.
    let statues: Vec<Item> = data()
        .statues
        .iter()
        .filter_map(|s| {
            let state = cx.pd.get(&format!("statueState{}", s.id))?;
            let tiers = (1..=3).filter(|n| state[format!("completedTier{n}")] == true).count() as u32;
            let (name, portrait) = cx.boss(&s.id);
            let mut item = Item::count(format!("statue-{}", s.id), name.unwrap_or_else(|| s.name.clone()), tiers, 3).location("Godhome");
            let names = if cx.fr { TIERS_FR } else { TIERS_EN };
            item = item.hint(if state["isUnlocked"] == true {
                (0..3).map(|i| format!("{} {}", names[i], if (i as u32) < tiers { "✓" } else { "·" })).collect::<Vec<_>>().join("  ")
            } else {
                t("Statue pas encore éveillée", "Statue not awoken yet").to_string()
            });
            if let Some(p) = portrait {
                item = item.image(format!("game:{p}"));
            }
            if let Some(w) = &s.wiki {
                item = item.link(format!("{}{w}", crate::WIKI));
            }
            Some(item)
        })
        .collect();
    if !statues.is_empty() {
        out.push(("godhome".into(), Section::new("hallOfGods", t("Panthéon des dieux", "Hall of Gods"), statues).gallery()));
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_data_loads() {
        let d = super::data();
        assert!(d.sections.len() >= 10);
        assert_eq!(d.statues.len(), 44);
    }
}
