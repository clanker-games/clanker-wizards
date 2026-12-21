//! The lich, the crypt's last wave (design.md, Zombies): it rises at the
//! slab at the nave's end when the crypt's waves are held, walks in until a
//! wizard is in its reach, and stands there casting back, a ring of hexes
//! and a fan of them at the nearest wizard by turns, and raising the dead
//! that fell in the crypt where they fell. When it goes down the dead it
//! raised go down with it, the wave is over, and the run ends in the dawn.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Kind, World, Zombie, waves, zombies};

/// What the lich casts and raises: `[zombie.cast]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastTuning {
    /// How near it comes to the nearest wizard before it stands and casts,
    /// pixels.
    pub range: f32,
    /// Steps between two casts, the hexes in a ring and in a fan, how wide a
    /// fan is, degrees, how fast a hex flies, pixels a second, and the steps
    /// it flies before it fades.
    pub wait: u32,
    pub ring: u32,
    pub fan: u32,
    pub fan_wide: f32,
    pub hex_speed: f32,
    pub hex_life: u32,
    /// Steps between two raisings, and the most dead it raises at once.
    pub raise_wait: u32,
    pub raise: u32,
    /// Steps of the dawn after it goes down, before the run starts again.
    pub dawn: u32,
    /// The lich's wave as a share of a wave of its number, 1 for the whole:
    /// the zombies that come in with it besides the dead it raises.
    #[serde(default = "whole")]
    pub wave_share: f32,
    /// A smaller team's fight (2026-12-21): for one, two, three and four
    /// wizards in play, the share of the lich's health, of its wave (the
    /// push, the surges and the most on the map) and of the dead it raises
    /// at once that they meet. All 1, the whole of each, in a tuning from
    /// before it.
    #[serde(default = "whole_team")]
    pub team: [f32; 4],
}

fn whole() -> f32 {
    1.0
}

fn whole_team() -> [f32; 4] {
    [1.0; 4]
}

/// The share of the lich's fight the wizards in play now meet: `[zombie.cast]
/// team`, by their number.
pub fn team(world: &World) -> f32 {
    let wizards = world.in_play().count().clamp(1, 4);
    world.tuning.zombie.cast.team[wizards - 1].max(0.0)
}

/// The push that comes in as the lich rises, a share of a wave of its
/// number: `wave_share`, cut for a smaller team.
pub fn wave_share(world: &World) -> f32 {
    world.tuning.zombie.cast.wave_share.clamp(0.0, 1.0) * team(world)
}

/// The most dead it raises at once for the wizards in play: `raise`, cut for
/// a smaller team, never to none.
pub fn raise_most(world: &World) -> u32 {
    let raise = world.tuning.zombie.cast.raise;
    ((raise as f32 * team(world)).round() as u32).max(raise.min(1))
}

/// A hex the lich cast.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hex {
    pub id: u32,
    pub pos: Vec2,
    pub vel: Vec2,
    pub age: u32,
    /// The highest level it reaches: the lich's (`heights`).
    #[serde(default)]
    pub up: u8,
}

/// The most hexes in the air: casts past it are lost.
pub const MOST_HEXES: usize = 64;

/// The most places the dead fell that are kept to raise: the newest.
pub const MOST_GRAVES: usize = 24;

/// How near a hex comes to a wizard's middle to hurt it.
pub const HEX_REACH: f32 = 5.0;

/// How hard a hex throws a wizard it hurts, pixels a second.
pub const HEX_KNOCK: f32 = 70.0;

/// Where the lich casts from: its staff's tip, over its feet.
pub const STAFF: Vec2 = vec2(-5.0, -18.0);

/// A violet smoke where the dead are raised.
pub const RAISE: Emitter = Emitter {
    count: 16,
    life: 30,
    speed: 22.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 1.6,
    gravity: -20.0,
    size: 1.0,
    color: Color::hex(0x9a62d0),
    fade: false,
};

/// Bones and violet where the lich goes down.
pub const FALL: Emitter = Emitter {
    count: 40,
    life: 50,
    speed: 46.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 3.0,
    gravity: 50.0,
    size: 1.0,
    color: Color::hex(0x9a62d0),
    fade: false,
};

/// The lich, if it is on the map and up.
pub fn lich(world: &World) -> Option<&Zombie> {
    world
        .zombies
        .iter()
        .find(|zombie| zombie.kind == Kind::Lich && zombie.health > 0)
}

/// The lich rises at the map's `lich` cell, or at its first gate on a map
/// with none, with [`health_for`] the team.
pub fn rise(world: &mut World, events: &mut Vec<Event>) {
    let cell = world
        .map
        .spawns_of("lich")
        .next()
        .or_else(|| world.map.spawns_of("gate").next())
        .expect("a map with a lich's cell or a gate");
    let id = world.ids.next_id();
    let health = health_for(world);
    let mut lich = Zombie::of(Kind::Lich, &world.map, cell, id, health, 0);
    let cast = &world.tuning.zombie.cast;
    lich.spit = cast.wait;
    lich.raise = cast.raise_wait;
    let feet = lich.feet();
    world.zombies.push(lich);
    let tick = world.tick;
    world.bursts.push(Burst::new(RAISE, feet, tick, id));
    events.push(Event::LichRose);
}

/// The lich's health: a lich's in the wave on now, grown for each wizard
/// past the first as a wave's size is (`[waves] per_wizard`), then cut for a
/// smaller team (`[zombie.cast] team`).
pub fn health_for(world: &World) -> u32 {
    health_in(world, world.waves.wave)
}

/// The lich's health were it to rise in wave `wave`, for the wizards in play
/// now.
pub fn health_in(world: &World, wave: u32) -> u32 {
    let one = waves::health_of(&world.tuning, wave, Kind::Lich) as f32;
    let wizards = world.in_play().count() as u32;
    let grown = one * waves::boss_team_of(&world.tuning.waves, wizards);
    ((grown * team(world)).round() as u32).max(1)
}

/// Where a zombie that is not the lich went down: the lich raises the newest.
pub fn grave(world: &mut World, kind: Kind, feet: Vec2) {
    if kind == Kind::Lich {
        return;
    }
    if world.graves.len() >= MOST_GRAVES {
        world.graves.remove(0);
    }
    world.graves.push(feet);
}

/// A step of the lich's: it casts, it raises, and its hexes fly.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    if let Some(index) = world
        .zombies
        .iter()
        .position(|zombie| zombie.kind == Kind::Lich && zombie.health > 0)
    {
        cast(world, index, events);
        raise(world, index, events);
    }
    fly(world, events);
}

/// Casts back when it may and a wizard who is up is in its reach and a
/// half: a ring all round, then a fan at the nearest, by turns.
fn cast(world: &mut World, index: usize, events: &mut Vec<Event>) {
    let tuning = world.tuning.zombie.cast.clone();
    let zombie = &mut world.zombies[index];
    if zombie.spit > 0 {
        zombie.spit -= 1;
        return;
    }
    let from = staff_tip(zombie);
    let up = crate::heights::under(&world.map, zombie.feet()).high;
    let nearest = world
        .up()
        .map(|(_, wizard)| wizard.center())
        .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
    let Some(at) = nearest.filter(|at| at.distance(from) <= tuning.range * 1.5) else {
        return;
    };
    let zombie = &mut world.zombies[index];
    zombie.spit = tuning.wait;
    zombie.casts += 1;
    let ways: Vec<Vec2> = if zombie.casts % 2 == 1 {
        // A ring, turned half a gap each time so a wizard who stood in a gap
        // last time stands in a hex.
        let turn = if zombie.casts % 4 == 1 { 0.0 } else { 0.5 };
        (0..tuning.ring)
            .map(|hex| {
                let angle = std::f32::consts::TAU * (hex as f32 + turn) / tuning.ring as f32;
                Vec2::from_angle(angle - std::f32::consts::PI)
            })
            .collect()
    } else {
        let aim = (at - from).angle();
        let wide = tuning.fan_wide.to_radians();
        let fan = tuning.fan.max(1);
        (0..fan)
            .map(|hex| {
                let share = if fan == 1 {
                    0.0
                } else {
                    hex as f32 / (fan - 1) as f32 - 0.5
                };
                Vec2::from_angle(aim + share * wide)
            })
            .collect()
    };
    for way in ways {
        if world.hexes.len() >= MOST_HEXES {
            break;
        }
        let id = world.ids.next_id();
        world.hexes.push(Hex {
            id,
            pos: from,
            vel: way * tuning.hex_speed,
            age: 0,
            up,
        });
    }
    events.push(Event::Hexed);
}

/// Raises the newest of the dead where they fell, walkers of the wave on
/// now, when it may and the map has room.
fn raise(world: &mut World, index: usize, events: &mut Vec<Event>) {
    let tuning = world.tuning.zombie.cast.clone();
    let zombie = &mut world.zombies[index];
    if zombie.raise > 0 {
        zombie.raise -= 1;
        return;
    }
    if world.graves.is_empty() {
        return;
    }
    world.zombies[index].raise = tuning.raise_wait;
    let most = world.tuning.waves.most as usize;
    let health = waves::health_of(&world.tuning, world.waves.wave, Kind::Walker);
    let tick = world.tick;
    let mut raised = 0;
    let at_once = raise_most(world);
    while raised < at_once && world.zombies.len() < most {
        let Some(feet) = world.graves.pop() else {
            break;
        };
        let Some(cell) = world.map.cell_at(feet - vec2(0.0, 1.0)) else {
            continue;
        };
        if world.map.is_solid(cell) {
            continue;
        }
        let id = world.ids.next_id();
        let mut dead = Zombie::of(Kind::Walker, &world.map, cell, id, health, 0);
        let (w, h) = Kind::Walker.size();
        dead.body.x = feet.x as i32 - w / 2;
        dead.body.y = feet.y as i32 - h;
        world.zombies.push(dead);
        world.bursts.push(Burst::new(RAISE, feet, tick, id));
        raised += 1;
    }
    if raised > 0 {
        events.push(Event::Raised { dead: raised });
    }
}

/// Hexes fly; one that meets a wall or its end fades, and one that meets a
/// wizard who is up and not guarded hurts it.
fn fly(world: &mut World, events: &mut Vec<Event>) {
    let life = world.tuning.zombie.cast.hex_life;
    let mut hurt = Vec::new();
    let mut hexes = std::mem::take(&mut world.hexes);
    hexes.retain_mut(|hex| {
        hex.pos += hex.vel * DT;
        hex.age += 1;
        if hex.age >= life {
            return false;
        }
        if crate::heights::thrown_stops(&world.map, hex.pos, hex.up) {
            return false;
        }
        let struck = world
            .up()
            .filter(|(_, wizard)| !wizard.guarded())
            .filter(|(_, wizard)| {
                crate::heights::reaches(hex.up, crate::heights::under(&world.map, wizard.feet()))
            })
            .find(|(_, wizard)| wizard.center().distance(hex.pos) < HEX_REACH)
            .map(|(seat, _)| seat);
        match struck {
            Some(seat) if !hurt.iter().any(|(at, _)| *at == seat) => {
                hurt.push((seat, hex.vel.normalized() * HEX_KNOCK));
                false
            }
            _ => true,
        }
    });
    world.hexes = hexes;
    for (seat, knock) in hurt {
        zombies::wound(world, seat, knock, events);
    }
}

/// The lich is down: the dead it raised and every other go down with it,
/// and what it cast fades.
pub fn fall(world: &mut World, events: &mut Vec<Event>) {
    let tick = world.tick;
    let struck = (world.zombies.iter())
        .find(|zombie| zombie.kind == Kind::Lich)
        .map(|lich| lich.last_by as usize);
    if let Some(seat) = struck.and_then(|by| world.seats.get_mut(by)) {
        seat.downed += 1;
    }
    for zombie in &world.zombies {
        if zombie.kind == Kind::Lich {
            world
                .bursts
                .push(Burst::new(FALL, zombie.feet(), tick, zombie.id));
            events.push(Event::ZombieDown {
                by: zombie.last_by,
                zombie: zombie.id,
            });
        } else {
            world
                .bursts
                .push(Burst::new(zombies::DUST, zombie.feet(), tick, zombie.id));
        }
    }
    world.waves.downed += world.zombies.len() as u32;
    world.zombies.clear();
    world.hexes.clear();
    world.biles.clear();
    world.gases.clear();
    world.arrows.clear();
    world.graves.clear();
    events.push(Event::LichDown);
}

/// Whether the crypt's last wave, the lich's, is due: the last chapter's
/// waves are all held and the lich has not come.
pub fn due(world: &World) -> bool {
    let waves = world.tuning.chapters.waves_of(world.chapter);
    waves > 0
        && (world.chapter == crate::chapters::CRYPT
            || (world.chapter == crate::chapters::CROSSING && !crate::objectives::cart_ends(world))
            || (world.chapter == crate::chapters::DUNGEON && !world.tuning.zombie.jail.on))
        && !world.waves.last
        && world.waves.wave.saturating_sub(world.waves.chapter_from) >= waves
}

/// Where the lich casts from: its staff's tip, as it faces.
pub fn staff_tip(lich: &Zombie) -> Vec2 {
    let staff = if lich.facing_left {
        vec2(-STAFF.x, STAFF.y)
    } else {
        STAFF
    };
    lich.feet() + staff
}
