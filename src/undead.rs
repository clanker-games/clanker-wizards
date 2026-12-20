//! Three undead of 2026-12-16 (AGENTS.md): the bloater, which bursts as it
//! goes down in a green gas that hurts the wizards standing in it; the bone
//! archer, which stands off and looses a straight, fast arrow after a draw
//! that shows; and the wraith, which drifts straight at a wizard through
//! fences and walls and fades in and out, hit only while it shows.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Kind, World, Zombie, zombies};

/// A bloater's gas: `[zombie.gas]`. How far from its middle it reaches, the
/// steps it lasts, and the steps between two hurts of a wizard in it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GasTuning {
    pub reach: f32,
    pub life: u32,
    pub every: u32,
}

/// A bone archer's bow: `[zombie.bow]`. How near it comes to a wizard it can
/// see before it stands and draws, the steps it draws, following them, the
/// steps from a loose to its next draw, and how fast and how long an arrow
/// flies.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BowTuning {
    pub range: f32,
    pub draw: u32,
    pub wait: u32,
    pub speed: f32,
    pub life: u32,
}

/// A wraith's fading: `[zombie.fade]`. The steps it shows, then the steps it
/// is faded, by turns, each wraith at its own point of the turn.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FadeTuning {
    pub shown: u32,
    pub hidden: u32,
}

/// A cloud of a bloater's gas on the ground.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gas {
    pub id: u32,
    pub pos: Vec2,
    pub age: u32,
}

/// An arrow in the air.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Arrow {
    pub id: u32,
    pub pos: Vec2,
    pub vel: Vec2,
    pub age: u32,
    /// The highest level it reaches: the archer's (`heights`).
    #[serde(default)]
    pub up: u8,
}

/// The most clouds of gas on the map and arrows in the air: past them the
/// oldest goes, or a loose is lost.
pub const MOST_GASES: usize = 16;
pub const MOST_ARROWS: usize = 32;

/// How near an arrow comes to a wizard's middle to strike it.
pub const ARROW_REACH: f32 = 4.0;

/// How hard an arrow throws a wizard it strikes, pixels a second.
pub const ARROW_KNOCK: f32 = 60.0;

/// Where an archer looses from: its bow, over its feet.
pub const BOW: Vec2 = vec2(3.0, -7.0);

/// A burst of green where a bloater pops.
pub const POP: Emitter = Emitter {
    count: 30,
    life: 34,
    speed: 40.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: std::f32::consts::PI,
    gravity: -10.0,
    size: 1.0,
    color: Color::hex(0x9ec23a),
    fade: false,
};

/// Whether `zombie` is a wraith faded now: it is not hit and does not bite.
pub fn faded(zombie: &Zombie, tick: u32, tuning: &FadeTuning) -> bool {
    if zombie.kind != Kind::Wraith {
        return false;
    }
    let turn = tuning.shown + tuning.hidden;
    if turn == 0 || tuning.hidden == 0 {
        return false;
    }
    (tick.wrapping_add(zombie.id.wrapping_mul(53))) % turn >= tuning.shown
}

/// How far into its turn a wraith is shown, 0 to 1, or how faded, -1 to 0:
/// for its look.
pub fn shown(zombie: &Zombie, tick: u32, tuning: &FadeTuning) -> f32 {
    let turn = (tuning.shown + tuning.hidden).max(1);
    let at = tick.wrapping_add(zombie.id.wrapping_mul(53)) % turn;
    if at < tuning.shown {
        at as f32 / tuning.shown.max(1) as f32
    } else {
        -((at - tuning.shown) as f32 / tuning.hidden.max(1) as f32)
    }
}

/// Moves a wraith's body by `delta`, through whatever is solid, keeping what
/// is less than a pixel as the engine's walk does.
pub fn drift(body: &mut Body, delta: Vec2) {
    let total = body.rem + delta;
    let whole = vec2(total.x.round(), total.y.round());
    body.x += whole.x as i32;
    body.y += whole.y as i32;
    body.rem = total - whole;
}

/// A bloater that went down at `feet` leaves its gas there.
pub fn pop(world: &mut World, feet: Vec2, id: u32, events: &mut Vec<Event>) {
    if world.gases.len() >= MOST_GASES {
        world.gases.remove(0);
    }
    world.gases.push(Gas {
        id,
        pos: feet - vec2(0.0, 2.0),
        age: 0,
    });
    let tick = world.tick;
    world.bursts.push(Burst::new(POP, feet, tick, id));
    events.push(Event::Popped);
}

/// A step of the three: gas lingers and hurts, archers draw and loose, and
/// arrows fly.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    linger(world, events);
    draw_bows(world, events);
    fly_arrows(world, events);
}

/// Gas ages and goes at its end; while it lasts it hurts each wizard up and
/// unguarded in it every so many steps, from its first.
fn linger(world: &mut World, events: &mut Vec<Event>) {
    let tuning = world.tuning.zombie.gas.clone();
    let mut hurt = Vec::new();
    world.gases.retain_mut(|gas| {
        gas.age += 1;
        if gas.age > tuning.life {
            return false;
        }
        if (gas.age - 1) % tuning.every.max(1) == 0 {
            hurt.push(gas.pos);
        }
        true
    });
    for at in hurt {
        let in_it: Vec<usize> = world
            .up()
            .filter(|(_, wizard)| !wizard.guarded() && wizard.center().distance(at) <= tuning.reach)
            .map(|(seat, _)| seat)
            .collect();
        for seat in in_it {
            zombies::wound(world, seat, Vec2::ZERO, events);
        }
    }
}

/// Where an archer looses from, as it faces.
pub fn bow_of(zombie: &Zombie) -> Vec2 {
    let bow = if zombie.facing_left {
        vec2(-BOW.x, BOW.y)
    } else {
        BOW
    };
    zombie.feet() + bow
}

/// Whether a bone archer stands to shoot: a wizard up is within its range,
/// with nothing solid between.
pub fn in_range(world: &World, zombie: &Zombie) -> bool {
    let range = world.tuning.zombie.bow.range;
    let (from, feet) = (zombie.body.center(), zombie.feet());
    let high = crate::heights::under(&world.map, feet).high > 0;
    world.up().any(|(_, wizard)| {
        let at = wizard.center();
        at.distance(from) <= range
            && (high || zombies::open_between(&world.map, from, at))
            && crate::heights::shot_between(&world.map, feet, from, at, wizard.feet())
    })
}

/// Each archer up and not stunned: one drawing turns to follow its wizard
/// and looses at the end of its draw, straight at where they stand then; one
/// that may draws on the nearest wizard it can see in range.
fn draw_bows(world: &mut World, events: &mut Vec<Event>) {
    let tuning = world.tuning.zombie.bow.clone();
    for index in 0..world.zombies.len() {
        let zombie = &world.zombies[index];
        if zombie.kind != Kind::Archer || zombie.health == 0 {
            continue;
        }
        if zombie.stun > 0 {
            let zombie = &mut world.zombies[index];
            zombie.draw = 0;
            continue;
        }
        let from = zombie.body.center();
        if zombie.draw > 0 {
            let on = zombie.draw_on as usize;
            let target = world
                .up()
                .find(|(seat, _)| *seat == on)
                .map(|(_, wizard)| wizard.center());
            let zombie = &mut world.zombies[index];
            let Some(at) = target else {
                zombie.draw = 0;
                zombie.spit = tuning.wait / 2;
                continue;
            };
            if (at.x - from.x).abs() >= 1.0 {
                zombie.facing_left = at.x < from.x;
            }
            zombie.draw += 1;
            if zombie.draw <= tuning.draw {
                continue;
            }
            zombie.draw = 0;
            zombie.spit = tuning.wait;
            let bow = bow_of(zombie);
            let way = (at - bow).normalized();
            if way == Vec2::ZERO || world.arrows.len() >= MOST_ARROWS {
                continue;
            }
            let id = world.ids.next_id();
            let up = crate::heights::under(&world.map, zombie.feet()).high;
            world.arrows.push(Arrow {
                id,
                pos: bow,
                vel: way * tuning.speed,
                age: 0,
                up,
            });
            events.push(Event::Loosed);
            continue;
        }
        let zombie = &mut world.zombies[index];
        if zombie.spit > 0 {
            zombie.spit -= 1;
            continue;
        }
        let feet = world.zombies[index].feet();
        let high = crate::heights::under(&world.map, feet).high > 0;
        let nearest = world
            .up()
            .map(|(seat, wizard)| (seat, wizard.center(), wizard.feet()))
            .filter(|(_, at, target)| {
                // From high ground it looses down over the edge; from below
                // it draws on no wizard a level up (`heights`).
                at.distance(from) <= tuning.range
                    && (high || zombies::open_between(&world.map, from, *at))
                    && crate::heights::shot_between(&world.map, feet, from, *at, *target)
            })
            .map(|(seat, at, _)| (seat, at))
            .min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from)));
        let Some((seat, _)) = nearest else {
            continue;
        };
        let zombie = &mut world.zombies[index];
        zombie.draw = 1;
        zombie.draw_on = seat as u32;
        events.push(Event::Drew { on: seat as u32 });
    }
}

/// Arrows fly; one that meets something solid or its end falls, and one
/// that meets a wizard up and unguarded strikes it.
fn fly_arrows(world: &mut World, events: &mut Vec<Event>) {
    let life = world.tuning.zombie.bow.life;
    let mut hurt = Vec::new();
    let mut arrows = std::mem::take(&mut world.arrows);
    arrows.retain_mut(|arrow| {
        arrow.pos += arrow.vel * DT;
        arrow.age += 1;
        if arrow.age >= life {
            return false;
        }
        if crate::heights::thrown_stops(&world.map, arrow.pos, arrow.up) {
            return false;
        }
        let struck = world
            .up()
            .filter(|(_, wizard)| !wizard.guarded())
            .filter(|(_, wizard)| {
                crate::heights::reaches(arrow.up, crate::heights::under(&world.map, wizard.feet()))
            })
            .find(|(_, wizard)| wizard.center().distance(arrow.pos) < ARROW_REACH)
            .map(|(seat, _)| seat);
        match struck {
            Some(seat) if !hurt.iter().any(|(at, _)| *at == seat) => {
                hurt.push((seat, arrow.vel.normalized() * ARROW_KNOCK));
                false
            }
            _ => true,
        }
    });
    world.arrows = arrows;
    for (seat, knock) in hurt {
        zombies::wound(world, seat, knock, events);
    }
}
