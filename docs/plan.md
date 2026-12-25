# Clanker Wizards: plan

## Status

- Done (2026-12-25, picked by the owner from a page of twenty-four): eighteen
  achievements, `src/achievements.rs`, and `docs/design.md` "Achievements" for
  what each asks. `tests/achievements.rs` earns each and tries what comes
  close to it; `tests/rollback.rs` has four clients over a late, lossy link
  each earn their own, on the frame `sim` gives. Not in a release yet. Not
  checked: one earned by a person in a match, in a window.
- Mended (2026-12-21, found by the owner playing alone: three idle wizards
  that never readied): the engine's window steps a run played alone with the
  other seats holding nothing (`Input::NONE`), and the game took only
  `Input::AWAY` for a seat no one plays, so every run played alone in a
  window was a run of four, its waves sized for four and `lone` and
  `lone_stands` never met. A seat now comes in with its player's first input
  (`wizards::arrive_and_leave`), a save made with the idle three among them.
  `tests/solo.rs`; `controls::IDLE` is a player there and doing nothing. The
  bots always played with the others away, so their numbers stand; what the
  owner found playing alone before this was found against waves for four.
- Built, not yet played in a window (2026-12-21, asked by the owner: "can
  you do a pass on all spells?", and for wind in place of poison): a sixth
  glow, wind, with gust and tornado, the slam of what wind throws, the
  upgrade Slam, and Force's throws slamming too. `docs/design.md` "The wind"
  has it; `tests/wind.rs`. Every spell's numbers were gone over by bots with
  random kits (`docs/playtests/2026-12-21-spells.txt`): from the best spell
  to the worst was 1.41 waves of a run, and is 1.01. Two faults found on the
  way and mended: a burn lit again before its first tick never hurt, and the
  codex's stage cast nothing in play from 2026-12-19. Open: every number, till
  people have played them; an ultimate of wind; and whether the fired spells,
  still the best for a bot, are as far ahead for a person.
- Built, not yet played in a window (2026-12-21, asked by the owner: "can
  you do a pass on the mapse? this could be layout, "tiles", ect"): oaks,
  hay, market stalls, crates and barrels as solid props on eight of the
  eleven maps, small things on the ground, new stone for the farm's wall,
  tombs in the crypt, winding tracks on the farm and the crossing, and a
  yard with roads and filled corners in the keep. `docs/design.md` "The look
  of the maps" has it; `tests/looks.rs`. Drawn whole by day and lit. Bots on
  the old maps and the new, twenty runs of Chapter I a size (half with no
  picks): waves held on average 11.8, 11.4, 12.0 and 13.0 before for one to
  four, 11.6, 11.3, 12.2 and 12.8 after. Three seeds a size of Chapters II
  and III on the new maps stuck nowhere, and one run of four reached the
  true dawn. `the_storm_keeps_its_invariants` now asks the most bolts in
  flight and not the last frame's, which sat on its limit. Open: whether the
  keep's corners are still camped, and how the props play with people.
- Built, not yet played in a window (2026-12-21, asked by the owner: "do a
  pass on the visuals"): icons for every spell, ultimate, upgrade, boon and
  campaign (`icons.rs`) in the slots and on the cards, a top line that gives
  way to the teammates' hearts, hearts and little wizards in the top bar,
  solid arrows kept off the words and a boss's health, one health bar for
  all the bosses, three looks of walker, and a heap where one of the dead
  goes down. `docs/design.md` "The look of the HUD and the crowd" has it;
  `tests/looks.rs`. Drawing only, but for the dust as the Jailer's hook
  catches a wizard, which is now earth's and not the dead's green. Open: how
  the icons and the heaps read in motion at the window's size.
- Built, not yet played in a window (2026-12-21, asked by the owner: "start
  objectives", after "i want to have the act more about objectives then
  just bosses"): three of the crossing's waves have a task
  (`objectives.rs`, `[objectives]`). A task's wave starts with a whole wave
  and then comes in surges of its own (`[objectives.surge]`) till the task
  is done, and is held once the map is clear; a task is never lost, only
  slowed. Wave 2, the beacon: a wizard on the hill by it lights it in 40
  seconds, and it burns down left alone. Wave 4, the gates: each of the
  four is shut by 8 seconds at its winch and lets none in after. After wave
  5, the cart, in place of the lich: it rolls up the road and over the
  bridge while a wizard walks beside it and stops while the dead are at it,
  and over the river is the dawn. Each has its banner, its line in the top
  bar, a ring to stand in, a bar, an arrow to it off the screen, and its
  light; the beacon and the cart have sprites of their own. Starts
  `beacon`, `winches` and `cart`. `docs/design.md` "Objectives" has it.
  Tests in `tests/objectives.rs` (its ignored `pictures_of_the_objectives`
  with `SHOTS=dir`). The bots walk to each task and keep in its ring
  (`chapter_three_by_bots`, with `WATCH=30` a line every thirty seconds):
  sixteen seeds a size, the dawn 14, 16, 16 and 16 of 16 for one to four,
  none stuck. Engine untouched. Not checked: play in a window; whether a
  person finds any task fun, fair or clear; the cart stopped by the dead in
  earnest, since the bots kill what nears it; a match over a link with a
  task on (its state is in the world, and its waves are stepped twice in
  the tests, but no rollback test plays one). The numbers are the agent's.
  Next: the owner's play of the three; then more tasks and maps for
  Chapter III, and whether a task may be failed.
- Built, not yet played in a window (2026-12-21, asked by the owner on the
  way to a Chapter III of objectives: "start with edge movement", and "we
  should allow moving in the water, but it should be slow"): going over the
  edges of high ground, on the crossing. The river is waded at `[chapters]
  deep` (0.4 of a walk; the ford 0.6), and the hill's cliff goes all round
  it. A dash into the edge of the high ground a wizard stands on carries
  over it to the ground below, never up (`[wizard.dash] drop`), and blink
  lands no level up. Walkers, runners and ghouls drop down after a wizard
  and stand half a second where they land; the rest go round. The ghoul, an
  eleventh kind (`Kind::Ghoul`, `[zombie.ghoul]`, `[zombie.climb]`), climbs
  an edge and is knocked off by a hit; it comes only on a map with edges,
  from its wave 2, and has its page in the codex. On a map with edges the
  dead find their ways by `heights::ways`, where water costs as it slows
  and the edges are ways for the kinds that take them. `docs/design.md`
  "Over the edges" has it. Tests in `tests/edges.rs` (its ignored
  `pictures_of_the_edges` with `SHOTS=dir`, and `what_the_ways_cost`).
  Bots through Chapter III, sixteen seeds a size: dawns 13, 15, 15 and 16
  of 16 for one to four, where they were 13, 16, 16 and 16; none stuck. Two
  Chapter I bot runs are the same to the line as before it. A field of
  ways costs 85 microseconds on the crossing where the engine's cost 60,
  and there are up to three a step. Engine untouched. Not checked: play in
  a window; how the hop, the drop and the climb look in motion (seen only
  in stills); a frame's cost with three fields under rollback over a link;
  whether a person finds the ghoul fair. The bots neither dash down nor
  knock ghouls off on purpose. Next: the objectives (a cart escorted over
  the bridge, a gate shut and held, the hill held).
- Built, not yet played in a window (2026-12-21, asked by the owner: "Start
  on the lich"): a smaller team meets less of the lich. `[zombie.cast] team`
  is the share a team of one, two, three and four meets of its health, of
  its wave (the push, the surges and the most on the map) and of the dead
  it raises at once: 0.8, 0.7, 0.8 and 1. It holds wherever the lich rises,
  the crossing's bridge too. The bots were taught to strike the lich first
  when it is in reach, as they do Chapter II's bosses (`LICH_AIM`, 0 for
  the old bot): they had only hurt it by what spilled onto it. Bots
  (`docs/playtests/2026-12-21-lich.txt`, forty seeds a size): of the fights
  met, one to four beat it 1 of 21, 2 of 21, 6 of 33 and 27 of 39 at
  fd67aaf; with the aim alone 4, 4, 14 and 32; now 16, 14, 24 and 32 (76,
  67, 73 and 82%). Four wizards' runs with the old bot are the same to the
  row as before. The balance file prints each lich fight (`lich:` lines)
  and has `LICH_TEAM`, `SURGE` and `SURGE_MOST`. Tests in `tests/lich.rs`
  (`a_smaller_team_meets_less_of_the_lich`). Engine untouched. Not checked:
  play in a window; the second act past the lich with fewer than four; the
  other bosses, which have no such table (Chapter II's dawns by bots 9, 7,
  11 and 16 of 16 for one to four); and why two bots meet the lich no more
  often than one (21 of 40, three 33, four 39).
- Built, not yet played in a window (2026-12-21, asked by the owner: "Start
  solo balance"): a wizard alone meets three quarters of a wave (`[waves]
  lone` 0.75, coming in over the same time; a boss's health is not cut) and
  stands up by themselves once a chapter (`[wizard] lone_stands` 1, built
  2026-12-15 and off till now). Both hold only for one wizard in play, so
  nothing two or more meet is changed. Bots
  (`docs/playtests/2026-12-21-solo.txt`, twenty seeds of Chapter I, sixteen
  of II and III): one bot held a middle of 9 waves, was past the keep 4
  runs of 20 and met the lich once; now 14, 17 of 20 and 11, where two bots
  are at 14, 18 and 11. Chapter II's dawns alone 3 of 16 to 9 (two: 7),
  Chapter III's 8 of 16 to 12 (two: 16). Two bots' runs are the same to the
  wave as before. None stuck. Tests in `tests/world.rs`
  (`a_wizard_alone_meets_a_smaller_wave_and_a_team_the_same`, and the
  stand-up's of 2026-12-15); the bots' `LONE_SHARE` sets the share. Engine
  untouched. Not checked: play in a window, whether a person alone finds it
  too easy, and the second act alone. The lich is as hard as it was: one
  bot beats it 1 run of 20, as two do.
- Built, not yet played in a window (2026-12-20, asked by the owner, who
  found solo play waiting out every breather): ready up. In a lead-in or a
  breather a wizard that owes no pick presses `ready` (R, a pad's B; an
  action of `controls.rs`, rebindable), and once every wizard in play has,
  the next wave comes at once. Alone, that is one press; with friends the
  wait holds for each player still to ready or to pick, and runs out as
  before if someone never does. The corner names the button, then who it
  waits on. Not on the campaigns' card, whose vote already ends when all
  have voted, nor the way on, which goes when all stand in it. Tests in
  `tests/ready.rs`. Engine untouched.
- Built, not yet played in a window (2026-12-20, asked by the owner,
  design.md "High ground and Chapter III"): a second level, high ground,
  on any map that has its kinds (`heights.rs`). What a wizard casts
  reaches its own level and below, never a level up; bile, arrows and
  hexes the same, and a bite only its own level. Chapter III, one map so
  far, the crossing: a bridge a level up over a deep river, a ford, and a
  small hill a level up with one slope; third on the new run's card; five
  waves, then the lich on the bridge as a stand-in, and its dawn ends the
  run. New map, cliff face sprite and kinds (river, shallows, ramp, slope,
  deck, cliff, hill, parapet, wood). Tests in `tests/chapter_three.rs`;
  the starts `chapter_three`, `crossing_in`, `high_ground` and
  `crossing_lich`; pictures by its ignored `pictures_of_chapter_three`.
  Bots (`chapter_three_by_bots`, 8 seeds a row): dawns 4, 8, 8, 6 of 8
  for one to four, none stuck. Engine untouched. Not checked: play in a
  window, and whether the heights read at a glance in motion.
- Built, not yet played in a window (2026-12-19, asked by the owner,
  design.md "The keep's three gates and the Hollow Rider"): the keep's
  sally port in the north wall, its gates taking turns two at a time
  with a horn before each turn, and the Hollow Rider, one in wave 10 and
  three to six in wave 11, the riders' wave, which surges till the last
  is unhorsed. The bone archer comes from wave 10. Each rider has its
  sprite, a visor light, sounds, lane marks and a codex page. Tests in
  `tests/riders.rs`; the `keep_gates` and `riders` starts. The bots dash
  across a gallop. Bots (`waves_held`, 5 seeds a row), as tuned, middle
  waves held 9, 14, 14, 14 for one to four, against 10, 14, 14, 15 with
  the riders off and the old keep. Without picks every row but one falls
  in the riders' wave (10 held), where it fell a wave or two later
  before (6, 11, 11, 12). `no_run_sticks`: none stuck, four bots to the
  dawn 6 of 8. Not checked: play in a window, the sounds by ear.
- Built, not yet played in a window (2026-12-19, asked by the owner,
  design.md "Chapter II", "The bosses"): the Mad Regent ends the palace
  (its decrees marching down a marked band, its gold that draws the dead,
  its sceptre, its fall dealing the masteries) and the Jailer ends the
  dungeon and Chapter II (its keys opening the cells, its chain and hook,
  its flood). Each has its sprite, light, sounds, banner, bar and marks,
  and its codex page; the butcher and the lich stand in again with `on =
  false`. Tests in `tests/city_bosses.rs`; `palace_boss` and `warden` now
  start on them, so the rollback suite plays both. Bots: one reaches the
  dawn 2 of 12, two 4, three 8, four 11, none stuck. Not checked: play in
  a window, the sounds by ear, and `cargo sim` (no ALSA library where
  this was done); `pictures_of_the_city_bosses` drew the pictures.
- Built, not yet played in a window (2026-12-19, asked by the owner,
  design.md "Chapter II"): a second campaign a run plays instead of the
  first, from scratch, chosen on a card as a new run opens (the team
  votes; `[chapters] choose`). Three new maps: the square (a very large
  fountain, water that slows, a statue), the palace (great hall and
  throne, two ways in: the servants' gate and the garden) and the dungeon
  (cells behind iron bars along a corridor, three ways in, the warden's
  hall), with four new tiles (the basin, the statue, the runner, the
  bars) and straw. The bosses are proposed in design.md and not built:
  the butcher stands in for the palace's, the lich for the dungeon's,
  whose dawn ends the run. Tests in `tests/chapter_two.rs` (the card, the
  vote and its tie, the way on, the rules each chapter plays by, the
  fountain and the bars, a fall and the dawn back to the card) and
  `tests/chapters.rs`'s two-wide check over the new maps; a whole Chapter
  II of four bots, square to dawn, every step checked, in `cargo test`.
  Bots (`chapter_two_by_bots`, 8 seeds a row, none stuck): one bot ends
  in the palace 3 and the dungeon 5, never the dawn; two reach the dawn 1
  of 8, three 5 of 8, four 7 of 8, about Chapter I's first act. Not
  checked: play in a window, and `cargo sim check`, `fuzz` and `assets`
  on the new maps, since `sim` could not be built where this was done
  (no ALSA library); `tests/chapter_two.rs`'s ignored
  `pictures_of_chapter_two` drew the pictures in its place.
- Built, not yet played in a window nor with a pad in hand (2026-12-17, the
  engine's A180 pinned at 56a0c10): the controls of the owner's playtests,
  design.md "Controls". The ultimate on Q (and the middle button), the
  fourth slot on E (and 1), the first two slots on the mouse's buttons, and
  the codex on Enter or Tab, each an action the player may rebind on the
  engine's `Controls` page; a gamepad plays the whole game, its right stick
  aiming in a wave (`[wizard.stick]`) and moving a cursor over a card, the
  codex and the slots' squares between waves,
  RT, LT, A and LB the slots, RB the ultimate, X the dash, Y the codex; and
  the codex and the reticle in the menu Esc opens. Tests in
  `tests/controls.rs`, the old suites moved to the actions, and a pad player
  aiming by stick in `tests/rollback.rs`'s crowd. Not checked: a pad in
  hand, the `Controls` page in a window, and how far the stick's aim
  reaches against how a lob feels.
- Built, not yet played in a window (2026-12-16, the owner's second
  playtest, design.md "The second playtest"): a card's guard against the
  click as it comes up and five seconds kept after the last pick; two
  hearts more from the crypt; each seat's first three spells drawn from a
  bottom tier, a fired one first; two support spells, chains and haste,
  fourteen in all; blink guarding as the dash does; the farm's wheat that
  burns; the codex's AIM page of three reticles; the dash a fifth farther,
  the butcher's charge a fifth faster, the witch doctor tougher and more
  of its wave drummed up, an arrow to a boss off the screen, and the
  abbey's gravestones walked among. Tests in `tests/picks.rs`,
  `tests/spells.rs`, `tests/fields.rs`, `tests/codex.rs` and
  `tests/act_two.rs`; the older suites keep the rules they were written for
  through `as_before()`. Not checked by the bots: how the random kit and
  the two hearts move the waves held (`cargo test --release --test balance
  waves_held -- --ignored`), nor the witch doctor's new numbers in a run.
  The ultimate on Q and the fourth slot on E waited on the engine (done
  2026-12-17, above).
- Built, not yet played in a window nor heard (2026-12-16, "build as
  written", design.md, The second act): the lich's dawn goes on into a
  second act of three chapters, each a map of its own drawn for it: the
  fen (morning; black water that slows all but the bog dead, boardwalks
  between islands; ends in the witch doctor, who plants totems that heal,
  throws dolls that pin, and drums up the bog dead), the abbey (dusk; a
  burned nave, a cloister round a garth, a graveyard) and the barrow
  (dark; a round chamber of six standing stones and a throne; the barrow
  king, who sweeps from its throne, then risen is armored till a wizard
  stands by each stone, then at bay calls wraiths as the dark comes down).
  The bog dead from wave 16, the grave knights from 24. A fourth slot on
  the digit 1, its spell dealt in the fen's first breather. The witch
  doctor's fall masters both ways of each ultimate. The run is kept as the
  team comes into the fen, loaded from the title screen's three slots; a
  match neither writes nor loads one yet (docs/for-the-engine-saves.md).
  Deep in the second act the kinds' shares came to more than a wave, so
  walkers keep a tenth of each (`[waves] walkers_least`). The bots cut the
  abbey's cloister and graveyard to two-cell gaps: a bloater and a spitter
  stood for an hour in a one-cell gap, pushing each other into its
  pillars, and `tests/chapters.rs` now holds every map to it. Tests in
  `tests/act_two.rs`, and the witch and the king under rollback. Four bots,
  seeds 1 to 5 (`through_the_second_act`): one fell to the lich, one in the
  barrow's first wave, three reached the barrow king and fell to its
  surges, keeping the passage they came in by and never pressing it. The
  king's health (40 walkers') and its surges are for the owner's playtest;
  so is whether 27 waves are too long a night. The fourth slot has no
  pad or touch button: the engine's to give, with E for the ultimate.
- Built, not yet played in a window nor heard (2026-12-16, asked by the
  owner after three of them lost to the lich twice): the lich's wave in
  surges, a push of a fifth of a wave as it rises and then 12% of one
  every ten seconds, at most 35% on the map, till it falls; the butcher,
  the town's boss in its last wave, which charges down a lane it marks and
  slams the ground near it, and whose fall deals each wizard a card of two
  masteries of its ultimate; and three more undead, the bloater (gas when
  it bursts, from the town), the bone archer (a straight arrow after a
  draw that shows, from the keep's last wave) and the wraith (through
  walls, hit only while it shows, from the crypt). design.md, Zombies, The
  butcher and The ultimates. Tests in `tests/butcher.rs`, `tests/undead.rs`
  and `tests/lich.rs`, and both under rollback in `tests/rollback.rs`; the
  bots measured in the playtest file's step 24. The nine new sounds are
  made, not yet heard by the owner. Next: the second act after the lich,
  its chapters and boss to be settled with the owner first.
- Done: the walker's lunge and the dash (2026-12-15, asked by the owner;
  design.md, The wizards and Zombies). A walker near a wizard crouches,
  trembling with its eyes flared, leaps at where they stood, and rests;
  two at most at one wizard. Shift dashes 14 pixels in a tenth of a
  second, with no guard, on a wait of 0.75 s; a pad's X and a touch
  button hold Shift. Tests in `tests/zombies.rs` and `tests/dash.rs`; the
  bots dash out of a lunge (`DODGE=0` stops it). Measured with the bots,
  five seeds a row: the waves held moved by a wave at most either way, and
  the bots took fewer bites with lunges on than off (495 against 568), as
  they keep 60 pixels from a crowd and a lunge stands its walker still for
  nearly a second. So the bots do not show the lunge's threat to a player
  who stands to cast: that wants a window. Not yet played in a window,
  nor heard: the dash's and the snarl's sounds are new.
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
- Planned (2026-12-14): the picks and upgrades, in design.md under that
  name, with M2 below cut into five steps. The owner said yes to its five
  choices that day; they are in AGENTS.md under "Settled".
- Done: M2's step 1, spells as data (2026-12-15). A seat has three slots,
  each a spell, and a slot's button casts what is in it; a spell is a shape
  and a glow; bolts and orbs carry the numbers they were cast with; a
  walker's health is 40 and the spells' damage 20, 20 and 30. Nothing
  changed in play: one script of 1,606 frames in the crowd gives the same
  82 events before and after. A slot holds no ranks yet: step 2 adds them
  with the first upgrades, where they first mean something.
- Done: M2's step 2, the level, the picks owed and the card (2026-12-15).
  `src/picks.rs`: the team's level is the waves held this run; a seat owes
  the level less the picks it made; in a breather each seat in play that
  owes is dealt a card of up to three choices from the world's `Rng`, by
  weight, none twice, each fitting its slot's spell and under its most. A
  click on a panel (`PANELS`, read by the step and the view) takes it. The
  card stays through a wave if left. The breather holds to `[picks] hold`
  (30 s) while anyone owes. No cast while the card is up, nor from the press
  that took it. A fall takes level, ranks and picks. Power, Quick hands and
  Reach, in `[upgrades.*]`. `--set start=picks`. `tests/picks.rs`, 11
  tests. Not yet played in a window.
- Done: M2's step 3, the rest of the first upgrades and tougher waves
  (2026-12-15). Twin (one more bolt in a fan, or one more orb beside the
  first, each counted toward `MOST_BOLTS`), Pierce, Burning (4 damage each
  half second for 3 s a rank, flames and a small light on the zombie), Deep
  chill (slower and longer), Force (the nova throws harder), and a heart
  more, the first boon, which fills the hearts at once. Arc is in the data
  and fits no spell until chain spark (step 4). `[waves] tougher` adds 12% of
  a walker's health each wave. `--set start=ranked` is the crowd with every
  spell at its most. `tests/picks.rs` has 19 tests. Not yet played in a
  window; the numbers are first guesses.
- Done: M2's step 4, four spells and the choice of a slot (2026-12-15).
  Chain spark (fired, storm: jumps twice to the nearest zombie it has not
  struck within 48 px, Arc adds a jump), ice lance (fired, frost: goes
  through 3, slows each), fire pot (lobbed, fire: a burst that sets burning
  and a patch of fire for 4 s), holy ground (a blast, arcane: a ring about
  the wizard for 5 s that hurts and pushes out each half second, Force
  pushes harder). Patches are `World::patches`, held to `MOST_PATCHES` (12).
  A card has at most one new spell (`[picks] spell_weight` 2 each), never
  one the seat holds, and while the pool allows not one on another seat's
  card. The first click chooses it, and the three slots stand under the
  card with the ranks that would stay; a slot's button, or a left click on
  its box, puts it there (`Slot::with` keeps the ranks that fit). Each
  spell's look in `fx.rs` and its sound. `Event::FrostBurst` became
  `Event::Burst { by, spell }`; `Picked` has the slot. `--set
  start=new_spells`. `tests/spells.rs` 9 tests, `tests/picks.rs` 24. Not yet
  played in a window.
- Done: M2's step 5, coming and going, and so M2 (2026-12-15). A late
  joiner owes the team's level and is dealt card after card; the breather
  holds for them only to `[picks] hold`; a seat that comes back has its
  slots and owes the picks it missed. The HUD shows `..` by a teammate's
  hearts while their card is up, and the newest pick for three seconds
  ("AZURE TOOK POWER"; seats are CRIMSON, AZURE, VIOLET, OCHRE).
  `tests/rollback.rs` plays picks on four clients, each choosing another
  panel with the mouse moving, and ends on the world `sim` gives.
  `tests/stress.rs` measures every wizard at full ranks: the step stays
  under a millisecond (worst 0.39 ms here); the picture does not, 22-23 ms
  at worst on this machine with every spell at its most, so `fx.rs` now
  draws at most 24 burning lights and 40 blast lights (the newest), which
  took the lights in a frame from 372 to 156. `tests/picks.rs` 28 tests. Not
  yet played in a window.
- Done: M4's first half, runners and brutes, and waves paced to the team
  (2026-12-15, overnight, by the agent's own choice of what to do next). A
  zombie has a `Kind`: a runner (half a walker's health, 44 px/s) from wave
  5 and a brute (six times, 13 px/s, a bite that throws a wizard back at 150
  px/s) from wave 6, each a share of a wave that grows, in `[zombie.runner]`
  and `[zombie.brute]`. Until M5 the farm stands in for the town from wave
  5, the design having both from chapter 2. Zombies come in `gap_of` steps
  apart: the 24 shared among the wizards as the wave is grown for them, 4%
  quicker a wave, never under 4, so a wave lasts about as long for four as
  for one. Fixed: a zombie a nova threw out through a gate stood off the map
  for ever and the wave never ended. Sprites `runner` (bare, bent forward)
  and `brute` (broad, stone-gray smock); `--set start=horde`.
  `tests/zombies.rs` 10 tests; `tests/balance.rs`, bots, and their numbers in
  `docs/playtests/2026-12-15-bots.txt`. Not yet played in a window.
- Done: M4's second half, the spitter and the bone knight (2026-12-15,
  overnight, by the agent's own choice). A spitter (0.8 of a walker's
  health, 18 px/s, from wave 9) walks in until a wizard is within 80 px,
  stands, and every 210 steps lobs bile at where that wizard stands; it
  flies 50 steps under a closing green ring, then splashes 9 px for a heart.
  A wizard who keeps moving is missed, and has one lob coming at a time:
  spitters take turns. A bone knight (2.5 times, 16 px/s, from wave 10)
  faces where it walks; a hit from within 60 degrees of its front does a
  quarter of its damage and glints and rings ("clink"). A bolt comes from
  behind where it flies, a nova from the caster, a lobbed orb from its
  thrower; burns and the fire or holy ground under it get under the armor.
  Until M6 the farm stands in for the keep from wave 9. In
  `[zombie.spitter]`, `[zombie.knight]`, `[zombie.spit]` and
  `[zombie.armor]`; sprites `spitter` and `knight`; sounds `spit`, `splat`
  and `clink`; `--set start=keep`. `tests/zombies.rs` 17 tests. The bots
  learned to step out of bile and shoot round a shield; their numbers are
  step 4 of `docs/playtests/2026-12-15-bots.txt` (one wizard 11 waves, two
  9, four 43). Not yet played in a window, and the sounds not listened to.
- Done: M3's first spell, the thunderhead (2026-12-15). Lobbed, storm: a
  small burst where it lands (6, reach 22) and a cloud 26 px over the ground
  that, every 30 steps for 300, strikes the zombie that is up nearest its
  middle for 22. Arc adds a strike each time. The strike comes from above,
  so it gets under a knight's armor. The cloud is a `Patch` with `strikes`
  and `struck_at`; `Event::Strike`; sounds `thunder_throw`,
  `thunder_burst`, `strike`; `[spells.thunder]`; `--set
  start=last_spells`. Not yet played in a window, and not yet in the bots'
  balance runs.
- Done: blink and ward, and so M3's spells (2026-12-15). Blink (blast,
  arcane): the wizard leaps toward the pointer, as far as 64 px, in 4 px
  hops so a fence stops it; 30 steps it cannot be bitten; a burst where it
  lands (12, reach 22, push 110; Force throws harder). Ward (blast, frost):
  a shield on the caster and every teammate up within 48 px, for 600 steps;
  it takes the next bite or splash (no heart, no throw, the guard as if
  bitten) and shatters in cold that hurts 12 and slows within 24 (Deep
  chill slows more). `Wizard.ward`, `spells::ward_takes` called first in
  `zombies::wound`; `Event::Warded { on, by }`; `BlastKind::Blink` (the
  trail); sounds `blink`, `ward`, `ward_break`; `[spells.blink]`,
  `[spells.ward]`; `start=last_spells` now holds blink, ward and the
  thunderhead. `tests/spells.rs` 17 tests. The bots cast them (a ward
  when one comes close, a blink out of a crowd) and swap a new spell in for
  the one of its shape; with them in the cards one wizard holds 10, two 9,
  four 37 (step 5 of `docs/playtests/2026-12-15-bots.txt`). Not yet
  played in a window, and the sounds not listened to.
- Done: M5, the move from the farm to the town (2026-12-15, overnight, by
  the agent's own choice). `src/chapters.rs` holds the run's chapters (the
  farm, then the town). When the farm's third wave is held and its breather
  ends, no fourth wave comes: the way on, a gate in the farm's east wall
  above the pen (`W` in `farm.map`), opens, glows gold, and an arrow at the
  screen's edge points to it while it is off screen. Till then it is shut
  and no wizard can step into it. Once every wizard in play stands in it, or
  5 seconds after the first one does, `town.map` loads, every wizard in play
  stands at its starts, all of them up, and the town's lead-in comes with
  "THE GATE SHUTS BEHIND YOU" (the gate they came by is drawn shut at the
  bottom). Wave numbers go on (the town opens at wave 4). A fall anywhere
  starts the run again at the farm. The town is a first map, 52 by 34 cells
  of cobbles, a paved square and houses of stone, five gates in (three
  north, one east, one west); it has no keep after it yet, so `town = 0` (it
  is held till it falls). `[chapters]` farm 3, town 0, gather 300, lead 300;
  `farm = 0` gives the farm alone, as before. `Phase::Way`;
  `Event::WayOpen`, `Event::WentOn`; sounds `way_open`, `went_on`; `--set
  start=way` and `start=town`. The camera now looks 11 px past the map's top
  and bottom so the edge rows clear the bars. `tests/chapters.rs` 8 tests.
  The bots walk to the way round what stands between; with the town one
  wizard holds 9, two 8, four 16 (steps 6 and 7 of
  `docs/playtests/2026-12-15-bots.txt`). Not yet played in a window, and the
  two sounds not listened to.
- Done: M6's keep, a first map, and the town's way to it (2026-12-15,
  overnight, by the agent's own choice). The town now holds four waves (4 to
  7, as design.md has it); then the north end of its high street opens as
  the way on. `keep.map`, 44 by 30 cells, smaller than the town: the team
  comes up by the south gate into the outer ward, the keep's tower stands in
  the north with a flagged yard before it, braziers and a well, and two inner
  walls close the yard off. The zombies come two ways, the front gate in the
  west wall, straight at the gap in the west inner wall, and the postern in
  the east wall, down the east ward or round the tower: design.md's C, two
  ways in from the keep on. The keep has no way on till the crypt (`keep =
  0`), so it is held till the team falls. `--set start=keep` is now in the
  keep's own yard, and `start=keep_in` is two wizards just come into it. The
  spitter and the knight still come from waves 9 and 10, so the keep's
  second wave on. Tests for the town's way, the keep's two ways, and every
  chapter's gates and way reaching its starts. Bots: one
  wizard 10, two 11, four 27 (step 8 of the playtest file). Not yet played
  in a window. Each chapter is a little darker than the last: `[chapters]
  town_ambient` and `keep_ambient` take the place of the farm's dusk (a
  frame about 7% and 10% darker), kept light enough to see the zombies by;
  the keep's yard has four braziers (sprite `brazier`, an iron bowl of fire
  on three legs) whose light is wider and redder than a torch's.
  `tests/chapters.rs` 14 tests, with a friend who joins while the way is
  open. `sim check` of `start=way` walking into the way (1,300 frames, the
  move to the town at frame 797) holds its determinism and restores at every
  frame.
- Done: M7's second half, the lich and the end of a run (2026-12-15,
  overnight, by the agent's own choice; design.md's one line on the lich
  made whole in `lich.rs`). The crypt holds three waves; the fourth, wave
  15, is the lich's: a wave as any other, and the lich rises at its slab
  (`L` in `crypt.map`). It walks in until a wizard is within 96 pixels,
  stands there and casts every 100 steps, a ring of 12 hexes and a fan of 5
  at the nearest by turns, each ring turned half a gap from the last; a hex
  wounds a wizard it meets and throws it a little, and fades at a wall.
  Every 6 seconds it raises up to 4 of the dead that fell in the crypt,
  where they fell, the newest first. Spells do not throw it. Its health is
  30 walkers' of the wave, grown for each wizard past the first as a wave
  is, and shows as a bar under the top line. When it goes down every zombie
  goes down with it, the wave is held, and the run ends in the dawn: the
  dark lifts to `dawn_ambient` over four seconds, THE DAWN, the waves held
  and each wizard's zombies struck down that run (on the fall's screen too)
  show for twelve, and a new run starts at the farm. `crypt = 0` keeps
  the old endless crypt. Starts `lich` and `dawn`. Bots: one wizard 10, two
  12 (both fall in the crypt's waves), four beat the lich in all five runs,
  in 59 to 118 seconds (step 10 of the playtest file). Not yet played in a
  window, nor its sounds heard.
- Done: M7's first half, the crypt (2026-12-15, overnight, by the agent's
  own choice). The keep now holds four waves (8 to 11); then its tower's
  door opens as the way down. `crypt.map`, 42 by 26 cells, the smallest and
  darkest (`crypt_ambient`): the team comes down the stairs in the north
  into a flagged nave between pillars, candlelit, with side chapels of tombs
  west and east; the dead come up by the chapels' far ends and the south
  door, and a slab stands at the nave's south end for the lich. It has no
  way on (`crypt = 0`), so a run now ends where the team falls in the crypt,
  as design.md's four chapters stand; the lich, the last wave and the end of
  a run are still to come. `start=crypt_in`. The camera keeps a map narrower
  or shorter than the canvas in its middle (none is, now). Bots: one wizard
  10 (the keep), two 12 (the keep held, the crypt reached), four 19 (15 to
  25, the crypt), step 9 of the playtest file. Not yet played in a window.
- Done: the bar of keys names all three spell buttons; with three long
  spell words WASD goes first (it had dropped RMB).
- Done: the balance bots step round hexes (hearts to hexes halved, 42 down to
  22 over five four-wizard runs) and the table has three wizards: two of
  five beat the lich, four beat it every time. Playtest file step 11.
- Done: `tests/rollback.rs` plays the lich's wave on four clients (hexes,
  graves and the raised dead under rollback) and ends on the world `sim`
  gives; `sim check` passes from every start and from a snapshot of a bot
  run's lich fight. And a fourth: a player who leaves in a breather and
  comes back in the next wave, and a new one who comes in during it and
  watches, on four clients over the link in memory (not yet in a match).
- Done: M3's two boons (2026-12-15): Swift feet, a tenth faster a rank (2
  ranks), and Steady hands, a friend stood up in half the steps (1 rank),
  dealt beside a heart more and drawn on the card in bone and heart; the
  stand-up bar fills to the fastest friend beside it. `tests/picks.rs` 31.
  Screenshot `card-of-the-three-boons.png`. Not yet played in a window.
- Done: pips over each slot's square in the HUD, one a rank, six to a row,
  the row lit again in the spell's glow past six and in white past twelve
  (2026-12-15). Screenshot `rank-pips-over-the-slots.png`.
- Done: who stood whom up (2026-12-15): each friend up beside a wizard when
  it stands has a stand-up to its name (`Seat::stood_up`, gone with a
  fall), and the fall's and the dawn's tallies show it after a small heart
  (`tests/world.rs`). Screenshot `dawn-tallies-with-friends-stood-up.png`
  (a film's dawn with the counts set by hand).
- Measured (2026-12-15, playtest step 18): bots that choose for damage
  (`PICK=damage` in `tests/balance.rs`) hold 8, 12, 14 and 15 waves, about
  a wave more than random choosers for one or two wizards. Three wizards
  lose the lich within half a minute of it rising whatever its health.
  Playtest step 19 found why: they are eaten by the crowd that comes with
  it (the run's biggest wave), not hexed. `[zombie.cast] wave_share`, the
  share of a whole wave that comes with the lich, is the lever: at 0.5
  three bots beat it every time they met it (4 of 4), four 4 of 5. Left at 1 until
  a play with three says.
- Done: the gates a wave comes by are marked (2026-12-15): in the last five
  seconds before a wave and its first second and a half, a red ring pulses
  round each gate on the screen and a red arrow at the edge points to each
  off it, so the team can stand where it means to meet them; in the keep,
  both ways in (`tests/world.rs`). Screenshot
  `keep-gates-marked-before-the-wave.png`.
- Done: a last heart beats (2026-12-15): on its last heart a wizard's heart
  grows and brightens for 8 steps of every 40, and the map's edge flushes a
  faint red with it, only on that player's screen (`tests/world.rs`).
  Screenshot `last-heart-beating.png`. How faint wants a play.
- Done: a rollback test of every spell at once (2026-12-15,
  `tests/rollback.rs`): start `every_spell`, the storm's crowd with the
  four wizards holding all ten spells among them at full ranks (Burst, Rime
  and Pull included), four clients over a late, lossy link, each ending on
  the world `sim` gives. Screenshot `every-spell-at-full-ranks-four-wizards.png`.
- Done: rollback across the run's two map loads (2026-12-15,
  `tests/rollback.rs`): start `at_way` (as `way`, both wizards two cells
  short of it), two walking in while two more come in at the farm's starts,
  the team going on to the town after the wait for stragglers; and start
  `dawn`, the lich falling, the dawn and the run starting again at the farm,
  its first wave coming in. Four clients over a late, lossy link, each
  ending on the world `sim` gives.
- A look at a whole run (2026-12-15): `FILM=dir EVERY=30` films every
  thirty seconds of a run of four bots as well as each chapter's start and
  the lich's fight; seed 1 downs the lich at about 9:18 (the farm 1:15, the town
  2:06, the keep 2:47, the crypt and the lich about 3:10). The sheet of
  27 frames is `a-whole-run-four-bots-farm-to-dawn.png` in the shots.
- Done: the engine's `sim search` and `sim fuzz` know the run (2026-12-15):
  goals for a new spell, the way open, each chapter, the lich risen and the
  dawn; a place (chapter, wave, the first wizard's 16-pixel cell; more
  waves held, then more downed, then more hearts); and a move, clicking a
  panel of the card or aiming at a zombie and casting for half a second.
  With the move, random input from `start=picks` takes a new spell in 17
  runs of 30 (none without it). `sim fuzz` of `lich`, `every_spell`,
  `keep_in`, `crypt_in`, `at_way`, `picks` and `dawn`, 40 to 60 runs of 900
  frames each: no rule broken. `tests/routes.rs` replays the routes in
  `scripts/routes/`; the first, found from `start=at_way` in half a
  minute, walks into the way and on to the town at frame 312.
- Done: a whole run as a test (2026-12-15, `tests/balance.rs`): four bots
  with picks, seed 1, farm to dawn (33,472 frames, about 9 minutes 18
  seconds), played again with every step checked as a route is, must reach
  the dawn. About 20 s in `cargo test`, the slowest test. Kept as a test of
  the bots' inputs rather than a route file, which would be 3.4 MB.
- Done: a hex's core is drawn over the bloom with a dark rim (2026-12-15),
  its halo and tail still glowing below, so a ring of hexes reads over
  burning ground and a crowd's sparks (`tests/lich.rs`). In the film of the
  lich's fight they had been lost among the fire. Screenshot
  `lich-hexes-rimmed-over-the-fight.png`. Whether they can be stepped round
  still wants a play.
- Done: an arrow to a friend who is down off the screen (2026-12-15), in
  their robe's color with a heart at its foot, at the edge as the way's
  arrow is, so whoever is up knows where to go to stand them up
  (`tests/world.rs`). Screenshot `a-friend-down-off-the-screen-pointed-to.png`.
- Done: a run-out slow is forgotten (2026-12-15): a zombie chilled hard
  once no longer takes a later, milder slow at the old share
  (`zombies::chill`).
- Done: a hurt wizard's view shakes (2026-12-15): up to 2 pixels for 12
  steps, twice as long when it goes down, only that player's view, and none
  with `[wizard] shake = 0`. The shake is the world's (`Wizard::shake`), and
  the step that reads the pointer sees the camera the frame was drawn with,
  so aim and rollback hold (`tests/world.rs`, two tests). Whether 2 pixels
  is too much or too little wants a play.
- Done: the starting spells' own upgrades (2026-12-15), dealt once a slot
  holds two ranks (`[picks] own_from`): Burst, a firebolt that bursts where
  it strikes for half its damage a rank round it, under a knight's armor;
  Rime, a frost orb that leaves ice where it lands, slowing what walks on it
  for two and a half seconds a rank; Pull, a nova that draws in what stands
  out to 1.6 or 2.2 times its reach for a quarter second, then throws. The
  ice and the pull are patches (`src/spells.rs`), drawn in `fx.rs`.
  `tests/picks.rs` 35. Screenshots `rime-ice-and-a-nova-pulling-in.png`,
  `bursting-firebolts-on-the-ice.png`. Stress at full ranks, now with all
  three: a step 0.12 ms (0.29 at most), pixels 13 ms (16 at the 95th, 20 at
  most). Rime's ice is held to eight patches of its own
  (`MOST_ICE`), apart from the twelve of fire, holy ground, clouds and
  pulls, so a team's ice never leaves a holy ground without room to cast. A pulling nova is heard drawing in (`pull`, a low rising sweep,
  never listened to) and its throw is the nova's own sound. Not yet played
  in a window.
- Done: no run sticks: 32 bot runs (eight seeds, one to four wizards) all
  end at the dawn or a fall, none quiet for ninety seconds in a wave or
  held in a breather or the Way (`no_run_sticks`, playtest step 14).
- Measured (2026-12-15, `tests/stress.rs`, release, this container): the
  lich casting every step it may, 64 hexes in the air at once, with four
  wizards at full ranks in the crypt: a step 0.08 ms (0.36 at most), the
  pixels 8 ms (10 at the 95th, 14 at most), less than the storm at full
  ranks (14, 17, 24 ms).
- Built, off (2026-12-15; on, one a chapter, from 2026-12-21, above):
  design.md's open question, a lone wizard's
  stand-up: `[wizard] lone_stands` (0 as built), the times a chapter a
  wizard alone in play who goes down lies for a friend's stand-up time and
  stands with two hearts, the bar over them filling and "YOU WILL STAND
  UP" under them, and as they rise what is within `lone_reach` is thrown
  back at `lone_push`, with no hurt; a friend coming and going starts the lying down over
  rather than hurrying it (any wizard going or coming does), and a player who leaves while down and comes
  back in the same wave is still down where they lay (true of any wizard
  down, not only one alone; held or fallen while they were away, they come
  back standing and whole); a new chapter gives the stand-ups back, and
  two down still fall, so one coming back down beside a lone wizard lying
  down ends the run at once, as does coming back down with nobody else in
  play while `lone_stands` is 0 or spent (`tests/world.rs`; under rollback on
  four clients, `tests/rollback.rs`). The bots (playtest step
  20): one a chapter holds about what none does (middle 10 waves), two hold
  12. An owner call, with what a stand-up should do to the crowd round it:
  as tuned, in wave 3's crowd of 36 (`start=crowd`), the throw-back opens
  a ring that the crowd fills again in about half a second, and the
  wizard is down again two seconds later; a throw twice as far and three
  times as hard holds no more waves for a bot (playtest step 20) (shots
  `lone-stand-up-lying-in-the-crowd.png`, `lone-stand-up-throw-back.png`).
- Measured (2026-12-15, playtest step 21): two bots fall in the keep or
  the crypt (middle 12 waves), a third to a half of it to bile; without
  knights, without spitters, or with `per_wizard` 0.4 they reach the lich
  three or four runs of five. Nothing changed: a play with two first.
- Done (2026-12-15): a friend dropping in, to play or to watch, is heard
  by everyone (`joined`, a light rising pickup), once (not again when a
  watcher comes into play, nor at a match's start), and one leaving too
  (`left`, a low blip); never listened to, but measured with `sim sound`: set
  quieter than a wave held (peaks 0.35 and 0.41), as cues of the team, not
  the fight. A test in `tests/world.rs` holds
  every sound an event makes to `sounds.toml`, and every sound there to an
  event that makes it.
- Measured (2026-12-15, playtest step 22): each later spell kept and
  ranked by bots (`KIT` in `tests/balance.rs`). Holy ground in the nova's
  place is the strongest change (11 of 20 runs won against 6 as dealt);
  the thunderhead in the frost orb's place the weakest (none won, a wave
  or more fewer held), as anything that takes the frost orb's slow away;
  chain spark, ice lance, blink and ward are about even with what they
  replace. Not changed until a play says.
- Measured (2026-12-15, playtest step 23): each upgrade and boon taken
  first whenever dealt (`FAVOR` in `tests/balance.rs`), on two sets of
  seeds. Twin is the strongest by a clear margin (fifteen to twenty waves
  more over twenty runs, three to five more won than Power first), Reach
  next; no boon moves a bot much either way. Not changed: Twin's weight or
  share is an owner call, and the boons want a play to say.
  With two bots (`WIZARDS=2`, ten runs) Twin first held 147 waves and
  won once, against 120 and none for damage picks alone, so it carries
  a pair furthest too.
- Measured (2026-12-15, playtest step 24): the sweeps in the nova's slot,
  `KIT=firebolt,frostorb,X PICK=damage WIZARDS=1,2`, five seeds a size.
  Middle waves held by one and two bots: the nova 9 and 12, fire breath 10
  and 12, stone spikes 11 and 14, holy ground 11 and 14; with no picks 7
  and 9, 7 and 9, 9 and 9, 8 and 10. Both are as strong as what they stand
  beside: the spikes about holy ground, the breath about the nova, its
  short reach the cost of its burn. Not changed until a play says.
- Soaked (2026-12-15): `no_run_sticks` with `RUNS=40`, 160 whole runs of
  one to four bots, none stuck (37 to the dawn); `sim fuzz` 40 runs of a
  minute from each of farm, town, keep_in, crypt_in, lich and picks, no
  invariant broken. `no_run_sticks` now takes the balance knobs and `KIT`:
  80 runs each with `LONE=1`, with two kits of the later spells, and with
  blink and `LONE=2`, none stuck; and 120 each with `PICK=damage`,
  `PICK=spells`, `FAVOR=twin` and `DODGE=0`, none stuck; and `RUNS=70`
  as dealt and with `PICK=damage LONE=1`, 280 each, none stuck.
- Measured (2026-12-15, `tests/stress.rs` with the sparks, then the
  spells' lights, left out by a change not kept): at full ranks at the
  game's own waits the pixels take 8.4 ms in the middle (13 at the 95th);
  without sparks the same, without the spells' lights 6.6 (9). So the
  sparks cost next to nothing now, the lights 2 to 4 ms, and about 5 ms is
  the frame with nothing cast. If a frame must come down, the lights are
  where to look (fewer, or smaller, when many overlap past `light_max`).
- Done: the town's houses look like houses (2026-12-15, asked by the owner
  after a play that reached the town, where they were blocks of the farm's
  stone). A house is three kinds of cell in `town.map`, the far slope of
  its roof, the near slope and its front, in clay tile, thatch or slate:
  the slopes are autotiles in two versions, the near one's top edge the
  ridge, and the front is daub between posts with a door and windows,
  braces and chimneys scattered. The well and the trough are autotiles cut
  for a block two cells by two. The map blocks the same cells as before, so
  no route or bot changes. Ten windows are lit (the spawn `lit`): a candle's
  gold in the glass on the glow layer and a small light with shadows on the
  street under it, and torches and windows soak 20 pixels into a house
  (`HOUSE_SOAK`) so a roof shows by the fire under it. `tests/town.rs`.
  The sprites are in `figures.sprites` and use no new palette key. Not yet
  seen in a window by the owner.
- Done: the codex's stage (2026-12-15, asked by the owner, to see a spell
  fired). The spells' page shows the chosen spell cast at a few walkers in a
  window over its lines, by the game's own steps on the map `stage`, with
  the ranks the seat holds; design.md's "The codex" has how. `--set
  start=codex` (or `cargo play --tuning` with it) opens a new run on the
  codex with two minutes to read. `tests/codex.rs` checks every spell's show
  (cast when it says, the dead hurt, no wizard hurt, all within the window),
  and `cargo test --release --test stress codex_stage -- --ignored
  --nocapture` prints a stage's cost: 1.0 to 2.0 ms at its show's end.
  Seen in screenshots, not yet in a window by the owner.
- Done: the codex (2026-12-15, asked by the owner). Enter opens a seat's
  own pages of every spell, upgrade, boon and kind of undead, with the
  tuning's numbers as they are and what the seat holds marked; the reader's
  wizard stands and casts nothing, a hit shuts it, and the match goes on.
  `src/codex.rs`, design.md's "The codex". `tests/codex.rs` has its rules,
  every page within its room for every seat of six starts, and a run with
  it read checked twice and from a snapshot; `tests/rollback.rs` four
  clients reading on and off against a crowd. Screenshots of each page
  looked at. `sim fuzz` and `sim search` press start at random, so
  `next_move` shuts an open codex. Not yet seen in a window by the owner.
- Done: the sounds as layers (2026-12-15). The owner heard the presets as
  "a little more retro space arcadey" than wanted, and asked for the
  firebolt 40% quieter again with "a slight wind noise overlapping with it
  so it has more of a range and depth". All 28 sfxr sounds are now layers in
  `assets/sounds.toml`, each written as the things that happen in it, by
  the engine's `docs/sound-design.md`; the bells, `frost_burst` and
  `zombie_down` were things already. The firebolt is a whoomp of flame, a
  wind that falls for 0.8 s and two echoes: of nine versions the engine's ear
  put each with wind over the preset and over one with no wind. Energies were set by an A-weighted measure of each sound's loudest
  fifth of a second, to about the presets' own, the file's head says which
  moved; `sim run --mix` over `crowd` and `every_spell` reads as it did
  (0.35 s and 1.85 s of 15 limited, against 0.30 and 1.90), `zombie_down`
  still the most. `tests/world.rs` keeps sfxr's presets out. Heard
  by the owner the same day: "those are all much better". What the work
  wanted of the engine and did not have is `docs/for-the-engine-sound.md`: a
  loudness beside the energy, a layer's share of a sound, presets for things
  that are not struck, and a way to try versions from a game's folder.
- Done: the sweeps (2026-12-15, asked by the owner). A fourth shape, cast
  over the ground in front of the wizard, and its two spells: stone spikes,
  an earth line that breaks out toward the pointer to its length or a wall
  and stuns what it comes up under (brutes and knights half as long, the
  lich never), and fire breath, a held cone that burns, runs out after two
  seconds, and puts its slot to wait when let go. Earth is a fifth glow with
  its own upgrade, Tremor; Reach makes a sweep longer. A stunned zombie
  stands, and neither bites nor spits. Each has its sprite or puffs, light,
  sound, codex page with a show, and the HUD's square shows the breath
  left. `tests/sweeps.rs` has their rules; `--set start=sweeps` is the keep
  with seat 0 holding both and the nova, and `every_spell` holds all twelve.
  The bots cast both (step 24 below). Seen in screenshots, not yet in a
  window by the owner.
- Done: the ultimates (2026-12-15, asked by the owner, who chose each of
  design.md's answers). In the breather after the farm's last wave each
  seat is dealt a card of three of the five, one of each glow, before its
  pick, and the team is dealt those it does not hold while there are three:
  the meteor, lobbed, falls after a second, hurts all round it from above
  and leaves fire; the blizzard freezes all round the wizard (brutes and
  knights half as long, the lich never) and leaves snow that slows; the
  tempest is a storm at the pointer striking one under it every 8 steps for
  3 seconds; the rift drags all near it in, hurting them, then blows them
  out; the quake runs a ring of spikes out from the wizard that stuns what
  it passes under. Cast by `b` (X) or the middle mouse button on a press,
  then 30 to 45 seconds' wait, ready again in each new chapter. A fall takes
  it; a late joiner chooses theirs in their first breather from the town on;
  replays from before have `ultimate_from` unset and are dealt none. The HUD
  has a fourth square that fills as it comes back, the bar its key while
  every slot's still fits, and the codex a page of them with each one's
  show. `tests/ultimates.rs` has their rules; `--set start=ultimate_card`
  is the card, and `meteor`, `blizzard`, `tempest`, `rift` and `quake` the
  keep with seat 0 holding that one. The bots cast theirs at six zombies
  within 70 px or one at 20, and the whole run of four does. Seen in
  screenshots, not yet in a window by the owner; one rift in the keep's
  wave 12 downed 18, which a play may find too much.
- Done: the farm's buildings and the keep's look (2026-12-15, asked by the
  owner). The farmhouse and the barn were blocks of plain stone: the
  farmhouse is now the town's thatch and daub over a ground floor of
  `fieldstone`, a door and a lit window; the barn `planks` under
  `shingle_far` and `shingle_near` (slate's pieces in timber) with
  `barn_door`, four cells by their neighbors, and a torch before it; the
  stone block by the field is the town's well. The keep read as the crypt
  did, flagstones between plain stone: its walls are now `rampart`
  (battlements from five pieces), the tower's front `keep_face`, `slit` and
  `banner` with a brazier either side of the door, its wards grass with a
  dirt track from the postern, its yard's block a well, and a brazier's
  light soaks 40 pixels up a wall (`view::KEEP_SOAK`). No solid cell moved,
  so the routes and the bots play as before. `tests/buildings.rs`. Seen in
  screenshots, not yet in a window by the owner; the tower's top is still
  dark past the braziers' reach.
- Done: the owner's playtest notes of 2026-12-15, evening. Own hearts under
  one's own wizard (`view::own_hearts`); the dash guards for 12 steps and a
  pulling nova for 30 (`Wizard::dodge`, apart from `guard` so it does not
  blink); fire breath breathes to its end once pressed; a bolt strikes by an
  oval round the sprite as drawn (`Zombie::struck_at`), where it had struck
  within 5 px of the feet' middle, which sat 5 px under where a bolt drawn at
  the hand crossed a zombie; the breather holds to a minute with no count
  till its last ten seconds; a spell given up is not dealt again
  (`Seat::given_up`); two slots swap between waves by their squares
  (`picks::swap`, `Event::Swapped`); teammates' casts are heard placed
  (`Event::Heard`, `ear`, `HEARING` 320); blink lands on the farthest point
  on its line clear of walls and reached from the wizard's cell by the
  walking field (`spells::blink_landing`); the ward's sound is a G4 chime,
  5 dB under; and spells fly over wells, which made a bolt burst in the air
  over the farm's. Asked of the engine, not built: the ultimate on E, a
  gamepad's aim and buttons, and the codex in the Esc menu
  (`docs/for-the-engine-controls.md`). The game builds against the engine as
  checked out beside it, 6556829, 18 commits past the pinned efb4643, with
  `Cargo.lock` brought up to it; the pin is not moved. Seen in screenshots
  and tests, not yet in a window by the owner; the bots were not rerun for
  balance, and bigger hitboxes and the guards make the waves easier.
- Next: a play in a window of a whole run, farm to dawn, with the new kinds,
  M3's spells and the lich: whether its hexes can be read and stepped round,
  and whether four players beat it as easily as four bots do. Then M8. The
  bots at the night's end (2026-12-15, picks at random, five seeds a size):
  one wizard falls in the keep (middle 8 waves held), two at the crypt's
  first wave (11 held), three and four reach the lich and beat it three
  runs of five.
- Known to be wrong: a single-track `sim` script gives the other three
  seats NONE, not away, so they come in as watchers: write `| away:N` for
  each. The sounds were presets, never listened to (redone 2026-12-15,
  below; the measures here are the presets'). Measured with `sim run
  --mix` (2026-12-15): one wizard casting all three at rank 0 in wave 3's
  crowd peaks at 1.46 (the window's limiter works 0.15 s of 15), and one
  at full ranks (`start=ranked`) at 2.46 (1.5 s of 15), the firebolt's
  stream and a nova's volley of zombie_down the loudest. The limiter keeps
  it from clipping; whether it pumps, and whether to bring the firebolt
  and zombie_down down a few dB, wants a listen. (Torches and upright
  fences read alike at a glance: fixed 2026-12-15, a torch's and a
  brazier's flame now drawn bright over the dark, as a spell's glow is.)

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

Planned 2026-12-14 in design.md, "The picks and upgrades". Built in five steps, each with its tests, each leaving a
game that plays:

1. Done 2026-12-15, but for the ranks, which come with step 2's upgrades.
   Spells as data. A slot holds a spell and its ranks; the button casts what
   is in it; bolts and orbs carry the numbers they were cast with; health
   and damage times ten. Nothing changes in play. Checks: M1's tests pass
   with the new numbers, and a wizard whose slots are set by a test casts
   what is in them.
2. Done 2026-12-15. The level, the picks owed and the card, in a new `src/picks.rs`, with
   Power, Quick hands and Reach only. The panels' boxes are in one place,
   read by the step for the click and by the view for the picture. Checks: a
   wave held deals each seat in play three choices that differ and fit; a
   click takes one and its number changes (a firebolt with Power downs a
   walker in fewer bolts); a rank never passes its most; a card left stays
   the same card at the next breather; no cast while the card is up, nor
   from the press that took it; a fall takes level and picks; one seed
   deals one card. `--set start=picks` is a breather with the cards up, for
   screenshots.
3. Done 2026-12-15. The rest of the first upgrades: Twin, Pierce, Burning, Deep chill, Arc,
   Force, a heart more, and `[waves] tougher`. A check for each: two bolts
   leave the hand, one bolt hurts two in a row, a zombie burns after the
   hit. Bolts of Twin count toward the most in the air.
4. Done 2026-12-15. Four spells, chain spark, ice lance, fire pot and holy ground, with the
   patch that lasts on the ground; the new spell's panel, the choice of a
   slot, and the ranks that stay. Each spell's light and trail in `fx.rs`,
   its sound, and a test. Checks: a new spell goes in the slot whose button
   was pressed; the ranks that fit stay and the rest go; a seat is never
   dealt a spell it holds.
5. Done 2026-12-15. Coming and going. A late joiner owes the level and is dealt card after
   card; the breather holds for them, to its most; a seat that comes back
   has its slots and owes what it missed; the HUD's line and the `..`.
   `tests/rollback.rs` plays picks on four clients, each choosing another
   panel with the mouse moving, and ends on the world `sim` gives;
   `tests/stress.rs` is measured again with every wizard at full ranks, the
   step still under a millisecond. `NOTES.md` has its lines.

### M3: more spells and upgrades

The rest of the design's spell list and upgrades. Each spell's glow, light and
sound. A test per spell. Thunderhead, blink and ward done 2026-12-15; the boons
Swift feet and Steady hands done 2026-12-15, and the three starting spells' own
upgrades (Burst, Rime, Pull) too; the sweeps, stone spikes and fire breath,
with the earth glow and Tremor, done 2026-12-15; more upgrades if play asks.

### M4: more zombies

Runner and brute, spitter and bone knight (done 2026-12-15). Waves that mix
them, as data in `tuning.toml`. The lich is M7's.

### M5: the move between chapters

The farm's last wave opens the way to the town; the team walks through; the
gate shuts behind them; the next section loads with the team's wizards in it.
Built to the owner's answer on the level design: fall back by section
(design.md, C). Done 2026-12-15, with a first town map.

### M6: the town and the keep

Chapters 2 and 3, with their maps, light and the zombies that start there.
The keep with two ways in if the owner picks option C. First maps of both,
the way between them and the keep's two ways in done 2026-12-15; their own
light done (each chapter's dark, the keep's braziers). The kinds still start
by the wave of the run, set to their chapter's second and third waves; a test
(tests/chapters.rs) fails if a change to a chapter's waves moves a kind out of
its chapter. Counting `from` within the chapter instead was tried and left:
with `farm = 0` (the farm alone, endless) every later kind would come from
wave 2, so it wants a call on what an endless chapter means first.

### M7: the crypt and the end

Chapter 4, the lich, the end of a run and its screen. Done 2026-12-15: the
crypt and the way down to it, then the lich's wave and the dawn.

### M8: a release

Sound for everything, release notes, the engine pinned at its newest main
with Mac builds (A154), and a tag that ships. The Mac build is in the
workflow from 2026-12-15, on engine efb4643, which has A154.
