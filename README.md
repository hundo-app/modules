# Hundo — game modules

[Hundo](https://github.com/hundo-app/releases/releases/latest) tells you what is left to do
in your games, read from your own save files. It learns each game through a
**game module**: a small WebAssembly program that reads a save and reports
what is done. This repository holds everything to write one, free and open:

- `wit/driver.wit` — the contract between Hundo and a module;
- `drivers/sdk` — the Rust SDK (`hundo-sdk`) that implements it;
- `drivers/<game>` — the official modules, as real examples: Clair Obscur:
  Expedition 33, Hades, Hollow Knight, Hollow Knight: Silksong, Nine Sols,
  Schedule I;
- `catalog/catalog.json` — the modules Hundo offers to install and update.

A module never touches the disk or the network: Hundo gives it the save's
files and runs it in a sandbox.

## The official modules

| Module | Version | What it reads | Map | Achievement guides | Status |
|---|---|---|:---:|:---:|---|
| [`hollow-knight`](drivers/hollow-knight) | 0.1.0 | Official 112 %, charms, equipment, spells, bosses, warrior dreams, Grimm, pantheons, Hunter's Journal | ✓ | 48 | ✅ Checked on real saves (game 1.5.12620) |
| [`silksong`](drivers/silksong) | 0.1.0 | 100 % completion, fleas, mementos, keys, Hunter's Journal | ✓ | 31 | ✅ Exact to the percent on two real saves (game 1.0.30000) |
| [`hades`](drivers/hades) | 0.1.0 | Infernal arms and Aspects, keepsakes, realms, Fated List, relationships, resources | ✓ | 43 | ✅ Checked on a real save (game 38290) |
| [`nine-sols`](drivers/nine-sols) | 0.1.0 | Seals, key items, root nodes, map chips, jades, skills, arrows, tools, collectibles, the database | ✓ | 22 | ✅ Checked on a real save |
| [`schedule-one`](drivers/schedule-one) | 0.1.0 | Rank, quests, regions, products, properties, businesses, customers | | 9 | ✅ Checked on a real save (game 0.4.7f12) |
| [`expedition-33`](drivers/expedition-33) | 0.1.0 | Weapons, pictos, outfits and haircuts, expedition journals | | 32 | 🟡 Not yet checked on a real save |

## Write a module

```sh
rustup target add wasm32-wasip2
hundo module new my-game --name "My Game"   # a project ready to build
cd my-game && cargo build --release
hundo module check . --save <a save file>   # try it on a real save
hundo module pack . -o my-game.hundo        # a package to share
```

The `hundo` command ships inside every installer of
[Hundo](https://github.com/hundo-app/releases/releases/latest); the
[guide](docs/AUTHORING.md#0-get-the-hundo-command) says how to reach it from
a terminal on each system. See
[docs/AUTHORING.md](docs/AUTHORING.md) for the manifest (`driver.toml`), the
report a module returns, options, the default page layout, and the rules of
the catalog.

To use the SDK from your own repository:

```toml
[dependencies]
hundo-sdk = { git = "https://github.com/hundo-app/modules" }
```

## Get a module into Hundo

Open a pull request that adds it to `catalog/catalog.json` (see the guide):
its id, version, where its signed package is, and your public key. Hundo
then offers it to every reader, and updates it when you publish a new
version — without reinstalling the app.

## License

The contract, the SDK and the modules are licensed under either of
[Apache License 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your
option — except where a module's `driver.toml` says otherwise: Hollow Knight
and Hollow Knight: Silksong are GPL-3.0-or-later, because their completion
lists come from GPL projects
([hollow-knight-completion-check](https://github.com/ReznoRMichael/hollow-knight-completion-check)
for Hollow Knight). Silksong's map places and categories also draw on the
MIT-licensed [silksong-tracker](https://github.com/th3r3dfox/silksong-tracker). Contributions are accepted under the license of what they change.
