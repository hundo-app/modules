"""Builds data/places.json: where things are in their rooms, read from the
game's scenes, as fractions of the room's size (from the left, from the
bottom), the way the game places its compass on the map.

- Things the save checks by a key (`slyRescued`, `mapGreenpath`…): the
  object of their room whose script names the key.
- Things the save checks by an object (`persistentBoolItems`): that object.
- The Hunter's Journal's creatures: in each room they live in, the first
  enemy whose death effects name their entry.

    python tools/places.py "<Hollow Knight>/hollow_knight_Data" .

Needs UnityPy and TypeTreeGeneratorAPI (the game's scripts give the tile
map's size).
"""
import json, os, re, struct, sys

import UnityPy
import UnityPy.config
from UnityPy.helpers.TypeTreeGenerator import TypeTreeGenerator

DATA, OUT = sys.argv[1], sys.argv[2]

# The room each key is set in, among those whose scripts name it: chosen by
# what the reference says of the place where several rooms name it.
KEYS = {
    "abyssGateOpened": "Abyss_06_Core", "bankerAccountPurchased": "Fungus3_35", "bankerSpaMet": "Ruins_Bathhouse",
    "bathHouseOpened": "Ruins2_04", "blueVineDoor": "Abyss_06_Core", "brettaRescued": "Fungus2_23",
    "deepnestBridgeCollapsed": "Deepnest_01", "dreamNailUpgraded": "RestingGrounds_07", "dreamReward5": "RestingGrounds_07",
    "dreamReward7": "RestingGrounds_07", "elderbugGaveFlower": "Town", "falseKnightDreamDefeated": "Crossroads_10",
    "fireballLevel2": ("Ruins1_31b", "fireballLevel"), "fountainGeo": "Abyss_04", "gaveSlykey": "Room_shop",
    "givenEmilitiaFlower": "Ruins_House_03", "givenOroFlower": "Room_nailmaster_03", "givenWhiteLadyFlower": "Room_Queen",
    "gladeDoorOpened": "RestingGrounds_07", "gotCharm_10": "Waterways_05", "gotCharm_20": "Crossroads_ShamanTemple",
    "gotCharm_26": "Room_Sly_Storeroom", "gotCharm_30": "RestingGrounds_07", "gotCharm_36": "White_Palace_09",
    "gotCharm_39": "Deepnest_45_v02", "gotCharm_40": "Grimm_Main_Tent", "gotGrimmNotch": "Grimm_Main_Tent",
    "greyPrinceDefeated": "Room_Bretta_Basement", "hasCyclone": "Room_nailmaster", "hasDashSlash": "Room_nailmaster_02",
    "hasUpwardSlash": "Room_nailmaster_03", "hasDreamGate": "RestingGrounds_07", "hasPinBlackEgg": "Ruins1_27",
    "hasPinGrub": "Ruins2_11", "hasPinGuardian": "RestingGrounds_04", "infectedKnightDreamDefeated": "Abyss_19",
    "jijiDoorUnlocked": "Town", "killedGrimm": "Grimm_Main_Tent", "grimmRitual": ("Grimm_Main_Tent", "killedGrimm"),
    "nightmareKing": ("Grimm_Main_Tent", "killedGrimm"), "killedHollowKnight": "Room_Final_Boss_Core",
    "killedFinalBoss": ("Room_Final_Boss_Core", "killedHollowKnight"), "mageLordDreamDefeated": "Ruins1_24_boss_defeated",
    "mapAbyss": "Abyss_04", "mapCity": "Ruins1_31", "mapCliffs": "Cliffs_01", "mapCrossroads": "Crossroads_33",
    "mapDeepnest": "Fungus2_25", "mapFogCanyon": "Fungus3_25", "mapFungalWastes": "Fungus2_18", "mapGreenpath": "Fungus1_06",
    "mapMines": "Mines_30", "mapOutskirts": "Deepnest_East_03", "mapRoyalGardens": "Fungus1_24", "mapWaterways": "Waterways_09",
    "maskmakerUnmasked1": "Room_Mask_Maker", "nightmareLanternLit": "Cliffs_06", "notchFogCanyon": "Fungus3_28",
    "notchShroomOgres": "Fungus2_05", "openedCityGate": "Fungus2_21", "openedLoveDoor": "Ruins2_11_b",
    "openedMageDoor_v2": "Ruins1_31", "openedWaterwaysManhole": "Ruins1_05b", "paidLegEater": "Fungus2_26",
    "quirrelEpilogueCompleted": "Crossroads_50", "slyRescued": "Room_ruinhouse", "spaBugsEncountered": "Crossroads_30",
    "stagEggInspected": "Cliffs_03", "vesselFragStagNest": "Cliffs_03", "watcherChandelier": "Ruins2_03",
    "waterwaysAcidDrained": "Waterways_05", "waterwaysGate": "Waterways_09", "whitePalaceSecretRoomVisited": "White_Palace_08",
    "xunFlowerGiven": "Room_Mansion", "xunRewardGiven": "Room_Mansion", "unlockedCompletionRate": "Room_Final_Boss_Atrium",
    # Mr Mushroom's seven stops, in order.
    "mrMushroomState1": ("Fungus2_18", "mrMushroomState"), "mrMushroomState2": ("Deepnest_East_01", "mrMushroomState"),
    "mrMushroomState3": ("Deepnest_40", "mrMushroomState"), "mrMushroomState4": ("Room_nailmaster", "mrMushroomState"),
    "mrMushroomState5": ("Abyss_21", "mrMushroomState"), "mrMushroomState6": ("Fungus3_44", "mrMushroomState"),
    "mrMushroomState7": ("Tutorial_01", "mrMushroomState"),
}

UnityPy.config.FALLBACK_UNITY_VERSION = "6000.0.61f1"
gm = UnityPy.load(f"{DATA}/globalgamemanagers")
NAMES = [os.path.basename(s)[:-6] for s in next(o.read() for o in gm.objects if o.type.name == "BuildSettings").scenes]
GEN = None


class Scene:
    def __init__(self, name):
        global GEN
        self.env = UnityPy.load(f"{DATA}/level{NAMES.index(name)}")
        self.file = self.env.objects[0].assets_file
        if GEN is None:
            GEN = TypeTreeGenerator(str(self.file.unity_version))
            GEN.load_local_dll_folder(f"{DATA}/Managed")
        self.env.typetree_generator = GEN
        self.objects = {o.path_id: o for o in self.env.objects}
        self.size = None
        # The tile map says the room's size.
        for o in self.env.objects:
            if o.type.name != "GameObject":
                continue
            go = o.read()
            if go.m_Name != "TileMap":
                continue
            for c in go.m_Component:
                mb = self.objects.get(c.component.m_PathID)
                if mb is None or mb.type.name != "MonoBehaviour":
                    continue
                try:
                    t = mb.read_typetree()
                except Exception:
                    continue
                if t.get("width") and "partitionSizeX" in t:
                    self.size = (t["width"], t["height"])
            if self.size:
                break

    def position(self, go_id):
        """A game object's place in the room, by walking up its parents."""
        go = self.objects[go_id].read()
        tr = next(c.component for c in go.m_Component if self.objects[c.component.m_PathID].type.name in ("Transform", "RectTransform"))
        chain = []
        t = self.objects[tr.m_PathID].read()
        while True:
            chain.append(t)
            if not t.m_Father.m_PathID:
                break
            t = self.objects[t.m_Father.m_PathID].read()
        x = y = 0.0
        sx = sy = 1.0
        for t in reversed(chain):
            x += t.m_LocalPosition.x * sx
            y += t.m_LocalPosition.y * sy
            sx *= t.m_LocalScale.x
            sy *= t.m_LocalScale.y
        return x, y

    def fraction(self, go_id):
        if not self.size:
            return None
        x, y = self.position(go_id)
        w, h = self.size
        if not (0 <= x <= w and 0 <= y <= h):
            return None
        return [round(x / w, 3), round(y / h, 3)]

    def named(self, name):
        """The first game object of that name."""
        for o in self.env.objects:
            if o.type.name == "GameObject" and o.read().m_Name == name:
                yield o.path_id

    def naming(self, text):
        """The game objects whose scripts name this string."""
        pat = struct.pack("<i", len(text)) + text.encode()
        seen = set()
        for o in self.env.objects:
            if o.type.name != "MonoBehaviour":
                continue
            raw = o.get_raw_data()
            if pat in raw:
                file_id, path_id = struct.unpack("<iq", raw[:12])
                if file_id == 0 and path_id not in seen:
                    seen.add(path_id)
                    yield path_id


CACHE = {}


def scene(name):
    if name not in CACHE:
        CACHE.clear()
        CACHE[name] = Scene(name)
    return CACHE[name]


def first(sc, ids):
    for go in ids:
        f = sc.fraction(go)
        if f:
            return f
    return None


extras = json.load(open(f"{OUT}/data/extras.json"))
things = {}
jobs = []  # (scene, id, how, what)
for key, where in KEYS.items():
    room, text = where if isinstance(where, tuple) else (where, key)
    jobs.append((room, key, "naming", text))
for sec in extras["sections"]:
    for it in sec["items"]:
        c = it["check"]
        if c["kind"] == "world":
            jobs.append((c["scene"], it["id"], "named", c["id"]))
spawns_rs = open(f"{OUT}/src/spawns.rs").read()
for entry, room in re.findall(r'\("(\w+)", "(\w+)", \d+, \w+\)', spawns_rs):
    jobs.append((room, f"journal:{entry}", "naming", entry))

jobs.sort()
spawns = {}
for room, id, how, what in jobs:
    if room not in NAMES:
        continue
    try:
        sc = scene(room)
        at = first(sc, sc.named(what) if how == "named" else sc.naming(what))
    except Exception as e:
        print("!", room, id, e, file=sys.stderr)
        at = None
    if not at:
        print("-", room, id, file=sys.stderr)
        # Its room is known even when its spot in it is not.
        if not id.startswith("journal:"):
            things[id] = {"scene": room, "at": None}
        continue
    if id.startswith("journal:"):
        spawns.setdefault(id[8:], {})[room] = at
    else:
        things[id] = {"scene": room, "at": at}

json.dump({"source": "the game's scenes", "things": things, "spawns": spawns}, open(f"{OUT}/data/places.json", "w"), indent=0, sort_keys=True)
print(f"{len(things)} things, {sum(len(v) for v in spawns.values())} creatures in their rooms", file=sys.stderr)
