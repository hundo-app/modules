"""Builds data/places.json: where the Hunter's Journal's creatures stand in
the rooms they live in, read from the game's scenes, as fractions of the
room's size (from the left, from the bottom), as pickups.rs places things.

In each room of src/spawns.rs, the first enemy whose death effects point to
the entry's journal record.

    python tools/places.py "<Hollow Knight Silksong>" .

Needs UnityPy.
"""
import glob, json, re, struct, sys

import UnityPy
import UnityPy.config

UnityPy.config.FALLBACK_UNITY_VERSION = "6000.0.50f1"
GAME, OUT = sys.argv[1], sys.argv[2]
AA = glob.glob(f"{GAME}/Hollow Knight Silksong_Data/StreamingAssets/aa/Standalone*")[0]
SCRIPTS = glob.glob(f"{AA}/*monoscripts.bundle")

# The journal records, by path id: their names are the entries' keys.
records = {}
data = UnityPy.load(*glob.glob(f"{AA}/dataassets_assets_assets/dataassets/**/*.bundle", recursive=True), *SCRIPTS)
for o in data.objects:
    if o.type.name != "MonoBehaviour":
        continue
    try:
        t = o.read_typetree()
    except Exception:
        continue
    if "killsRequired" in t and t.get("m_Name"):
        records[o.path_id] = t["m_Name"]
print(f"{len(records)} journal records", file=sys.stderr)

spawns_rs = open(f"{OUT}/src/spawns.rs").read()
wanted = {}
for entry, scene in re.findall(r'Spawn \{ entry: "([^"]+)", scene: "([^"]+)"', spawns_rs):
    wanted.setdefault(scene, set()).add(entry)

spawns = {}
for scene, entries in sorted(wanted.items()):
    path = f"{AA}/scenes_scenes_scenes/{scene.lower()}.bundle"
    try:
        env = UnityPy.load(path, *SCRIPTS)
    except Exception as e:
        print("!", scene, e, file=sys.stderr)
        continue
    objects = {o.path_id: o for o in env.objects}
    size = None
    found = {}
    for o in env.objects:
        if o.type.name != "MonoBehaviour":
            continue
        try:
            t = o.read_typetree()
        except Exception:
            continue
        if "partitionSizeX" in t and t.get("width"):
            size = (t["width"], t["height"])
        rec = t.get("journalRecord") or t.get("maggotJournalRecord")
        name = records.get(rec["m_PathID"]) if isinstance(rec, dict) else None
        if name in entries and name not in found:
            found[name] = t["m_GameObject"]["m_PathID"]
    if not size:
        print("- size", scene, file=sys.stderr)
        continue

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

    for name, go in found.items():
        x, y = position(go)
        w, h = size
        if 0 <= x <= w and 0 <= y <= h:
            spawns.setdefault(name, {})[scene] = [round(x / w, 3), round(y / h, 3)]
    for name in entries - set(found):
        print("-", scene, name, file=sys.stderr)

json.dump({"source": "the game's scenes", "spawns": spawns}, open(f"{OUT}/data/places.json", "w"), indent=0, sort_keys=True)
print(f"{sum(len(v) for v in spawns.values())} creatures in their rooms", file=sys.stderr)
