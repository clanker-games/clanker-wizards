# Clanker Wizards: plan

## Status

- Done: M1, the first wave on the farm (2026-12-14). Every check below
  passes; screenshots looked at.
- Done: the spells' looks (2026-12-14). Each spell has its own light,
  trail and burst: a firebolt's flickering head, cooling tail, embers and
  smoke; a frost orb's turning shards, the ring where it will land, and a
  ring of ice where it bursts; the nova's rings, runes and a shockwave that
  bends the ground. `src/fx.rs` draws them all from the world as it is.
- Done: a most for the light (2026-12-15), as `clanker-logger` holds its
  light: the farm's light layer is `lights_max(ambient, light_max)`, so
  however many lights overlap a pixel gets one full light over the dusk at
  most, and a crowd of spells no longer burns the ground white.
- Done: room past the most (2026-12-15), the engine's A158, merged into
  engine main on Matthew's word: the layer is `lights_soft(ambient,
  light_max, light_room)`, so lights that overlap past one full light get a
  little brighter, eased into `light_room`, and no more.
- Measured (2026-12-14, `tests/stress.rs`, release, this container, which
  varies by a third from run to run): a frame's pixels take about 3 to 5 ms
  with no spells, about 5 ms (8 ms at the 95th) with four wizards casting at
  the game's own waits, and about 9 ms (14 to 16 ms at most) with every spell
  at once at the game's limits: 48 bolts, 16 orbs, 76 blasts, 2,100 sparks
  and 142 lights. A step is under 0.5 ms in all three. The sparks and their
  glow are the largest part, then the spells' lights.
- Played (2026-12-14): the first live match, match 18, three players by
  rollback in the hub, build cd91ee7 on engine efb4643, about four minutes
  (14,550 frames). Its `match.txt`, from player 3's machine, is
  `docs/playtests/2026-12-14-match18.txt`. Both others were reached
  straight, not by relay, after the first second, at 28 ms and 69 ms round
  trips, steady all match; whether all three were on separate networks
  was not noted. No step waited for a player, no desync, nobody left. The
  most frames stepped again at once was 8 of the 12 allowed, about 1.2
  frames stepped again for each frame played; steps took under 1 ms of a
  display frame but once, 4.6 ms at a pause; 6 frames were waited for
  drift. Untried still: a big wave's step cost in a match, a player who
  leaves and comes back, and a late joiner.
- Decided (2026-12-14): the level design. The team falls back section by
  section, farm, town, keep, crypt, a gate shutting behind it each time, and
  from the keep on a section has two ways in (design.md, C). M5 builds it.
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
Built to the owner's answer on the level design: fall back by section
(design.md, C).

### M6: the town and the keep

Chapters 2 and 3, with their maps, light and the zombies that start there.
The keep with two ways in if the owner picks option C.

### M7: the crypt and the end

Chapter 4, the lich, the end of a run and its screen.

### M8: a release

Sound for everything, release notes, the engine pinned at its newest main
with Mac builds (A154), and a tag that ships.
