"""Builds data/dlc.json: everything of the Sea of Sorrow expansion a player
can track, read from the installed game alone (1.1 and later): its data
assets, its scenes and its language sheets.

What belongs to the expansion is what the game files say: the rooms of its
region (`Bay_*` scenes), the things the game words in its `Bay` sheet, and
the journal's records that the base game's list (src/journal.rs) does not
have. Names, descriptions and pictures stay the game's, by language key and
sprite name; nothing is written by hand.

    uv venv -p 3.12 .venv && uv pip install -p .venv/bin/python UnityPy pycryptodome
    hundo map silksong   # the map Hundo draws, for the rooms' areas
    .venv/bin/python tools/dlc.py "path/to/Hollow Knight Silksong" path/to/pharloom.json .
"""
import glob, json, os, re, sys, warnings

import UnityPy
import UnityPy.config

sys.path.insert(0, os.path.dirname(__file__))
from tracker import data_assets, texts  # noqa: E402

warnings.filterwarnings("ignore")
UnityPy.config.FALLBACK_UNITY_VERSION = "6000.0.50f1"

# The section titles of the expansion's tab, in the driver's languages.
TITLES = {
    "sosBosses": ("Boss", "Bosses"),
    "sosWishes": ("Vœux", "Wishes"),
    "sosGear": ("Emblème et outils", "Crest and tools"),
    "sosRelics": ("Reliques et souvenirs", "Relics and mementos"),
    "sosMaterium": ("Matérium", "Materium"),
    "sosItems": ("Objets", "Items"),
    "sosMaps": ("Cartes", "Maps"),
    "sosPlaces": ("Lieux", "Places"),
    "sosBenches": ("Bancs", "Benches"),
    "sosArenas": ("Arènes", "Arenas"),
    "sosChests": ("Coffres", "Chests"),
    "sosCocoons": ("Cocons de larves de soie", "Silk grub cocoons"),
    "sosWalls": ("Murs cassables", "Breakable walls"),
    "sosLevers": ("Leviers", "Levers"),
}

# The map's areas of the expansion, by the map's own id, as the game names
# them (`Sheet/KEY`).
AREAS = {
    "Pharloom_Bay": "Map Zones/PHARLOOM_BAY",
    "Bay_Fort": "Map Zones/BAY_FORT",
    "Undersea": "Map Zones/UNDERSEA",
    "Kelp_Forest": "Map Zones/KELP_FOREST",
    "Galleon": "Bay/AREA_PIRATE_FLAGSHIP",
    "BlueIsland": "Bay/BAY_LOCATION_BLUEISLAND",
}

# The places the boat and the submersible go to, as the game names them, and
# the save's flags for having found each (`visited*` set on arriving,
# `DiscoveredLocation_*` once the boatman knows it).
PLACES = [
    ("BAY_LOCATION_TOWN", ["visitedBayTown"]),
    ("BAY_LOCATION_TWINS", ["visitedBayTwins"]),
    ("BAY_LOCATION_CLAM", ["visitedBayClam"]),
    ("BAY_LOCATION_TAVERN", ["visitedBayTavern"]),
    ("BAY_LOCATION_REEF", ["DiscoveredLocation_Reef", "visitedBayReef"]),
    ("BAY_LOCATION_RAFT", ["DiscoveredLocation_Raft"]),
    ("BAY_LOCATION_FORT", ["DiscoveredLocation_Fort", "visitedBayFort"]),
    ("BAY_LOCATION_BLUEISLAND", ["DiscoveredLocation_Blue", "visitedBayBlueIsland"]),
    ("BAY_LOCATION_MANSION", ["DiscoveredLocation_Mansion", "visitedBayMansion"]),
    ("BAY_LOCATION_PILLARS", ["DiscoveredLocation_Pillars", "visitedBayPillar"]),
    ("BAY_LOCATION_DEEPCAVE", ["DiscoveredLocation_DeepCave"]),
    ("BAY_LOCATION_ARMADA", ["DiscoveredLocation_Armada"]),
]


# What one fishes at, in a room: the components that hold a draw of reelbugs.
FISHING_SOURCES = ("SurfaceWaterRegion", "LavaBox", "ReelbugSource")

# The lures a reelbug can ask for (`Reelbug.LureTypes`): 0 is the
# Linecaster's own, 1 the lava one, 2 the one the game calls Lifeblood, the
# locket's.
LURES = {1: "lava", 2: "locket"}


# The game's map zones of the region's scenes (`GlobalEnums.MapZone`, as the
# scene's manager has it), for the rooms the map does not draw.
ZONES = {14: "Pharloom_Bay", 42: "Kelp_Forest", 43: "Bay_Fort", 44: "Undersea"}


def kind_of(name):
    """What a room's remembered object is, by its name as the scene has it:
    the driver's kinds (pickups.rs) and the tracker's world sections."""
    n = re.sub(r"\s*\(\d+\)$", "", name)
    if n.startswith("Geo Small Persistent") or n.startswith("rosary_cache"):
        return "rosary"
    if n.startswith("Geo Rock"):
        return "rock"
    if n.startswith("Shell Shard Fossil"):
        return "fossil"
    if n.startswith("Heart Piece"):
        return "mask"
    if n.startswith("Silk Spool"):
        return "spool"
    if "Chest" in n:
        return "sosChests"
    if "Cocoon" in n and "Silk Grub" in n:
        return "sosCocoons"
    if n == "Battle Scene":
        return "sosArenas"
    if re.search(r"Breakable Wall|One Way Wall|one way wall|Secret_Wall|break wall|Crust Wall", n):
        return "sosWalls"
    if re.search(r"[Ll]ever", n):
        return "sosLevers"
    if n.startswith("Remasker") or n.startswith("Inverse Remasker"):
        return "secret"
    return None


def groups(aa, scripts):
    """The map's groups the game shows on their own (an island, the ship),
    by the map's id, as the game names them (`Sheet/KEY`): Hundo's map lays
    them apart, each its own region."""
    env = UnityPy.load(f"{aa}/maps_assets_all.bundle", *scripts)
    names, out = {}, {}
    for o in env.objects:
        if o.type.name == "GameObject":
            names[o.path_id] = o.read().m_Name
    for o in env.objects:
        if o.type.name != "MonoBehaviour":
            continue
        try:
            if o.read().m_Script.read().m_ClassName != "GameMapIsolatedSceneGroup":
                continue
        except Exception:
            continue
        t = o.read_typetree()
        name = t["areaNameOverride"]
        if name.get("Key"):
            out[names[t["m_GameObject"]["m_PathID"]]] = f"{name['Sheet']}/{name['Key']}"
    return out


def main(game, map_json, out_dir):
    words = texts(game)
    en = words["EN"]
    assets = data_assets(game)
    aa = glob.glob(f"{game}/Hollow Knight Silksong_Data/StreamingAssets/aa/Standalone*")[0]
    scripts = glob.glob(f"{aa}/*monoscripts.bundle")

    # Every data asset, its type and its fields, by path id (unique across
    # the game's bundles).
    atlases = glob.glob(f"{aa}/atlases_assets_assets/sprites/_atlases/*.bundle")
    env = UnityPy.load(*glob.glob(f"{aa}/dataassets_assets_assets/dataassets/**/*.bundle", recursive=True), *scripts, *atlases)
    by_id, by_type = {}, {}

    def script(o, t):
        try:
            p = UnityPy.classes.PPtr(m_FileID=t["m_Script"]["m_FileID"], m_PathID=t["m_Script"]["m_PathID"])
            p.assetsfile = o.assets_file
            return p.deref().read_typetree().get("m_ClassName") or p.deref().read().m_Name
        except Exception:
            return None

    sprites = {}
    for o in env.objects:
        if o.type.name == "Sprite":
            try:
                sprites[o.path_id] = o.read().m_Name
            except Exception:
                pass
            continue
        if o.type.name != "MonoBehaviour":
            continue
        try:
            t = o.read_typetree()
        except Exception:
            continue
        kind = script(o, t)
        by_id[o.path_id] = (kind, t)
        by_type.setdefault(kind, []).append(t)

    def ref(v):
        return by_id.get(v.get("m_PathID")) if isinstance(v, dict) and v.get("m_PathID") else (None, None)

    def key(v):
        return f"{v['Sheet']}/{v['Key']}" if isinstance(v, dict) and v.get("Key") and f"{v['Sheet']}/{v['Key']}" in en else None

    def bay(t, *fields):
        """Whether the game words this thing in the expansion's sheet."""
        return any(isinstance(t.get(f), dict) and t[f].get("Sheet") == "Bay" for f in fields)

    def sprite(name, *fields):
        rec = assets.get(name, {"sprites": {}})["sprites"]
        for f in fields:
            if rec.get(f):
                return rec[f]
        if rec:
            return next(iter(rec.values()))
        # A thing of several looks: its first state's picture.
        t = next((t for k, t in by_id.values() if t.get("m_Name") == name and t.get("states")), None)
        if t and isinstance(t["states"][0], dict):
            for f in ("InventorySprite", "Sprite", "Icon"):
                pid = (t["states"][0].get(f) or {}).get("m_PathID")
                if pid in sprites:
                    return sprites[pid]
        return None

    sections = {}

    def add(sid, entry):
        # One thing listed once, however many records lead to it.
        if any(e["check"] == entry["check"] for e in sections.get(sid, {"items": []})["items"]):
            return
        if sid not in sections:
            fr, en_title = TITLES[sid]
            sections[sid] = {"id": sid, "title": {"fr": fr, "en": en_title}, "group": "dlc", "optional": sid in ("sosWalls", "sosLevers"), "items": []}
        entry.setdefault("act", 0)
        sections[sid]["items"].append(entry)

    # The journal: the records the base game's list does not have.
    base = set(re.findall(r'E \{ key: "([^"]+)"', open(f"{out_dir}/src/journal.rs").read()))
    records = {t["m_Name"]: t for k, t in by_id.values() if k == "EnemyJournalRecord" and t["m_Name"] not in base}
    record_by_id = {pid: t["m_Name"] for pid, (k, t) in by_id.items() if k == "EnemyJournalRecord"}

    def dlc_thing(t):
        """Whether a thing to pick up is the expansion's, by its words."""
        return bay(t, "displayName", "description", "uiMsgName")

    # The region's rooms: what each holds, and where. The other rooms of
    # Pharloom too, for what the expansion put in them: its things to pick
    # up and its creatures.
    rooms, elsewhere = {}, {}
    # Where one fishes: every water surface, lava pool and other source of
    # reelbugs in every room, with the draw of reelbugs it holds.
    fishing_spots = []
    for path in sorted(glob.glob(f"{aa}/scenes_scenes_scenes/*.bundle")):
        full = os.path.basename(path).startswith("bay_")
        try:
            senv = UnityPy.load(path, *scripts)
        except Exception as e:
            print("!", path, e, file=sys.stderr)
            continue
        objects = {o.path_id: o for o in senv.objects}
        scene = next((c[0] for o in senv.objects if o.type.name == "AssetBundle" for c in o.read_typetree()["m_Container"]), "")
        scene = os.path.basename(scene).removesuffix(".unity")
        size, things, creatures, bench, shop, zone = None, [], {}, 0, None, None
        gos = {}
        for o in senv.objects:
            if o.type.name != "MonoBehaviour":
                continue
            try:
                t = o.read_typetree()
            except Exception:
                continue
            kind = script(o, t)
            if "partitionSizeX" in t and t.get("width"):
                size = (t["width"], t["height"])
            if kind == "CustomSceneManager" and zone is None:
                zone = ZONES.get(t.get("mapZone"))
            gos.setdefault(t["m_GameObject"]["m_PathID"], []).append((kind, t))

        def position(go_id):
            go = objects[go_id].read()
            tr = next(c.component for c in go.m_Component if objects[c.component.m_PathID].type.name in ("Transform", "RectTransform"))
            chain, t = [], objects[tr.m_PathID].read()
            while True:
                chain.append(t)
                if not t.m_Father.m_PathID or t.m_Father.m_PathID not in objects:
                    break
                t = objects[t.m_Father.m_PathID].read()
            x = y = 0.0
            sx = sy = 1.0
            for t in reversed(chain):
                x += t.m_LocalPosition.x * sx
                y += t.m_LocalPosition.y * sy
                sx *= t.m_LocalScale.x
                sy *= t.m_LocalScale.y
            return x, y

        def frac(go_id):
            try:
                x, y = position(go_id)
            except Exception:
                return [-1.0, -1.0]
            if not size or not (0 <= x <= size[0] and 0 <= y <= size[1]):
                return [-1.0, -1.0]
            return [round(x / size[0], 3), round(y / size[1], 3)]

        for go_id, comps in gos.items():
            for k, t in comps:
                if k in FISHING_SOURCES and go_id in objects:
                    groups_here = [g for g in (t.get("reelbugGroup"), t.get("reelbugGroupPersistent")) if isinstance(g, dict) and g.get("m_PathID")]
                    if groups_here:
                        fishing_spots.append({"scene": scene, "kind": k, "groups": [g["m_PathID"] for g in groups_here], "at": frac(go_id)})
        for go_id, comps in gos.items():
            if go_id not in objects:
                continue
            kinds = [k for k, _ in comps]
            name = objects[go_id].read().m_Name
            persist = next(((k, t) for k, t in comps if k in ("PersistentBoolItem", "PersistentIntItem")), None)
            pid = (persist[1].get("itemData") or {}).get("ID") if persist else None
            pid = pid or name
            for k, t in comps:
                for field in ("journalRecord", "maggotJournalRecord"):
                    rec = record_by_id.get((t.get(field) or {}).get("m_PathID"))
                    if rec in records:
                        creatures.setdefault(rec, []).append(go_id)
            if not full:
                pickup = next((t for k, t in comps if k == "CollectableItemPickup"), None)
                gk, gt = ref(pickup.get("item")) if pickup is not None else (None, None)
                if gt and persist and dlc_thing(gt):
                    things.append({"id": pid, "what": gt["m_Name"], "type": gk, "persist": persist[0], "at": frac(go_id)})
                continue
            if "RestBench" in kinds:
                bench += 1
            if "ShopOwner" in kinds:
                shop = frac(go_id)
            pickup = next((t for k, t in comps if k == "CollectableItemPickup"), None)
            if pickup is not None and persist:
                gk, gt = ref(pickup.get("item"))
                if gt:
                    things.append({"id": pid, "what": gt["m_Name"], "type": gk, "persist": persist[0], "at": frac(go_id)})
                continue
            if persist:
                k = kind_of(name)
                if k:
                    things.append({"id": pid, "what": k, "persist": persist[0], "at": frac(go_id)})
        # The save knows a room's object by its name: one entry per name.
        seen, unique = set(), []
        for th in things:
            if th["id"] not in seen:
                seen.add(th["id"])
                unique.append(th)
        things = unique
        if not full:
            if things or creatures:
                elsewhere[scene] = {"zone": None, "size": size, "things": things, "benches": 0, "shop": None, "creatures": {r: [frac(g) for g in gs] for r, gs in creatures.items()}}
                print(scene, "(Pharloom)", len(things), list(creatures), file=sys.stderr)
            continue
        rooms[scene] = {"zone": zone, "size": size, "things": things, "benches": bench, "shop": shop, "creatures": {r: [frac(g) for g in gs] for r, gs in creatures.items()}}
        print(scene, len(things), file=sys.stderr)

    # Each room's area, from the map Hundo drew; a room the map does not draw
    # takes the area of the room it is a variant of.
    world = json.load(open(map_json))
    drawn = {r["scene"].lower(): r["area"] for r in world["rooms"]}

    def area_of(scene):
        s = scene.lower()
        while s:
            if s in drawn:
                return drawn[s]
            s = s.rpartition("_")[0]
        return rooms.get(scene, {}).get("zone")

    # Bosses: the expansion's journal records one kill completes.
    for name, t in records.items():
        if t["killsRequired"] == 1:
            text = key(t["displayName"])
            add("sosBosses", {
                "id": f"sos-boss-{name.lower().replace(' ', '-')}",
                "label": name,
                "check": {"kind": "journal", "name": name, "required": 1},
                **({"text": text} if text else {}),
                **({"desc": key(t["description"])} if key(t["description"]) else {}),
                **({"sprite": s} if (s := sprite(name, "enemySprite")) else {}),
            })

    # Wishes: the expansion's quests, a quest of several steps as one wish.
    quests = {t["m_Name"]: t for k, t in by_id.values() if k in ("Quest", "MainQuest")}
    steps = {}
    for name, t in quests.items():
        if not bay(t, "displayName"):
            continue
        steps.setdefault(t["displayName"]["Key"], []).append(name)
    for title, names in steps.items():
        # In order: each step names the one before it.
        prev = {n: (ref(quests[n].get("previousQuestStep"))[1] or {}).get("m_Name") for n in names}
        chain = [n for n in names if not prev[n] or prev[n] not in names]
        while len(chain) < len(names):
            nxt = [n for n in names if prev[n] == chain[-1] and n not in chain]
            if not nxt:
                chain += [n for n in names if n not in chain]
                break
            chain.append(nxt[0])
        last = quests[chain[-1]]
        first = quests[chain[0]]
        qtype = (ref(last.get("questType"))[1] or {}).get("m_Name")
        entry = {
            "id": f"sos-wish-{chain[0].lower().replace(' ', '-')}",
            "label": chain[0],
            "check": {"kind": "questChain", "names": chain} if len(chain) > 1 else {"kind": "quest", "name": chain[0]},
            "text": f"Bay/{title}",
        }
        desc = key(last.get("wallDescription")) or key(last.get("inventoryDescription")) or key(first.get("wallDescription"))
        loc = next((key(quests[n].get("location")) for n in reversed(chain) if key(quests[n].get("location"))), None)
        spr = sprite(qtype, "typeIcon", "icon") if qtype else None
        entry.update({k: v for k, v in (("desc", desc), ("loc", loc), ("sprite", spr), ("kindName", qtype)) if v})
        add("sosWishes", entry)

    # Tools and the crest.
    for k, t in by_id.values():
        if k and k.startswith("ToolItem") and bay(t, "displayName"):
            add("sosGear", {
                "id": f"sos-tool-{t['m_Name'].lower().replace(' ', '-')}",
                "label": t["m_Name"],
                "check": {"kind": "tool", "names": [t["m_Name"]]},
                "text": key(t["displayName"]),
                **({"desc": key(t["description"])} if key(t.get("description")) else {}),
                **({"sprite": s} if (s := sprite(t["m_Name"], "inventorySprite", "inventorySpriteBase")) else {}),
            })
        if k == "ToolCrest" and bay(t, "displayName"):
            # A crest's upgrade is a crest of its own (`_v2`).
            base_name, _, version = t["m_Name"].partition("_v")
            flag = f"completedMemory_{base_name.lower()}" if not version else f"upgraded{base_name}Crest"
            add("sosGear", {
                "id": f"sos-crest-{t['m_Name'].lower().replace('_', '-')}",
                "label": t["m_Name"],
                "check": {"kind": "any", "checks": [{"kind": "flag", "keys": [flag]}, {"kind": "tool", "names": [t["m_Name"]]}]},
                "text": key(t["displayName"]),
                **({"desc": key(t["description"])} if key(t.get("description")) else {}),
                **({"sprite": s} if (s := sprite(t["m_Name"], "crestSprite")) else {}),
                **({"suffix": "+"} if version else {}),
            })

    # Relics, mementos and materium.
    for k, t in by_id.values():
        if k == "CollectableRelic" and bay(t, "description"):
            # Its kind, which names it: the relic type its name begins with.
            rt = next((r for rk, r in by_id.values() if rk == "CollectableItemRelicType" and t["m_Name"].startswith(r["m_Name"].removeprefix("R "))), None)
            add("sosRelics", {
                "id": f"sos-relic-{t['m_Name'].lower().replace(' ', '-')}",
                "label": t["m_Name"],
                "check": {"kind": "relic", "name": t["m_Name"]},
                **({"text": key(rt["typeName"])} if rt and key(rt.get("typeName")) else {}),
                "desc": key(t["description"]),
                **({"sprite": s} if rt and (s := sprite(rt["m_Name"], "icon")) else {}),
            })
        if k == "CollectableItemMemento" and bay(t, "displayName"):
            add("sosRelics", {
                "id": f"sos-memento-{t['m_Name'].lower().replace(' ', '-')}",
                "label": t["m_Name"],
                "check": {"kind": "relic", "name": t["m_Name"]},
                "text": key(t["displayName"]),
                **({"desc": key(t["description"])} if key(t.get("description")) else {}),
                **({"sprite": s} if (s := sprite(t["m_Name"], "icon")) else {}),
            })
        if k == "MateriumItem" and bay(t, "displayName"):
            add("sosMaterium", {
                "id": f"sos-materium-{t['m_Name'].lower().replace(' ', '-')}",
                "label": t["m_Name"],
                "check": {"kind": "materium", "name": t["m_Name"]},
                "text": key(t["displayName"]),
                **({"desc": key(t["description"])} if key(t.get("description")) else {}),
                **({"sprite": s} if (s := sprite(t["m_Name"], "icon")) else {}),
            })

    # Items: what the inventory keeps, by the save's own record of it.
    reelbug_kinds = ("CollectableItemReelbug",)
    for k, t in by_id.values():
        if k in ("CollectableItemBasic", "CollectableItemStates", "CollectableItemGrower", "CollectableItemQuestDisplay", "CollectableItemStatesLinecaster") and bay(t, "displayName"):
            # Rosaries to sell are money, and materium is listed as such.
            if t["m_Name"].startswith("Rosary_Set") or any(mk == "MateriumItem" and m["m_Name"] == t["m_Name"] for mk, m in by_id.values()):
                continue
            checks = [{"kind": "collectable", "name": t["m_Name"]}]
            if t.get("uniqueCollectBool"):
                checks.append({"kind": "flag", "keys": [t["uniqueCollectBool"]]})
            add("sosItems", {
                "id": f"sos-item-{t['m_Name'].lower().replace(' ', '-')}",
                "label": t["m_Name"],
                "check": checks[0] if len(checks) == 1 else {"kind": "any", "checks": checks},
                "text": key(t["displayName"]),
                **({"desc": key(t["description"])} if key(t.get("description")) else {}),
                **({"sprite": s} if (s := sprite(t["m_Name"], "icon")) else {}),
            })
        # Flags the game sets on getting a thing: maps, lures, lockets.
        if k == "PlayerDataCollectable" and t.get("linkedPDBool") and (bay(t, "displayName", "uiMsgName") or t["m_Name"].startswith("Bay")):
            sid = "sosMaps" if t.get("isMap") else "sosItems"
            name = key(t.get("displayName")) or key(t.get("uiMsgName"))
            add(sid, {
                "id": f"sos-flag-{t['linkedPDBool'].lower()}",
                "label": t["m_Name"],
                "check": {"kind": "flag", "keys": [t["linkedPDBool"]]},
                **({"text": name} if name else {}),
                **({"desc": key(t["description"])} if key(t.get("description")) else {}),
                **({"sprite": s} if (s := sprite(t["m_Name"], "icon")) else {}),
            })

    # Maps sold rather than found: the shop item names the flag it sets.
    for k, t in by_id.values():
        if k == "ShopItem" and bay(t, "displayName") and t.get("playerDataBoolName", "").startswith("Has") and t["playerDataBoolName"].endswith("Map"):
            if not any(e["check"] == {"kind": "flag", "keys": [t["playerDataBoolName"]]} for e in sections.get("sosMaps", {"items": []})["items"]):
                add("sosMaps", {
                    "id": f"sos-flag-{t['playerDataBoolName'].lower()}",
                    "label": t["m_Name"],
                    "check": {"kind": "flag", "keys": [t["playerDataBoolName"]]},
                    "text": key(t["displayName"]),
                    **({"desc": key(t["description"])} if key(t.get("description")) else {}),
                    "sprite": "I_quill_and_map",
                })

    # The places the boat goes to.
    for text, flags in PLACES:
        if f"Bay/{text}" in en:
            add("sosPlaces", {"id": f"sos-place-{text.lower()}", "label": en[f"Bay/{text}"], "check": {"kind": "flag", "keys": flags}, "text": f"Bay/{text}"})

    # The rooms' benches, arenas, chests, cocoons, walls and levers.
    pickups, secrets = [], {}
    for scene, r in sorted({**rooms, **elsewhere}.items()):
        for n in range(r["benches"]):
            add("sosBenches", {"id": f"sos-bench-{scene.lower()}-{n + 1}", "label": f"Bench: {scene}", "check": {"kind": "scene", "scene": scene}, "sprite": "pin_bench", "scene": scene})
        for th in r["things"]:
            what = th["what"]
            if what == "secret":
                secrets.setdefault(scene, []).append(th["id"])
            elif what.startswith("sos"):
                add(what, {
                    "id": f"sos-{what[3:].lower()}-{scene.lower()}-{th['id'].lower().replace(' ', '-')}",
                    "label": th["id"],
                    "check": {"kind": "sceneFlag", "scene": scene, "id": th["id"]},
                    "scene": scene,
                    "spot": th["at"],
                })
            elif what in ("rosary", "rock", "fossil", "mask", "spool"):
                pickups.append({"scene": scene, "id": th["id"], "kind": what, "gives": "", "text": "", "int": th["persist"] == "PersistentIntItem", "x": th["at"][0], "y": th["at"][1]})
            else:
                # An item on the ground: what it gives, by the game's name.
                rec = assets.get(what, {"texts": {}})["texts"]
                text = rec.get("displayName") or rec.get("uiMsgName") or rec.get("description") or next(iter(rec.values()), None)
                kind = "tool" if th.get("type", "").startswith("ToolItem") else "item"
                pickups.append({"scene": scene, "id": th["id"], "kind": kind, "gives": what, "text": text.split("/", 1)[1] if text else "", "int": False, "x": th["at"][0], "y": th["at"][1]})

    # A thing found lying in a room: its room and its spot there, when it lies
    # in one place only.
    for sec in sections.values():
        for e in sec["items"]:
            c = e["check"]
            names = c.get("names") or [c.get("name")] or []
            if c["kind"] == "any":
                names = [n for sub in c["checks"] for n in (sub.get("names") or [sub.get("name")])]
            lying = [p for p in pickups if p["gives"] and p["gives"] in names]
            if len(lying) == 1 and "scene" not in e:
                e["scene"] = lying[0]["scene"]
                e["spot"] = [lying[0]["x"], lying[0]["y"]]

    # The rooms seen, area by area, with their secret passages.
    by_area = {}
    for scene in sorted(rooms):
        a = area_of(scene)
        if not a:
            print("- area", scene, file=sys.stderr)
            continue
        by_area.setdefault(a, []).append({"scene": scene, **({"secrets": sorted(secrets[scene])} if scene in secrets else {})})
    room_list = [{"area": a, "rooms": by_area[a]} for a in AREAS if a in by_area]

    # The journal's new entries, with the areas and the busiest room of each.
    journal = []
    for name, t in records.items():
        everywhere = {**rooms, **elsewhere}
        where = {s: len(r["creatures"][name]) for s, r in everywhere.items() if name in r["creatures"]}
        busiest = sorted(where, key=lambda s: -where[s])
        areas = []
        for s in busiest:
            a = area_of(s)
            if a and a not in areas:
                areas.append(a)
        spot = None
        for s in busiest:
            at = next((p for p in everywhere[s]["creatures"][name] if p[0] >= 0), None)
            if at:
                spot = [s, at[0], at[1]]
                break
        image = sprite(name, "enemySprite") or ""
        text = t["displayName"]["Key"].removeprefix("NAME_")
        journal.append({"key": name, "text": text, "image": image, "kills": t["killsRequired"], "required": bool(t.get("isRequiredForCompletion")), "areas": areas, **({"spot": spot} if spot else {})})

    # Fishing: every reelbug, the region it is caught in, how rare, the lure
    # it takes, and every room it can be caught in. A reelbug of the board is
    # one or more of the game's `Reelbug`s (its looks), each drawn from the
    # spots' groups by weight.
    regions = {pid: t for pid, (k, t) in by_id.items() if k == "ReelbugRegion"}
    looks = {}
    for pid, (k, t) in by_id.items():
        if k == "Reelbug" and (t.get("collectibleItem") or {}).get("m_PathID"):
            looks[pid] = t
    reelbugs = []
    for item_pid, (k, t) in by_id.items():
        if k not in reelbug_kinds:
            continue
        mine = {pid: r for pid, r in looks.items() if r["collectibleItem"]["m_PathID"] == item_pid}
        # By room: the best share of a draw it has there, and where.
        rooms_of = {}
        for spot in fishing_spots:
            for g in spot["groups"]:
                gk, gt = by_id.get(g, (None, None))
                if gk != "ReelbugGroup":
                    continue
                weights = gt["reelbugGroup"]
                total = sum(e["Probability"] for e in weights) or 1
                share = sum(e["Probability"] for e in weights if e["Reelbug"]["m_PathID"] in mine) / total
                if share <= 0:
                    continue
                old = rooms_of.get(spot["scene"])
                if not old or share > old["share"]:
                    rooms_of[spot["scene"]] = {"scene": spot["scene"], "share": round(share, 3), "at": spot["at"], "lava": spot["kind"] == "LavaBox"}
        spots = sorted(rooms_of.values(), key=lambda r: (-r["share"], r["scene"]))
        # The lure: the one a look of it asks for; else lava where it lives
        # only in lava; else the Linecaster's own.
        asked = max((r.get("requiredLureType", -1) for r in mine.values()), default=-1)
        lure = LURES.get(asked) or ("lava" if spots and all(r["lava"] for r in spots) else "basic")
        reg = regions.get((t.get("region") or {}).get("m_PathID"))
        reelbugs.append({
            "name": t["m_Name"],
            "text": key(t["displayName"]),
            "desc": key(t.get("description")),
            "sprite": sprite(t["m_Name"], "icon"),
            "tier": t.get("rewardTier", 0),
            "region": key(reg["hintDescription"]) if reg else None,
            "regionName": reg["m_Name"] if reg else None,
            "lure": lure,
            "spots": [{"scene": r["scene"], "share": r["share"], "at": r["at"]} for r in spots],
        })
    reelbugs.sort(key=lambda r: (r["regionName"] or "~", r["name"]))

    # The region's merchant: what it sells and the flag set once bought.
    wares = []
    stock = next((t for k, t in by_id.values() if k == "ShopItemList" and t["m_Name"].startswith("Bay")), None)
    shop_scene = next(((s, r["shop"]) for s, r in rooms.items() if r["shop"]), None)
    for v in (stock or {}).get("shopItems", []):
        _, t = ref(v)
        if not t:
            continue
        gk, gt = ref(t.get("savedItem"))
        flag = t.get("playerDataBoolName") or (gt or {}).get("linkedPDBool") or (gt or {}).get("uniqueCollectBool") or ""
        tool = bool(gk and gk.startswith("ToolItem"))
        wares.append({
            "merchant": stock["m_Name"],
            "scene": shop_scene[0] if shop_scene else "",
            "x": shop_scene[1][0] if shop_scene else -1.0,
            "y": shop_scene[1][1] if shop_scene else -1.0,
            "text": key(t["displayName"]),
            "geo": t.get("cost", 0),
            "flag": flag,
            "gives": (gt or {}).get("m_Name", ""),
            "tool": tool,
            "sprite": sprite(t["m_Name"], "itemSprite"),
        })

    out = {
        "source": "the installed game's data assets and scenes, read by tools/dlc.py",
        "areas": AREAS,
        "groups": groups(aa, scripts),
        "sections": list(sections.values()),
        "rooms": room_list,
        "journal": journal,
        "pickups": pickups,
        "reelbugs": reelbugs,
        "wares": wares,
    }
    json.dump(out, open(f"{out_dir}/data/dlc.json", "w"), indent=0, ensure_ascii=False, sort_keys=True)
    total = sum(len(s["items"]) for s in sections.values())
    print(f"{total} entries in {len(sections)} sections, {len(journal)} journal entries, {len(pickups)} pickups, {len(reelbugs)} reelbugs ({sum(len(r['spots']) for r in reelbugs)} rooms to fish in), {len(wares)} wares, {sum(len(a['rooms']) for a in room_list)} rooms", file=sys.stderr)


if __name__ == "__main__":
    main(*sys.argv[1:4])
