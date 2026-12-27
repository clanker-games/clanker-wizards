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
- For one wizard alone in play it is three quarters of that (`[waves] lone`
  0.75, from 2026-12-21), coming in over the same time. A boss's health is
  not cut for one alone.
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
- A wizard alone has no one to stand them up, so once a chapter one who goes
  down stands up by themselves (`[wizard] lone_stands` 1, from 2026-12-21):
  they lie for a friend's two seconds, then rise with two hearts, and what
  stood over them is thrown back. Down again in that chapter, the run falls.
- Shift dashes (2026-12-15, asked by the owner): a short hop of about two
  wizards' widths, done in a tenth of a second, toward where the wizard walks,
  or where it aims when it stands, then three quarters of a second before the
  next. A pad's X holds Shift, and by touch it has its own button (the
  engine's A156). Walls stop it as they stop a walk. A dash out of a
  walker's leap gets away because the leap was aimed where the wizard stood;
  and from 2026-12-15, asked by the owner, nothing hurts the wizard for a
  fifth of a second from a dash's start (`[wizard.dash] guard`), so a dash
  through a bite is not bitten either. It is kept well under blink (a spell,
  four times as far, through inner walls, a longer guard and a burst), so
  blink is still worth a slot. It is no spell and no pick, the same for every wizard, so it leaves
  the levels and the picks as they are.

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
| Blink | blast | arcane | the wizard leaps toward the pointer, through fences and inner walls to ground it could walk to, a burst where they land |
| Ward | blast | frost | a shield that takes the next hits, on a teammate too |

Upgrades are offered at a breather beside the new spells. "The picks and
upgrades" below is how.

### The sweeps

Asked by the owner 2026-12-15 and built the same day: a fourth shape, the
sweep, cast over the ground in front of the wizard toward the pointer with
nothing that flies, so the upgrades for what flies (Twin, Pierce) do not fit
it, and Reach makes it longer. Two spells of it:

| Spell | Shape | Glow | What it does |
|---|---|---|---|
| Stone spikes | sweep | earth | a line of spikes breaks out of the ground toward the pointer, to its length or the first wall, its front running out over a fifth of a second; each zombie it comes up under is hurt and stunned, standing still and neither biting nor spitting |
| Fire breath | sweep | fire | a press: a cone of fire that hurts and sets burning all in it a few times a second, but not through a wall, for two seconds, held or let go; then its slot waits |

- Earth is a fifth glow, a dull amber (AGENTS.md has its four colors), with
  its own upgrade, Tremor: a stun a share longer a rank. While the spikes are
  the only earth spell, the codex says Tremor fits them only.
- A stun is new to the zombies: a brute or a bone knight shakes it off in
  half the time, and the lich is never stunned, or a line of spikes would
  hold the last wave's one foe still. Spikes come up from below, so a
  knight's shield does not turn them; the breath comes from the wizard, so
  it does, but not the burn after.
- The breath is shown as puffs of flame born at the hand that fly out across
  the cone, swell, rise and cool, so its edge is never a straight line. A
  puff that would pass a wall is not drawn.
- The bots hold as many waves with either in the third slot as with the
  nova or holy ground (playtest step 24).

### The wind

Asked by the owner 2026-12-21, in place of poison: "push away that does damage
if it collides with a wall or something. or a tornado that grabs and damages".
Wind is a sixth glow, near white, with two spells:

| Spell | Shape | Glow | What it does |
|---|---|---|---|
| Gust | sweep | wind | a cone toward the pointer that hurts a little and throws back all in it |
| Tornado | lobbed | wind | wanders on the way it was thrown for a little over three seconds, till a wall stops it; catches what it meets, spins it round, hurts it, and flings all of it out as it ends |

- **A slam**: one of the dead that wind threw into a wall or another zombie
  while still fast is hurt and stunned, and the one it struck is hurt, stunned
  and thrown on. So where the wizard stands matters: a gust toward a wall or
  into a crowd is worth far more than one over open ground.
- No boss is thrown or caught, but one may be slammed into. What a tornado
  holds neither walks nor bites.
- Its upgrade is Slam. Force gives the arcane spells' throws a slam too.

### The ultimates

Asked by the owner 2026-12-15, after the sweeps; the four choices are the
owner's (AGENTS.md, "Settled"). A fourth spell for each wizard, on a wait of half a
minute or more, for the moment a wave turns bad.

- **Gained** in the breather after the farm's last wave: a card of three of
  the five, before that breather's pick, and the breather holds for it as
  for a pick. A click takes one. It is the seat's for the run, as its slots
  are: a fall takes it, a seat that comes back has it, and a late joiner
  chooses in their first breather from the town on. While the pool allows,
  teammates are dealt ones the others do not hold, so a team spreads out.
- **Cast** by `b` (X) or the middle mouse button, a press and not a hold
  (from 2026-12-17, on Q or the middle mouse button, a pad's RB: see
  "Controls"),
  when its wait is over. Its wait runs on a timer from the cast; it is ready
  when chosen and at the start of each chapter, as a new map brings each
  wizard in fresh. Its square on the HUD is a fourth, apart from the three,
  filling as it comes back.
- **No upgrades** fit them, and they are dealt on no other card, but one
  (2026-12-16, asked by the owner): when the butcher falls, each wizard is
  dealt a card of two masteries of its own ultimate and takes one, kept for
  the run as the ultimate is, and taken by a fall with it. It is no pick,
  and it brings the ultimate back ready. Each ultimate's two:

| Ultimate | Mastery | What it does |
|---|---|---|
| Meteor | Great meteor | a bigger rock: half again the hurt, the reach and the fire |
| Meteor | Starfall | three smaller meteors fall round the mouse, each 60% of one |
| Blizzard | Whiteout | a wider freeze, held longer |
| Blizzard | Hailstorm | the snow hurts what is in it and lasts twice as long |
| Tempest | Long storm | the storm lasts twice as long |
| Tempest | Forked | each strike forks to three under the cloud |
| Rift | Deep pull | drags from farther and harder |
| Rift | Collapse | its blow-out hurts twice as much and throws farther |
| Quake | Fault line | its ring runs out farther and faster |
| Quake | Upheaval | it hurts more and stuns longer |

| Ultimate | Shape | Glow | What it does |
|---|---|---|---|
| Meteor | lobbed | fire | a rock falls from the sky where the mouse is, after a second's warning ring: a great hurt round where it lands, from above so no shield turns it, a throw outward, fire that burns, and the ground left burning; the views of the wizards near shake |
| Blizzard | blast | frost | freezes all round the wizard solid for three seconds (a brute or a knight half, the lich not) and hurts them, and leaves a snowstorm there for five that slows what walks in it |
| Tempest | lobbed | storm | a storm over where the mouse is for three seconds that strikes a zombie under it at random every few steps, from above |
| Rift | lobbed | arcane | a tear where the mouse is that drags in every zombie near for a second and a half, hurting them, then blows them all out with a great hurt |
| Quake | blast | earth | the ground breaks in a ring that runs out from the wizard, hurting and stunning each zombie it passes under, from below; spikes break out along it and the views near shake |

- A freeze is a stun with the frost's look: the zombie stands in ice.
- The codex has a page of them, with each one cast on its stage.

## The picks and upgrades

Planned 2026-12-14, for M2 and M3, and read by the owner that day, who said
yes to the five choices put to him: three spells at the start, the ranks
that fit stay when a spell is replaced, a few boons, a fall takes the picks,
and the breather holds for a pick. Those are in `AGENTS.md` under "Settled".
The rest of this section is the default the game builds.

### A spell is a shape, a glow and its numbers

Today a spell is its slot: `Spell::SLOTS` ties firebolt to the left button.
From M2 a spell is data: its shape (fired, lobbed, blast), its glow (fire,
frost, storm, arcane) and its numbers in `[spells.NAME]` of `tuning.toml`. A
slot holds a spell and the ranks of its upgrades, and the slot's button casts
whatever is in it.

An upgrade fits a spell by its shape or by its glow, never by its name, so a
new spell has its upgrades the day it is added:

| Upgrade | Fits | Each rank | Ranks |
|---|---|---|---|
| Power | every spell that hurts | a quarter more damage | 4 |
| Quick hands | every spell | an eighth less wait | 4 |
| Reach | lobbed, blast and sweep | a bigger burst, a longer sweep | 3 |
| Twin | fired and lobbed | one more bolt in a narrow fan, or one more orb beside the first, each a fifth weaker (from 2026-12-21) | 2 |
| Pierce | fired | goes through one more zombie | 3 |
| Burning | fire | what it hurts burns for three seconds more | 3 |
| Deep chill | frost | its slow is longer and slower | 3 |
| Arc | storm | jumps to one more zombie | 3 |
| Force | arcane | throws back harder and farther, and from 2026-12-21 what it throws slams (`[zombie.slam] force`) | 3 |
| Slam (built 2026-12-21) | wind | throws and slams three tenths harder | 3 |
| Tremor (built 2026-12-15) | earth | stuns three tenths longer | 3 |

And the boons, which are the wizard's and in no slot:

| Boon | Each rank | Ranks |
|---|---|---|
| A heart more | one more heart, full at once | 3 |
| Swift feet (built 2026-12-15) | walks a tenth faster | 2 |
| Steady hands (built 2026-12-15) | stands a friend up in half the time | 1 |

Every number above is a line of `[upgrades.NAME]` in `tuning.toml`: what a
rank adds, the most ranks, and how often it is dealt. M3 adds one upgrade of
its own for each spell, dealt only at rank 2 or more of that spell: a
firebolt that bursts where it strikes, a frost orb that leaves ice on the
ground, a nova that pulls in before it throws. Built 2026-12-15 as Burst,
Rime and Pull, dealt once the slot holds two ranks of anything.

A run of fifteen waves is fourteen picks or so for a wizard. Three slots of
five or six upgrades that fit, at three ranks each, is about fifty ranks, so
a wizard ends a run with under a third of what it could have had, and two
runs do not end alike.

### Damage needs finer numbers first

A firebolt does 2 and a walker has 4 hearts, so one more damage is half as
much again and there is no smaller step. Before any upgrade, the zombies'
health and every spell's damage are multiplied by ten (a walker 40, a
firebolt 20), which changes nothing in play. A wizard's hearts stay hearts.

A spell in flight carries the numbers it was cast with: a bolt its damage,
its pierces left and its burn. Today a bolt reads the tuning when it strikes,
which no longer works once two wizards' firebolts differ, and a number
copied at the cast is not changed by a pick made while the bolt flies.

### The level and the picks owed

- The team's level is the waves held this run: 0 in wave 1, 1 after it. It
  goes back to 0 on a fall, with every wizard's picks, because the run does.
- What a seat has picked is the seat's, not the wizard's: its three slots,
  its boons, and the count of picks made. It stays while the seat is away, as
  AGENTS.md settles, and whoever takes the seat has it.
- A seat owes the level less the picks it has made. That one number is the
  whole of catching up: a late joiner owes the level, a seat that was away
  for two waves owes two, and a player who let a card stand owes one.
- In a breather, a seat in play that owes a pick and has no card is dealt
  one. When it picks and still owes, it is dealt the next at once.
- A card not picked when the wave starts stays that seat's card, and comes
  back at the next breather unchanged: waiting is not a way to draw again.
- The breather is ten seconds as now, and holds while any wizard in play
  owes a pick, to thirty seconds at most (`[picks] hold`). Then the wave
  comes, and what is owed waits for the next breather. From 2026-12-15,
  asked by the owner ("don't do a timer, just let everyone choose"), it
  holds to a minute, the most kept for one whose link is lost, and the top
  line counts nothing while anyone picks till that minute's last ten
  seconds.
- A spell a seat gives up for another is not dealt to it again till the run
  starts over (2026-12-15, asked by the owner).
- Between waves, with its card taken, a seat may swap the spells of two of
  its slots: a click on one's square in the HUD takes it up, a click on
  another swaps them, their ranks and waits with them (2026-12-15, asked by
  the owner: to keep a spell but move it to Space, and put a new one on the
  left button).

### The card

- Three choices, each a new spell, an upgrade to a spell the seat holds, or
  a boon. No two are the same, none is at its most ranks, and at most one is
  a new spell.
- A new spell is one the seat does not hold. While the pool allows, the new
  spells dealt in one breather differ from seat to seat, so a team spreads
  out.
- It is drawn from the world's `Rng` in the step, seats in order, so every
  client of a match draws the same card on the same frame and a replay holds
  it.
- Not in M2: a draw again, a skip for something else, and rarer or better
  cards. Each is a thing to try once the first set has been played.

### Picking

- The card is three panels across the middle of the seat's own picture,
  each 100 pixels wide: an icon in the spell's glow, a name of twelve letters
  at most, two lines of what it does, its rank as pips, and for an upgrade
  the slot it is in. The font is 8 by 8 and the canvas 40 columns, so twelve
  letters a line is what a panel holds.
- The panel under the mouse is lit in `draw_cursor`, from the mouse as it
  is, so the light never trails the hand in a match. The click goes through
  the step like any input.
- An upgrade or a boon: a click on its panel takes it.
- A new spell: a click on its panel chooses it, and the three slots stand
  in the middle with what each holds; the button of a slot, the left button,
  the right or Space, puts it there. A click on another panel changes the
  choice instead. Two presses, because the second one gives a spell up.
- The spell given up is gone. Its ranks that fit the new spell stay in the
  slot, and the rest are lost: Power and Quick hands always stay, Pierce
  stays from one fired spell to another, Burning is lost from fire to frost.
  So a new spell late in a run is not a step back to nothing.
- While a seat's card is up, that seat casts nothing, and it walks as
  always. The press that took the card casts nothing either: a button held
  when the card closes is not read until it is let go.
- The others see it: `..` by a teammate who is still choosing, and a line
  in the HUD for a few seconds, `AZURE TOOK ICE LANCE`.
- Swapping two slots' spells is left out of M2: a new spell is put where the
  player says, which is most of what a swap was for.

### What it needs of the waves

A team that picks every wave is stronger every wave, and today a wave grows
only in its count. M2 adds `[waves] tougher`, the share a walker's health
grows each wave, set by play. M4's runners and brutes are the real answer.

### The first spells

M2 adds four, one new thing each, chosen so that every upgrade above has a
spell to fit: chain spark (fired, storm: jumps), ice lance (fired, frost:
pierces from the start), fire pot (lobbed, fire: a patch that burns), holy
ground (blast, arcane: a ring that stays). The fire pot and holy ground
need one new thing in the world, a patch on the ground that lasts, held to a
most as bolts and orbs are. Thunderhead, blink and ward are M3; the
thunderhead's cloud is a patch too, that strikes instead of burning, and
a ward is held on the wizard it shields.

## The codex

Asked for by the owner 2026-12-15, who had not played far and wanted to look
things up, and built that day: `src/codex.rs`.

- Enter (`start`) opens it and shuts it. The Esc menu is the engine's and a
  game adds nothing to it, so the codex is the game's own screen. (From
  2026-12-17 the menu lists it: see "Controls".)
- From the Esc menu it is read while the game is paused, since 2026-12-23,
  asked by the owner ("wizards should be able to view codex while in the game
  menu pause thing"): a page of the engine's menu (its A201), worked on a
  copy of the world that is dropped as it closes. No wave moves and no bite
  shuts it, the stage still plays, and Esc goes back to the menu. It opens on
  the page the seat last read in the game, and where it is left is not kept.
  The `AIM` page is not in it, since a reticle chosen in a copy would be
  lost: the menu's `Reticle` chooses one. Enter in a wave opens the codex
  over the match as before.
- It is the seat's own, on its own picture: the match goes on for the
  others, and for the reader, whose wizard stands where it is and casts
  nothing. A hit on that wizard shuts it, so nobody reads through a bite. One
  who watches a wave they came late to may read while they wait.
- Four pages, a list on the left and what the chosen row says on the right:
  every spell (a stage where it is cast, then what it does, its numbers
  and the upgrades that fit), every upgrade (what a rank adds, the most ranks, what it fits,
  and the ranks of it in each of the seat's slots), the three boons, and the
  undead, the lich among them (health in the wave it first comes in, speed
  beside a wizard's, the wave it comes from, and what is its own).
- A and D turn the page, W and S choose a row, and a click on a tab or a row
  goes there. It opens again where it was shut.
- What the seat holds is marked: a bar by the row, the slot's button over a
  spell's stage, the ranks by an upgrade's.
- The stage (asked by the owner 2026-12-15, to see a spell fired): a window
  of 200 by 56 at the top of a spell's page, where a wizard in the seat's
  robe casts the chosen spell at a few walkers, round and round. A fired
  spell goes down a track at those coming up it, a lobbed one onto a knot of
  them, a blast is cast with them all round; the ward has a friend beside it
  and a bite to break it. It is no film: `codex::stage` builds a small world
  on the map `stage` and steps it with the game's own wizards, spells and
  zombies, from its start to the step shown, every time it is drawn. So it
  shows what the spell does with the tuning as it is and the ranks the seat
  holds of it (two bolts with Twin), the match's world holds none of it but
  the step the row was chosen on, and rollback has nothing more to step. It
  costs the reader's frame 1 to 2 ms on the spells' page, where the match
  under the pages is not drawn. The stage makes no sound. The room it takes
  is why a spell's numbers stand two to a line and nothing scrolls.
- Every number is read from the tuning when the page is drawn, and what an
  upgrade fits is worked from `Upgrade::fits`, so a page is never behind the
  game. A spell's numbers are its own, before any upgrade.
- Over a card it keeps the clicks: a pick is made with the codex shut, and
  the breather holds for it as for any pick not made.
- `ENTER CODEX` shows in the corner whenever no wave is on, and for one who
  watches. In a wave the corner is clear.
- Not built: a tree of skills beside the picks, which the owner asked about.
  One kept between runs needs a save loaded into a match, which the engine
  has not built, and would make friends unequal, against "every wizard levels
  at the same rate"; one inside a run competes with the cards. An upgrade of
  its own for each of the seven spells that have none is the nearer step.

## Zombies

The undead are the only green in the palette. M1 has the walker; the runner
and the brute are built (2026-12-15) and come from waves 5 and 6, in the
town; the spitter and the bone knight are built too, and come from waves 9
and 10, in the keep (the town holds waves 4 to 7, the keep from 8). The lich
is built too (2026-12-15), wave 15, the crypt's fourth: it stands off and
casts rings and fans of hexes, raises the dead where they fell, and takes
them with it when it goes down, and the run ends in the dawn. A smaller
team meets less of it (2026-12-21, `[zombie.cast] team`): one wizard and
three meet 0.8, two 0.7, of its health, of its wave (the push, the surges
and the most on the map) and of the dead it raises at once; four meet the
whole:

| Zombie | Chapter | What it does |
|---|---|---|
| Walker | from 1 | slow, walks at the nearest wizard, lunges when near |
| Runner | from 2 | fast and thin, few hearts |
| Brute | from 2 | big, slow, many hearts, knocks a wizard back |
| Spitter | from 3 | stops at range and lobs bile that lands where you stood |
| Bone knight | from 3 | armored in front, hit from the side or behind |
| Bloater | from 2 | swollen and slow; bursts in a green gas that hurts who stands in it |
| Bone archer | from 3 | keeps off, draws with a line that shows, and looses straight and fast |
| Wraith | chapter 4 | drifts through walls at a wizard; fades out by turns, and faded is neither hit nor bites |
| The butcher | the town's last wave | its boss: charges and slams |
| Hollow Rider | the keep's last two waves | gallops through in passes; unhorsed, a bone knight |
| Lich | chapter 4 | the last wave: raises the fallen and casts back |

The bloater, the bone archer and the wraith (2026-12-16, chosen by the
owner from four). Each is a share of a wave from its wave, as the others:
the bloater from 4 (the town's first), the archer from 11 (the keep's
last; from 10, its third, since 2026-12-19), the wraith from 12 (the crypt's first), their shares kept small and
the runners' most cut from 35% to 25% so the crypt still has walkers in
it. A bloater's gas lasts a little over three seconds, a heart every
five-sixths of one to a wizard in it; so it is struck from afar, or its
cloud walked round. The archer stands where it sees a wizard within its
range, draws for 0.8 s with a red line to them, and looses at where they
stood: a step aside clears it, and a wall stops it, nor does it draw
through one. Faded, a wraith shows only two faint eyes, so it can be followed.

### The butcher

The town's boss (2026-12-16, asked by the owner; AGENTS.md, "Settled"). It
rises at the north end of the high street in the town's last wave, with a
quarter of a wave, and its surges come as the lich's do till it falls:

- **Charge.** At a wizard between 32 and 130 pixels off, with the way open,
  it lowers its head for 0.8 s, a lane drawn on the ground to where it
  will run, and its target hears a snort. Then it runs straight down the
  lane at 220 pixels a second for 0.6 s, throwing aside each wizard it runs
  into, and rests half a second. Into a wall, it stands dazed for two
  seconds: the time to hurt it. A dash out of the lane clears it.
- **Slam.** With a wizard within 22 pixels it raises its fists for two
  thirds of a second, a ring drawn round it, and slams the ground, hurting
  and throwing all within 30.
- A stun ends a windup or a slam's raising, at half a brute's length.
  Spells do not throw it, as they do not the lich.
- Its fall takes the wave with it, as the lich's does, and deals the
  masteries.

The walker's lunge (2026-12-15, asked by the owner). A walker that comes
within a few strides of a wizard, with no wall between, crouches with its
eyes lit and a snarl that wizard's player hears, for about 0.4 s, turning to
follow them. Then it leaps a fixed way, about three of its own lengths in an
eighth of a second, straight at where the wizard stood as it sprang, biting
if it reaches them, and stands a moment after, open to spells. A walker
pressed against a wizard still bites as before, so a crowd still hurts; the
lunge is the threat to a wizard who stands to cast. No more than two lunge
at one wizard at once, and each walker waits a while before its next, so a
crowd's lunges stay ones a player can read. Only walkers lunge: runners are
fast and brutes throw already, and each kind keeps its own feel. A dash
across the leap's line clears it, as does backing off from a far one; a
walk across it does not.

## The farm (chapter 1)

A section of 60 by 36 cells, 480 by 288 pixels, so the camera follows each
player's wizard and the farm is a little more than one screen each way. Grass,
a dirt track that crosses it, a field of wheat, fences round two pens. The
farmhouse is built as a house of the town is, thatch over a floor of daub
over one of fieldstone, a candle in one window; the barn is planks under
dark wood shingles, its braced doors two cells wide and two tall; a well
stands by the field's corner (2026-12-15, asked by the owner; they were
blocks of plain stone). The gaps in the hedge at the four edges are
where the zombies come in. Torches on posts light the yard at dusk.

## The keep's look (chapter 3)

The keep is a castle under the sky and the crypt a vault under it, and they
must not read alike (2026-12-15, asked by the owner: both were flagstones
between plain stone). The keep's walls and tower are battlements seen from
above, a walk between two parapets of merlons; the tower's front and each
inner wall's south end are a face of dressed stone, with arrow slits, and
two crimson banners hang by the door that is the way down. The wards are
grass gone wild, a dirt track worn from the postern, with cobbles only
before the tower and inside the south gate, and the flagged yard has a
well. A brazier burns either side of the door, and a brazier's light soaks
far up a wall (`view::KEEP_SOAK`), so the battlements by a fire show. The
solid cells are as they were: nothing about the fight changes.

## The keep's three gates and the Hollow Rider (2026-12-19, built)

Asked by the owner 2026-12-19: the keep was too easy to camp. A team stood
at the top right, where the postern's dead come down the east ward, and at
the middle left, the front gate's gap, and everything walked into them.
The owner asked for a third way in and a mini boss of the keep's own, and
chose this from the agent's proposal.

- **The sally port.** A third gate in the north wall behind the tower.
  The tower is a row shorter, so the strip behind it is two cells wide:
  the sally port's dead split round both sides of the tower into the
  yard's north corners, behind a team holding the west gap and onto the
  top-right corner.
- **The gates take turns.** Three gates held at once would only be three
  places to camp, so only two of them are open. Every seven seconds of a
  wave (`[waves.turns] every`) the gate open longest is barred and the shut
  one opens. A horn sounds two seconds before (`warn`), and the gate about
  to open is marked as a wave's gates are before it starts. A wave begins
  at the turn of its own number, so each wave starts at a different pair.
  A barred gate is drawn shut. Only the maps named in `maps` turn, the keep
  alone for now.
- **The Hollow Rider.** A dead knight of the keep's garrison on a dead
  horse. One comes in the keep's third wave, at the first gate that opens
  in it. The keep's last wave is the riders': three, four, five or six for
  one to four wizards (`[zombie.riding] last`), two as it starts at the
  gates open, then two at each gate as it opens. Its health is a walker's
  times six, not grown for the wizards, since their number grows how
  many come. It trots the field till it sees a wizard within its reach.
  Then it wheels round at them, slowly, its lance lowered and its lane
  shown on the ground, and gallops at twice a wizard's walk. Its gallop
  bends after its wizard till it has passed them, then runs straight on.
  It throws whoever it rides into, once a pass, then wheels round again.
  The answer is the dash across its way as it comes. A wall ahead
  stumbles it for a second, so it can be led into the tower or a wall. A
  stun or chains stop it (it is no boss). Its horse brought down, the
  knight gets up on foot, a bone knight of one and a half times a knight's
  health. Its visor burns a cold green, with a light of its own, so one
  is seen coming out of the dark.
- **The riders' wave** opens with a push of 0.4 of a wave, then comes in
  surges as a boss's wave does, till the last rider has come and been
  unhorsed. Then the surges stop, and the wave is held as any other once
  the map is clear: the knights on foot fight on, and nothing falls with
  the last horse. Its title counts the riders left to bring down.
- The bone archer comes a wave sooner, from the keep's third, so it does
  not first come in the riders' wave.

## The second act (2026-12-16, built)

Asked by the owner 2026-12-16: the lich is the run's middle, not its end,
and a second act of new chapters runs on to a bigger last boss, the witch
doctor among its bosses. The owner read this and said "build as written",
with a fourth spell slot and the run saved at the dawn; the open points
below were left to the agent, whose choices are in each. As built:

**The turn.** The lich falls, the dawn comes as now, and the team climbs
out of the crypt into the morning. Its banner reads the dawn, then "THE
DEAD STILL WALK": the lich was a servant. The way on opens out of the
crypt's stair, and act two starts in daylight that falls to night again
over its three chapters, as act one's did.

| Chapter | Waves | Light | The ground | It ends in |
|---|---|---|---|---|
| 5. The fen | 4 | morning | a marsh of reeds and black water crossed by boardwalks and islands; water slows all who wade, wizards and undead alike, so the boardwalks are where the fight is | the witch doctor |
| 6. The abbey | 4 | dusk | a burned abbey: a cloister round a yard, a nave with pillars, a graveyard behind; stained glass casts coloured light | a plain last wave, harder |
| 7. The barrow | 4 | night, then dark | a great barrow under a hill, rings of standing stones round a pit, the dead king's throne at its heart | the last boss |

That is 27 waves in all, against 15 now: a whole run is two acts of about
ten minutes each, at the pace the bots play.

**The witch doctor** (the fen's boss). It keeps to the far islands and
never stands still for long:

- **Totems.** It plants a totem on a boardwalk every while: a ring round
  each where the undead heal and are not slowed. Broken by any spell, a
  few hits; the first thing to do.
- **Hex dolls.** It throws a doll that lands beside a wizard and pins them
  for a moment unless they dash before it lands: a dash test of its own,
  as the butcher's charge is.
- **The drum.** When hurt to a half, then a quarter, it drums, and the fen
  gives up a ring of bog dead round it that rise slowly from the water.
- Its wave comes in surges, as the lich's and the butcher's.

**The last boss: the barrow king**, the lich's master, bigger than any
before it, taking several screens of the barrow to fight:

- **First, on its throne.** It sits and sends the dead: its knights come
  in surges, and its sword's sweep, a wide arc shown on the ground before
  it falls, reaches any wizard near the dais.
- **Then, risen** (at two thirds of its health). It walks the barrow,
  sweeping and stamping; the standing stones light one by one, and each a
  wizard stands by for a few seconds is broken, and each broken takes a
  share of its armour off. It is hurt little till they are broken.
- **Last, at bay** (at a third). It calls down the barrow's dark: the
  lights go out but the wizards' own and the stones', and it summons
  wraiths in numbers while it strikes harder. Its fall is the run's end,
  the true dawn.

**Two new undead** to carry the act, beside all eight of act one: the
bog dead in the fen (from wave 16, they rise from the water at the map's bog
cells and wade it unslowed) and the barrow's grave knights (from wave 24,
bone knights with a tall shield that lets 5% of a hit on its front through).
The grave knights have no lunge: only walkers lunge (2026-12-15).

**What a wizard gains.** Levels go on as now. A fourth slot, chosen by the
owner: in the fen's first breather each wizard is dealt a card of three
spells it does not hold, and the one it takes goes in the fourth slot, cast
by the digit 1; it is no pick. A pad and a touch screen have no button for
it yet. (From 2026-12-17, on E, and a pad's LB: see "Controls".) When the witch doctor falls each wizard masters both ways of its
ultimate. No new spells.

**What it needs.** Three maps (`fen.map`, `abbey.map`, `barrow.map`),
water that slows on the ground, a boss each with tests as the butcher's,
the two undead, and the chapters' sequence grown from four to seven with
the dawn at four of them. The engine needs nothing new for it, as far as
is seen.

**The save.** As the team comes into the fen the run is kept: each seat's
spells and ranks, boons, ultimate and mastery, and the team's level and
waves. The game opens on the engine's title screen with three slots;
`Continue` on a kept run starts in the fen's lead-in with each seat's kit.
A fall in the second act starts a new run at the farm, and the save stays
at the fen till the next run reaches it. The engine writes no save in a
match and cannot load one into a match yet (`docs/for-the-engine-saves.md`).

The points left to the agent, as chosen: 27 waves (act one as it was); the
barrow king as the last boss; the witch doctor ends the fen; no new spells.

## Chapter II (2026-12-19, maps built, bosses proposed)

Asked by the owner 2026-12-19: "instead of progressing in the same set of
levels, you can now progress on a totally different set, like chapter 2.
You still start from scratch, but it has new maps and new bosses. Keep
enemies the same for now." He named three places to think about: a town
with a very large fountain in its middle, a palace, and a dungeon or jail.
He asked for the maps first; the bosses below were a proposal, with
stand-ins, till he asked for them to be built the same day.

In the code a "chapter" was already one section's map (the farm, the town);
the owner's two chapters are called campaigns there, and Chapter I and
Chapter II everywhere a player reads them.

**How a run picks a chapter.** A new run opens on the farm, as it always
did, with a card over it of the two: CHAPTER I, THE COUNTRY (farm, town,
keep, crypt and on) and CHAPTER II, THE CITY (square, palace, dungeon). The
farm's lead-in waits while it is up. Each player in play votes with a click
on a panel, a pad's RT over it, and may change it till the card goes; a pip
in their robe shows on the panel. Once everyone in play has voted, the run
plays the one with the most votes, a tie going the way of the lowest seat
that voted; if `[chapters] choose` steps (thirty seconds) pass first, the
votes there are decide, and none at all is Chapter I. Chapter II loads the
square at once, every wizard at its start there, and its lead-in begins:
nothing is carried in, as the run is from scratch either way. A fall, or
either chapter's dawn, starts a new run and the card comes up again. A
player who joins while it is up votes too. Starts other than the farm's own
(`start = "..."`) have no card, and `choose = 0` turns it off.

Why a card and not a road to walk: the farm's lead-in is three seconds, the
engine's menu holds no more of a game's own items (two, the codex and the
reticle), and its title screen's slots are for saves. A card is what the
game already uses for every choice, works with the mouse and a pad, and
plays under rollback like any input.

**The chapters.** One act of three, as long as Chapter I's first act:

| Chapter | Waves | Light | The ground | It ends in |
|---|---|---|---|---|
| The square | 4 | night | a city square paved in a wide oval round a very large fountain: a stepped basin of pale stone (low: spells fly over its rim, nobody walks over it), black water that slows whoever wades (as the fen's), steps down into it at the four points, a statue of a wizard on a plinth in the middle; two avenues cross at it; houses close round it | its last wave held; the card of ultimates in the breather after it, as after the farm |
| The palace | 5 | lamplit dusk | a forecourt with two fountains and a crimson runner up its middle; the great hall, pillars, lit windows, the throne on a dais; a cobbled servants' court west, a garden of hedges and a fountain east, a lane behind the hall | the palace's boss (for now the butcher, whose fall deals the masteries) |
| The dungeon | 4 and a last one | dark | a guardroom under the stair; a long corridor lined with cells behind iron bars (low: spells go between them), each open by a gap; the warden's hall south, slabbed and pillared round a pit | the dungeon's boss (for now the lich), and its dawn ends the run |

Two ways in: the palace's dead come by the servants' gate in the west and
the garden gate in the east, as the keep's do by its front gate and
postern; the dungeon's come at both ends of the corridor and by the
warden's hall's south door, three ways. The square's come by both ends of
its east-west avenue and two lanes. The team falls back inward as in
Chapter I: the gate shuts behind them at the palace and at the dungeon's
stair.

Each chapter plays by the rules of the Chapter I chapter in its place
(`chapters::role`): the square is the farm (the ultimates after it), the
palace the town (its last wave a boss's, the masteries), the dungeon the
crypt (two hearts more, the last boss's wave of surges, the dawn). No
fourth slot and no save: those are the second act's. The undead come by
wave number as they do in Chapter I, so the square has walkers, runners and
brutes, the palace bloaters, spitters and knights from its later waves,
the dungeon archers and wraiths.

**The bosses** (built 2026-12-19, asked by the owner: "Build the bosses
next"; `regent.rs` and `jailer.rs`, `[zombie.regency]` and `[zombie.jail]`).
The stand-ins stay behind `on = false` in each.

- **The palace: the Mad Regent** rises on the dais before the throne in
  the palace's last wave, with a quarter of a wave, and its surges come as
  the butcher's do. It sits the throne till it is hurt to a half or 25
  seconds of its wave have gone (`rise_after`; bots that kept off it lost
  every run to the surges while it sat out of reach), then walks at the
  team, slow.
  - Its **decree**: every five and a half seconds it points at a wizard
    and a band 20 pixels high is marked across the floor through them,
    wall to wall but no more than 96 pixels either side, passing over a
    pillar, brightening for 1.2 seconds. Then a front of spears marches
    down it in under a second, throwing and hurting each wizard it meets,
    once. Out of the band, or the dash's guard, clears it.
  - Its **gold**: every seven seconds it throws a purse that lands by a
    wizard (the second nearest it, with two or more) and spills; for four
    seconds every undead within 64 pixels of the coins, but a wraith or
    one that stands its ground, goes to them and stands there. It pulls
    them off a wizard, or onto one who stays.
  - Its **sceptre**: a wizard within 24 pixels has it raise its sceptre
    for 0.6 s, a ring marked on the floor, then swing it round, throwing
    and hurting all in 30 pixels. A stun lowers it.
  - Its fall takes the rest, clears its bands and coins, and deals the
    masteries, as the butcher's does. Its look: a dead king in crimson and
    ermine, a gold crown that casts a warm light, a gold sceptre.
- **The dungeon: the Jailer**, the last boss, rises in the warden's hall
  with a fifth of a wave and surges, and walks at the team, slow and
  heavy, its bite throwing. A lantern at its belt.
  - Its **keys**: every eight seconds two of the cells along the corridor
    give up two dead each, who lie a moment getting up off the straw.
  - Its **chain**: at the nearest wizard it can see, 28 to 120 pixels off,
    it swings its hook for 0.8 s, a dashed line drawn from it to them,
    closing up and following them, then throws it straight and fast. A
    wizard it catches is dragged at it and hurt. A step off the line as it
    flies, or the dash, clears it. A stun ends a swing.
  - The **flood**: hurt to 40% it opens the sluice and the corridor's
    floor turns to water that slows, as the fen's, for the rest of the
    fight.
  - Its fall is the dawn and the end of Chapter II.
- **The square** ends in a plain last wave for now. A boss there would
  be the first of the run; if wanted, the **Fountain's Drowned**, a
  bloated thing that rises out of the basin and pulls the water's slow
  over the square around it, fits the map.

Bots through Chapter II (`chapter_two_by_bots`, 12 seeds a row, none
stuck), the bots stepping out of a marked band, away from a raised
sceptre and dashing off a hook in flight, and aiming at a boss in reach
first: one bot reaches the dawn 2 of 12, two 4, three 8 and four 11.
With the stand-ins it was 0, 1, 5 and 7 of 8. The engine needed nothing
new.

## High ground and Chapter III (2026-12-20, built)

Asked by the owner 2026-12-20: "add a second layer of elevation to some
maps. You can shoot at enemies at lower or same elevation, but not those
one elevation up." And a Chapter III of one map for now, "maybe like a
bridge over water and a small hill", to try it out.

**Levels.** A map's cells are ground (level 0) or high ground (level 1),
read from their kind (`heights.rs`): `hill` and `deck` are high, `slope`
and `ramp` are the ways between and count as both, and `cliff` and
`parapet` are the edges, solid, so a body comes up and down only by a
ramp. Nothing about levels is kept in the state; a map with none of these
kinds plays as it did. A body's level is the cell its feet stand in.

**The rule.** What a wizard casts reaches what stands on its level or
below, never a level up: from the hill or the bridge every spell reaches
the ground below, and from the ground none reaches up. It holds for every
spell and ultimate, by the level the caster stood on as it cast:
- A bolt from below bursts on a cliff or a parapet, and on high ground it
  flies up a ramp onto; one from above flies down over them, as over a
  fence.
- What lands or lies on the ground (an orb, a pot's fire, chains, ice, a
  meteor, a tempest, a rift) reaches no higher than where it was thrown
  from, and no higher than the ground it lands on: thrown up onto the hill
  from below it lands and hurts nothing there; thrown down from the hill it
  hurts what stands where it lands, and not the hill's edge round it.
- A blast round the wizard (the nova, the blizzard, the quake, holy
  ground, a ward's shatter, blink's burst where it lands) reaches what
  stands on its level and below.
- Spells that help wizards (haste, ward) reach teammates on any level.

The undead are held to it too, the agent's defaults: a spitter's bile, a
bone archer's arrow and the lich's hexes reach no wizard a level up, and a
spitter or an archer does not aim at one; from high ground they reach down
over the edge. A bite, and a lunge's bite, reach only a wizard on the
biter's own level (a ramp meets both). The undead climb by the ramps, as
the wizards do, by the same paths they find round walls (from 2026-12-21
some go over the edges too: "Over the edges").

**How heights read.** The hill's top is a lighter grass, its edge a rim of
grey rock lit along the top-left, and its south side a cliff face of rock
over a dark foot; it casts a shadow onto the ground below. The bridge's
deck is dressed stone between two parapets, with its ramps at each end,
and casts its shadow onto the river.

**Chapter III, the crossing.** The card at a new run's start has a third
panel, CHAPTER III, THE CROSSING. One map, at dusk: a river (too deep to
wade as first built; waded slowly from 2026-12-21) runs across the
middle under a stone bridge, four cells wide, a level up; a ford of
shallows in the west can be waded slowly, as the fen's water. On the south
bank east of the bridge stands a small hill, a level up, one slope up its
west side toward the bridge. The team starts on the road south of the
bridge; the dead come from the woods to the north (three gates) and by a
lane from the south-west. It plays by the crypt's rules (`chapters::role`):
its first breather deals the ultimates, every wizard has two hearts more,
it holds 5 waves (`[chapters] crossing`), then the lich rises in the middle
of the bridge and its fall is the dawn and the end of the run, as the
dungeon's is. The lich is the agent's stand-in: on the bridge it reaches
everything, and only a wizard on the bridge or the hill reaches it.

Bots (8 seeds a row): one wizard reaches the dawn 4 of 8, two 8, three 8,
four 6; none stuck; a wizard stands on high ground about 80 to 145 seconds
of a run. The bots were taught to aim past what they cannot reach, not to
shy from undead on another level, and to go up after the nearest out of
reach when nothing else is near; they hold the bridge's south end.

## Over the edges (2026-12-21, built)

Asked by the owner 2026-12-21, on the way to a Chapter III of objectives
(close a gate and hold it, escort a cart): "an enemy who can climb
elevation", wizards dashing "from higher elevation to lower (not vice
versa)", "enemies jumping down", and of the crossing, "we should allow
moving in the water, but it should be slow. It doesn't really look like it
is inaccessible." The objectives are not built; this is the movement they
will stand on.

**The river is waded.** It is no wall now. Deep water (`heights::DEEP`, the
kind `river`) slows what wades it to `[chapters] deep` of its walk (0.4),
wizards and the dead alike; the ford's shallows stay at `[chapters] water`
(0.6), so the ford is still the quicker way over on foot and the bridge the
quickest. The hill's cliff now goes all round it: its north side stood open
to the river while the river was a wall.

**A dash goes down, never up.** A dash that runs into the edge of the high
ground the wizard stands on, a cliff or a parapet, carries on over it and
lands on the ground below, if clear ground lies within `[wizard.dash] drop`
pixels (30, enough for the hill's cliff two cells thick) with nothing
between but the edge. From the ground a dash stops at an edge as at any
wall. The wizard is in the air for the few steps it takes, drawn in a small
arc, and nothing hurts or throws it till it lands; then the dash's wait
runs as after any dash. Off the bridge it lands in the river. Only a dash
does it: a walk, a knock-back and a throw stop at the edge.

**Blink the same** (the agent's, for the one rule): it lands on the
caster's level or below, never a level up. Before, it landed anywhere a
walk could have reached, the hill's top from under its cliff too.

**The light dead come down after you.** Walkers, runners and ghouls
(`Kind::goes`) whose way to a wizard is shorter over an edge than round by
the ramp go over it: straight to the cell below at `[zombie.climb]
drop_speed`, in an arc, then stand `land` steps (half a second) where they
land, biting nothing and open to a hit. Brutes, knights, bloaters,
spitters, archers and the bosses go round. Without this a dash down would
be free: lead the dead up the ramp, hop off, and they walk back round.

**The ghoul**, an eleventh kind: thin, bare, on all fours, quicker than a
walker (24) with less health (0.7). It climbs an edge where its way to a
wizard is shorter that way, `[zombie.climb] steps` (50) to a cell of edge,
hand over hand on the face. A hit as it climbs, from above or below, knocks
it off: back where it started, stunned `fall_stun` (a second). It comes
only on a map with edges, from that map's wave 2, a fifth of a wave growing
to three tenths. High ground was safe from all but what walked up the
ramp; a ghoul is why it is not.

**How the dead find their ways there.** On a map with edges the dead no
longer use the engine's distance field, which counts every step as one and
has no one-way steps. `heights::ways` finds the cheapest way instead: a
step costs as much more as the ground slows it, so the dead take the bridge
when it is near and wade when it is far; a drop is a step for the kinds
that drop, and a climb for the ghoul, each costing a little more than the
cells it crosses. One field for each way of taking an edge that some
zombie on the map has, three at most. A map with no edges plays as it did,
to the step.

Open: whether the dead that drop should be more or fewer kinds; whether a
wizard may be thrown off high ground; the ghoul's numbers, the agent's and
seen only by bots; and what three fields cost a frame under rollback, not
yet measured over a link.

## Objectives (2026-12-21, built)

The owner asked for a Chapter III "more about objectives than just bosses":
"close this gate and hold it, or escort this cart to destination". Three
are built, all on the crossing, in `objectives.rs`.

**What a task's wave is.** A boss's wave with no boss. It starts with
`[objectives] wave_share` of a wave (the whole of one), and then the dead
come in surges at the gates till the task is done: `[objectives.surge]`,
0.15 of a wave every five seconds with 0.6 of a wave the most on the map,
thicker and oftener than a boss's, since there is no boss to fight. Then no
more come, and the wave is held once the map is clear. Killing does not
end it and waiting does not either: only the task does. A task is never
lost, only slowed, so the one way to lose is still the team falling. That
is the agent's choice and open: a task that can be failed (a cart that is
broken, a beacon put out for good) needs something to happen after, and
the game has only the fall.

**The beacon** (the crossing's wave 2). A cold stack of logs stands on the
hill. A wizard who is up, on the hill within `beacon_near` of it, lights
it a step a step, to `beacon_hold` (40 seconds); with no one there it
burns down a step every `slip` steps (half as fast). More wizards there do
not light it faster, so the rest are free to fight below. It is the high
ground's own task: hold the hill, with the ghouls climbing it and the
walkers on its slope.

**The gates** (wave 4). Each gate has a winch a little inside it. A wizard
up within `gate_near` of a winch turns it, `gate_turn` steps (8 seconds)
to shut; left short of that it slips back. A gate shut stays shut for the
wave and none come in by it, so the dead come thicker at the gates still
open, and the last winch is turned in the thick of them. All shut, the
task is done. The gates open again for the next wave. A team may split
over the four or go round together.

**The cart** (after wave 5, in place of the lich). A cart stands on the
south road from the chapter's start. In its wave it rolls up the road and
over the bridge, at `cart_speed` (4 pixels a second, most of a minute if
nothing stopped it), while a wizard who is up walks within `cart_near` of
it on its level, and it stops while one of the dead is within `cart_block`
of it. Over the river, at the north end of the road, the dead fall where
they stand and the dawn comes: Chapter III is won. `[objectives] cart =
false` has the lich end the crossing again, as `[zombie.regency] on` does
for the Regent.

A wizard under the bridge is not beside the cart on it, and the dead in
the river do not stop it: beside and at are by level, as bites are.

**What a seat sees.** A banner as the wave starts with the task's name and
what to do; the top bar with how far along it is (the beacon's seconds,
the gates shut of how many, the cart's share of its road) in place of the
count of the dead; a gold ring on the ground to stand in, which beats
while someone does (the cart's turns red while the dead stop it); a bar
over the place; an arrow at the screen's edge to it when it is off the
screen, to the nearest winch still to turn; the beacon's fire growing as
it is held, and its light over the hill once lit; a lantern's light on the
cart. A horn as a task starts, the gate's own sound as one shuts, and the
dawn's as the cart comes home.

**Starts.** `beacon`, `winches` and `cart` begin each task's wave on the
crossing with two wizards.

**By bots** (`chapter_three_by_bots`, sixteen seeds a size, the bots
walking to each task and keeping in its ring): the dawn 14, 16, 16 and 16
times of 16 for one to four wizards, where the lich at the crossing gave
13, 15, 15 and 16. With the first numbers (half a wave, a boss's surges,
quicker tasks) no bot lost a heart to a task. The bots kill what nears the
cart before it stops it, so they say little of how the cart feels.

Open: whether a task should be able to fail; whether the lich should come
back as Chapter III's last wave with the cart before it, once there are
more maps; the numbers, all the agent's and seen only by bots; whether a
lone wizard should have fewer gates to shut; more tasks (a ritual to break,
a survivor to bring in) and maps made for them.

## The second playtest (2026-12-16, built)

What the owner asked after playing through the second act, and what was
built of it (AGENTS.md has each as settled):

- **The card's guard and the ready time.** A wave's last zombie is often
  shot at with the button held or clicked fast, and the card came up under
  the click. A card now takes no press for its breather's first `[picks]
  guard` steps (two thirds of a second), and is not lit under the mouse
  till then. The breather holds for a pick as before, and while it holds,
  its count is kept at `[picks] ready` (five seconds) at least, so whoever
  picks last still has those to swap slots before the wave.
- **Two hearts more from the crypt.** The owner found the lich a little
  hard. Of stand-ups of a wizard's own, retries of the chapter and hearts,
  the owner chose hearts: `[wizard] later_hearts` from `later_from`, the
  crypt, as a wizard's most. The fall takes it with the chapter.
- **The kit.** Every seat starting with firebolt, frost orb and nova made
  every run open alike. The bottom tier of `[picks] kit` is six spells
  with no upkeep of their own; a seat is dealt one fired spell of it for
  the left button, so it can always shoot, and two others at random. It is
  drawn from an rng of its own off the world's, so the waves' rolls do not
  change with it, again at each fall.
- **Support spells.** Chains (lobbed, earth): a circle where it lands that
  holds every zombie in it where it stands, for four seconds, and the dead
  that walk into it while it lasts. Held is not stunned: a held zombie
  still bites and spits what is in reach, but neither walks nor lunges, so
  chains buy room and a stun buys safety. No boss is held. Tremor holds
  longer, Reach widens it, Twin throws two. Haste (a blast, storm): the
  wizard and the teammates up within reach walk 40% faster and their waits
  run half again as fast, for five seconds; it does no damage, so Power
  does not fit it, and Arc has nothing to add to.
- **Blink.** Its guard was the hurt guard, which makes the wizard flicker
  as a hurt does: the landing read as a hurt. It is now the dash's, which
  does not, for half a second from the cast. Its burst stays, damage and
  throw: it is what clears the landing.
- **The farm's wheat burns.** A firebolt's end, a fire pot's or a meteor's
  burning ground, and the breath's far end light the cells of wheat they
  land on. A fire burns six seconds, catches the wheat beside it at odds
  every while, sets the undead in it burning and leaves stubble that never
  burns again. The wizards are not hurt by it: the fields are a thing to
  use against the first waves, not a danger. Its rolls are a hash of the
  cell and the step, apart from the world's rng.
- **The reticle.** Asked of the Esc menu, which is the engine's; until it
  takes a game's items, the codex has an AIM page of three, a cross, a dot
  and a ring, the seat's own and kept across runs.
- **Numbers.** The dash a fifth farther, the butcher's charge a fifth
  faster, the witch doctor at 30 walkers' health from 22, its push 10% of a
  wave from 25%, its surges 40% of the lich's, and a drum every nine
  seconds besides those at a half and a quarter; an arrow at the screen's
  edge in the bosses' violet to a boss off the screen; the abbey's
  gravestones no longer solid. With the two hearts more, the lich a little
  harder, asked by the owner untested: 34 walkers' health from 30, a cast
  every 90 steps from 100, five of the dead raised from four.
- **Q and E.** The ultimate on Q and the fourth slot on E need letter keys
  in `Input`, which the engine does not give: asked in
  `docs/for-the-engine-controls.md`. Done 2026-12-17: see "Controls".

## The look of the HUD and the crowd (2026-12-21, built)

Asked by the owner: "do a pass on the visuals. anything you think can be
improved on". The maps, the light and the spells were left as they were; what
read worst was the HUD and a crowd of one figure. The choices are the agent's.

- **Icons** (`icons.rs`): ten pixels square, one each for the fourteen
  spells, the five ultimates, the upgrades, the boons and the campaigns, drawn
  in the four colors of a glow, so an upgrade's takes the glow of the spell it
  goes on. A mastery shows its ultimate's. They are rows of text in code, not
  sprites, since the glow colors are not in the palette.
- **A spell's button** is beside its square: a mouse with its left or right
  button lit, or the name of what it is bound to. The bar of keys shows only
  between waves and under the codex (2026-12-27, asked by the owner).
- **A slot's square** is its spell's icon: in color when ready, gray while it
  comes back, the color rising from the bottom.
- **The top line** gives way to the teammates' hearts: where both do not fit,
  only what follows its first double space is shown.
- **Arrows at the screen's edge** are solid darts edged in ink, kept clear of
  the slots, the words in the corner and a boss's health (`arrow_room`).
- **A boss's health** is one function for all six bosses, on a band of ink,
  with a notch at each quarter.
- **Walkers** wear one of three looks by their id. They differ in dress alone,
  and nothing in the rules tells them apart.
- **A heap** is left where one of the dead goes down, for as long as its dust
  flies. It is worked from the dust's burst, so the world keeps nothing for it.

## The look of the maps (2026-12-21, built)

Asked by the owner: "can you do a pass on the mapse? this could be layout,
"tiles", ect". The choices are the agent's, and open. What read worst was
large bare floors of one stone, ruler-straight tracks and empty banks. The
barrow's cells were left as they were, and no gate, start, torch place of a rule or boss
place moved.

- **Props**, five kinds every map may use (`farm.map`), all solid and none low
  (`spells::LOW`), so they stop a spell and throw a shadow: an oak three cells
  square, a hay mound two square, a market stall four by two, a crate and a
  barrel a cell each. One of more than a cell is one sprite hung on its top
  left cell, so two of a kind never touch (`tests/looks.rs`). They stand
  against walls or with two cells clear, for two of the dead to pass.
- **Ground**: the lanes' cobbles are larger and darker and the streets'
  flagstones calmer, so a street shows from a lane. Flowers, leaves, weeds,
  pebbles, puddles and mushrooms lie on it, and stop nothing.
- **The farm's stone wall** has a lit lip, courses on its face and three
  versions, on every map it runs round.
- **Layouts**: the farm's track winds and leads to the way on, which it did
  not reach; the crossing's roads wind and meet at the ford, with oaks on the
  banks; the keep's yard has a flagged ring and roads to its gaps, and crates
  in its corners, where the owner found it easy to camp; the crypt's chapels
  hold tombs.

## Achievements (2026-12-25, built)

The engine's A206: the player's window says each over the picture as it is
earned and keeps it, and the launcher shows it to their friends. The owner took
eighteen of the twenty-four proposed. `achievements.rs` has them, each a
question asked of the world for one seat. What is less than plain in them:

- **Bosses, a wave held and the dawns** are the team's: whoever is in the
  match as it happens has them. The Mad Regent's fall sets `butcher_down` as
  the butcher's does, so the chapter's campaign tells the two apart.
- **`lich_down`** also holds all through the second act, so a run kept at the
  fen before there were achievements gives it.
- **`butcher_wall`** is the wizard's the butcher charged at, and only if the
  charge did not hit them on its way.
- **`chained_fire`** is whose fire it is, in anyone's chains.
- **`helping_hand` and `last_heart`** go with the player and not the seat
  (`Seat::helped`, `Seat::helped_on_last_heart`), so one who takes a seat after
  a helper has their own to earn. `stood_up`, the run's tally, stays the
  seat's. The last heart is the one the helper had as the friend stood, though
  the wave end on that step and give the hearts back.
- **`fire_and_ice`** is both wizards': the one whose snow lies over the
  frozen zombie and the one whose fire burns it.
- **`six_kinds`** counts the wizards in play and those who left after a pick
  this run, so a friend who leaves does not take their kinds away. An empty
  seat's kit, dealt as a run starts over, is nobody's. One wizard holds five
  at most.
- **`never_down`** is `Seat::never_down`: set for each wizard in play as wave 1 begins, and
  lost by going down, by leaving, or by the run starting over. Any chapter's
  dawn will do, the lich's too. A run loaded at the fen does not count.

Bots that try for none of them (`tests/balance.rs`, `achievements_by_bots`, six
runs of each chapter for one, two and four wizards) earned all eighteen between
them, `true_dawn` in one run. Five burning in chains came up in ten of eighteen
runs of Chapter I and the most was 68, so five stands. `never_down` is easier
than was thought: in Chapter III every run of bots earned it, in under five
minutes. Left as the owner picked it.

## Controls

From 2026-12-17, when the engine gave a game actions of its own (its A180,
pinned at 56a0c10) and the owner said the game could take them:
`src/controls.rs`, tested in `tests/controls.rs`.

| Does | Keyboard and mouse | Gamepad |
|---|---|---|
| Walk | WASD or the arrows | left stick or d-pad |
| Aim | the mouse | right stick |
| First slot | left button | RT |
| Second slot | right button | LT |
| Third slot | Space or Z (`a`) | A |
| Fourth slot (second act) | E, or 1 as before | LB |
| Ultimate | Q, or the middle button | RB |
| Dash | Shift | X |
| Codex | Enter or Tab | Y, or Start |
| Reticle | the Esc menu | the menu |

- Everything but the walk, the third slot and the dash is an action of the
  game's, so the engine's `Controls` page lets a player put it on another
  key; the third slot stays `a` and the dash Shift, which that page rebinds
  as buttons. The game reads the actions and never a key, and a hint names
  each by its mark (`{ult}`), shown as `Q` or `RB` for the device in hand.
- The left mouse button still clicks a card's panel, a slot's square and a
  page of the codex wherever the first slot is bound; the first slot's
  button, a pad's RT, clicks them too.
- The right stick aims while it leans, as far from the hand as it leans,
  from 24 pixels at the least lean to 88 at the whole throw
  (`[wizard.stick]`): a lobbed spell lands there. Let go, the aim stays
  where it was beside the wizard. The mouse moved or clicked takes the aim
  back. With a card up, the codex open or between waves, when two slots'
  squares may be swapped, the stick moves a cursor over the screen instead,
  150 pixels a second at the whole throw, and RT clicks. In a wave it aims.
- The menu Esc opens lists two of the game's own: `Codex`, a page read while
  the game is paused (see "The codex"), and `Reticle`, which closes the menu
  and turns the seat's reticle to the next of the three. The AIM page of the
  codex that Enter opens still chooses one too.
- X (`b`) casts nothing now, nor a pad's B. A touch screen has no button
  for an action yet (the engine's A182).

## Open questions

| Question | Default built |
|---|---|
| How many waves a chapter | 3 on the farm, 4 later |
| Does a lone wizard get a free stand-up | yes, one a chapter (`[wizard] lone_stands` 1, 2026-12-21, the agent's number when the owner asked for solo balance); 0 is none |
| How big is a wave for one wizard alone | three quarters of one wizard's (`[waves] lone` 0.75, 2026-12-21, the agent's number); with the stand-up one bot gets as far as two do (`docs/playtests/2026-12-21-solo.txt`); not yet played by a person, and the second act not tried alone |
| Can a wizard swap which slot a spell is in at a breather | not in M2: a new spell goes where the player says |
| Does a run end after the crypt, or go on endless | ends in the dawn when the lich is down (built); `crypt = 0` is endless |
| Does friendly fire hurt | no |
| Do picks show for the others to see | yes, as a line in the HUD |
| Does the codex show the undead not met yet, the lich too | yes, all of them, from wave 1 |
| Is there a tree of skills beside the picks | no; see "The codex" for why not yet |
| How much of a wave comes with the lich | a push of a fifth as it rises (`[zombie.cast] wave_share` 0.2), then a surge of 12% of a wave every ten seconds, never more than 35% on the map (`[waves.surge]`), till it falls (2026-12-16, asked by the owner after losing to it twice) |
| Is Twin too strong beside Power | from 2026-12-21 each bolt or orb is a fifth weaker a rank; bots with random kits find the two even |
| Are the spells even with each other | nearer from 2026-12-21, by bots with random kits (`docs/playtests/2026-12-21-spells.txt`): the fired spells are still the best and the close ones the worst, which people may play better than bots |
| Should wind have an ultimate, and is a slam worth aiming for | none yet; the agent's numbers, not played by people |
| Do two wizards get help in the keep and the crypt | no; bots fall there, much of it to bile (playtest step 21) |
| Should the ultimates be upgraded, or swapped later in a run | upgraded once: a mastery of two when the butcher falls (2026-12-16); never swapped |
| Chapter II's bosses: the Mad Regent in the palace, the Jailer in the dungeon, one on the square at all | the Regent and the Jailer built as proposed (2026-12-19, asked by the owner), with a time on the Regent's throne the agent added; a plain last wave on the square, open ("Chapter II") |
| Are Chapter II's bosses' numbers right | as built and seen only by bots: two reach the dawn 4 of 12, four 11 of 12; not yet played by a person |
| How a run picks Chapter II | a card at a new run's start, voted on; ties to the lowest seat that voted; 30 s and no votes is Chapter I |
| Is the lich fair to fewer than four | a table by the wizards in play, `[zombie.cast] team` 0.8, 0.7, 0.8, 1 (2026-12-21, the agent's numbers when the owner asked): the share of its health, its wave and the dead it raises at once; bots that aim at it first then beat it about three fights of four at every size, where one to three won one in five (`docs/playtests/2026-12-21-lich.txt`); not yet played by a person. The other bosses have no such table: in Chapter II two bots reach the dawn 7 runs of 16 and four 16 |
| What comes after the lich | a second act to a bigger last boss (2026-12-16); its chapters and boss are to be settled with the owner |
| Is the crossing's river a wall | no (2026-12-21, asked by the owner): waded at 0.4 of a walk, the ford at 0.6; the dead wade it too, and take the bridge when it is nearer by their own reckoning ("Over the edges") |
| Can a task be lost | no (2026-12-21, the agent's default): the dead keep coming till it is done, and the team falling is the only loss |
| What ends Chapter III | the cart over the bridge, in place of the lich (2026-12-21, the agent's choice; `[objectives] cart = false` has the lich back) |
| May a wizard go down off high ground | by a dash, over a cliff or a parapet, never up (2026-12-21, asked by the owner); blink is held to the same, the agent's |
| Do the dead follow a wizard down | walkers, runners and ghouls drop and stand half a second where they land; the rest go round (the agent's split) |
| What reaches a wizard on high ground besides the ramp | the ghoul, which climbs an edge and is knocked off by a hit (2026-12-21); its numbers are the agent's |
| Do the undead keep to the high-ground rule | yes (the agent's default, 2026-12-20): bile, arrows and hexes reach no wizard a level up and are not aimed at one; from up high they reach down; a bite reaches only its own level |
| Do blasts round a wizard (the nova, the blizzard, the quake) keep to it | yes, by the caster's level: they reach down off the hill's edge, not up it |
| What lies on the ground (fire, ice, chains, a rift) thrown down from the hill | reaches only the ground it lies on, not the hill's edge in its reach |
| Does a ramp count as high ground | as both: from a ramp a wizard reaches up, and from below it is reached |
| Does the bridge count as high ground over the river | yes, its deck is a level up; the river is deep and stops bodies but no spell |
| Can the undead climb | yes, by the ramps and the slope only; the cliff and the parapets stop them |
| Chapter III's end | five waves, then the lich on the bridge as a stand-in boss; its dawn ends the run |
| Is Chapter III's crossing too easy | bots reach its dawn 4, 8, 8 and 6 of 8 for one to four; its waves are the run's first five, with no picks banked |
| Should a spell thrown up at the hill burst on the cliff's face rather than land on top | it lands and hurts nothing up there, as built |