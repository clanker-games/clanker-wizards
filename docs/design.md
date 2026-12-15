# Clanker Wizards: design

A top-down co-op wave holdout for two to four players, in a medieval land at
nightfall. The wizards hold ground against zombies that come in waves. Between
waves there is a breather, and that is when each wizard picks a new spell or an
upgrade. The team levels together, by the waves it has held.

What the owner settled on 2026-12-02 and 2026-12-03 is in `AGENTS.md`, under
"Settled", and is not repeated here: the loop, levels by waves held, late
joiners and leavers by seat, mouse aim with three spell shapes, three spell
slots, the art, the palette, and the light. This file is the rest of the game,
written 2026-12-14. Where it says "open", the owner has not decided, and the
game builds the default until he does.

## The level design

Decided 2026-12-14 by the owner, "Fall back by section", on the choice
put to him as: farm, then the town gate, then the keep, with the gate
shutting behind the team, and a section with two ways in later. That is C
below: chapters that fall back inward, and from the keep on, two ways in.
The options as they were weighed follow.

The owner asked on 2026-12-14: hold three or four waves in one place and then
move on, a farm first and then the town with its gate shut behind you? Or does
the team take on a second place to cover, with more ground to walk between?

### A: fall back inward, in chapters

A run is a few chapters. Each chapter is one section of the map and three or
four waves. When the last wave of a chapter is held, a way opens (the town gate,
the keep's door), the team has a short walk to it, and the way shuts behind
them. The next chapter is smaller, darker and harder:

| Chapter | Place | Waves | Light |
|---|---|---|---|
| 1 | The farm, open fields and fences | 3 | dusk |
| 2 | The town square, behind the gate | 4 | night |
| 3 | The keep's yard and walls | 4 | night, braziers |
| 4 | The crypt under the keep | 3 and a last one | crypt |

- Good: the team stays together, so two players feel as strong as four. Each
  chapter is a new look and a new rule (fences on the farm, narrow streets in
  the town, a wall to hold in the keep). A run has a shape and an end. A late
  joiner walks in at a breather and is with the team at once.
- Costs: more maps to build, one per chapter. A chapter's map is used for
  three or four waves only.

### B: grow outward, more ground to hold

One map. After some waves a second place opens (the barn, the mill) and the
team holds both: zombies come at each, and the team splits or runs between.

- Good: one map, and the choices are about where to stand.
- Costs: it splits a team of two badly and suits four best, which is the
  opposite of what drop-in co-op wants. Walking between the two places is dead
  time. A wizard alone at one place cannot be revived.

### C: both, chapters with a split late on

Chapters as in A, with the later ones built with two ways in, the keep's
front gate and its postern, say, so the team chooses to split or to hold the
middle. Splitting is a choice the map offers, not something the game forces.

### Recommendation

C: chapters that fall back inward, and from the keep on, sections with two ways
in. It keeps a team together by default, scales from two players to four, and
gives a run a beginning and an end that a release can stand on. It is also the
cheapest to grow: each chapter is its own map file, built and tested alone.

M1 builds one section, the farm, which is the first chapter under every option.
He picked C.

## A wave

- A wave is a number of zombies, sized when it starts by the wizards in play
  then: `(base + growth × (wave − 1)) × (1 + per_wizard × (wizards − 1))`,
  rounded, from `[waves]` in `tuning.toml`. They walk in from the gaps at the
  map's edges, a few at a time, so a wave is a stream and not a wall.
- A wave is held when its last zombie is down. Then a breather of ten seconds:
  every wizard who is down stands up, everyone is healed, and from M2 each
  picks a spell or an upgrade.
- If every wizard in play is down at once, the section falls. The game says so,
  and the run starts again from wave 1 with the same seats.

## The wizards

- Each seat is a wizard in that seat's robe: 1 crimson, 2 azure, 3 violet,
  4 ochre. WASD walks; the mouse aims.
- Health is a few hearts. A hit takes one, and a moment after a hit the wizard
  cannot be hit again.
- A wizard at no hearts is down: they lie where they fell and cast nothing. A
  teammate who stands beside them for two seconds stands them up with half
  their hearts. Every wizard down stands up at the breather.
- A wizard alone has no one to stand them up, so one player who goes down has
  lost the section. (Open: whether a lone wizard gets one free stand-up a
  chapter.)

## Spells

Three slots, on the left button, the right button and Space. M1 starts every
wizard with one spell of each shape in the slot that suits it:

| Slot | Spell | Shape | What it does |
|---|---|---|---|
| Left | Firebolt | fired toward the pointer | a fast bolt that burns the first zombie it meets |
| Right | Frost orb | lobbed to where the pointer was | bursts where it lands, hurts and slows everything in reach |
| Space | Arcane nova | a blast around the wizard | hurts and throws back everything near, on a long wait |

Spells to come with the breather picks (M2 and M3), each in one of the three
shapes and one of the four glows:

| Spell | Shape | Glow | Idea |
|---|---|---|---|
| Chain spark | fired | storm | jumps from zombie to zombie |
| Ice lance | fired | frost | goes through a row of them |
| Fire pot | lobbed | fire | leaves a patch that burns for a while |
| Thunderhead | lobbed | storm | a cloud that strikes what is under it |
| Holy ground | blast | arcane | a ring that hurts the undead who stand in it |
| Blink | blast | arcane | the wizard leaps toward the pointer, a burst where they land |
| Ward | blast | frost | a shield that takes the next hits, on a teammate too |

Upgrades, offered at a breather beside the new spells: more damage, a shorter
wait, a bigger reach, a second bolt, pierce, burning, a slow that lasts, a
heart more. Each pick is a card of three, drawn for that wizard, so four
wizards do not all pick the same.

## Zombies

The undead are the only green in the palette. M1 has the walker. To come:

| Zombie | Chapter | What it does |
|---|---|---|
| Walker | from 1 | slow, walks at the nearest wizard |
| Runner | from 2 | fast and thin, few hearts |
| Brute | from 2 | big, slow, many hearts, knocks a wizard back |
| Spitter | from 3 | stops at range and lobs bile that lands where you stood |
| Bone knight | from 3 | armored in front, hit from the side or behind |
| Lich | chapter 4 | the last wave: raises the fallen and casts back |

## The farm (chapter 1)

A section of 60 by 36 cells, 480 by 288 pixels, so the camera follows each
player's wizard and the farm is a little more than one screen each way. Grass,
a dirt track that crosses it, a field of wheat, fences round two pens, the
farmhouse and the barn as stone. The gaps in the hedge at the four edges are
where the zombies come in. Torches on posts light the yard at dusk.

## Open questions

| Question | Default built |
|---|---|
| How many waves a chapter | 3 on the farm, 4 later |
| Does a lone wizard get a free stand-up | no |
| Can a wizard swap which slot a spell is in at a breather | yes, from M2 |
| Does a run end after the crypt, or go on endless | ends, with an endless mode later |
| Does friendly fire hurt | no |
| Do picks show for the others to see | yes, as a line in the HUD |
