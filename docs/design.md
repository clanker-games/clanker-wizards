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
- **Cast** by `b` (X) or the middle mouse button, a press and not a hold,
  when its wait is over. Its wait runs on a timer from the cast; it is ready
  when chosen and at the start of each chapter, as a new map brings each
  wizard in fresh. Its square on the HUD is a fourth, apart from the three,
  filling as it comes back.
- **No upgrades** fit them, and they are dealt on no other card: what one
  does is the tuning's alone, so it is the same for every wizard.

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
| Twin | fired and lobbed | one more bolt in a narrow fan, or one more orb beside the first | 2 |
| Pierce | fired | goes through one more zombie | 3 |
| Burning | fire | what it hurts burns for three seconds more | 3 |
| Deep chill | frost | its slow is longer and slower | 3 |
| Arc | storm | jumps to one more zombie | 3 |
| Force | arcane | throws back harder and farther | 3 |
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
  game adds nothing to it, so the codex is the game's own screen.
- It is the seat's own, on its own picture: the match goes on for the
  others, and for the reader, whose wizard stands where it is and casts
  nothing. A hit on that wizard shuts it, so nobody reads through a bite. One
  who watches a wave they came late to may read while they wait.
- Four pages, a list on the left and what the chosen row says on the right:
  the ten spells (a stage where it is cast, then what it does, its numbers
  and the upgrades that fit), the twelve upgrades (what a rank adds, the most ranks, what it fits,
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
them with it when it goes down, and the run ends in the dawn:

| Zombie | Chapter | What it does |
|---|---|---|
| Walker | from 1 | slow, walks at the nearest wizard, lunges when near |
| Runner | from 2 | fast and thin, few hearts |
| Brute | from 2 | big, slow, many hearts, knocks a wizard back |
| Spitter | from 3 | stops at range and lobs bile that lands where you stood |
| Bone knight | from 3 | armored in front, hit from the side or behind |
| Lich | chapter 4 | the last wave: raises the fallen and casts back |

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

## Open questions

| Question | Default built |
|---|---|
| How many waves a chapter | 3 on the farm, 4 later |
| Does a lone wizard get a free stand-up | no; `[wizard] lone_stands` (0) turns it on, a number a chapter |
| Can a wizard swap which slot a spell is in at a breather | not in M2: a new spell goes where the player says |
| Does a run end after the crypt, or go on endless | ends in the dawn when the lich is down (built); `crypt = 0` is endless |
| Does friendly fire hurt | no |
| Do picks show for the others to see | yes, as a line in the HUD |
| Does the codex show the undead not met yet, the lich too | yes, all of them, from wave 1 |
| Is there a tree of skills beside the picks | no; see "The codex" for why not yet |
| How much of a wave comes with the lich | all of one (`[zombie.cast] wave_share` 1); at 0.5 three bots beat it (playtest step 19) |
| Is Twin too strong beside Power | as dealt (weight 2, a whole spell more a rank); bots find it the best pick (playtest step 23) |
| Are holy ground and the thunderhead even with the rest | as built; bots find holy ground the strongest and the thunderhead the weakest (playtest step 22) |
| Do two wizards get help in the keep and the crypt | no; bots fall there, much of it to bile (playtest step 21) |
| Should the ultimates be upgraded, or swapped later in a run | no: one chosen when the farm is held, kept for the run, the same for every wizard |