//! The Mad Regent, the palace's boss (design.md, Chapter II; asked by the
//! owner 2026-12-19). It rises on the dais before the throne in the palace's
//! last wave, with a share of a wave, and its surges come as the butcher's
//! do till it falls. It sits there till it is hurt to `rise_at` of its
//! health, or `rise_after` steps of its wave have gone, then leaves the
//! throne and walks at the team, so a team that keeps off it still meets
//! it. All the while:
//!
//! - **Its decree.** It points at a wizard, and a band of the floor across
//!   the hall through them is marked, wall to wall. When the mark is done
//!   the palace guard's dead march down it, a front of spears from one end
//!   to the other, throwing and hurting each wizard they meet. Out of the
//!   band, or a dash through the front, clears it.
//! - **Its gold.** It throws a purse that lands beside a wizard and spills;
//!   for a few seconds every undead near the coins goes to them, onto the
//!   wizard it was thrown at, or away from one who stands clear.
//! - **Its sceptre.** A wizard close has it raise its sceptre, a ring shown,
//!   and swing, throwing all within its reach.
//!
//! Its fall takes the wave with it, and deals the masteries, as the
//! butcher's does in the town.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Kind, World, Zombie, waves, zombies};

/// Its numbers: `[zombie.regency]`. None in a tuning from before it, and the
/// palace ends in the butcher's wave as it did.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegencyTuning {
    /// Whether the palace's last wave is the Mad Regent's.
    pub on: bool,
    /// The push that comes with it as it rises, a share of a wave of its
    /// number; then its wave comes in surges (`[waves.surge]`).
    pub wave_share: f32,
    /// The share of its health at which it leaves the throne, and the most
    /// steps of its wave it sits there.
    pub rise_at: f32,
    pub rise_after: u32,
    /// Steps between two decrees, the steps a band is marked before the
    /// march, the band's height and how far it runs either side of its
    /// wizard at most, pixels, the steps the march takes to cross it, how
    /// near the front a wizard is met, pixels, and how hard it throws.
    pub decree_every: u32,
    pub decree_windup: u32,
    pub band: f32,
    pub band_most: f32,
    pub march: u32,
    pub march_reach: f32,
    pub march_throw: f32,
    /// Steps between two purses, the steps one flies, how far from its
    /// wizard it lands at most, the steps the coins lie, and how far from
    /// them the dead are drawn.
    pub gold_every: u32,
    pub gold_flight: u32,
    pub gold_near: f32,
    pub gold_last: u32,
    pub gold_pull: f32,
    /// The sceptre: how near a wizard comes for it to raise it, the steps it
    /// is raised, how far round it the swing reaches, how hard it throws,
    /// and the steps from one swing to the next.
    pub swing_near: f32,
    pub swing_windup: u32,
    pub swing_reach: f32,
    pub swing_throw: f32,
    pub swing_wait: u32,
    /// Its share of a stun's steps, after a brute's (`big`) is taken.
    pub stun_share: f32,
}

/// The chapter it ends.
pub const PALACE: u32 = crate::chapters::PALACE;

/// What a decree's band passes over, one cell wide, from wall to wall.
pub const PASSED: [&str; 4] = ["pillar", "statue", "basin", "brazier"];

/// The most decrees marked or marching at once, and purses in the air or on
/// the floor.
pub const MOST_DECREES: usize = 2;
pub const MOST_GOLDS: usize = 3;

/// How near the coins a lured zombie stands still, pixels.
pub const GATHER: f32 = 5.0;

/// A decree: a band of the floor from `x0` to `x1`, its middle at `y`,
/// marked for `windup` steps and then marched down from `from_left`'s end.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Decree {
    pub id: u32,
    pub y: f32,
    pub x0: f32,
    pub x1: f32,
    pub from_left: bool,
    pub age: u32,
    /// The seats the march has met, a bit each.
    pub struck: u8,
}

impl Decree {
    /// Where its march's front is, if it marches.
    pub fn front(&self, tuning: &RegencyTuning) -> Option<f32> {
        if self.age < tuning.decree_windup {
            return None;
        }
        let t = (self.age - tuning.decree_windup) as f32 / tuning.march.max(1) as f32;
        let t = t.min(1.0);
        Some(if self.from_left {
            self.x0 + (self.x1 - self.x0) * t
        } else {
            self.x1 - (self.x1 - self.x0) * t
        })
    }

    /// Whether its march is over.
    pub fn done(&self, tuning: &RegencyTuning) -> bool {
        self.age >= tuning.decree_windup + tuning.march
    }
}

/// A purse of gold, in the air from `from` to `to`, then coins on the floor
/// for `left` steps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gold {
    pub id: u32,
    pub from: Vec2,
    pub to: Vec2,
    pub age: u32,
    pub flight: u32,
    pub left: u32,
}

/// How high a purse arcs at its middle, for show.
pub const GOLD_ARC: f32 = 16.0;

impl Gold {
    /// Whether it has landed.
    pub fn landed(&self) -> bool {
        self.age >= self.flight
    }

    /// Where it is, in the air as drawn, or on the floor.
    pub fn pos(&self) -> Vec2 {
        let t = (self.age as f32 / self.flight.max(1) as f32).min(1.0);
        let ground = self.from + (self.to - self.from) * t;
        ground - vec2(0.0, 4.0 * GOLD_ARC * t * (1.0 - t))
    }
}

/// Coins spilling where a purse lands.
pub const SPILL: Emitter = Emitter {
    count: 16,
    life: 24,
    speed: 40.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 2.6,
    gravity: 120.0,
    size: 1.0,
    color: Color::hex(0xe0b040),
    fade: false,
};

/// Dust and torn crimson where it goes down.
pub const FALL: Emitter = Emitter {
    count: 40,
    life: 50,
    speed: 44.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 3.0,
    gravity: 50.0,
    size: 1.0,
    color: Color::hex(0x8c2a3a),
    fade: false,
};

/// The Mad Regent, if it is up.
pub fn regent(world: &World) -> Option<&Zombie> {
    world
        .zombies
        .iter()
        .find(|zombie| zombie.kind == Kind::Regent && zombie.health > 0)
}

/// Whether the palace's last wave, its, is due: the palace's waves are all
/// held but that one, and it has not come.
pub fn due(world: &World) -> bool {
    let waves = world.tuning.chapters.waves_of(world.chapter);
    world.tuning.zombie.regency.on
        && world.chapter == PALACE
        && waves > 0
        && !world.waves.boss
        && world.waves.wave.saturating_sub(world.waves.chapter_from) + 1 == waves
}

/// Its wave: the push that comes with it, then surges, and it rises.
pub fn start(world: &mut World, events: &mut Vec<Event>) {
    let share = world.tuning.zombie.regency.wave_share.clamp(0.0, 1.0);
    waves::start_wave(world, share, events);
    waves::start_surges(world);
    rise(world, events);
}

/// It rises at the map's `regent` cell, before the throne, or its first gate
/// on a map with none.
pub fn rise(world: &mut World, events: &mut Vec<Event>) {
    let cell = world
        .map
        .spawns_of("regent")
        .next()
        .or_else(|| world.map.spawns_of("gate").next())
        .expect("a map with a regent's cell or a gate");
    let id = world.ids.next_id();
    let health = crate::butcher::boss_health(world, Kind::Regent, world.waves.wave);
    let tuning = &world.tuning.zombie.regency;
    let mut regent = Zombie::of(Kind::Regent, &world.map, cell, id, health, 0);
    regent.decree_wait = tuning.decree_every / 3;
    regent.gold_wait = tuning.gold_every / 2;
    let feet = regent.feet();
    world.zombies.push(regent);
    let tick = world.tick;
    world.bursts.push(Burst::new(SPILL, feet, tick, id));
    events.push(Event::RegentRose);
}

/// Whether it still sits the throne: above `rise_at` of its health.
pub fn seated(zombie: &Zombie, tuning: &RegencyTuning) -> bool {
    !zombie.risen && zombie.health as f32 > zombie.full as f32 * tuning.rise_at
}

/// The velocity it moves at this step in place of its walk: still while it
/// sits the throne or its sceptre is raised.
pub fn moving(zombie: &Zombie, tuning: &RegencyTuning) -> Option<Vec2> {
    if zombie.kind != Kind::Regent {
        return None;
    }
    if seated(zombie, tuning) || zombie.slam > 0 {
        return Some(Vec2::ZERO);
    }
    None
}

/// Where the coins of each purse that has landed lie: what the dead near
/// them go to.
pub fn lures(world: &World) -> Vec<Vec2> {
    world
        .golds
        .iter()
        .filter(|gold| gold.landed())
        .map(|gold| gold.to)
        .collect()
}

/// A step of the Mad Regent's, before the crowd walks: the decrees marked
/// and marching, the purses flying and lying, and its own decree, purse and
/// sceptre.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let tuning = world.tuning.zombie.regency.clone();
    march(world, &tuning, events);
    spill(world, &tuning, events);
    let Some(index) = world
        .zombies
        .iter()
        .position(|zombie| zombie.kind == Kind::Regent && zombie.health > 0)
    else {
        return;
    };
    {
        let zombie = &mut world.zombies[index];
        zombie.decree_wait = zombie.decree_wait.saturating_sub(1);
        zombie.gold_wait = zombie.gold_wait.saturating_sub(1);
        zombie.slam_wait = zombie.slam_wait.saturating_sub(1);
        let late = tuning.rise_after > 0 && world.waves.in_phase >= tuning.rise_after;
        if !zombie.risen && (late || !seated(zombie, &tuning)) {
            zombie.risen = true;
            events.push(Event::RegentRisen);
        }
        // A stun lowers a raised sceptre, and holds its tongue.
        if zombie.stun > 0 {
            zombie.slam = 0;
            return;
        }
    }
    if world.zombies[index].slam > 0 {
        swing(world, index, &tuning, events);
        return;
    }
    let from = world.zombies[index].body.center();
    let nearest = world
        .up()
        .map(|(seat, wizard)| (seat, wizard.center()))
        .min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from)));
    let Some((seat, at)) = nearest else {
        return;
    };
    if (at.x - from.x).abs() >= 1.0 {
        world.zombies[index].facing_left = at.x < from.x;
    }
    if at.distance(from) <= tuning.swing_near && world.zombies[index].slam_wait == 0 {
        world.zombies[index].slam = 1;
        events.push(Event::SceptreRaised);
        return;
    }
    if world.zombies[index].decree_wait == 0 && world.decrees.len() < MOST_DECREES {
        world.zombies[index].decree_wait = tuning.decree_every.max(1);
        decree(world, seat, at, events);
    }
    if world.zombies[index].gold_wait == 0 && world.golds.len() < MOST_GOLDS {
        world.zombies[index].gold_wait = tuning.gold_every.max(1);
        throw_gold(world, index, &tuning, events);
    }
}

/// A band across the floor through `at`, seat `seat`'s wizard: from wall to
/// wall along its row, marched from the end farther from them.
fn decree(world: &mut World, seat: usize, at: Vec2, events: &mut Vec<Event>) {
    let Some(middle) = world.map.cell_at(at) else {
        return;
    };
    let (w, _) = world.map.cell_size();
    let open = |col: i32| {
        col >= 0
            && col < world.map.width() as i32
            && !world.map.is_solid(Cell::new(col as u32, middle.row))
    };
    // Wall to wall: a pillar or a statue one cell wide is passed over, as
    // the march goes round it, but never a wall.
    let pillar = |col: i32| {
        col >= 0
            && col < world.map.width() as i32
            && PASSED.contains(&world.map.kind(Cell::new(col as u32, middle.row)).unwrap_or(""))
    };
    let (mut left, mut right) = (middle.col as i32, middle.col as i32);
    loop {
        if open(left - 1) {
            left -= 1;
        } else if pillar(left - 1) && open(left - 2) {
            left -= 2;
        } else {
            break;
        }
    }
    loop {
        if open(right + 1) {
            right += 1;
        } else if pillar(right + 1) && open(right + 2) {
            right += 2;
        } else {
            break;
        }
    }
    let most = world.tuning.zombie.regency.band_most;
    let x0 = (left as f32 * w as f32).max(at.x - most);
    let x1 = ((right + 1) as f32 * w as f32).min(at.x + most);
    let id = world.ids.next_id();
    world.decrees.push(Decree {
        id,
        y: at.y,
        x0,
        x1,
        from_left: at.x - x0 > x1 - at.x,
        age: 0,
        struck: 0,
    });
    events.push(Event::Decreed { on: seat as u32 });
}

/// Each decree ages; while it marches, its front meets each wizard up in the
/// band and unguarded once, throwing them on down the band and out of it.
fn march(world: &mut World, tuning: &RegencyTuning, events: &mut Vec<Event>) {
    let mut index = 0;
    while index < world.decrees.len() {
        world.decrees[index].age += 1;
        let decree = world.decrees[index].clone();
        if decree.age == tuning.decree_windup {
            events.push(Event::Marched);
        }
        if let Some(front) = decree.front(tuning) {
            let half = tuning.band / 2.0;
            let hit: Vec<(usize, Vec2)> = world
                .up()
                .filter(|(seat, wizard)| {
                    let at = wizard.center();
                    decree.struck & (1 << seat) == 0
                        && !wizard.guarded()
                        && (at.y - decree.y).abs() <= half
                        && (at.x - front).abs() <= tuning.march_reach
                })
                .map(|(seat, wizard)| (seat, wizard.center()))
                .collect();
            for (seat, at) in hit {
                world.decrees[index].struck |= 1 << seat;
                let on = if decree.from_left { 1.0 } else { -1.0 };
                let out = if at.y < decree.y { -1.0 } else { 1.0 };
                let throw = vec2(on, out * 0.9).normalized() * tuning.march_throw;
                zombies::wound(world, seat, throw, events);
            }
        }
        if decree.done(tuning) {
            world.decrees.remove(index);
        } else {
            index += 1;
        }
    }
}

/// A purse at the nearest wizard up but the one it stands nearest when it
/// can, to land within `gold_near` of them.
fn throw_gold(world: &mut World, index: usize, tuning: &RegencyTuning, events: &mut Vec<Event>) {
    let from = world.zombies[index].body.center();
    let mut wizards: Vec<Vec2> = world.up().map(|(_, wizard)| wizard.center()).collect();
    wizards.sort_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
    let Some(&target) = wizards.get(1).or(wizards.first()) else {
        return;
    };
    let angle = world.rng.f32() * std::f32::consts::TAU;
    let (sin, cos) = trig::sin_cos(angle);
    let off = vec2(cos, sin) * (tuning.gold_near * world.rng.f32());
    let mut to = target + off;
    // Never into a wall: the wizard's own spot instead.
    if world.map.cell_at(to).is_none_or(|cell| world.map.is_solid(cell)) {
        to = target;
    }
    let id = world.ids.next_id();
    world.golds.push(Gold {
        id,
        from,
        to,
        age: 0,
        flight: tuning.gold_flight.max(1),
        left: tuning.gold_last,
    });
    events.push(Event::GoldThrown);
}

/// Each purse flies on, spills where it lands, and its coins lie their
/// steps and are gone.
fn spill(world: &mut World, tuning: &RegencyTuning, events: &mut Vec<Event>) {
    let tick = world.tick;
    let mut index = 0;
    while index < world.golds.len() {
        let gold = &mut world.golds[index];
        if !gold.landed() {
            gold.age += 1;
            if gold.landed() {
                let (to, id) = (gold.to, gold.id);
                world.bursts.push(Burst::new(SPILL, to, tick, id));
                events.push(Event::GoldLanded);
            }
            index += 1;
            continue;
        }
        gold.left = gold.left.saturating_sub(1);
        if gold.left == 0 || tuning.gold_last == 0 {
            world.golds.remove(index);
        } else {
            index += 1;
        }
    }
}

/// Its sceptre is raised: at the end it swings, throwing every wizard up and
/// unguarded within its reach out and hurting them.
fn swing(world: &mut World, index: usize, tuning: &RegencyTuning, events: &mut Vec<Event>) {
    let zombie = &mut world.zombies[index];
    zombie.slam += 1;
    if zombie.slam <= tuning.swing_windup {
        return;
    }
    zombie.slam = 0;
    zombie.slam_wait = tuning.swing_wait;
    let center = zombie.body.center();
    let feet = zombie.feet();
    world
        .blasts
        .push(crate::Blast::at(crate::spells::BlastKind::Slam, feet, tuning.swing_reach));
    crate::spells::shake_near(world, center, tuning.swing_reach * 3.0);
    events.push(Event::Swung);
    let hit: Vec<(usize, Vec2)> = world
        .up()
        .filter(|(_, wizard)| !wizard.guarded() && wizard.center().distance(center) < tuning.swing_reach)
        .map(|(seat, wizard)| (seat, wizard.center() - center))
        .collect();
    for (seat, off) in hit {
        let away = if off == Vec2::ZERO { vec2(1.0, 0.0) } else { off.normalized() };
        zombies::wound(world, seat, away * tuning.swing_throw, events);
    }
}

/// It is down: every other zombie goes down with it, its decrees and its
/// gold are gone, and each wizard is owed a mastery, as when the butcher
/// falls.
pub fn fall(world: &mut World, events: &mut Vec<Event>) {
    let tick = world.tick;
    let struck = (world.zombies.iter())
        .find(|zombie| zombie.kind == Kind::Regent)
        .map(|regent| (regent.last_by, regent.id));
    if let Some((by, zombie)) = struck {
        if let Some(seat) = world.seats.get_mut(by as usize) {
            seat.downed += 1;
        }
        events.push(Event::ZombieDown { by, zombie });
    }
    for zombie in &world.zombies {
        let fall = if zombie.kind == Kind::Regent { FALL } else { zombies::DUST };
        world.bursts.push(Burst::new(fall, zombie.feet(), tick, zombie.id));
    }
    world.waves.downed += world.zombies.len() as u32;
    world.zombies.clear();
    world.biles.clear();
    world.gases.clear();
    world.arrows.clear();
    world.decrees.clear();
    world.golds.clear();
    world.waves.butcher_down = true;
    events.push(Event::RegentDown);
}
