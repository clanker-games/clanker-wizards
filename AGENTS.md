# Clanker Wizards

A game on Clanker Engine, a 2D engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. It is empty so far: the world clears the canvas.

## The game to make

The owner's brief, 2026-12-02: a top-down co-op roguelike zombie survival game in a medieval setting, with lots of spells and upgrades. Its details are not settled: the first session works them out with the owner, and building starts after. Write what is settled here, in this section, as it is settled.

Settled:

- 2026-12-02, the core loop: a wave holdout. The wizards hold one medieval map against zombies that come in waves, with a breather between waves, which is when upgrades are picked. Not a horde survivor with spells that cast themselves, and not a crawl through rooms.
- 2026-12-03, levels: every wizard levels at the same rate, by the waves the team has held, never by what one wizard did: no kills, damage or pickups counted for a player.
- 2026-12-03, late joiners: a player may join a match that is running. They watch until the wave ends, and in the breather they level their wizard up to where the others are, then play from the next wave. Who may join is `const JOIN_RUNNING: Joining = Joining::Friends` (the engine's A142): a friend of a player still in the match, or one such a player invited. They take the lowest seat no one has played, or with none, the lowest a player left (A144). The seat's input is `Input::AWAY` until the frame they are played from.
- 2026-12-03, a player who leaves: their wizard is gone at once. The waves are sized by the wizards in play, counted at the start of each wave and never changed during one. What happens to one who comes in is decided by the seat, never by who they are, which the game is not told. A seat that was played before plays at once, with the wizard and the picks it had, whoever takes it, and makes the picks it is behind by at the next breather. A seat never played watches until the wave ends, as a late joiner does.
- 2026-12-03, asked of the engine and built by 5b36a28 (the game pins c009995, which has them): a match that one player starts alone, `Start alone` on the front, for friends to join as it runs (A143); a seat a player left open to any newcomer the joining rule allows, while the one who left may come back to any free seat (A144); and a match of three or four that does not split when one link fails (A145). The game sees only a seat's `away` turn false: it is not told whether the one coming in held the seat before, so what it keeps by seat passes to whoever takes it.
- 2026-12-03, aiming: by the mouse. A spell has one of three shapes: fired from the wizard toward the pointer, lobbed to land where the pointer was, or a blast around the wizard that is not aimed.
- 2026-12-03, casting: a wizard has three spell slots, on the left mouse button, the right mouse button and Space. What each casts is the spell the player chose for it, of any shape: no button is tied to a shape. A pick in the breather is a new spell for a slot or an upgrade to a spell in one; with every slot full, a new spell takes the place of the one the player chooses.
- 2026-12-03, the art: shaded pixel art drawn as text sprites on the 320×180 canvas, not PNGs, meshes or vector shapes, because it is the style every light and layer effect of the engine works with. Figures are about 12 to 14 pixels tall, with `shade topleft` and `outline ramp k`, built from parts and poses. Natural ground is `ground` lines, walls autotiles, with `scatter` over them.
- 2026-12-03, the palette: `assets/palette.txt`, every material a ramp from dark to light, its dark end toward blue or purple and its light end warmer: stone, earth and timber, moss, skin, and a robe ramp for each of the four players (crimson, azure, violet, ochre), with ink `k` and bone `w` apart. It uses 28 of the 32 keys; the last 4 are kept for the undead, whose hue is a sickly green that nothing else uses.
- 2026-12-03, light and darkness: the scene can be dark. A frame draws the map, then shadows with `Blend::Darker`, then the figures, then `d.lights_soft(ambient, light_max, light_room)` with torches and braziers that cast shadows from the walls (`.shadows(&map).bands(5).dither()`), a small light on each wizard and one on each spell in flight; the most holds overlapping lights to one full light over the dusk, as Logger does, and the room lets them pass it a little (A158, 2026-12-15). Then a layer of only the bright things, spell cores and particle bursts, closed with `.glow(..)`, so they shine at full color in the dark, then the HUD, unlit. The ambient sets the time: no lights layer by day, then dusk, night and crypt.
- 2026-12-14, the picks, on the plan in `docs/design.md`, "The picks and upgrades", which the owner read and said yes to. A wizard starts with three spells, firebolt, frost orb and arcane nova. A new spell takes the slot the player says, and the ranks of the spell given up that fit the new one stay in the slot; the rest are lost. A pick may also be a boon to the wizard and no spell, such as a heart more, and there are few of them. A fall takes the picks with the level. The breather holds for a wizard who still owes a pick, to thirty seconds at most.
- 2026-12-03, glow colors are not in the palette: fire `#c0301a #ff7a1e #ffc24a #fff2b0`, frost `#2a6cd8 #5cc8ff #bff4ff #ffffff`, arcane `#4a1aa8 #9a3cff #e07bff #ffd6ff`, storm `#3a5cc8 #9ab8ff #fff07a #fffbe0`, each from ember to core. Lights, emitters and spell cores take them in code or tuning.

It is also the engine's test of rollback over a direct link, A128 in the engine's `docs/decisions.md`: a co-op action game of two to four players on the desktop, whose matches go from player to player over iroh, with SpacetimeDB for sign-in, friends and the lobby. The guide's "Rollback matches" says how a game takes it: `const NETCODE: Netcode = Netcode::Rollback` and `play`'s feature `direct`. What A128 and A130 left untried is what this game is to find out, and a problem found there is the engine's to fix, not this game's to work around:

- Two machines on two networks, with a NAT between them, and their clocks' drift.
- A step with many zombies and spells, stepped again up to the rollback window each frame: A128 measured only small toys, at 0.4 ms a frame at most.
- A match of three or four, and one that loses a player.
- A player who joins a match late.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine` and `serde`.

## The project

- The canvas is 320×180. The window scales it ×4, and screenshots ×2 unless `--scale` says otherwise.
- The origin is top-left, +x is right, +y is down. Units are pixels and seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is the game, a `World` that implements the engine's `Game`, whose `NAME` is `wizards` and `TITLE` `Clanker Wizards`, with its `Tuning` and `Event`. Each system is a module beside it: `wizards.rs` the seats and their wizards (walking, aiming, down and stood up, coming and going), `spells.rs` the ten spells and the three slots a seat holds them in (a spell is a shape and a glow, and what is cast carries the numbers it was cast with: bolts, orbs, and the patches of fire, holy ground and the thunderhead's cloud that last), `zombies.rs` the crowd and its five kinds, walker, runner, brute, spitter and bone knight (distance field, push apart, bites, a brute's throw, a spitter's bile, a knight's armor), `waves.rs` the lead-in, waves, breathers, the fall and the dawn, `lich.rs` the crypt's last wave (the lich at its slab, its hexes, the dead it raises, and its fall), `chapters.rs` the run's chapters (the farm, the town, the keep, then the crypt) and the way on between them, `view.rs` the frame and HUD of each seat, `picks.rs` the team's level, the picks each seat owes, the card it is dealt in a breather and the upgrades a slot holds, `fx.rs` how the spells look (their lights, trails, rings, sparks and the nova's shockwave, all worked from the world when drawn), and `scenarios.rs` the starts other than the farm (`--set start=crowd`, `picks`: a breather with every seat's card up, `storm`: all four wizards in a hundred zombies, `ranked`: the crowd with every spell at its most, `new_spells`: the crowd with seat 0 holding the chain spark, the fire pot and holy ground, `horde`: the crowd in wave 8 with walkers, runners and brutes, `keep`: two wizards in the keep's yard in wave 12 among walkers, spitters and bone knights, `last_spells`: the keep with seat 0 holding blink, ward and the thunderhead, `way`: two wizards with the farm held and the way to town open, `town`: two wizards just come into the town, `keep_in`: two wizards just come into the keep, `crypt_in`: two wizards just come down into the crypt, `lich`: the lich just risen in the run's last wave, or `dawn`: the lich all but down, for the end). `tuning.toml` holds every number. Asset files go in `assets/`, each listed in `World::ASSETS`: `palette.txt`, `figures.sprites`, `farm.map`, `town.map`, `keep.map`, `crypt.map` and `sounds.toml`.
- `docs/design.md` is the game as designed, with its open questions; `docs/plan.md` the milestones and where they stand. Read both before a change of any size, and update the plan's status after one.
- The buttons are `left`, `right`, `up`, `down`, `a`, `b` and `start`. In the window: arrows or WASD, Space or Z for `a`, X for `b`, Enter for `start`. Game code reads `Input`, never keys.
- The mouse is read only by a game that sets `Game::POINTER`: then `Input` has the left, right and middle buttons and the pointer in canvas pixels, and scripts write it as `mouse_left@120,40`. The guide has the rest.
- `tests/dependencies.rs` checks the dependencies, `tests/palette.rs` the palette's ramps and the undead's keys, `tests/world.rs` the assets folder and the game's rules, `tests/picks.rs` the level, the cards, the upgrades and putting a new spell in a slot, `tests/spells.rs` the four spells a breather brings, `tests/zombies.rs` each kind of zombie (the runner, the brute, the spitter's bile and the knight's armor), the mix of a wave and the gates, `tests/rollback.rs` four clients over the engine's link in memory against a crowd, at a breather of picks, against the lich, and with players coming late, leaving and coming back, each of which must end on the world `sim` gives (`cargo test --release --test rollback -- --nocapture` prints a frame's cost), `tests/balance.rs` bots that play the farm from wave 1 to its fall (`cargo test --release --test balance waves_held -- --ignored --nocapture` prints the waves held by one, two, three and four, with picks and without, and the hearts lost to bites, to bile and to hexes (`DODGE=0` has the bots stand in a hex's way, `PER_WIZARD` sets the waves' growth with the team, `LICH_HEALTH` the lich's health and `WIZARDS=2,3` plays only those rows), `OFF=spitter,knight` leaving kinds out; `where_a_wave_sticks` with `SEED`, `SEATS` and `MINUTES` prints where a run ends), and `tests/stress.rs` the storm, every spell cast as fast as it may be (`cargo test --release --test stress -- --ignored --nocapture` prints what a frame's step, draw list and pixels cost).
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux and the browser from it.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done.
- A change a player would notice adds its line under `# Next` in `NOTES.md`, in the player's words, in the commit that makes it. Before a release is tagged, `cargo ship notes TAG` makes the draft that tag's notes: commit it, then tag.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "right:40 right+a:20"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
