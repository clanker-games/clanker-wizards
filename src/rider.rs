//! The Hollow Rider, the keep's own (AGENTS.md, 2026-12-19): a dead knight
//! of the keep's garrison on a dead horse. One comes in the keep's wave
//! before its last, and three to six, for one to four wizards, in its last,
//! two as it starts and more at each gate that opens. It never stands to
//! bite: a wizard it sees it wheels round at, its lance lowered at them,
//! then gallops at them, bending its way after them till it has passed, and
//! on, throwing whoever it rides into; then it wheels round for another
//! pass. A wall ahead stumbles it. Its horse brought down, it gets up on
//! foot as a bone knight. The last wave comes in surges till every rider is
//! unhorsed, and is held once the map is clear.

use engine::prelude::*;
use engine::trig;
use serde::{Deserialize, Serialize};

use crate::{Event, Kind, Phase, World, Zombie, chapters, waves, zombies};

/// Its riding: `[zombie.riding]`. None in a tuning from before it, which has
/// no riders.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RidingTuning {
    /// Whether the keep's last two waves bring riders.
    pub on: bool,
    /// Riders in the keep's wave before its last, and in its last for one,
    /// two, three and four wizards.
    pub before_last: u32,
    pub last: [u32; 4],
    /// Riders that come in as the last wave starts, and at each gate that
    /// opens after.
    pub first: u32,
    pub per_turn: u32,
    /// The push that comes with the last wave, a share of a wave of its
    /// number; then it comes in surges (`[waves.surge]`).
    pub wave_share: f32,
    /// How far it sees a wizard to ride at, pixels.
    pub reach: f32,
    /// Its wheel round: the least steps, pixels a second, degrees a second
    /// it turns, and how near it faces its wizard, degrees, to set off.
    pub wheel: u32,
    pub wheel_speed: f32,
    pub wheel_turn: f32,
    pub aim: f32,
    /// Its gallop: the steps, pixels a second, and degrees a second it bends
    /// after its wizard till it has passed them.
    pub gallop: u32,
    pub gallop_speed: f32,
    pub turn: f32,
    /// How hard it throws a wizard it rides into, pixels a second.
    pub throw: f32,
    /// Steps it stands after it rides into a wall, and from a gallop's end to
    /// its next wheel.
    pub stumble: u32,
    pub wait: u32,
    /// Its health on foot, times a bone knight's in its wave.
    pub foot_health: f32,
    /// Its share of a stun's steps, after a brute's (`big`) is taken.
    pub stun_share: f32,
}

/// Where a rider is in a pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pass {
    /// It wheels round at its wizard, its lance lowered.
    Wheel,
    /// It gallops.
    Gallop,
}

/// How far in front of its middle a gallop looks for a wall, pixels.
pub const LOOK: f32 = 7.0;

/// How near its middle a wizard's comes to be ridden into, pixels.
pub const RIDE_INTO: f32 = 10.0;

/// Dust where a horse goes down or stumbles.
pub const THROWN: Emitter = Emitter {
    count: 34,
    life: 36,
    speed: 52.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 2.8,
    gravity: 70.0,
    size: 1.0,
    color: Color::hex(0x9294a8),
    fade: false,
};

impl Zombie {
    /// Where a rider is in a pass, if it is in one: `charge` counts its
    /// steps, and `charge_ran` its gallop's.
    pub fn pass(&self) -> Option<Pass> {
        if self.kind != Kind::Rider || self.charge == 0 {
            None
        } else if self.charge_ran == 0 {
            Some(Pass::Wheel)
        } else {
            Some(Pass::Gallop)
        }
    }
}

/// Whether the keep's riders are on in the tuning, and the team is in the
/// keep.
fn in_the_keep(world: &World) -> bool {
    world.tuning.zombie.riding.on && world.chapter == chapters::KEEP
}

/// The wave on now's place among the keep's: 1 its first.
fn wave_of_keep(world: &World) -> u32 {
    world.waves.wave.saturating_sub(world.waves.chapter_from)
}

/// Whether the wave on now is the keep's last, the riders'.
pub fn riders_wave(world: &World) -> bool {
    let waves = world.tuning.chapters.waves_of(chapters::KEEP);
    in_the_keep(world) && waves > 0 && wave_of_keep(world) == waves
}

/// Whether the keep's last wave, the riders', is due: the keep's other
/// waves are held.
pub fn due(world: &World) -> bool {
    let waves = world.tuning.chapters.waves_of(chapters::KEEP);
    in_the_keep(world)
        && waves > 0
        && !world.waves.boss
        && wave_of_keep(world) + 1 == waves
}

/// The riders' wave: its push, then surges, and two riders come.
pub fn start(world: &mut World, events: &mut Vec<Event>) {
    let share = world.tuning.zombie.riding.wave_share.clamp(0.0, 1.0);
    waves::start_wave(world, share, events);
    waves::start_surges(world);
}

/// How many riders the last wave brings for the wizards in play.
pub fn last_riders(world: &World) -> u32 {
    let wizards = world.in_play().count().clamp(1, 4);
    world.tuning.zombie.riding.last[wizards - 1]
}

/// A wave begins: in the keep's wave before its last, its rider is due at
/// the first gate that opens; in its last, its riders, the first of them
/// now at the gates open. Where the gates do not turn, all come now.
pub fn arm(world: &mut World, events: &mut Vec<Event>) {
    world.waves.riders = 0;
    if !in_the_keep(world) {
        return;
    }
    let waves = world.tuning.chapters.waves_of(chapters::KEEP);
    let riding = world.tuning.zombie.riding.clone();
    let at = wave_of_keep(world);
    if waves >= 2 && at + 1 == waves {
        world.waves.riders = riding.before_last;
    } else if at == waves {
        world.waves.riders = last_riders(world);
    } else {
        return;
    }
    let now = if waves::turning(world) {
        if at == waves { riding.first } else { 0 }
    } else {
        world.waves.riders
    };
    let runs = waves::open_runs(world);
    for index in 0..now.min(world.waves.riders) {
        let gate = runs[index as usize % runs.len().max(1)];
        come(world, gate, 1, events);
    }
}

/// The gates turned and `gate` opened: the riders due come in at it.
pub fn at_turn(world: &mut World, gate: usize, events: &mut Vec<Event>) {
    if world.waves.riders == 0 {
        return;
    }
    let per_turn = world.tuning.zombie.riding.per_turn.max(1);
    come(world, gate, per_turn, events);
}

/// Up to `riders` of the riders due come in at gate run `gate`, side by
/// side along it.
fn come(world: &mut World, gate: usize, riders: u32, events: &mut Vec<Event>) {
    let runs = waves::gate_runs(&world.map);
    let Some(cells) = runs.get(gate) else {
        return;
    };
    let cells = cells.clone();
    let riders = riders.min(world.waves.riders);
    if riders == 0 || cells.is_empty() {
        return;
    }
    let health = waves::health_of(&world.tuning, world.waves.wave, Kind::Rider);
    let wait = world.tuning.zombie.riding.wait;
    for index in 0..riders {
        let cell = cells[index as usize % cells.len()];
        let id = world.ids.next_id();
        let mut rider = Zombie::of(Kind::Rider, &world.map, cell, id, health, 0);
        rider.charge_wait = wait;
        let feet = rider.feet();
        world.zombies.push(rider);
        let tick = world.tick;
        world.bursts.push(Burst::new(zombies::DUST, feet, tick, id));
    }
    world.waves.riders -= riders;
    events.push(Event::RidersCame { riders });
}

/// Whether the riders' wave has none left to fight on horse: every rider
/// has come and been unhorsed.
pub fn done(world: &World) -> bool {
    world.waves.riders == 0 && !world.zombies.iter().any(|zombie| zombie.kind == Kind::Rider)
}

/// The velocity it moves at this step while in a pass, in place of its
/// walk: its way at its wheel's speed or its gallop's.
pub fn moving(zombie: &Zombie, tuning: &RidingTuning) -> Option<Vec2> {
    match zombie.pass()? {
        Pass::Wheel => Some(zombie.charge_way * tuning.wheel_speed),
        Pass::Gallop => Some(zombie.charge_way * tuning.gallop_speed),
    }
}

/// `way` turned toward `want` by at most `most` radians.
pub fn turn_toward(way: Vec2, want: Vec2, most: f32) -> Vec2 {
    if want == Vec2::ZERO {
        return way;
    }
    if way == Vec2::ZERO {
        return want;
    }
    let (sin, cos) = trig::sin_cos(most);
    if way.dot(want) >= cos {
        return want;
    }
    let cross = way.x * want.y - way.y * want.x;
    let sin = if cross < 0.0 { -sin } else { sin };
    vec2(way.x * cos - way.y * sin, way.x * sin + way.y * cos).normalized()
}

/// A step of each rider's, before the crowd walks: a pass goes on, or one
/// begins at the nearest wizard it can see.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    if !world.zombies.iter().any(|zombie| zombie.kind == Kind::Rider) {
        return;
    }
    let tuning = world.tuning.zombie.riding.clone();
    for index in 0..world.zombies.len() {
        let zombie = &mut world.zombies[index];
        if zombie.kind != Kind::Rider || zombie.health == 0 {
            continue;
        }
        zombie.charge_wait = zombie.charge_wait.saturating_sub(1);
        // A stun or chains end a pass: it stands, and wheels again after.
        if zombie.stun > 0 || zombie.held > 0 {
            if zombie.charge > 0 {
                end(zombie, &tuning);
            }
            continue;
        }
        if zombie.charge > 0 {
            ride(world, index, &tuning, events);
        } else {
            begin(world, index, &tuning, events);
        }
    }
}

fn end(zombie: &mut Zombie, tuning: &RidingTuning) {
    zombie.charge = 0;
    zombie.charge_ran = 0;
    zombie.charge_done = false;
    zombie.charge_struck = 0;
    zombie.charge_wait = tuning.wait;
}

/// With no pass under way and its wait out: the nearest wizard up within its
/// reach, with nothing solid between, has it wheel round at them.
fn begin(world: &mut World, index: usize, tuning: &RidingTuning, events: &mut Vec<Event>) {
    if world.zombies[index].charge_wait > 0 {
        return;
    }
    let from = world.zombies[index].body.center();
    let nearest = world
        .up()
        .map(|(seat, wizard)| (seat, wizard.center()))
        .filter(|(_, at)| {
            at.distance(from) <= tuning.reach && zombies::open_between(&world.map, from, *at)
        })
        .min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from)));
    let Some((seat, _)) = nearest else {
        return;
    };
    let zombie = &mut world.zombies[index];
    zombie.charge = 1;
    zombie.charge_on = seat as u32;
    zombie.charge_ran = 0;
    zombie.charge_done = false;
    zombie.charge_struck = 0;
    zombie.charge_way = zombie.facing();
    events.push(Event::Lowered { on: seat as u32 });
}

/// A pass goes on: wheeling, it turns at its wizard and sets off once it
/// faces them; galloping, it bends after them till it has passed them,
/// throws whoever it rides into once, and pulls up at its end or a wall.
fn ride(world: &mut World, index: usize, tuning: &RidingTuning, events: &mut Vec<Event>) {
    let target = world
        .up()
        .find(|(seat, _)| *seat as u32 == world.zombies[index].charge_on)
        .map(|(_, wizard)| wizard.center());
    let zombie = &mut world.zombies[index];
    zombie.charge += 1;
    let from = zombie.body.center();
    match zombie.pass() {
        Some(Pass::Wheel) => {
            let Some(at) = target else {
                end(zombie, tuning);
                return;
            };
            let want = (at - from).normalized();
            let most = (tuning.wheel_turn * DT).to_radians();
            zombie.charge_way = turn_toward(zombie.charge_way, want, most);
            if zombie.charge_way.x.abs() > 0.2 {
                zombie.facing_left = zombie.charge_way.x < 0.0;
            }
            let (_, aimed) = trig::sin_cos(tuning.aim.to_radians());
            let facing = zombie.charge_way.dot(want) >= aimed;
            if (zombie.charge > tuning.wheel && facing) || zombie.charge > tuning.wheel * 3 {
                zombie.charge_ran = 1;
                events.push(Event::Galloped {
                    on: zombie.charge_on,
                });
            }
        }
        Some(Pass::Gallop) => {
            zombie.charge_ran += 1;
            // It bends after its wizard till it has passed them, then rides
            // straight on.
            if let Some(at) = target
                && !zombie.charge_done
            {
                let to = at - from;
                if to.dot(zombie.charge_way) < 0.0 {
                    zombie.charge_done = true;
                } else {
                    let most = (tuning.turn * DT).to_radians();
                    zombie.charge_way = turn_toward(zombie.charge_way, to.normalized(), most);
                }
            }
            if zombie.charge_way.x.abs() > 0.2 {
                zombie.facing_left = zombie.charge_way.x < 0.0;
            }
            let ahead = from + zombie.charge_way * LOOK;
            let wall = world
                .map
                .cell_at(ahead)
                .is_none_or(|cell| world.map.is_solid(cell));
            if wall {
                end(zombie, tuning);
                zombie.stun = zombie.stun.max(tuning.stumble);
                let (tick, id) = (world.tick, zombie.id);
                world.bursts.push(Burst::new(THROWN, ahead, tick, id));
                events.push(Event::Stumbled);
                return;
            }
            if zombie.charge_ran > tuning.gallop {
                end(zombie, tuning);
                return;
            }
            let way = zombie.charge_way;
            let struck = zombie.charge_struck;
            let hit: Vec<usize> = world
                .up()
                .filter(|(seat, wizard)| {
                    struck & (1 << seat) == 0
                        && !wizard.guarded()
                        && wizard.center().distance(from) < RIDE_INTO
                })
                .map(|(seat, _)| seat)
                .collect();
            for seat in hit {
                world.zombies[index].charge_struck |= 1 << seat;
                // Thrown on its way and off to the side it stood on.
                let off = world.seats[seat].wizard.center() - from;
                let side = vec2(-way.y, way.x);
                let side = if off.dot(side) < 0.0 { side * -1.0 } else { side };
                let throw = (way + side).normalized() * tuning.throw;
                events.push(Event::Trampled { on: seat as u32 });
                zombies::wound(world, seat, throw, events);
            }
        }
        None => {}
    }
}

/// A rider's horse is brought down: it gets up on foot, a bone knight of
/// `foot_health` times a knight's health, where it fell.
pub fn unhorse(world: &mut World, index: usize, events: &mut Vec<Event>) {
    let wave = world.waves.wave;
    let share = world.tuning.zombie.riding.foot_health.max(0.0);
    let knight = waves::health_of(&world.tuning, wave, Kind::Knight) as f32;
    let health = ((knight * share).round() as u32).max(1);
    let tick = world.tick;
    let zombie = &mut world.zombies[index];
    let by = zombie.last_by;
    let (feet, id) = (zombie.feet(), zombie.id);
    let (w, h) = Kind::Knight.size();
    let center = zombie.body.center();
    zombie.kind = Kind::Knight;
    zombie.body = Body::new(
        center.x as i32 - w / 2,
        center.y as i32 - h / 2,
        w,
        h,
    );
    zombie.health = health;
    zombie.full = health;
    zombie.charge = 0;
    zombie.charge_ran = 0;
    zombie.charge_done = false;
    zombie.charge_struck = 0;
    zombie.burn = 0;
    zombie.vel = Vec2::ZERO;
    // It stands a moment, getting up.
    zombie.stun = zombie.stun.max(world.tuning.zombie.riding.stumble);
    world.bursts.push(Burst::new(THROWN, feet, tick, id));
    world.waves.downed += 1;
    if let Some(seat) = world.seats.get_mut(by as usize) {
        seat.downed += 1;
    }
    events.push(Event::Unhorsed { by });
}

/// The riders on the map, as they come in the riders' wave and the one
/// before it: for the HUD.
pub fn on_horse(world: &World) -> u32 {
    world
        .zombies
        .iter()
        .filter(|zombie| zombie.kind == Kind::Rider && zombie.health > 0)
        .count() as u32
}

/// Whether a wave of the keep with riders in it is on: for the HUD's count.
pub fn riding(world: &World) -> bool {
    world.waves.phase == Phase::Wave && (world.waves.riders > 0 || on_horse(world) > 0)
}
