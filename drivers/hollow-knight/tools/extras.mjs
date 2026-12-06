// Builds data/extras.json from the database of ReznoRMichael/hollow-knight-completion-check
// (GPL-3.0, https://github.com/ReznoRMichael/hollow-knight-completion-check): what
// each thing is, where it is, and how the save records it, for what this
// driver did not track yet: shards, vessel fragments and notches place by
// place, stag stations, maps, world interactions, secret rooms, Cornifer's
// notes, secondary bosses, the pantheons' feats and the Hall of Gods.
//
//   node tools/extras.mjs path/to/hollow-knight-completion-check > data/extras.json
import { copyFileSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const repo = resolve(process.argv[2]);
const tmp = join(mkdtempSync(join(tmpdir(), "hundo-")), "db.mjs");
copyFileSync(join(repo, "src/js/hk-database.js"), tmp);
const HK = (await import(pathToFileURL(tmp))).default;

// The database's sections taken, where they go, and how their items are named.
const TAKE = [
  ["maskShards", "maskShards", "pct", "masks"],
  ["vesselFragments", "vesselFragments", "pct", "vessels"],
  ["charmNotches", "charmNotches", "pct", "notches"],
  ["essentialsBosses", "minorBosses", "bosses", null],
  ["achievementsBosses", "dreamBosses", "bosses", null],
  ["essentialsStagStations", "stags", "exploration", "stag"],
  ["achievementsMaps", "maps", "exploration", "map"],
  ["items", "tools", "exploration", null],
  ["corniferNotes", "corniferNotes", "exploration", "note"],
  ["secretRooms", "secretRooms", "exploration", null],
  ["essentialsWorldInteractions", "interactions", "interactions", null],
  ["achievementsWorldInteractions", "interactions", "interactions", null],
  ["worldInteractions", "interactions", "interactions", null],
];

// What the driver already lists under the same save key: left out here.
const ALREADY = new Set([
  "killedHiveKnight", "hasGodfinder", "killedGrimm", "hasLantern", "greyPrinceDefeated", "whiteDefenderDefeated",
  "killedHollowKnight", "killedFinalBoss", "hasDreamNail", "dreamNailUpgraded", "mothDeparted",
]);

// Counters of the whole, and states the reference reads by hand: left out.
const SKIP = new Set(["stagStationsOpened", "areaMaps", "killsBindingSeal", "zoteStatus", "nailsmithStatus", "millibelleLeft", "millibelleCheckedStand", "millibelleReclaimedAllGeo", "pantheonHallownest"]);

function check(key, e) {
  if (e.sceneName && e.id) return { kind: "world", scene: e.sceneName, id: e.id };
  // Mr Mushroom's journey: each stage reached.
  if (key.startsWith("mrMushroomState")) return { kind: "intAtLeast", key: "mrMushroomState", value: e.state };
  if (e.max !== undefined) return { kind: "count", key, max: e.max };
  return { kind: "flag", key };
}

const sections = [];
for (const [from, id, group, naming] of TAKE) {
  const src = HK.sections[from];
  let sec = sections.find((s) => s.id === id);
  if (!sec) sections.push((sec = { id, group, items: [] }));
  for (const [key, e] of Object.entries(src.entries)) {
    if (ALREADY.has(key) || SKIP.has(key) || sec.items.some((i) => i.id === key)) continue;
    const item = { id: key, name: (e.nameDefault ?? e.name).replace(/^P\d /, ""), where: e.spoilerDefault ?? e.spoiler, check: check(key, e) };
    if (naming) item.naming = naming;
    // "Map: Greenpath", "Note #2: Greenpath", "Stag Station: Dirtmouth": the area.
    const area = item.name.match(/^(?:Map|Stag Station|Note #\d+): (.+)$/);
    if (area) item.area = area[1];
    if (e.wiki) item.wiki = e.wiki;
    sec.items.push(item);
  }
}

// The pantheons: each feat of each, by the save's door state.
const pantheons = [];
for (const [n, from] of ["pantheonOfTheMaster", "pantheonOfTheArtist", "pantheonOfTheSage", "pantheonOfTheKnight", "pantheonOfHallownest"].entries()) {
  const s = HK.sections[from];
  pantheons.push({ tier: n + 1, key: s.property, name: s.h2.replace(/^P\d – /, ""), feats: Object.keys(s.entries) });
}

// The Hall of Gods: each statue, its save key and name.
const statues = [];
for (const e of Object.values(HK.sections.hallOfGods.entries)) {
  if (statues.some((s) => s.id === e.id)) continue;
  statues.push({ id: e.id, name: e.name.replace(/: Unlocked$/, ""), wiki: e.wiki });
}

writeFileSync(
  join(resolve("."), "data/extras.json"),
  JSON.stringify({ source: "ReznoRMichael/hollow-knight-completion-check (GPL-3.0)", sections, pantheons, statues }, null, 1) + "\n",
);
console.error(`${sections.length} sections, ${sections.reduce((n, s) => n + s.items.length, 0)} items, ${pantheons.length} pantheons, ${statues.length} statues`);
