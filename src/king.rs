//! The barrow king, the run's last boss (design.md, The second act): the
//! lich's master. It rises on its throne when the barrow's waves are held,
//! and its wave comes in surges till it falls, in three parts by its health.
//!
//! - On its throne, above two thirds: it sits and sends the dead, and sweeps
//!   its sword in an arc, shown on the ground before it falls, at a wizard
//!   who comes near the dais.
//! - Risen, above a third: it walks, sweeps and stamps. The standing stones
//!   are lit, and each a wizard stands by long enough is broken; till they
//!   are, its armor takes the most of every hit.
//! - At bay: the barrow's dark comes down, wraiths come at its call, and its
//!   sword strikes for two hearts.
//!
//! Its fall is the run's end, the true dawn.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Kind, World, Zombie, waves, zombies};

/// Its numbers: `[zombie.kingship]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KingshipTuning {
    /// Whether the barrow ends in its wave. Off, the barrow ends as the
    /// crypt does without the lich: the run starts over when it is held.
    pub on: bool,
    /// The share of a wave that comes in with it, before its surges.
    pub wave_share: f32,
    /// Its sweep: how far it reaches, half the arc in degrees, the steps it
    /// is raised before it falls, the steps after till the next, and how
    /// hard it throws.
    pub sweep_reach: f32,
    pub sweep_arc: f32,
    pub sweep_windup: u32,
    pub sweep_wait: u32,
    pub sweep_throw: f32,
    /// Its stamp, risen: how near a wizard comes for it, the steps its foot
    /// is raised, how far the stamp reaches, how hard it throws, and the
    /// steps till the next.
    pub stamp_near: f32,
    pub stamp_windup: u32,
    pub stamp_reach: f32,
    pub stamp_throw: f32,
    pub stamp_wait: u32,
    /// How near a stone a wizard stands to break it, and the steps it takes.
    pub stone_reach: f32,
    pub stone_hold: u32,
    /// The share of a hit its armor lets through with no stone broken; each
    /// stone broken lets through its share of the rest.
    pub armored: f32,
    /// At bay: the steps between two calls and the wraiths each brings, and
    /// the dark that comes down.
    pub summon_every: u32,
    pub summon: u32,
    pub dark: Color,
    /// What share of a stun holds it.
    pub stun_share: f32,
}

impl Default for KingshipTuning {
    /// None: a tuning from before it has no king.
    fn default() -> KingshipTuning {
        KingshipTuning {
            on: false,
            wave_share: 0.0,
            sweep_reach: 0.0,
            sweep_arc: 0.0,
            sweep_windup: 0,
            sweep_wait: 0,
            sweep_throw: 0.0,
            stamp_near: 0.0,
            stamp_windup: 0,
            stamp_reach: 0.0,
            stamp_throw: 0.0,
            stamp_wait: 0,
            stone_reach: 0.0,
            stone_hold: 0,
            armored: 1.0,
            summon_every: 0,
            summon: 0,
            dark: Color::hex(0x000000),
            stun_share: 0.0,
        }
    }
}

/// The chapter it ends.
pub const BARROW: u32 = crate::chapters::BARROW;

/// Where it is in its fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reign {
    Throne,
    Risen,
    AtBay,
}

/// A standing stone of the barrow: lit while the king is risen, till a
/// wizard stands by it `stone_hold` steps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stone {
    pub pos: Vec2,
    /// Steps a wizard has stood by it, running back when none does.
    pub held: u32,
    pub broken: bool,
}

/// Dust and grave light.
pub const DUST: Emitter = Emitter {
    count: 20,
    life: 30,
    speed: 44.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 3.1,
    gravity: 50.0,
    size: 1.0,
    color: Color::hex(0x8a8472),
    fade: true,
};

pub const BREAK: Emitter = Emitter {
    count: 26,
    life: 36,
    speed: 52.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 3.1,
    gravity: 70.0,
    size: 1.0,
    color: Color::hex(0x9ab8ff),
    fade: true,
};

pub const FALL: Emitter = Emitter {
    count: 60,
    life: 70,
    speed: 50.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 3.1,
    gravity: 20.0,
    size: 1.0,
    color: Color::hex(0xffe9a8),
    fade: true,
};

/// The king, if it is up.
pub fn king(world: &World) -> Option<&Zombie> {
    world
        .zombies
        .iter()
        .find(|zombie| zombie.kind == Kind::King && zombie.health > 0)
}

/// Where a king is in its fight, by its health.
pub fn reign(king: &Zombie) -> Reign {
    let full = king.full.max(1);
    if king.health * 3 > full * 2 {
        Reign::Throne
    } else if king.health * 3 > full {
        Reign::Risen
    } else {
        Reign::AtBay
    }
}

/// Whether the barrow's last wave, its, is due: the barrow's waves are all
/// held and it has not come.
pub fn due(world: &World) -> bool {
    let waves = world.tuning.chapters.waves_of(world.chapter);
    world.tuning.zombie.kingship.on
        && world.chapter == BARROW
        && waves > 0
        && !world.waves.last
        && world.waves.wave.saturating_sub(world.waves.chapter_from) >= waves
}

/// Its wave: a wave as any other, the run's last, and it rises on its throne.
pub fn start(world: &mut World, events: &mut Vec<Event>) {
    let share = world.tuning.zombie.kingship.wave_share.clamp(0.0, 1.0);
    waves::start_wave(world, share, events);
    world.waves.last = true;
    waves::start_surges(world);
    rise(world, events);
}

/// It rises at the map's `king` cell, or its first gate on a map with none,
/// and the stones of the map stand unbroken.
pub fn rise(world: &mut World, events: &mut Vec<Event>) {
    let cell = world
        .map
        .spawns_of("king")
        .next()
        .or_else(|| world.map.spawns_of("gate").next())
        .expect("a map with a king's cell or a gate");
    let id = world.ids.next_id();
    let health = crate::butcher::boss_health(world, Kind::King, world.waves.wave);
    let tuning = &world.tuning.zombie.kingship;
    let mut king = Zombie::of(Kind::King, &world.map, cell, id, health, 0);
    king.sweep_wait = tuning.sweep_wait / 2;
    let feet = king.feet();
    world.zombies.push(king);
    world.stones = world
        .map
        .spawns_of("stone")
        .map(|cell| Stone {
            pos: world.map.cell_rect(cell).center(),
            held: 0,
            broken: false,
        })
        .collect();
    let tick = world.tick;
    world.bursts.push(Burst::new(DUST, feet, tick, id));
    crate::spells::shake_near(world, feet, 400.0);
    events.push(Event::KingRose);
}

/// What of a hit of `damage` its armor lets through: all of it on its
/// throne; risen and at bay, `armored` of it with no stone broken, and the
/// rest as the stones break.
pub fn through(world: &World, king: &Zombie, damage: u32) -> u32 {
    if reign(king) == Reign::Throne || world.stones.is_empty() {
        return damage;
    }
    let armored = world.tuning.zombie.kingship.armored.clamp(0.0, 1.0);
    let broken = world.stones.iter().filter(|stone| stone.broken).count() as f32;
    let share = armored + (1.0 - armored) * broken / world.stones.len() as f32;
    ((damage as f32 * share).round() as u32).max(1)
}

/// The velocity it moves at this step in place of its walk: still on its
/// throne, and while its sword or its foot is raised.
pub fn moving(zombie: &Zombie) -> Option<Vec2> {
    if zombie.kind != Kind::King {
        return None;
    }
    if reign(zombie) == Reign::Throne || zombie.sweep > 0 || zombie.stamp > 0 {
        return Some(Vec2::ZERO);
    }
    None
}

/// A step of the king's, before the crowd walks.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let Some(index) = world
        .zombies
        .iter()
        .position(|zombie| zombie.kind == Kind::King && zombie.health > 0)
    else {
        return;
    };
    let tuning = world.tuning.zombie.kingship.clone();
    // Its parts, each told once as it comes.
    let now = reign(&world.zombies[index]);
    let reached = match now {
        Reign::Throne => 0,
        Reign::Risen => 1,
        Reign::AtBay => 2,
    };
    if world.zombies[index].drums < reached {
        world.zombies[index].drums = reached;
        let feet = world.zombies[index].feet();
        crate::spells::shake_near(world, feet, 400.0);
        events.push(match now {
            Reign::AtBay => Event::KingAtBay,
            _ => Event::KingRisen,
        });
        if now == Reign::AtBay {
            world.zombies[index].summon_wait = 0;
        }
    }
    if now != Reign::Throne {
        stones(world, &tuning, events);
    }
    if now == Reign::AtBay {
        summon(world, index, &tuning, events);
    }
    let king = &mut world.zombies[index];
    king.sweep_wait = king.sweep_wait.saturating_sub(1);
    king.stamp_wait = king.stamp_wait.saturating_sub(1);
    if king.stun > 0 {
        king.sweep = 0;
        king.stamp = 0;
        return;
    }
    if king.sweep > 0 {
        sweep(world, index, &tuning, now, events);
    } else if king.stamp > 0 {
        stamp(world, index, &tuning, events);
    } else {
        begin(world, index, &tuning, now, events);
    }
}

/// With neither under way: a wizard close by, risen, has it raise its foot;
/// one within its sword's reach has it raise its sword at them.
fn begin(world: &mut World, index: usize, tuning: &KingshipTuning, now: Reign, events: &mut Vec<Event>) {
    let from = world.zombies[index].body.center();
    let nearest = world
        .up()
        .map(|(seat, wizard)| (seat, wizard.center()))
        .min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from)));
    let Some((seat, at)) = nearest else {
        return;
    };
    let far = at.distance(from);
    let king = &mut world.zombies[index];
    if now != Reign::Throne && king.stamp_wait == 0 && far <= tuning.stamp_near {
        king.stamp = 1;
        events.push(Event::StampRaised);
    } else if king.sweep_wait == 0 && far <= tuning.sweep_reach {
        king.sweep = 1;
        king.sweep_on = seat as u32;
        king.sweep_way = (at - from).normalized();
        if (at.x - from.x).abs() >= 1.0 {
            king.facing_left = at.x < from.x;
        }
        events.push(Event::SweepRaised { on: seat as u32 });
    }
}

/// Its sword is raised along `sweep_way`: at the end it falls, hurting and
/// throwing every wizard up and unguarded in the arc within its reach.
fn sweep(world: &mut World, index: usize, tuning: &KingshipTuning, now: Reign, events: &mut Vec<Event>) {
    let king = &mut world.zombies[index];
    king.sweep += 1;
    if king.sweep <= tuning.sweep_windup {
        return;
    }
    king.sweep = 0;
    king.sweep_wait = tuning.sweep_wait;
    let center = king.body.center();
    let way = king.sweep_way;
    events.push(Event::Swept);
    let (_, cos) = trig::sin_cos(tuning.sweep_arc.to_radians());
    let hit: Vec<(usize, Vec2)> = world
        .up()
        .filter(|(_, wizard)| {
            let off = wizard.center() - center;
            !wizard.guarded()
                && off.length() <= tuning.sweep_reach
                && (off.length() < 6.0 || way.dot(off.normalized()) >= cos)
        })
        .map(|(seat, wizard)| (seat, wizard.center() - center))
        .collect();
    let blows = if now == Reign::AtBay { 2 } else { 1 };
    for (seat, off) in hit {
        let away = if off == Vec2::ZERO { way } else { off.normalized() };
        for _ in 0..blows {
            if world.seats[seat].wizard.down {
                break;
            }
            // The second blow lands through the guard the first gives.
            world.seats[seat].wizard.guard = 0;
            zombies::wound(world, seat, away * tuning.sweep_throw, events);
        }
    }
}

/// Its foot is raised: at the end it stamps, hurting and throwing every
/// wizard up and unguarded within its reach.
fn stamp(world: &mut World, index: usize, tuning: &KingshipTuning, events: &mut Vec<Event>) {
    let king = &mut world.zombies[index];
    king.stamp += 1;
    if king.stamp <= tuning.stamp_windup {
        return;
    }
    king.stamp = 0;
    king.stamp_wait = tuning.stamp_wait;
    let center = king.body.center();
    let feet = king.feet();
    let id = king.id;
    let tick = world.tick;
    world.bursts.push(Burst::new(DUST, feet, tick, id));
    world
        .blasts
        .push(crate::Blast::at(crate::spells::BlastKind::Slam, feet, tuning.stamp_reach));
    crate::spells::shake_near(world, center, tuning.stamp_reach * 3.0);
    events.push(Event::Stamped);
    let hit: Vec<(usize, Vec2)> = world
        .up()
        .filter(|(_, wizard)| {
            !wizard.guarded() && wizard.center().distance(center) < tuning.stamp_reach
        })
        .map(|(seat, wizard)| (seat, wizard.center() - center))
        .collect();
    for (seat, off) in hit {
        let away = if off == Vec2::ZERO {
            vec2(1.0, 0.0)
        } else {
            off.normalized()
        };
        zombies::wound(world, seat, away * tuning.stamp_throw, events);
    }
}

/// Each stone unbroken that a wizard up stands by fills toward its break;
/// one no wizard stands by runs back.
fn stones(world: &mut World, tuning: &KingshipTuning, events: &mut Vec<Event>) {
    let wizards: Vec<Vec2> = world.up().map(|(_, wizard)| wizard.center()).collect();
    let tick = world.tick;
    for (index, stone) in world.stones.iter_mut().enumerate() {
        if stone.broken {
            continue;
        }
        let by = wizards
            .iter()
            .any(|at| at.distance(stone.pos) <= tuning.stone_reach);
        if by {
            stone.held += 1;
        } else {
            stone.held = stone.held.saturating_sub(2);
        }
        if stone.held >= tuning.stone_hold.max(1) {
            stone.broken = true;
            world
                .bursts
                .push(Burst::new(BREAK, stone.pos, tick, 9_000 + index as u32));
            events.push(Event::StoneBroken);
        }
    }
}

/// At bay, every `summon_every` steps it calls `summon` wraiths, who come up
/// at the gates.
fn summon(world: &mut World, index: usize, tuning: &KingshipTuning, events: &mut Vec<Event>) {
    let king = &mut world.zombies[index];
    if king.summon_wait > 0 {
        king.summon_wait -= 1;
        return;
    }
    king.summon_wait = tuning.summon_every.max(1);
    let gates: Vec<Cell> = world.map.spawns_of("gate").collect();
    if gates.is_empty() {
        return;
    }
    let wave = world.waves.wave;
    let health = waves::health_of(&world.tuning, wave, Kind::Wraith);
    for at in 0..tuning.summon {
        if world.zombies.len() >= world.tuning.waves.most as usize {
            break;
        }
        let gate = gates[(world.waves.came as usize + at as usize) % gates.len()];
        let id = world.ids.next_id();
        world
            .zombies
            .push(Zombie::of(Kind::Wraith, &world.map, gate, id, health, 0));
        world.waves.size += 1;
    }
    world.waves.came += tuning.summon;
    events.push(Event::Summoned);
}

/// It is down: the run is won. Every other zombie goes down with it.
pub fn fall(world: &mut World, events: &mut Vec<Event>) {
    let tick = world.tick;
    let struck = (world.zombies.iter())
        .find(|zombie| zombie.kind == Kind::King)
        .map(|king| (king.last_by, king.id));
    if let Some((by, zombie)) = struck {
        if let Some(seat) = world.seats.get_mut(by as usize) {
            seat.downed += 1;
        }
        events.push(Event::ZombieDown { by, zombie });
    }
    for zombie in &world.zombies {
        let fall = if zombie.kind == Kind::King {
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
    world.dolls.clear();
    events.push(Event::KingDown);
}
