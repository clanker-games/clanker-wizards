# Clanker Wizards: plan

## Status

- Done: M1, the first wave on the farm (2026-12-14). Every check below
  passes; screenshots looked at.
- Open: the level design question in docs/design.md, chapters or one map.
  It decides M5.
- Next: M2, the breather picks.
- Known to be wrong: a single-track `sim` script gives the other three
  seats NONE, not away, so they come in as watchers: write `| away:N` for
  each. Torches and upright fences read alike at a glance. The sounds are
  presets, never listened to.

## Milestones

Each milestone ends when its checks pass in `cargo test` and `cargo lint`, and
its screenshots have been looked at.

### M1: the first wave on the farm

Adds: the farm (chapter 1's section), wizards for one to four seats who walk
and aim by the mouse, the three starting spells (firebolt, frost orb, arcane
nova), the walker, waves sized by the wizards in play, the breather, being
down and stood up, the fall and the restart, the light at dusk, the HUD, and
rollback (`Netcode::Rollback`, `play`'s `direct` feature). Late joiners and
leavers by seat, as AGENTS.md has them.

Checks: a wizard walks and is stopped by fences; each spell hurts a zombie;
zombies walk round fences to the nearest wizard and hurt it; a wave is sized
by the wizards in play and ends when its last zombie is down; a breather
stands the downed up and heals; all down is a fall and a restart; a seat that
turns away loses its wizard at once; a new seat watches until the wave ends;
a seat played before plays at once; `sim check`; and `tests/rollback.rs`, four
clients over the link in memory with a crowd of zombies, which ends on the
world `sim` gives and prints what a frame costs.

### M2: the breather picks and the levels

A card of three at each breather for each wizard: a new spell or an upgrade
to one in a slot, chosen with the mouse, with the slot it goes in. The team's
level is the waves held. A late joiner picks up to the team's level in the
breather. A seat played before keeps its picks and is behind by the picks it
missed. Four more spells (from the design's list) and the first upgrades.

### M3: more spells and upgrades

The rest of the design's spell list and upgrades. Each spell's glow, light and
sound. A test per spell.

### M4: more zombies

Runner and brute, then spitter and bone knight. Waves that mix them, as data
in `tuning.toml`.

### M5: the move between chapters

The farm's last wave opens the way to the town; the team walks through; the
gate shuts behind them; the next section loads with the team's wizards in it.
Built to the owner's answer on the level design (design.md).

### M6: the town and the keep

Chapters 2 and 3, with their maps, light and the zombies that start there.
The keep with two ways in if the owner picks option C.

### M7: the crypt and the end

Chapter 4, the lich, the end of a run and its screen.

### M8: a release

Sound for everything, release notes, the engine pinned at its newest main
with Mac builds (A154), and a tag that ships.
