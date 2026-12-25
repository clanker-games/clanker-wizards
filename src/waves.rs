//! The run: a lead-in, waves of zombies at the gates, a breather after each
//! wave held, and a fall when every wizard is down, or the dawn when the lich
//! is down, after which the run is played again from wave 1.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Kind, SEATS, WavesTuning, World, Zombie, butcher, chapters, lich, picks, rider, wizards};

/// Where the run is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Before wave 1.
    Lead,
    /// A wave is coming in or still on the map.
    Wave,
    /// Between two waves.
    Breather,
    /// Every wizard went down; the run starts again when the timer ends.
    Fallen,
    /// The chapter's waves are held and the way to the next is open, until
    /// the team goes through it.
    Way,
    /// The lich is down and the run is won: the dawn, until the run starts
    /// again when the timer ends.
    Dawn,
}

/// The run's waves, and what has happened in it, for goals and tests.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Waves {
    pub phase: Phase,
    /// The wave on now or last: 0 before the first.
    pub wave: u32,
    /// Steps left of the lead-in, the breather or the fall.
    pub timer: u32,
    /// The steps the phase has lasted, for banners.
    pub in_phase: u32,
    /// Zombies of this wave still to come in, and the steps until the next.
    pub to_come: u32,
    pub next_in: u32,
    /// The wave's size, for the HUD.
    pub size: u32,
    /// Zombies that have come in so far this wave, which gate is next.
    pub came: u32,
    /// Steps between two zombies coming in this wave.
    #[serde(default)]
    pub gap: u32,
    /// The team's level: the waves held this run, which a fall takes.
    pub level: u32,
    /// Counts over the whole game.
    pub held: u32,
    pub falls: u32,
    pub downed: u32,
    pub wizards_downed: u32,
    pub revives: u32,
    /// The wave the chapter the team is in began after: its waves are those
    /// after it.
    #[serde(default)]
    pub chapter_from: u32,
    /// Steps since the first wizard stood in the open way, 0 before.
    #[serde(default)]
    pub gathering: u32,
    /// Whether the wave on now, or last, is the lich's, the run's last.
    #[serde(default)]
    pub last: bool,
    /// Runs won to the true dawn, the barrow king down, over the whole game.
    #[serde(default)]
    pub ended: u32,
    /// Times the lich went down, over the whole game: a run won, when there
    /// is no second act.
    #[serde(default)]
    pub won: u32,
    /// The stand-ups a wizard alone has had in this chapter, and the steps
    /// the one alone has lain down for the one under way (`[wizard]
    /// lone_stands`); that count is 0 whenever anyone is up or nobody is in.
    #[serde(default)]
    pub lone_stood: u32,
    #[serde(default)]
    pub lone_down: u32,
    /// Whether the wave on now is a boss's, which comes in surges till the
    /// boss falls, and the steps until its next surge.
    #[serde(default)]
    pub boss: bool,
    #[serde(default)]
    pub surge_in: u32,
    /// Whether the butcher has fallen this run: from then each wizard is
    /// owed a mastery of its ultimate.
    #[serde(default)]
    pub butcher_down: bool,
    /// The witch doctor has fallen this run: each wizard masters both ways
    /// of its ultimate.
    #[serde(default)]
    pub witch_down: bool,
    /// Whether this run's card of the two campaigns has gone (2026-12-19):
    /// a fall or a dawn puts it up again.
    #[serde(default)]
    pub chosen: bool,
    /// Each seat's vote on the card, while it is up: 0 for Chapter I, 1 for
    /// Chapter II.
    #[serde(default)]
    pub votes: [Option<u8>; SEATS],
    /// The keep's Hollow Riders still to come in this wave (2026-12-19).
    #[serde(default)]
    pub riders: u32,
    /// Each seat that has readied up in this lead-in or breather (playtest,
    /// 2026-12-20): once every wizard in play has, and none owes a pick, the
    /// next wave comes at once instead of at the end of the wait.
    #[serde(default)]
    pub ready: [bool; SEATS],
}

/// The gates that take turns (AGENTS.md, 2026-12-19): on the maps named,
/// `open` of the gates are open at once, and every `every` steps of a wave
/// the oldest open one shuts and the next opens, with a horn `warn` steps
/// before. `every` 0, or no map: every gate is open.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnsTuning {
    pub maps: Vec<String>,
    pub open: u32,
    pub every: u32,
    pub warn: u32,
}

/// A boss's wave after the push that comes as it rises (AGENTS.md,
/// 2026-12-16): every `every` steps a surge of `share` of a whole wave of its
/// number comes in at the gates, unless `most` of a whole wave are on the
/// map or still to come in already, when it comes only to that. `every` 0:
/// no surges.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SurgeTuning {
    pub share: f32,
    pub every: u32,
    pub most: f32,
}

impl Waves {
    pub fn new(tuning: &WavesTuning) -> Waves {
        Waves {
            phase: Phase::Lead,
            wave: 0,
            timer: tuning.first,
            in_phase: 0,
            to_come: 0,
            next_in: 0,
            size: 0,
            came: 0,
            gap: tuning.every,
            level: 0,
            held: 0,
            falls: 0,
            downed: 0,
            wizards_downed: 0,
            revives: 0,
            chapter_from: 0,
            gathering: 0,
            last: false,
            won: 0,
            ended: 0,
            lone_stood: 0,
            lone_down: 0,
            boss: false,
            surge_in: 0,
            butcher_down: false,
            witch_down: false,
            chosen: false,
            votes: [None; SEATS],
            riders: 0,
            ready: [false; SEATS],
        }
    }

    pub(crate) fn enter(&mut self, phase: Phase, timer: u32) {
        self.phase = phase;
        self.timer = timer;
        self.in_phase = 0;
        self.ready = [false; SEATS];
    }
}

/// How a wave is grown for `wizards` wizards: by `per_wizard` for each past
/// the first, and for one alone it is `lone` of a wave.
pub fn team_of(tuning: &WavesTuning, wizards: u32) -> f32 {
    if wizards <= 1 {
        tuning.lone
    } else {
        1.0 + tuning.per_wizard * (wizards - 1) as f32
    }
}

/// How a boss's health is grown for `wizards` wizards: by `per_wizard` for
/// each past the first, as a wave is; one alone meets the whole of it.
pub fn boss_team_of(tuning: &WavesTuning, wizards: u32) -> f32 {
    1.0 + tuning.per_wizard * wizards.saturating_sub(1) as f32
}

/// The zombies of wave `wave` for `wizards` wizards, rounded, at least one:
/// `(base + growth * (wave - 1)) * (1 + per_wizard * (wizards - 1))`, and for
/// one alone `(base + growth * (wave - 1)) * lone`.
pub fn size_of(tuning: &WavesTuning, wave: u32, wizards: u32) -> u32 {
    let base = (tuning.base + tuning.growth * wave.saturating_sub(1)) as f32;
    let more = team_of(tuning, wizards);
    ((base * more).round() as u32).max(1)
}

/// Steps between two zombies of wave `wave` for `wizards` wizards: `every`,
/// shared among the wizards as the wave's size is grown for them, so a wave
/// comes in over about the same time for one wizard or four, and quicker by
/// `quicker` a wave after the first; never under `every_least`, unless
/// `every` itself is.
pub fn gap_of(tuning: &WavesTuning, wave: u32, wizards: u32) -> u32 {
    let more = team_of(tuning, wizards);
    let pace = 1.0 + tuning.quicker * wave.saturating_sub(1) as f32;
    let gap = (tuning.every as f32 / (more * pace)).round() as u32;
    gap.max(tuning.every_least.min(tuning.every)).max(1)
}

pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let tuning = world.tuning.waves.clone();
    world.waves.in_phase = world.waves.in_phase.saturating_add(1);
    match world.waves.phase {
        Phase::Lead | Phase::Breather => {
            // While anyone picks, the breather keeps `[picks] ready` steps in
            // hand, so the last to pick has them to swap slots in.
            if held_for_a_pick(world) {
                world.waves.timer = world.waves.timer.max(world.tuning.picks.ready);
            }
            // A new run's card of the two campaigns holds the farm's lead-in.
            if chapters::choosing(world) {
                world.waves.timer = world.waves.timer.max(2);
            }
            // Every wizard in play ready, and nobody still to pick: the wait
            // is over. A wizard alone goes on as soon as it readies.
            if all_ready(world) {
                world.waves.timer = world.waves.timer.min(1);
            }
            world.waves.timer = world.waves.timer.saturating_sub(1);
            if world.waves.timer == 0 && world.in_play().next().is_some() && !held_for_a_pick(world)
            {
                if world.waves.phase == Phase::Breather && chapters::done(world) {
                    chapters::open(world, events);
                } else if let Some(task) = crate::objectives::due(world) {
                    // A wave with a task: Chapter III's objectives.
                    crate::objectives::start(world, task, events);
                } else if world.waves.phase == Phase::Breather && crate::jailer::due(world) {
                    crate::jailer::start(world, events);
                } else if world.waves.phase == Phase::Breather && crate::regent::due(world) {
                    crate::regent::start(world, events);
                } else if world.waves.phase == Phase::Breather && lich::due(world) {
                    start_last(world, events);
                } else if world.waves.phase == Phase::Breather && crate::king::due(world) {
                    crate::king::start(world, events);
                } else if world.waves.phase == Phase::Breather && butcher::due(world) {
                    butcher::start(world, events);
                } else if world.waves.phase == Phase::Breather && crate::witch::due(world) {
                    crate::witch::start(world, events);
                } else if world.waves.phase == Phase::Breather && rider::due(world) {
                    rider::start(world, events);
                } else {
                    start_wave(world, 1.0, events);
                }
            }
        }
        Phase::Way => {
            chapters::step(world, events);
        }
        Phase::Wave => {
            let in_play = world.in_play().count();
            if in_play == 0 || world.up().next().is_some() {
                // A lone wizard's lie-down starts over once anyone stands or
                // nobody is left: it is never hurried by an old count.
                world.waves.lone_down = 0;
            }
            if in_play > 0 && world.up().next().is_none() && !lone_stand(world, events) {
                world.waves.lone_down = 0;
                world.waves.falls += 1;
                events.push(Event::Fallen {
                    wave: world.waves.wave,
                });
                world.waves.enter(Phase::Fallen, tuning.fallen);
                return;
            }
            if world.objective.is_some() {
                if crate::objectives::step(world, events) {
                    // The cart is over the river: Chapter III is won, its
                    // dawn, as the lich's fall was.
                    crate::objectives::home(world);
                    world.waves.held += 1;
                    world.waves.won += 1;
                    events.push(Event::WaveHeld {
                        wave: world.waves.wave,
                    });
                    let dawn = world.tuning.zombie.cast.dawn;
                    world.waves.enter(Phase::Dawn, dawn);
                    stand_everyone_up(world, events);
                    return;
                }
            } else if world.waves.last && world.chapter == chapters::DUNGEON && world.tuning.zombie.jail.on {
                if crate::jailer::jailer(world).is_none() {
                    // The Jailer is down: Chapter II is won, its dawn.
                    crate::jailer::fall(world, events);
                    world.waves.to_come = 0;
                    world.waves.boss = false;
                    world.waves.held += 1;
                    world.waves.won += 1;
                    events.push(Event::WaveHeld {
                        wave: world.waves.wave,
                    });
                    let dawn = world.tuning.zombie.cast.dawn;
                    world.waves.enter(Phase::Dawn, dawn);
                    stand_everyone_up(world, events);
                    return;
                }
            } else if world.waves.last && world.chapter == chapters::BARROW {
                if crate::king::king(world).is_none() {
                    // The barrow king is down: the run is won, the true dawn.
                    crate::king::fall(world, events);
                    world.waves.to_come = 0;
                    world.waves.boss = false;
                    world.waves.held += 1;
                    world.waves.ended += 1;
                    events.push(Event::WaveHeld {
                        wave: world.waves.wave,
                    });
                    let dawn = world.tuning.zombie.cast.dawn;
                    world.waves.enter(Phase::Dawn, dawn);
                    stand_everyone_up(world, events);
                    return;
                }
            } else if world.waves.last && lich::lich(world).is_none() {
                lich::fall(world, events);
                world.waves.to_come = 0;
                world.waves.boss = false;
                world.waves.held += 1;
                world.waves.won += 1;
                events.push(Event::WaveHeld {
                    wave: world.waves.wave,
                });
                let dawn = world.tuning.zombie.cast.dawn;
                world.waves.enter(Phase::Dawn, dawn);
                stand_everyone_up(world, events);
                return;
            }
            if world.waves.boss && rider::riders_wave(world) {
                // The keep's riders: once the last has come and is unhorsed
                // the surges stop, and the wave is held as any other once
                // the map is clear.
                if rider::done(world) {
                    world.waves.boss = false;
                    events.push(Event::RidersDown);
                }
            } else if world.waves.boss
                && !world.waves.last
                && world.objective.is_none()
                && butcher::boss_down(world)
            {
                // The butcher or the witch doctor is down: the rest go with
                // it, and the wave is held as any other.
                if world.chapter == chapters::FEN {
                    crate::witch::fall(world, events);
                } else if world.chapter == chapters::PALACE && world.tuning.zombie.regency.on {
                    crate::regent::fall(world, events);
                } else {
                    butcher::fall(world, events);
                }
                world.waves.to_come = 0;
                world.waves.boss = false;
            }
            if world.waves.boss {
                surge(world, events);
            }
            turn(world, events);
            world.waves.next_in = world.waves.next_in.saturating_sub(1);
            if world.waves.to_come > 0
                && world.waves.next_in == 0
                && world.zombies.len() < tuning.most as usize
            {
                come_in(world);
                world.waves.to_come -= 1;
                world.waves.next_in = world.waves.gap.max(1);
            }
            // A wave with a task is not held till the task is done, though
            // the map be clear between two surges.
            let task_left = world.objective.as_ref().is_some_and(|objective| !objective.done);
            if world.waves.to_come == 0 && world.zombies.is_empty() && !task_left {
                world.waves.held += 1;
                world.waves.level += 1;
                events.push(Event::WaveHeld {
                    wave: world.waves.wave,
                });
                world.waves.enter(Phase::Breather, tuning.breather);
                stand_everyone_up(world, events);
                // The wave's task goes with it, and its gates open again.
                world.objective = None;
            }
        }
        Phase::Dawn if world.chapter == chapters::CRYPT && chapters::act_two(world) => {
            // The lich's dawn is the run's middle: the team climbs out into
            // the fen, as it is, and the run is kept there.
            world.waves.timer = world.waves.timer.saturating_sub(1);
            if world.waves.timer == 0 {
                chapters::go_on(world, events);
                crate::saving::keep(world);
            }
        }
        Phase::Fallen | Phase::Dawn => {
            world.waves.timer = world.waves.timer.saturating_sub(1);
            if world.waves.timer == 0 {
                start_over(world);
            }
        }
    }
}

/// A wizard alone in play who is down, with a stand-up left in the chapter
/// (`[wizard] lone_stands`): lies down for a friend's stand-up time and then
/// stands, as a friend would have stood them. True while that holds the fall.
fn lone_stand(world: &mut World, events: &mut Vec<Event>) -> bool {
    let tuning = world.tuning.wizard.clone();
    let alone: Vec<usize> = world.in_play().map(|(seat, _)| seat).collect();
    let [seat] = alone[..] else {
        return false;
    };
    if world.waves.lone_stood >= tuning.lone_stands {
        return false;
    }
    world.waves.lone_down += 1;
    let steps = tuning.revive_steps.max(1);
    let wizard = &mut world.seats[seat].wizard;
    if world.waves.lone_down >= steps {
        wizard.down = false;
        wizard.revive = 0;
        wizard.hearts = wizards::STAND_UP_HEARTS.min(tuning.hearts.max(1));
        wizard.guard = wizards::STAND_UP_GUARD;
        let at = wizard.center();
        world.waves.lone_down = 0;
        world.waves.lone_stood += 1;
        world.waves.revives += 1;
        events.push(Event::Revived { on: seat as u32 });
        if tuning.lone_push > 0.0 && tuning.lone_reach > 0.0 {
            crate::spells::throw_back(world, at, tuning.lone_reach, tuning.lone_push, seat as u32);
        }
    }
    true
}

/// Whether the breather waits on: a wizard in play still owes a pick, and
/// the breather has not lasted its most.
/// Whether seat `seat` may ready up now: it is in play, in a lead-in or a
/// breather with no card of the campaigns up, and owes no pick.
pub fn may_ready(world: &World, seat: usize) -> bool {
    matches!(world.waves.phase, Phase::Lead | Phase::Breather)
        && !chapters::choosing(world)
        && world.seats[seat].in_play()
        && !picks::owes(world, seat)
}

/// Each seat that presses `ready` while it may readies up (playtest,
/// 2026-12-20). It stays ready till the lead-in or breather ends.
pub fn ready_step(world: &mut World, held: &[Input; SEATS]) {
    for (seat, input) in held.iter().enumerate() {
        if world.waves.ready[seat] || !may_ready(world, seat) || crate::codex::open(world, seat) {
            continue;
        }
        let prev = world.prev[seat];
        if input.held(crate::controls::READY) && !prev.held(crate::controls::READY) {
            world.waves.ready[seat] = true;
        }
    }
}

/// The wizards in play still to ready up, in a lead-in or a breather.
pub fn not_ready(world: &World) -> usize {
    world
        .in_play()
        .filter(|(seat, _)| !world.waves.ready[*seat])
        .count()
}

/// Every wizard in play has readied up and none owes a pick: the wait ends.
pub fn all_ready(world: &World) -> bool {
    matches!(world.waves.phase, Phase::Lead | Phase::Breather)
        && !chapters::choosing(world)
        && world.in_play().next().is_some()
        && not_ready(world) == 0
        && !picks::anyone_owes(world)
}

pub fn held_for_a_pick(world: &World) -> bool {
    world.waves.phase == Phase::Breather
        && world.waves.in_phase < world.tuning.picks.hold
        && picks::anyone_owes(world)
}

/// The run's last wave: a wave as any other, and the lich rises at its slab.
pub fn start_last(world: &mut World, events: &mut Vec<Event>) {
    let share = lich::wave_share(world);
    start_wave(world, share, events);
    world.waves.last = true;
    start_surges(world);
    lich::rise(world, events);
}

/// A boss's wave begins: after its push, its first surge comes in `[waves.surge]
/// every` steps.
pub fn start_surges(world: &mut World) {
    world.waves.boss = true;
    world.waves.surge_in = world.tuning.waves.surge.every;
}

/// The same for a task's wave, by its own wait when it has one.
pub fn start_task_surges(world: &mut World) {
    start_surges(world);
    let own = world.tuning.objectives.surge.every;
    if own > 0 {
        world.waves.surge_in = own;
    }
}

/// A step of a boss's wave: when the wait is out a surge comes in at the
/// gates, a share of a whole wave of its number for the wizards in play,
/// cut to what keeps the zombies on the map and still to come within the
/// most; none when that is reached already.
fn surge(world: &mut World, events: &mut Vec<Event>) {
    // A task's wave has surges of its own (`[objectives.surge]`).
    let own = &world.tuning.objectives.surge;
    let tuning = if world.objective.is_some() && own.every > 0 {
        own.clone()
    } else {
        world.tuning.waves.surge.clone()
    };
    if tuning.every == 0 {
        return;
    }
    world.waves.surge_in = world.waves.surge_in.saturating_sub(1);
    if world.waves.surge_in > 0 {
        return;
    }
    world.waves.surge_in = tuning.every;
    let wizards = world.in_play().count() as u32;
    let mut whole = size_of(&world.tuning.waves, world.waves.wave, wizards) as f32;
    // The lich's wave is less of one for a smaller team.
    if lich::lich(world).is_some() {
        whole *= lich::team(world);
    }
    let most = (whole * tuning.most).round() as u32;
    let bosses = (world.zombies.iter())
        .filter(|zombie| zombie.kind.boss() || zombie.kind == Kind::Rider)
        .count() as u32;
    let on = world.zombies.len() as u32 - bosses + world.waves.to_come;
    // The witch doctor's wave is more of the dead it raises than of those
    // at the gates.
    let share = if world.chapter == chapters::FEN {
        tuning.share * world.tuning.zombie.witchcraft.surge_share.max(0.0)
    } else {
        tuning.share
    };
    if share <= 0.0 {
        return;
    }
    let share = ((whole * share).round() as u32).max(1);
    let zombies = share.min(most.saturating_sub(on));
    if zombies == 0 {
        return;
    }
    world.waves.to_come += zombies;
    world.waves.size += zombies;
    events.push(Event::Surge { zombies });
}

/// A wave starts, `share` of the size of a wave of its number.
pub fn start_wave(world: &mut World, share: f32, events: &mut Vec<Event>) {
    let wizards = world.in_play().count() as u32;
    let waves = &mut world.waves;
    waves.wave += 1;
    let whole = size_of(&world.tuning.waves, waves.wave, wizards);
    waves.size = (whole as f32 * share).round() as u32;
    waves.to_come = waves.size;
    waves.gap = gap_of(&world.tuning.waves, waves.wave, wizards);
    waves.came = 0;
    waves.next_in = 0;
    waves.boss = false;
    waves.surge_in = 0;
    waves.enter(Phase::Wave, 0);
    events.push(Event::WaveStarted {
        wave: waves.wave,
        zombies: waves.size,
        wizards,
    });
    // Who is there for a run's first wave has the whole of it to stay up.
    if waves.wave == 1 {
        for seat in &mut world.seats {
            seat.never_down = seat.in_play() && !seat.wizard.down;
        }
    }
    rider::arm(world, events);
}

/// One zombie comes in at the next gate, nudged a pixel or two so a line of
/// them does not stack.
fn come_in(world: &mut World) {
    let gates = open_cells(world);
    // Every gate shut at its winch: none comes.
    if gates.is_empty() {
        return;
    }
    let gate = gates[world.waves.came as usize % gates.len()];
    world.waves.came += 1;
    let nudge = world.rng.index(5) as i32 - 2;
    let id = world.ids.next_id();
    let kind = kind_for(world);
    let health = health_of(&world.tuning, world.waves.wave, kind);
    // The bog dead rise out of the water at the map's bog cells, if it has
    // any, not at its gates.
    let bogs: Vec<Cell> = world.map.spawns_of("bog").collect();
    if kind == Kind::Bog && !bogs.is_empty() {
        let cell = bogs[world.rng.index(bogs.len())];
        let mut zombie = Zombie::of(kind, &world.map, cell, id, health, nudge);
        zombie.rise = world.tuning.zombie.witchcraft.rise;
        world.zombies.push(zombie);
        return;
    }
    let zombie = Zombie::of(kind, &world.map, gate, id, health, nudge);
    world.zombies.push(zombie);
}

/// The map's gates, each a run of gate cells side by side, in the order of
/// their first cells on the map.
pub fn gate_runs(map: &Map) -> Vec<Vec<Cell>> {
    let mut runs: Vec<Vec<Cell>> = Vec::new();
    for cell in map.spawns_of("gate") {
        let beside =
            |other: &Cell| cell.col.abs_diff(other.col) <= 1 && cell.row.abs_diff(other.row) <= 1;
        match runs.iter_mut().find(|run| run.iter().any(beside)) {
            Some(run) => run.push(cell),
            None => runs.push(vec![cell]),
        }
    }
    runs
}

/// Whether the gates of the map the team is on take turns: it is named in
/// `[waves.turns] maps` and has more gates than are open at once.
pub fn turning(world: &World) -> bool {
    let turns = &world.tuning.waves.turns;
    let map = chapters::chapter(world).map;
    turns.every > 0
        && turns.open > 0
        && turns.maps.iter().any(|name| name == map)
        && gate_runs(&world.map).len() > turns.open as usize
}

/// The turn the gates are at: in a wave, its number and the turns since it
/// began; else the next wave's first. Each wave so begins at a gate of its
/// own.
fn turn_now(world: &World) -> u32 {
    let waves = &world.waves;
    let every = world.tuning.waves.turns.every.max(1);
    match waves.phase {
        Phase::Wave => waves.wave + waves.in_phase / every,
        _ => waves.wave + 1,
    }
}

/// Which of [`gate_runs`] are open now: every one unless the gates turn.
pub fn open_runs(world: &World) -> Vec<usize> {
    let runs = gate_runs(&world.map).len();
    if !turning(world) {
        return (0..runs).collect();
    }
    let base = turn_now(world) as usize;
    let open = world.tuning.waves.turns.open as usize;
    (0..open).map(|at| (base + at) % runs).collect()
}

/// The gate that opens next and the one that shuts then, while the horn for
/// them has sounded: the last `warn` steps before a turn of a wave.
pub fn opening(world: &World) -> Option<(usize, usize)> {
    if !turning(world) || world.waves.phase != Phase::Wave {
        return None;
    }
    let turns = &world.tuning.waves.turns;
    let every = turns.every.max(1);
    let left = every - world.waves.in_phase % every;
    if left > turns.warn {
        return None;
    }
    let runs = gate_runs(&world.map).len();
    let base = turn_now(world) as usize;
    Some(((base + turns.open as usize) % runs, base % runs))
}

/// The gate cells open now, in their order on the map, as every map's were
/// before its gates took turns: a wave comes in at them by turns.
pub fn open_cells(world: &World) -> Vec<Cell> {
    // A gate shut at its winch lets none in (`objectives`).
    if matches!(&world.objective, Some(objective) if objective.task == crate::objectives::Task::Gates) {
        let runs = gate_runs(&world.map);
        return (world.map.spawns_of("gate"))
            .filter(|cell| {
                let run = runs.iter().position(|run| run.contains(cell));
                !run.is_some_and(|run| crate::objectives::shut(world, run))
            })
            .collect();
    }
    if !turning(world) {
        return world.map.spawns_of("gate").collect();
    }
    let runs = gate_runs(&world.map);
    let open: Vec<Cell> = (open_runs(world).into_iter())
        .flat_map(|run| runs[run].clone())
        .collect();
    world.map.spawns_of("gate").filter(|cell| open.contains(cell)).collect()
}

/// A step of a wave on a map whose gates turn: the horn `warn` steps before
/// a turn, and at the turn the gate that opens lets in the riders due.
fn turn(world: &mut World, events: &mut Vec<Event>) {
    if !turning(world) {
        return;
    }
    let turns = world.tuning.waves.turns.clone();
    let every = turns.every.max(1);
    let at = world.waves.in_phase % every;
    if turns.warn > 0
        && turns.warn < every
        && at == every - turns.warn
        && let Some((gate, _)) = opening(world)
    {
        events.push(Event::Horn { gate: gate as u32 });
    }
    if at == 0 {
        let runs = gate_runs(&world.map).len();
        let base = turn_now(world) as usize;
        let gate = (base + turns.open as usize - 1) % runs;
        let shut = (base + runs - 1) % runs;
        events.push(Event::GatesTurned {
            gate: gate as u32,
            shut: shut as u32,
        });
        rider::at_turn(world, gate, events);
    }
}

/// The kind of the next zombie to come in: a roll of the world's `Rng`
/// against each kind's share of the wave in [`ROLLED`]'s order; what none
/// takes is a walker. Where the shares come to more than all but `[waves]
/// walkers_least` of the wave, as they do deep in the second act, each is
/// cut by the same part, so every kind still comes, walkers too.
pub fn kind_for(world: &mut World) -> Kind {
    let wave = world.waves.wave;
    let roll = world.rng.f32();
    let room = 1.0 - world.tuning.waves.walkers_least;
    // A ghoul comes only where there is an edge to climb.
    let edged = crate::heights::has_edges(&world.map);
    let comes = |kind: &Kind| *kind != Kind::Ghoul || edged;
    let total: f32 = (ROLLED.iter())
        .filter(|kind| comes(kind))
        .filter_map(|kind| world.tuning.zombie.of(*kind))
        .map(|tuning| tuning.share_in(wave))
        .sum();
    let cut = if total > room { room / total } else { 1.0 };
    let mut under = 0.0;
    for kind in ROLLED {
        if !comes(&kind) {
            continue;
        }
        if let Some(tuning) = world.tuning.zombie.of(kind) {
            under += tuning.share_in(wave) * cut;
            if roll < under {
                return kind;
            }
        }
    }
    Kind::Walker
}

/// The kinds a zombie coming in is rolled for, in order: a new kind goes at
/// the end, so the waves before it comes in roll as they did.
const ROLLED: [Kind; 10] = [
    Kind::Brute,
    Kind::Runner,
    Kind::Spitter,
    Kind::Knight,
    Kind::Bloater,
    Kind::Archer,
    Kind::Wraith,
    Kind::Bog,
    Kind::Grave,
    Kind::Ghoul,
];

/// The health of a zombie of `kind` in wave `wave`: a walker's, times the
/// kind's.
pub fn health_of(tuning: &crate::Tuning, wave: u32, kind: Kind) -> u32 {
    let walker = health_in(tuning, wave) as f32;
    let times = tuning.zombie.of(kind).map_or(1.0, |kind| kind.health);
    ((walker * times).round() as u32).max(1)
}

/// A walker's health in wave `wave`: the tuning's, grown by `[waves] tougher`
/// a wave after the first, so a team that picks every wave meets more.
pub fn health_in(tuning: &crate::Tuning, wave: u32) -> u32 {
    let grow = 1.0 + tuning.waves.tougher * wave.saturating_sub(1) as f32;
    (tuning.zombie.health as f32 * grow).round() as u32
}

/// A wave held: every wizard down stands up, and every wizard has its hearts
/// back.
fn stand_everyone_up(world: &mut World, events: &mut Vec<Event>) {
    world.waves.lone_down = 0;
    for seat in 0..SEATS {
        let hearts = world.seats[seat].hearts_most(&world.tuning, world.chapter);
        let slot = &mut world.seats[seat];
        // The wave it left lying down in is over.
        slot.left_down = false;
        if !slot.in_play() {
            continue;
        }
        if slot.wizard.down {
            slot.wizard.down = false;
            slot.wizard.revive = 0;
            events.push(Event::Revived { on: seat as u32 });
        }
        slot.wizard.hearts = hearts;
    }
}

/// After a fall: the map is cleared, every seat has the spells a run starts
/// with and none of its picks, those here stand at their start, and the run
/// begins again from the lead-in at level 0.
fn start_over(world: &mut World) {
    world.chapter = 0;
    world.waves.chapter_from = 0;
    world.kept = None;
    chapters::load(world);
    world.zombies.clear();
    world.bolts.clear();
    world.orbs.clear();
    world.biles.clear();
    world.gases.clear();
    world.arrows.clear();
    world.dolls.clear();
    world.decrees.clear();
    world.golds.clear();
    world.hooks.clear();
    world.stones.clear();
    world.blasts.clear();
    world.objective = None;
    picks::forget(world);
    for seat in 0..SEATS {
        world.seats[seat].left_down = false;
        if world.seats[seat].here {
            wizards::bring_in(world, seat);
        }
    }
    let first = world.tuning.waves.first;
    let waves = &mut world.waves;
    waves.wave = 0;
    waves.level = 0;
    waves.last = false;
    waves.boss = false;
    waves.butcher_down = false;
    waves.witch_down = false;
    waves.chosen = false;
    waves.votes = [None; SEATS];
    waves.to_come = 0;
    waves.riders = 0;
    waves.size = 0;
    waves.enter(Phase::Lead, first);
}
