"""Builds data/tracker.json: everything of Pharloom a player can track beyond
the 100 % list, from the database of th3r3dfox/silksong-tracker (MIT,
https://github.com/th3r3dfox/silksong-tracker), joined to the game's own
words and pictures read from the installed game.

What it takes from the tracker is facts: what each thing is, which act it
belongs to, the room it is in, and how the save records it. Names and
descriptions are the game's, by language key, so the driver shows them in the
reader's language; the tracker's English stays only where the game has no
words (rooms, walls, levers), as a note.

    uv venv -p 3.12 .venv && uv pip install -p .venv/bin/python UnityPy pycryptodome
    .venv/bin/python tools/tracker.py path/to/silksong-tracker "path/to/Hollow Knight Silksong" .
"""
import base64, glob, html, json, os, re, sys

import UnityPy
import UnityPy.config
from Crypto.Cipher import AES

UnityPy.config.FALLBACK_UNITY_VERSION = "6000.0.50f1"
KEY = b"UKu52ePUBwetZ9wNX88o54dnfKRu0T1l"

# The tracker's categories this driver adds, by file and label: where they go
# (section id, group), and whether they are needed for nothing (optional).
# What the 100 % list (data/checks.json) and the driver's own scene data
# already track (mask shards, tools, fleas, rosary caches, fossils…) is left out.
TAKE = {
    ("bosses", "Bosses"): ("bosses", "bosses", False),
    ("bosses", "Boss Variants"): ("bossVariants", "bosses", False),
    ("mini-bosses", "Rhinogrund"): ("miniBosses", "bosses", False),
    ("mini-bosses", "Covetous Pilgrim"): ("miniBosses", "bosses", False),
    ("mini-bosses", "Shardillard"): ("miniBosses", "bosses", False),
    ("mini-bosses", "Void Masses"): ("voidMasses", "bosses", False),
    ("wishes", "Main Wishes"): ("wishesMain", "wishes", False),
    ("wishes", "Wayfarer Wishes"): ("wishesWayfarer", "wishes", False),
    ("wishes", "Gather Wishes"): ("wishesGather", "wishes", False),
    ("wishes", "Hunt Wishes"): ("wishesHunt", "wishes", False),
    ("wishes", "Grand Hunt Wishes"): ("wishesGrandHunt", "wishes", False),
    ("wishes", "Donate Wishes"): ("wishesDonate", "wishes", False),
    ("wishes", "Delivery Wishes"): ("wishesDelivery", "wishes", False),
    ("wishes", "Unique Wishes"): ("wishesUnique", "wishes", False),
    ("completion", "Relics"): ("relics", "collection", False),
    ("completion", "Cylinder"): ("cylinders", "collection", False),
    ("completion", "Mementos"): ("mementos", "collection", False),
    ("completion", "Materium"): ("materium", "collection", False),
    ("completion", "Mossberries"): ("mossberries", "collection", False),
    ("completion", "Silkeater"): ("silkeaters", "collection", False),
    ("completion", "Hornet Statuette"): ("trinkets", "collection", False),
    ("completion", "Misc Collectables"): ("trinkets", "collection", False),
    ("essentials", "Pale Oils"): ("trinkets", "collection", False),
    ("essentials", "Cloaks"): ("trinkets", "collection", False),
    ("completion", "Maps"): ("maps", "exploration", False),
    ("completion", "Quills"): ("maps", "exploration", False),
    ("completion", "Map Pins"): ("mapPins", "exploration", False),
    ("completion", "Bellway Stations"): ("bellways", "exploration", False),
    ("completion", "Ventrica Stations"): ("ventricas", "exploration", False),
    ("completion", "Benches"): ("benches", "exploration", False),
    ("completion", "Arenas"): ("arenas", "exploration", False),
    ("completion", "Chests"): ("chests", "world", False),
    ("completion", "Silk Grub Cocoons"): ("cocoons", "world", False),
    ("completion", "Breakable Walls"): ("walls", "world", True),
    ("completion", "Coral Walls"): ("coralWalls", "world", True),
    ("completion", "Levers"): ("levers", "world", True),
}

# Titles of the sections, in the driver's languages.
TITLES = {
    "bosses": ("Boss", "Bosses"),
    "bossVariants": ("Boss : variantes", "Boss variants"),
    "miniBosses": ("Mini-boss", "Mini-bosses"),
    "voidMasses": ("Masses du Vide", "Void Masses"),
    "wishesMain": ("Vœux principaux", "Main wishes"),
    "wishesWayfarer": ("Vœux du voyageur", "Wayfarer wishes"),
    "wishesGather": ("Vœux de collecte", "Gather wishes"),
    "wishesHunt": ("Vœux de chasse", "Hunt wishes"),
    "wishesGrandHunt": ("Grandes chasses", "Grand hunts"),
    "wishesDonate": ("Vœux de don", "Donate wishes"),
    "wishesDelivery": ("Livraisons", "Deliveries"),
    "wishesUnique": ("Vœux uniques", "Unique wishes"),
    "relics": ("Reliques", "Relics"),
    "cylinders": ("Cylindres de psaume", "Psalm cylinders"),
    "mementos": ("Souvenirs", "Mementos"),
    "materium": ("Matérium", "Materium"),
    "mossberries": ("Baies de mousse", "Mossberries"),
    "silkeaters": ("Mangesoies", "Silkeaters"),
    "trinkets": ("Objets divers", "Other items"),
    "maps": ("Cartes et plumes", "Maps and quills"),
    "mapPins": ("Épingles de carte", "Map pins"),
    "bellways": ("Clochevoies", "Bellways"),
    "ventricas": ("Ventrica", "Ventrica"),
    "benches": ("Bancs", "Benches"),
    "arenas": ("Arènes", "Arenas"),
    "chests": ("Coffres", "Chests"),
    "cocoons": ("Cocons de larves de soie", "Silk grub cocoons"),
    "walls": ("Murs cassables", "Breakable walls"),
    "coralWalls": ("Murs de corail", "Coral walls"),
    "levers": ("Leviers", "Levers"),
}

# Things the game names that the tracker words otherwise, by the tracker's
# label: the text key of the game's own name.
NAMES = {
    "Garmond and Zaza": "Journal/NAME_GARMOND_ZAZA",
    "Bench Pin": None,
}


# The game's sprite for things whose data names none, by section, or by the
# first words of the tracker's label.
SPRITES = {
    "Choral Commandment": "Hornet_icon_0000_R_seal_chit",
    "Bone Scroll": "Hornet_icon_0002_R_bone_record",
    "Rune Harp": "Hornet_icon_0002_R_weaver_record",
    "Arcane Egg": "Hornet_icon_0004_R_ancient_egg",
    "Psalm Cylinder": "Hornet_icon_0000_R_psalm_cylinder",
    "Quill (White)": "I_quill",
    "Quill (Red)": "I_quill_red",
    "Quill (Purple)": "I_quill_purple",
    "cylinders": "Hornet_icon_0000_R_psalm_cylinder",
    "mossberries": "I_moss_berry",
    "maps": "I_quill_and_map",
    "bellways": "pin_stag_station",
    "ventricas": "pin_tube_station",
    "benches": "pin_bench",
}


def texts(game):
    """The game's language sheets, EN and FR, by `Sheet/KEY`."""
    env = UnityPy.load(f"{game}/Hollow Knight Silksong_Data/resources.assets")
    out = {"EN": {}, "FR": {}}
    for obj in env.objects:
        if obj.type.name != "TextAsset":
            continue
        d = obj.read()
        m = re.match(r"^(EN|FR)_(.+)$", d.m_Name)
        if not m:
            continue
        raw = d.m_Script
        if isinstance(raw, str):
            raw = raw.encode("utf-8", "surrogateescape")
        try:
            plain = AES.new(KEY, AES.MODE_ECB).decrypt(base64.b64decode(raw.strip()))
            plain = plain[: -plain[-1]].decode("utf8", "replace")
        except Exception:
            continue
        for k, v in re.findall(r'<entry name="([^"]+)">(.*?)</entry>', plain, re.S):
            out[m.group(1)][f"{m.group(2)}/{k}"] = html.unescape(v)
    return out


def data_assets(game):
    """Every named data asset: its language keys and its sprites, by name."""
    aa = glob.glob(f"{game}/Hollow Knight Silksong_Data/StreamingAssets/aa/Standalone*")[0]
    files = glob.glob(f"{aa}/dataassets_assets_assets/dataassets/**/*.bundle", recursive=True)
    files += glob.glob(f"{aa}/atlases_assets_assets/sprites/_atlases/*.bundle")
    env = UnityPy.load(*files)

    def deref(o, v):
        try:
            p = UnityPy.classes.PPtr(m_FileID=v["m_FileID"], m_PathID=v["m_PathID"])
            p.assetsfile = o.assets_file
            return p.deref()
        except Exception:
            return None

    def walk(o, t, rec, depth, prefix=""):
        for k, v in t.items():
            if k in ("m_Script", "m_GameObject") or not isinstance(v, dict):
                continue
            if set(v) == {"Sheet", "Key"}:
                if v["Key"]:
                    rec["texts"].setdefault(prefix + k, f"{v['Sheet']}/{v['Key']}")
            elif "m_PathID" in v:
                if not v["m_PathID"]:
                    continue
                r = deref(o, v)
                if r is None:
                    continue
                try:
                    if r.type.name == "Sprite":
                        rec["sprites"].setdefault(prefix + k, r.read().m_Name)
                    elif r.type.name == "MonoBehaviour" and depth > 0:
                        walk(r, r.read_typetree(), rec, depth - 1, prefix + k + ".")
                except Exception:
                    pass
            elif depth > 0:
                walk(o, v, rec, depth, prefix + k + ".")

    out = {}
    for o in env.objects:
        if o.type.name != "MonoBehaviour":
            continue
        try:
            t = o.read_typetree()
        except Exception:
            continue
        name = t.get("m_Name")
        if not name:
            continue
        rec = {"texts": {}, "sprites": {}}
        walk(o, t, rec, 2)
        if rec["texts"] or rec["sprites"]:
            # The richest record of a name wins (a quest and its proxy).
            old = out.get(name)
            if not old or len(rec["texts"]) + len(rec["sprites"]) > len(old["texts"]) + len(old["sprites"]):
                out[name] = rec
    return out


def norm(s):
    return re.sub(r"\s+", " ", s.replace("’", "'").replace("<br>", " ")).strip().lower()


def check(item):
    """How the save records one of the tracker's items, as the driver reads it."""
    t = item["type"]
    flag = item.get("flag")
    scene = item.get("scene")
    if t in ("flag", "boss"):
        return {"kind": "flag", "keys": [flag]}
    if t == "key":
        return {"kind": "flag", "keys": list(item.get("flags") or [flag])}
    if t == "flagInt":
        return {"kind": "intAtLeast", "key": flag, "value": 1}
    if t == "level":
        return {"kind": "intAtLeast", "key": flag, "value": item["required"]}
    if t == "quill":
        return {"kind": "intAtLeast", "key": flag, "value": int(item["id"].rsplit("_", 1)[1])}
    if t == "sceneBool":
        if flag.startswith("Shell Fossil Mimic"):
            return {"kind": "sceneInt", "scene": scene, "id": flag, "min": item["required"], "max": item["required"]}
        return {"kind": "sceneFlag", "scene": scene, "id": flag}
    if t == "sceneInt":
        c = {"kind": "sceneInt", "scene": scene, "id": flag}
        if "required" in item:
            c["min"] = item["required"]
        if "maximum" in item:
            c["max"] = item["maximum"]
        return c
    if t == "geoRock":
        return {"kind": "geoRock", "scene": scene, "id": flag}
    if t == "sceneVisited":
        return {"kind": "scene", "scene": scene}
    if t == "tool":
        return {"kind": "tool", "names": [flag]}
    if t == "collectable":
        return {"kind": "collectable", "name": flag}
    if t == "quest":
        return {"kind": "quest", "name": flag}
    if t == "journal":
        return {"kind": "journal", "name": flag, "required": item["required"]}
    if t == "relic":
        return {"kind": "relic", "name": flag}
    if t == "materium":
        return {"kind": "materium", "name": flag}
    if t == "device":
        return {"kind": "device", "scene": scene, "id": flag, "related": item["relatedFlag"]}
    if t == "anyOf":
        return {"kind": "any", "checks": [check({**item, **c, "id": item["id"]}) for c in item["anyOf"]]}
    raise ValueError(f"unknown type {t} ({item['id']})")


def main(tracker, game, out_dir):
    words = texts(game)
    assets = data_assets(game)
    by_text = {}
    for k, v in words["EN"].items():
        by_text.setdefault(norm(v), k)
    # Journal records: a boss of the tracker is often a journal entry.
    journal = {n: r for n, r in assets.items() if any(k.startswith("Journal/NAME_") for k in r["texts"].values())}

    def look(item):
        """The game's key for its name and description, and its sprite."""
        flag = item.get("flag")
        label = re.sub(r"\s*#\d+$", "", item["label"])
        rec = assets.get(flag) if isinstance(flag, str) else None
        name = desc = sprite = loc = None
        if rec:
            loc = rec["texts"].get("location")
            name = rec["texts"].get("displayName") or rec["texts"].get("giveNameOverride")
            desc = rec["texts"].get("description") or rec["texts"].get("inventoryDescription") or rec["texts"].get("wallDescription")
            sprite = rec["sprites"].get("icon") or rec["sprites"].get("typeIcon") or next(iter(rec["sprites"].values()), None)
        if item["type"] == "journal" and flag in journal:
            r = journal[flag]
            name = name or next((k for k in r["texts"].values() if "/NAME_" in k), None)
        if label in NAMES:
            name = NAMES[label] or name
        if not name and norm(label) in by_text:
            name = by_text[norm(label)]
        # A Bellway or a Ventrica: named by the place the game's travel menu gives.
        if not name and item.get("link", "").endswith("Fast_Travel_(Silksong)"):
            place = norm(re.sub(r"\s+(Station|Tube)$", "", label)).replace("putrefied", "putrified")
            kind = "TUBE_NAME_" if label.endswith("Tube") else "STATION_NAME_"
            name = next((k for k, v in words["EN"].items() if k.startswith(f"Fast Travel/{kind}") and norm(v) == place), None)
        if name and name not in words["EN"]:
            name = None
        if desc and desc not in words["EN"]:
            desc = None
        # A name with a matching description in the same sheet.
        if name and not desc:
            for guess in (name.replace("_NAME", "_DESC"), name.replace("NAME_", "DESC_"), name.replace("_TITLE", "_DESC_WALL")):
                if guess != name and guess in words["EN"]:
                    desc = guess
                    break
        if loc and loc not in words["EN"]:
            loc = None
        return name, desc, sprite, loc

    sections = {}
    order = []
    for (file, label), (sid, group, optional) in TAKE.items():
        data = json.load(open(f"{tracker}/src/data/{file}.json"))
        cat = next(c for c in data["categories"] if c["label"] == label)
        if sid not in sections:
            fr, en = TITLES[sid]
            sections[sid] = {"id": sid, "title": {"fr": fr, "en": en}, "group": group, "optional": optional, "items": []}
            order.append(sid)
        for it in cat["items"]:
            name, desc, sprite, loc = look(it)
            entry = {
                "id": it["id"],
                "label": it["label"],
                "act": it["act"],
                "check": check(it),
            }
            # A mini-boss's kills are numbered under its own name.
            if sid == "miniBosses" or sid == "voidMasses":
                entry["label"] = f"{label} {it['label'].replace('Kill #', '#')}"
                boss = by_text.get(norm(label))
                if boss:
                    entry["text"] = boss
                    entry["number"] = int(it["label"].rsplit("#", 1)[1])
            elif name:
                entry["text"] = name
            if desc:
                entry["desc"] = desc
            if loc:
                entry["loc"] = loc
            # A relic: the game names its kind, the tracker numbers it.
            if sid in ("relics", "cylinders"):
                base = re.sub(r"\s*(\d+|- .*)$", "", it["label"])
                if norm(base) in by_text:
                    entry["text"] = by_text[norm(base)]
                    tail = it["label"][len(base):].strip(" -")
                    if tail.isdigit():
                        entry["number"] = int(tail)
                    elif tail:
                        entry["suffix"] = tail
                sprite = sprite or SPRITES.get(base)
            sprite = sprite or SPRITES.get(it["label"]) or SPRITES.get(sid)
            if sprite:
                entry["sprite"] = sprite
            if it.get("description") and it["description"].strip(" .") and not desc:
                entry["note"] = it["description"].strip()
            elif it.get("description") and sid not in ("wishesMain", "wishesWayfarer", "wishesGather", "wishesHunt", "wishesGrandHunt", "wishesDonate", "wishesDelivery", "wishesUnique"):
                # Where to find it, which the game's description does not say.
                entry["note"] = it["description"].strip()
            if it.get("scene"):
                entry["scene"] = it["scene"]
            if it.get("mapViewer"):
                entry["at"] = [round(it["mapViewer"]["x"], 4), round(it["mapViewer"]["y"], 4)]
            if it.get("link") and "Hollow_Knight_Wiki" not in it["link"]:
                entry["wiki"] = it["link"]
            if it.get("missable"):
                entry["missable"] = True
            if it.get("mode"):
                entry["mode"] = it["mode"]
            sections[sid]["items"].append(entry)

    # The rooms, area by area, with their secret passages.
    rooms = []
    for cat in json.load(open(f"{tracker}/src/data/scenes.json"))["categories"]:
        rooms.append({
            "area": cat["label"],
            "rooms": [{"scene": it["scene"], **({"secrets": it["secrets"]} if it.get("secrets") else {})} for it in cat["items"]],
        })

    # The act of each entry of the 100 % list, by what the save checks.
    acts = {}
    places = {}
    checks = json.load(open(f"{out_dir}/data/checks.json"))
    known = []
    for file in ("main", "essentials"):
        for cat in json.load(open(f"{tracker}/src/data/{file}.json"))["categories"]:
            known.extend(cat["items"])
    for sec in checks["sections"]:
        for it in sec["items"]:
            c = it["check"]
            keys = set(c.get("keys", [])) | set(c.get("names", [])) | {c.get("scene"), c.get("name"), c.get("key"), c.get("id"), it["id"]}
            keys.discard(None)
            hit = next((k for k in known if k.get("flag") in keys and (not k.get("scene") or not c.get("scene") or k["scene"] == c["scene"])), None)
            hit = hit or next((k for k in known if it.get("wiki") and k.get("link") == it["wiki"] and k.get("label", "").split(" #")[0] in it["name"]), None)
            if hit:
                acts[it["id"]] = hit["act"]
                # Where the tracker pins it, on its own framing of the map.
                if hit.get("mapViewer"):
                    places[it["id"]] = [hit["mapViewer"]["x"], hit["mapViewer"]["y"]]

    out = {
        "source": "th3r3dfox/silksong-tracker (MIT), names and pictures read from the game",
        "sections": [sections[s] for s in order],
        "rooms": rooms,
        "acts": acts,
        "places": places,
    }
    with open(f"{out_dir}/data/tracker.json", "w") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
    total = sum(len(s["items"]) for s in out["sections"])
    named = sum(1 for s in out["sections"] for i in s["items"] if "text" in i)
    print(f"{len(order)} sections, {total} items ({named} named by the game), {sum(len(a['rooms']) for a in rooms)} rooms, acts for {len(acts)} entries of the 100 % list")


if __name__ == "__main__":
    main(*sys.argv[1:4])
