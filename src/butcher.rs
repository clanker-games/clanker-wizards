//! The butcher, the town's boss (AGENTS.md, 2026-12-16): it comes in the
//! town's last wave at the north end of the high street, a huge bloated
//! brute with a cleaver. A wizard it can see at a distance it lowers its
//! head at, turning to follow them, then charges in a straight line,
//! throwing whoever it runs into; a charge into a wall dazes it. A wizard
//! close to it it slams the ground round. Its wave comes in surges till it
//! falls, and when it falls the rest fall with it, the wave is held, and
//! each wizard is dealt the card of its ultimate's masteries.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Kind, World, Zombie, waves, zombies};

/// The butcher's charge and slam, and its wave: `[zombie.charge]`. None in a
/// tuning from before it, which has no butcher.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChargeTuning {
    /// Whether the town's last wave is the butcher's.
    pub on: bool,
    /// The push that comes in with it as it rises, a share of a wave of its
    /// number; then its wave comes in surges (`[waves.surge]`).
    pub wave_share: f32,
    /// The farthest and nearest a wizard is for it to lower its head at
    /// them, pixels, with nothing solid between.
    pub reach: f32,
    pub near: f32,
    /// Steps it stands with its head down, following its wizard; then the
    /// most steps it charges, and how fast, pixels a second.
    pub windup: u32,
    pub steps: u32,
    pub speed: f32,
    /// How hard it throws a wizard it runs into, pixels a second.
    pub throw: f32,
    /// Steps it stands dazed after it runs into a wall, and stands after a
    /// charge that did not, and the steps from a charge's end to the next.
    pub dazed: u32,
    pub rest: u32,
    pub wait: u32,
    /// The slam: how near a wizard comes for it to raise its fists, the
    /// steps they are raised, how far round it the slam reaches, how hard it
    /// throws, and the steps from one slam to the next.
    pub slam_near: f32,
    pub slam_windup: u32,
    pub slam_reach: f32,
    pub slam_throw: f32,
    pub slam_wait: u32,
    /// Its share of a stun's steps, after a brute's (`big`) is taken.
    pub stun_share: f32,
}

/// Where it is in a charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Charge {
    /// Its head down, turning to follow its wizard.
    Windup,
    /// It runs the way it set off, throwing whoever it meets.
    Run,
    /// It stands after, dazed if it met a wall.
    Rest,
}

/// Dust where the butcher slams the ground, and where it meets a wall.
pub const SLAM_DUST: Emitter = Emitter {
    count: 28,
    life: 26,
    speed: 60.0,
    angle: 0.0,
    spread: std::f32::consts::PI,
    gravity: 40.0,
    size: 1.0,
    color: Color::hex(0x8a7a62),
    fade: false,
};

/// Blood and dust where it goes down.
pub const FALL: Emitter = Emitter {
    count: 40,
    life: 50,
    speed: 46.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 3.0,
    gravity: 60.0,
    size: 1.0,
    color: Color::hex(0x8a2a2a),
    fade: false,
};

/// How far in front of its middle a charge looks for a wall, pixels.
pub const LOOK: f32 = 6.0;

/// How near its middle a wizard's comes to be run into, pixels.
pub const RUN_INTO: f32 = 9.0;

impl Zombie {
    /// Where the butcher is in its charge, if it charges.
    pub fn charging(&self, tuning: &ChargeTuning) -> Option<Charge> {
        match self.charge {
            0 => None,
            t if t <= tuning.windup => Some(Charge::Windup),
            _ if self.charge_ran < tuning.steps && !self.charge_done => Some(Charge::Run),
            _ => Some(Charge::Rest),
        }
    }
}

/// The butcher, if it is on the map and up.
pub fn butcher(world: &World) -> Option<&Zombie> {
    world
        .zombies
        .iter()
        .find(|zombie| zombie.kind == Kind::Butcher && zombie.health > 0)
}

/// Whether the town's last wave, the butcher's, is due: the waves of the
/// chapter it ends are all held but that one, and it has not come.
pub fn due(world: &World) -> bool {
    let waves = world.tuning.chapters.waves_of(world.chapter);
    world.tuning.zombie.charge.on
        && (world.chapter == TOWN
            || (world.chapter == crate::chapters::PALACE && !world.tuning.zombie.regency.on))
        && waves > 0
        && !world.waves.boss
        && world.waves.wave.saturating_sub(world.waves.chapter_from) + 1 == waves
}

/// The chapter it ends.
pub const TOWN: u32 = 1;

/// Its wave: the push that comes with it, then surges, and it rises.
pub fn start(world: &mut World, events: &mut Vec<Event>) {
    let share = world.tuning.zombie.charge.wave_share.clamp(0.0, 1.0);
    waves::start_wave(world, share, events);
    waves::start_surges(world);
    rise(world, events);
}

/// It rises at the map's `butcher` cell, or its first gate on a map with
/// none, with [`health_for`] the team.
pub fn rise(world: &mut World, events: &mut Vec<Event>) {
    let cell = world
        .map
        .spawns_of("butcher")
        .next()
        .or_else(|| world.map.spawns_of("gate").next())
        .expect("a map with a butcher's cell or a gate");
    let id = world.ids.next_id();
    let health = health_for(world);
    let mut butcher = Zombie::of(Kind::Butcher, &world.map, cell, id, health, 0);
    butcher.charge_wait = world.tuning.zombie.charge.wait / 2;
    let feet = butcher.feet();
    world.zombies.push(butcher);
    let tick = world.tick;
    world.bursts.push(Burst::new(SLAM_DUST, feet, tick, id));
    events.push(Event::ButcherRose);
}

/// Whether the boss of a wave of surges that is not the last is down: the
/// witch doctor's in the fen, else the butcher's.
pub fn boss_down(world: &World) -> bool {
    if world.chapter == crate::chapters::FEN {
        crate::witch::witch(world).is_none()
    } else if world.chapter == crate::chapters::PALACE && world.tuning.zombie.regency.on {
        crate::regent::regent(world).is_none()
    } else {
        butcher(world).is_none()
    }
}

/// A boss of `kind`'s health in wave `wave`, grown for each wizard in play
/// past the first as a wave's size is.
pub fn boss_health(world: &World, kind: Kind, wave: u32) -> u32 {
    let one = waves::health_of(&world.tuning, wave, kind) as f32;
    let wizards = world.in_play().count().max(1) as f32;
    (one * (1.0 + world.tuning.waves.per_wizard * (wizards - 1.0))).round() as u32
}

/// Its health: a butcher's in the wave on now, grown for each wizard past
/// the first as a wave's size is.
pub fn health_for(world: &World) -> u32 {
    health_in(world, world.waves.wave)
}

/// Its health were it to come in wave `wave`, for the wizards in play now.
pub fn health_in(world: &World, wave: u32) -> u32 {
    let one = waves::health_of(&world.tuning, wave, Kind::Butcher) as f32;
    let wizards = world.in_play().count().max(1) as f32;
    (one * (1.0 + world.tuning.waves.per_wizard * (wizards - 1.0))).round() as u32
}

/// The velocity it moves at this step if its charge or slam says, in place
/// of its walk: still with its head down, its fists up or after, and its
/// charge's way at its speed as it runs.
pub fn moving(zombie: &Zombie, tuning: &ChargeTuning) -> Option<Vec2> {
    if zombie.kind != Kind::Butcher {
        return None;
    }
    if zombie.slam > 0 {
        return Some(Vec2::ZERO);
    }
    match zombie.charging(tuning) {
        Some(Charge::Windup | Charge::Rest) => Some(Vec2::ZERO),
        Some(Charge::Run) => Some(zombie.charge_way * tuning.speed),
        None => None,
    }
}

/// A step of the butcher's, before the crowd walks: its charge goes on or
/// starts, and its slam.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let Some(index) = world
        .zombies
        .iter()
        .position(|zombie| zombie.kind == Kind::Butcher && zombie.health > 0)
    else {
        return;
    };
    let tuning = world.tuning.zombie.charge.clone();
    {
        let zombie = &mut world.zombies[index];
        zombie.charge_wait = zombie.charge_wait.saturating_sub(1);
        zombie.slam_wait = zombie.slam_wait.saturating_sub(1);
        // A stun ends a charge's wind-up or a raised slam, though not a run
        // under way.
        if zombie.stun > 0 {
            if zombie.charging(&tuning) == Some(Charge::Windup) {
                end_charge(zombie, &tuning);
            }
            zombie.slam = 0;
            return;
        }
    }
    if world.zombies[index].charge > 0 {
        charge(world, index, &tuning, events);
    } else if world.zombies[index].slam > 0 {
        slam(world, index, &tuning, events);
    } else {
        begin(world, index, &tuning, events);
    }
}

fn end_charge(zombie: &mut Zombie, tuning: &ChargeTuning) {
    zombie.charge = 0;
    zombie.charge_ran = 0;
    zombie.charge_done = false;
    zombie.charge_struck = 0;
    zombie.charge_wait = tuning.wait;
}

/// A charge goes on: in its wind-up it turns to follow its wizard and sets
/// off at its end; as it runs it throws each wizard it meets once, and a
/// wall ahead dazes it; after, it stands.
fn charge(world: &mut World, index: usize, tuning: &ChargeTuning, events: &mut Vec<Event>) {
    let target = world
        .up()
        .find(|(seat, _)| *seat as u32 == world.zombies[index].charge_on)
        .map(|(_, wizard)| wizard.center());
    let zombie = &mut world.zombies[index];
    zombie.charge += 1;
    let from = zombie.body.center();
    match zombie.charging(tuning) {
        Some(Charge::Windup) => {
            let Some(at) = target else {
                end_charge(zombie, tuning);
                return;
            };
            let way = (at - from).normalized();
            if way != Vec2::ZERO {
                zombie.charge_way = way;
            }
            if (at.x - from.x).abs() >= 1.0 {
                zombie.facing_left = at.x < from.x;
            }
            if zombie.charge == tuning.windup {
                events.push(Event::Charged);
            }
        }
        Some(Charge::Run) => {
            zombie.charge_ran += 1;
            let ahead = from + zombie.charge_way * LOOK;
            let wall = world
                .map
                .cell_at(ahead)
                .is_none_or(|cell| world.map.is_solid(cell));
            if wall {
                zombie.charge_done = true;
                zombie.stun = zombie.stun.max(tuning.dazed);
                let tick = world.tick;
                let id = zombie.id;
                world.bursts.push(Burst::new(SLAM_DUST, ahead, tick, id));
                crate::spells::shake_near(world, ahead, 60.0);
                events.push(Event::Slammed);
                return;
            }
            let way = zombie.charge_way;
            let struck = zombie.charge_struck;
            let hit: Vec<usize> = world
                .up()
                .filter(|(seat, wizard)| {
                    struck & (1 << seat) == 0
                        && !wizard.guarded()
                        && wizard.center().distance(from) < RUN_INTO
                })
                .map(|(seat, _)| seat)
                .collect();
            for seat in hit {
                world.zombies[index].charge_struck |= 1 << seat;
                // Thrown on its way and off to the side it stood on.
                let off = world.seats[seat].wizard.center() - from;
                let side = vec2(-way.y, way.x);
                let side = if off.dot(side) < 0.0 { side * -1.0 } else { side };
                let throw = (way + side * 0.8).normalized() * tuning.throw;
                zombies::wound(world, seat, throw, events);
            }
        }
        Some(Charge::Rest) => {
            let rest = if zombie.stun > 0 { 0 } else { tuning.rest };
            if zombie.charge > tuning.windup + zombie.charge_ran + rest {
                end_charge(zombie, tuning);
            }
        }
        None => {}
    }
}

/// Its fists are raised: at the end it slams the ground, throwing every
/// wizard up and unguarded within its reach out and hurting them.
fn slam(world: &mut World, index: usize, tuning: &ChargeTuning, events: &mut Vec<Event>) {
    let zombie = &mut world.zombies[index];
    zombie.slam += 1;
    if zombie.slam <= tuning.slam_windup {
        return;
    }
    zombie.slam = 0;
    zombie.slam_wait = tuning.slam_wait;
    let center = zombie.body.center();
    let feet = zombie.feet();
    let id = zombie.id;
    let tick = world.tick;
    world.bursts.push(Burst::new(SLAM_DUST, feet, tick, id));
    world
        .blasts
        .push(crate::Blast::at(crate::spells::BlastKind::Slam, feet, tuning.slam_reach));
    crate::spells::shake_near(world, center, tuning.slam_reach * 3.0);
    events.push(Event::Slammed);
    let hit: Vec<(usize, Vec2)> = world
        .up()
        .filter(|(_, wizard)| {
            !wizard.guarded() && wizard.center().distance(center) < tuning.slam_reach
        })
        .map(|(seat, wizard)| (seat, wizard.center() - center))
        .collect();
    for (seat, off) in hit {
        let away = if off == Vec2::ZERO {
            vec2(1.0, 0.0)
        } else {
            off.normalized()
        };
        zombies::wound(world, seat, away * tuning.slam_throw, events);
    }
}

/// With neither under way: a wizard up close has it raise its fists, and
/// one it can see farther off, when its charge has waited, has it lower its
/// head at them. The nearest is the one.
fn begin(world: &mut World, index: usize, tuning: &ChargeTuning, events: &mut Vec<Event>) {
    let from = world.zombies[index].body.center();
    let nearest = world
        .up()
        .map(|(seat, wizard)| (seat, wizard.center().distance(from), wizard.center()))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let Some((seat, distance, at)) = nearest else {
        return;
    };
    let zombie = &mut world.zombies[index];
    if distance <= tuning.slam_near {
        if zombie.slam_wait == 0 {
            zombie.slam = 1;
            events.push(Event::SlamRaised);
        }
        return;
    }
    if zombie.charge_wait > 0
        || distance > tuning.reach
        || distance < tuning.near
        || !zombies::open_between(&world.map, from, at)
    {
        return;
    }
    let zombie = &mut world.zombies[index];
    zombie.charge = 1;
    zombie.charge_on = seat as u32;
    zombie.charge_ran = 0;
    zombie.charge_done = false;
    zombie.charge_struck = 0;
    zombie.charge_way = (at - from).normalized();
    events.push(Event::HeadDown { on: seat as u32 });
}

/// The butcher is down: every other zombie goes down with it, and what
/// they threw fades.
pub fn fall(world: &mut World, events: &mut Vec<Event>) {
    let tick = world.tick;
    // Still on the list at no health, it is counted to who downed it.
    let struck = (world.zombies.iter())
        .find(|zombie| zombie.kind == Kind::Butcher)
        .map(|butcher| (butcher.last_by, butcher.id));
    if let Some((by, zombie)) = struck {
        if let Some(seat) = world.seats.get_mut(by as usize) {
            seat.downed += 1;
        }
        events.push(Event::ZombieDown { by, zombie });
    }
    for zombie in &world.zombies {
        let fall = if zombie.kind == Kind::Butcher {
            FALL
        } else {
            zombies::DUST
        };
        world.bursts.push(Burst::new(fall, zombie.feet(), tick, zombie.id));
    }
    world.waves.downed += world.zombies.len() as u32;
    world.zombies.clear();
    world.biles.clear();
    world.gases.clear();
    world.arrows.clear();
    world.waves.butcher_down = true;
    events.push(Event::ButcherDown);
}
