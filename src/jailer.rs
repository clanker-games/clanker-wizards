//! The Jailer, the dungeon's boss and Chapter II's last (design.md, Chapter
//! II; asked by the owner 2026-12-19). It rises in the warden's hall in the
//! dungeon's last wave, with a share of a wave, and the surges come as the
//! lich's do till it falls; its fall is the dawn and the end of the run. It
//! walks at the team, slow and heavy, and its bite throws. Besides:
//!
//! - **Its keys.** Every while it turns its keys and a few of the cells along
//!   the corridor give up their dead: they get up off the straw where they
//!   lay and come out at the team, so the cells that were quiet are a
//!   threat that grows.
//! - **Its chain.** At a wizard in its sight it swings a hook, a line drawn
//!   to them first, then throws it straight and fast; a wizard it catches is
//!   dragged to it and hurt. A dash, or a step off the line, clears it.
//! - **The flood.** Hurt to `flood_at` of its health it opens the sluice: the
//!   corridor's floor turns to water that slows whoever wades it, as the
//!   fen's does, for the rest of the fight.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Kind, World, Zombie, waves, zombies};

/// Its numbers: `[zombie.jail]`. None in a tuning from before it, and the
/// dungeon ends in the lich's wave as it did.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JailTuning {
    /// Whether the dungeon's last wave is the Jailer's.
    pub on: bool,
    /// The push that comes with it as it rises, a share of a wave of its
    /// number; then its wave comes in surges (`[waves.surge]`).
    pub wave_share: f32,
    /// Steps between two turns of its keys, the cells each turn opens, and
    /// the dead that get up in each.
    pub keys_every: u32,
    pub keys_cells: u32,
    pub keys_dead: u32,
    /// Its chain: the farthest and nearest a wizard is for it to swing at
    /// them, pixels, with nothing solid between; the steps it swings, how
    /// fast the hook flies, pixels a second, how hard it drags a wizard it
    /// catches, and the steps from one throw to the next.
    pub chain_reach: f32,
    pub chain_near: f32,
    pub chain_windup: u32,
    pub chain_speed: f32,
    pub chain_pull: f32,
    pub chain_wait: u32,
    /// The share of its health at which the flood comes in.
    pub flood_at: f32,
    /// Its share of a stun's steps, after a brute's (`big`) is taken.
    pub stun_share: f32,
}

/// The chapter it ends.
pub const DUNGEON: u32 = crate::chapters::DUNGEON;

/// The most hooks in the air.
pub const MOST_HOOKS: usize = 1;

/// How near a hook's point comes to a wizard's middle to catch them.
pub const CATCH: f32 = 6.0;

/// A hook thrown from `from` the way `way`, at the seat `on`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hook {
    pub id: u32,
    pub on: u32,
    pub from: Vec2,
    pub way: Vec2,
    pub pos: Vec2,
}

/// Straw and dust as the dead in a cell get up.
pub const STRAW: Emitter = Emitter {
    count: 14,
    life: 28,
    speed: 26.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 2.8,
    gravity: 50.0,
    size: 1.0,
    color: Color::hex(0xb08458),
    fade: false,
};

/// Water rushing in at the corridor's floor.
pub const RUSH: Emitter = Emitter {
    count: 10,
    life: 30,
    speed: 30.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 2.4,
    gravity: 60.0,
    size: 1.0,
    color: Color::hex(0x5c9adf),
    fade: true,
};

/// Rust and iron where it goes down.
pub const FALL: Emitter = Emitter {
    count: 44,
    life: 50,
    speed: 46.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 3.1,
    gravity: 60.0,
    size: 1.0,
    color: Color::hex(0x80553a),
    fade: false,
};

/// The Jailer, if it is up.
pub fn jailer(world: &World) -> Option<&Zombie> {
    world
        .zombies
        .iter()
        .find(|zombie| zombie.kind == Kind::Jailer && zombie.health > 0)
}

/// Whether the dungeon's last wave, its, is due: the dungeon's waves are all
/// held and it has not come.
pub fn due(world: &World) -> bool {
    let waves = world.tuning.chapters.waves_of(world.chapter);
    world.tuning.zombie.jail.on
        && world.chapter == DUNGEON
        && waves > 0
        && !world.waves.last
        && world.waves.wave.saturating_sub(world.waves.chapter_from) >= waves
}

/// Its wave, the run's last: the push that comes with it, then surges, and
/// it rises.
pub fn start(world: &mut World, events: &mut Vec<Event>) {
    let share = world.tuning.zombie.jail.wave_share.clamp(0.0, 1.0);
    waves::start_wave(world, share, events);
    world.waves.last = true;
    waves::start_surges(world);
    rise(world, events);
}

/// It rises at the map's `jailer` cell, or its first gate on a map with none.
pub fn rise(world: &mut World, events: &mut Vec<Event>) {
    let cell = world
        .map
        .spawns_of("jailer")
        .next()
        .or_else(|| world.map.spawns_of("gate").next())
        .expect("a map with a jailer's cell or a gate");
    let id = world.ids.next_id();
    let health = crate::butcher::boss_health(world, Kind::Jailer, world.waves.wave);
    let tuning = &world.tuning.zombie.jail;
    let mut jailer = Zombie::of(Kind::Jailer, &world.map, cell, id, health, 0);
    jailer.keys_wait = tuning.keys_every / 3;
    jailer.chain_wait = tuning.chain_wait / 2;
    let feet = jailer.feet();
    world.zombies.push(jailer);
    let tick = world.tick;
    world.bursts.push(Burst::new(FALL, feet, tick, id));
    events.push(Event::JailerRose);
}

/// The velocity it moves at this step in place of its walk: still while it
/// swings its chain.
pub fn moving(zombie: &Zombie) -> Option<Vec2> {
    if zombie.kind == Kind::Jailer && zombie.chain > 0 {
        return Some(Vec2::ZERO);
    }
    None
}

/// A step of the Jailer's, before the crowd walks: the hooks in the air,
/// then its flood, its keys and its chain.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let tuning = world.tuning.zombie.jail.clone();
    fly_hooks(world, &tuning, events);
    let Some(index) = world
        .zombies
        .iter()
        .position(|zombie| zombie.kind == Kind::Jailer && zombie.health > 0)
    else {
        return;
    };
    flood(world, index, &tuning, events);
    {
        let zombie = &mut world.zombies[index];
        zombie.keys_wait = zombie.keys_wait.saturating_sub(1);
        zombie.chain_wait = zombie.chain_wait.saturating_sub(1);
        // A stun ends a swing.
        if zombie.stun > 0 {
            zombie.chain = 0;
            return;
        }
    }
    if world.zombies[index].keys_wait == 0 {
        world.zombies[index].keys_wait = tuning.keys_every.max(1);
        keys(world, &tuning, events);
    }
    chain(world, index, &tuning, events);
}

/// Hurt to `flood_at` of its health, once: every `flood` cell of the map
/// turns to water.
fn flood(world: &mut World, index: usize, tuning: &JailTuning, events: &mut Vec<Event>) {
    let zombie = &world.zombies[index];
    if zombie.flooded || zombie.health as f32 > zombie.full as f32 * tuning.flood_at {
        return;
    }
    world.zombies[index].flooded = true;
    let cells: Vec<Cell> = world.map.spawns_of("flood").collect();
    let tick = world.tick;
    for (at, cell) in cells.iter().enumerate() {
        world.map.set(*cell, "water");
        if at % 6 == 0 {
            let middle = world.map.cell_rect(*cell).center();
            world.bursts.push(Burst::new(RUSH, middle, tick, at as u32));
        }
    }
    events.push(Event::Flooded);
}

/// It turns its keys: `keys_cells` of the map's `cell`s, chosen by the
/// world's roll, each give up `keys_dead` of the wave's kinds, who lie a
/// while getting up.
fn keys(world: &mut World, tuning: &JailTuning, events: &mut Vec<Event>) {
    let mut cells: Vec<Cell> = world.map.spawns_of("cell").collect();
    if cells.is_empty() || tuning.keys_dead == 0 {
        return;
    }
    let rise = world.tuning.zombie.witchcraft.rise;
    let mut dead = 0;
    for _ in 0..tuning.keys_cells.min(cells.len() as u32) {
        let cell = cells.remove(world.rng.index(cells.len()));
        for at in 0..tuning.keys_dead {
            let id = world.ids.next_id();
            let kind = waves::kind_for(world);
            let kind = if kind.wades() { Kind::Walker } else { kind };
            let health = waves::health_of(&world.tuning, world.waves.wave, kind);
            let nudge = at as i32 * 3 - 2;
            let mut zombie = Zombie::of(kind, &world.map, cell, id, health, nudge);
            zombie.rise = rise;
            let feet = zombie.feet();
            world.zombies.push(zombie);
            let tick = world.tick;
            world.bursts.push(Burst::new(STRAW, feet, tick, id));
            dead += 1;
        }
    }
    world.waves.size += dead;
    events.push(Event::KeysTurned { dead });
}

/// Its chain: with none swinging and its wait over, at the nearest wizard up
/// within its reach and no nearer than `chain_near`, with nothing solid
/// between, it swings for `chain_windup` steps, following them, then throws
/// the hook.
fn chain(world: &mut World, index: usize, tuning: &JailTuning, events: &mut Vec<Event>) {
    let from = world.zombies[index].body.center();
    if world.zombies[index].chain > 0 {
        let on = world.zombies[index].chain_on;
        let target = world
            .up()
            .find(|(seat, _)| *seat as u32 == on)
            .map(|(_, wizard)| wizard.center());
        let zombie = &mut world.zombies[index];
        let Some(at) = target else {
            zombie.chain = 0;
            zombie.chain_wait = tuning.chain_wait / 2;
            return;
        };
        zombie.chain += 1;
        let way = (at - from).normalized();
        if way != Vec2::ZERO {
            zombie.chain_way = way;
        }
        if (at.x - from.x).abs() >= 1.0 {
            zombie.facing_left = at.x < from.x;
        }
        if zombie.chain <= tuning.chain_windup {
            return;
        }
        zombie.chain = 0;
        zombie.chain_wait = tuning.chain_wait;
        let way = zombie.chain_way;
        let id = world.ids.next_id();
        world.hooks.push(Hook { id, on, from, way, pos: from });
        events.push(Event::HookThrown);
        return;
    }
    if world.zombies[index].chain_wait > 0 || world.hooks.len() >= MOST_HOOKS {
        return;
    }
    let target = world
        .up()
        .map(|(seat, wizard)| (seat, wizard.center()))
        .filter(|(_, at)| {
            let distance = at.distance(from);
            distance <= tuning.chain_reach
                && distance >= tuning.chain_near
                && zombies::open_between(&world.map, from, *at)
        })
        .min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from)));
    let Some((seat, at)) = target else {
        return;
    };
    let zombie = &mut world.zombies[index];
    zombie.chain = 1;
    zombie.chain_on = seat as u32;
    zombie.chain_way = (at - from).normalized();
    events.push(Event::ChainSwung { on: seat as u32 });
}

/// Each hook flies on its line: into a wall, or past its reach, it is gone;
/// at a wizard up and unguarded it catches them, dragging them to the Jailer
/// and hurting them.
fn fly_hooks(world: &mut World, tuning: &JailTuning, events: &mut Vec<Event>) {
    let holder = jailer(world).map(|jailer| jailer.body.center());
    let mut index = 0;
    while index < world.hooks.len() {
        let step = tuning.chain_speed * DT;
        let hook = &mut world.hooks[index];
        hook.pos += hook.way * step;
        let (pos, from, id) = (hook.pos, hook.from, hook.id);
        let wall = world
            .map
            .cell_at(pos)
            .is_none_or(|cell| world.map.is_solid(cell) && !crate::spells::LOW.contains(&world.map.kind(cell).unwrap_or("")));
        let caught = world
            .up()
            .filter(|(_, wizard)| !wizard.guarded() && wizard.center().distance(pos) <= CATCH)
            .map(|(seat, wizard)| (seat, wizard.center()))
            .min_by(|a, b| a.1.distance(pos).total_cmp(&b.1.distance(pos)));
        if let Some((seat, at)) = caught {
            let to = holder.unwrap_or(from);
            let drag = (to - at).normalized() * tuning.chain_pull;
            zombies::wound(world, seat, drag, events);
            events.push(Event::Hooked { on: seat as u32 });
            let tick = world.tick;
            world.bursts.push(Burst::new(zombies::LANDING, at, tick, id));
            world.hooks.remove(index);
            continue;
        }
        if wall || pos.distance(from) > tuning.chain_reach * 1.2 {
            world.hooks.remove(index);
            continue;
        }
        index += 1;
    }
}

/// It is down, the run's end: every other zombie goes down with it, and its
/// hook is gone.
pub fn fall(world: &mut World, events: &mut Vec<Event>) {
    let tick = world.tick;
    let struck = (world.zombies.iter())
        .find(|zombie| zombie.kind == Kind::Jailer)
        .map(|jailer| (jailer.last_by, jailer.id));
    if let Some((by, zombie)) = struck {
        if let Some(seat) = world.seats.get_mut(by as usize) {
            seat.downed += 1;
        }
        events.push(Event::ZombieDown { by, zombie });
    }
    for zombie in &world.zombies {
        let fall = if zombie.kind == Kind::Jailer { FALL } else { zombies::DUST };
        world.bursts.push(Burst::new(fall, zombie.feet(), tick, zombie.id));
    }
    world.waves.downed += world.zombies.len() as u32;
    world.zombies.clear();
    world.biles.clear();
    world.gases.clear();
    world.arrows.clear();
    world.hooks.clear();
    events.push(Event::JailerDown);
}
