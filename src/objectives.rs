//! Objectives (2026-12-21, asked by the owner: Chapter III "more about
//! objectives than just bosses", "close this gate and hold it or escort this
//! cart to destination"). Some of the crossing's waves have a task. Such a
//! wave is a boss's wave with no boss: a push as it starts, then surges at
//! the gates till the task is done, and then it is held once the map is
//! clear. A task is never lost, only slowed: the one way to lose is still
//! the team falling.
//!
//! - The beacon: stand on the hill by its beacon till it is lit. Left alone
//!   it burns down again, slowly.
//! - The gates: stand at each gate's winch till the gate is shut. A winch
//!   left alone slips back; a gate shut stays shut for the wave, and no more
//!   dead come in by it.
//! - The cart: it rolls up the road and over the bridge while a wizard walks
//!   beside it, and stops while the dead are at it. It ends the crossing in
//!   place of the lich: when it is over the river the dawn comes.
//!
//! Where each is on the map is the map's own: the spawns `beacon`, `gate`
//! (a winch stands inside each) and `cart` and `cart_end`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Phase, World, chapters, heights, waves};

/// What a wave asks of the team.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Task {
    Beacon,
    Gates,
    Cart,
}

impl Task {
    /// Its name on the banner as its wave starts, and what to do.
    pub fn name(self) -> &'static str {
        match self {
            Task::Beacon => "LIGHT THE BEACON",
            Task::Gates => "SHUT THE GATES",
            Task::Cart => "THE CART",
        }
    }

    pub fn says(self) -> &'static str {
        match self {
            Task::Beacon => "HOLD THE HILL TILL IT BURNS",
            Task::Gates => "STAND AT EACH WINCH TILL ITS GATE SHUTS",
            Task::Cart => "WALK BESIDE IT OVER THE BRIDGE",
        }
    }
}

/// `[objectives]`. A tuning from before them has none: every wave of the
/// crossing is a plain one, and the lich ends it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectivesTuning {
    /// The crossing's waves, by their number in the chapter, that are the
    /// beacon's and the gates': 0, none.
    pub beacon_wave: u32,
    pub gates_wave: u32,
    /// Whether the cart's wave ends the crossing, in place of the lich's.
    pub cart: bool,
    /// The share of a wave that comes as a task's wave starts; more come in
    /// surges till the task is done.
    pub wave_share: f32,
    /// A task's surges, as `[waves.surge]` has a boss's: a surge of `share`
    /// of a wave every `every` steps, with `most` of a wave on the map and
    /// to come. With `every` 0, a boss's own.
    #[serde(default)]
    pub surge: waves::SurgeTuning,
    /// Steps a wizard stands by the beacon to light it, and how near.
    pub beacon_hold: u32,
    pub beacon_near: f32,
    /// Steps a wizard stands at a gate's winch to shut it, and how near.
    pub gate_turn: u32,
    pub gate_near: f32,
    /// A beacon or a winch left alone loses a step every `slip` steps: 0,
    /// it keeps what it has.
    pub slip: u32,
    /// Pixels a second the cart rolls, how near a wizard walks for it to
    /// roll, and how near one of the dead stops it.
    pub cart_speed: f32,
    pub cart_near: f32,
    pub cart_block: f32,
}

/// The task of the wave on now, and how far along it is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Objective {
    pub task: Task,
    /// It is done: the surges have stopped.
    pub done: bool,
    /// The beacon: steps it has been held.
    pub held: u32,
    /// The gates: the steps each gate's winch is turned, in the order of
    /// the map's gates.
    pub gates: Vec<u32>,
    /// The cart: pixels it has rolled along its road.
    pub rolled: f32,
}

/// How far inside the map from its gate a winch stands, in pixels.
pub const WINCH_IN: f32 = 20.0;

/// The beacon: the middle of its cell.
pub fn beacon_at(world: &World) -> Option<Vec2> {
    world.map.spawns_of("beacon").next().map(|cell| world.map.cell_rect(cell).center())
}

/// Each gate's winch, in the order of the map's gates: inside the map from
/// the middle of the gate, away from the edge the gate is in.
pub fn winches(world: &World) -> Vec<Vec2> {
    let (width, height) = (world.map.width(), world.map.height());
    waves::gate_runs(&world.map)
        .iter()
        .map(|run| {
            let mut middle = Vec2::ZERO;
            for cell in run {
                middle += world.map.cell_rect(*cell).center();
            }
            middle = middle / run.len() as f32;
            let first = run[0];
            let inward = if first.row == 0 {
                vec2(0.0, 1.0)
            } else if first.row + 1 == height {
                vec2(0.0, -1.0)
            } else if first.col == 0 {
                vec2(1.0, 0.0)
            } else if first.col + 1 == width {
                vec2(-1.0, 0.0)
            } else {
                Vec2::ZERO
            };
            middle + inward * WINCH_IN
        })
        .collect()
}

/// The cart's road: where it starts and where it ends. The road is two
/// cells wide and each mark is in its left cell, so the cart rolls down its
/// middle, the right edge of the marked cells.
pub fn road(world: &World) -> Option<(Vec2, Vec2)> {
    let mark = |name: &str| {
        world.map.spawns_of(name).next().map(|cell| {
            let rect = world.map.cell_rect(cell);
            vec2(rect.right(), rect.center().y)
        })
    };
    Some((mark("cart")?, mark("cart_end")?))
}

/// Where the cart is on its road: at its start before its wave.
pub fn cart_at(world: &World) -> Option<Vec2> {
    let (from, to) = road(world)?;
    let rolled = match &world.objective {
        Some(objective) if objective.task == Task::Cart => objective.rolled,
        _ => 0.0,
    };
    Some(from + (to - from).normalized() * rolled.min(from.distance(to)))
}

/// Whether the crossing ends in the cart's wave, not the lich's.
pub fn cart_ends(world: &World) -> bool {
    world.chapter == chapters::CROSSING && world.tuning.objectives.cart && road(world).is_some()
}

/// The task of the wave to come, if it has one.
pub fn due(world: &World) -> Option<Task> {
    if world.chapter != chapters::CROSSING || world.waves.last {
        return None;
    }
    let tuning = &world.tuning.objectives;
    let held = world.waves.wave.saturating_sub(world.waves.chapter_from);
    let waves = world.tuning.chapters.waves_of(world.chapter);
    if held >= waves {
        return (waves > 0 && cart_ends(world)).then_some(Task::Cart);
    }
    let next = held + 1;
    if tuning.beacon_wave == next && tuning.beacon_hold > 0 && beacon_at(world).is_some() {
        Some(Task::Beacon)
    } else if tuning.gates_wave == next && tuning.gate_turn > 0 {
        Some(Task::Gates)
    } else {
        None
    }
}

/// A task's wave begins: its push, then surges till the task is done.
pub fn start(world: &mut World, task: Task, events: &mut Vec<Event>) {
    let share = world.tuning.objectives.wave_share.clamp(0.0, 1.0);
    waves::start_wave(world, share, events);
    waves::start_task_surges(world);
    if task == Task::Cart {
        world.waves.last = true;
    }
    let gates = waves::gate_runs(&world.map).len();
    world.objective = Some(Objective {
        task,
        done: false,
        held: 0,
        gates: vec![0; gates],
        rolled: 0.0,
    });
    events.push(Event::TaskSet { task });
}

/// Whether a wizard who is up stands within `near` of `spot`, on its level.
pub fn attended(world: &World, spot: Vec2, near: f32) -> bool {
    world.up().any(|(_, wizard)| {
        wizard.center().distance(spot) <= near
            && heights::level_with(&world.map, wizard.feet(), spot + vec2(0.0, 1.0))
    })
}

/// Whether one of the dead is at the cart, within `block` of it on its level.
pub fn blocked(world: &World, cart: Vec2, block: f32) -> bool {
    world.zombies.iter().any(|zombie| {
        zombie.health > 0
            && zombie.body.center().distance(cart) <= block
            && heights::level_with(&world.map, zombie.feet(), cart + vec2(0.0, 1.0))
    })
}

/// Whether gate `run` of the map's gates is shut by the task on now.
pub fn shut(world: &World, run: usize) -> bool {
    let turn = world.tuning.objectives.gate_turn;
    matches!(&world.objective, Some(objective)
        if objective.task == Task::Gates
            && turn > 0
            && objective.gates.get(run).is_some_and(|turned| *turned >= turn))
}

/// A step of the wave's task. True on the step the cart comes over the
/// river: the dawn, which the waves bring.
pub fn step(world: &mut World, events: &mut Vec<Event>) -> bool {
    let Some(mut objective) = world.objective.clone() else {
        return false;
    };
    if objective.done || world.waves.phase != Phase::Wave {
        return false;
    }
    let tuning = world.tuning.objectives.clone();
    let slips = tuning.slip > 0 && world.tick.is_multiple_of(tuning.slip);
    let mut home = false;
    match objective.task {
        Task::Beacon => match beacon_at(world) {
            Some(at) => {
                if attended(world, at, tuning.beacon_near) {
                    objective.held += 1;
                } else if slips {
                    objective.held = objective.held.saturating_sub(1);
                }
                objective.done = objective.held >= tuning.beacon_hold;
            }
            None => objective.done = true,
        },
        Task::Gates => {
            let winches = winches(world);
            objective.gates.resize(winches.len(), 0);
            for (gate, winch) in winches.iter().enumerate() {
                let turned = &mut objective.gates[gate];
                if *turned >= tuning.gate_turn {
                    continue;
                }
                if attended(world, *winch, tuning.gate_near) {
                    *turned += 1;
                    if *turned >= tuning.gate_turn {
                        events.push(Event::GateShut { gate: gate as u32 });
                    }
                } else if slips {
                    *turned = turned.saturating_sub(1);
                }
            }
            objective.done = objective.gates.iter().all(|turned| *turned >= tuning.gate_turn);
        }
        Task::Cart => match (road(world), cart_at(world)) {
            (Some((from, to)), Some(cart)) => {
                if attended(world, cart, tuning.cart_near) && !blocked(world, cart, tuning.cart_block) {
                    objective.rolled += tuning.cart_speed * DT;
                }
                objective.done = objective.rolled >= from.distance(to);
                home = objective.done;
            }
            _ => {
                objective.done = true;
                home = true;
            }
        },
    }
    if objective.done {
        // No more come: what is on the map is what is left of the wave.
        world.waves.boss = false;
        world.waves.to_come = 0;
        events.push(Event::TaskDone { task: objective.task });
    }
    world.objective = Some(objective);
    home
}

/// The cart is over the river: the dead fall where they stand, and what
/// they threw fades, as when the lich falls.
pub fn home(world: &mut World) {
    let tick = world.tick;
    for zombie in &world.zombies {
        world.bursts.push(Burst::new(crate::zombies::DUST, zombie.feet(), tick, zombie.id));
    }
    world.waves.downed += world.zombies.len() as u32;
    world.zombies.clear();
    world.hexes.clear();
    world.biles.clear();
    world.gases.clear();
    world.arrows.clear();
    world.graves.clear();
}

/// How far along the task on now is, 0 to 1.
pub fn share_done(world: &World) -> f32 {
    let Some(objective) = &world.objective else {
        return 0.0;
    };
    let tuning = &world.tuning.objectives;
    let share = match objective.task {
        Task::Beacon => objective.held as f32 / tuning.beacon_hold.max(1) as f32,
        Task::Gates => {
            let all = objective.gates.len().max(1) as f32;
            let turn = tuning.gate_turn.max(1) as f32;
            objective.gates.iter().map(|turned| (*turned as f32 / turn).min(1.0)).sum::<f32>() / all
        }
        Task::Cart => road(world).map_or(1.0, |(from, to)| objective.rolled / from.distance(to).max(1.0)),
    };
    share.clamp(0.0, 1.0)
}

/// The gates shut so far, of how many.
pub fn gates_shut(world: &World) -> (usize, usize) {
    let turn = world.tuning.objectives.gate_turn;
    match &world.objective {
        Some(objective) => (
            objective.gates.iter().filter(|turned| **turned >= turn).count(),
            objective.gates.len(),
        ),
        None => (0, 0),
    }
}

/// The task's line in the top bar while it is still to do.
pub fn line(world: &World) -> Option<String> {
    let objective = world.objective.as_ref().filter(|objective| !objective.done)?;
    let wave = world.waves.wave;
    Some(match objective.task {
        Task::Beacon => {
            let left = world.tuning.objectives.beacon_hold.saturating_sub(objective.held);
            format!("WAVE {wave}  LIGHT THE BEACON {}S", left.div_ceil(60))
        }
        Task::Gates => {
            let (shut, all) = gates_shut(world);
            format!("WAVE {wave}  GATES SHUT {shut} OF {all}")
        }
        Task::Cart => format!("WAVE {wave}  THE CART {}%", (share_done(world) * 100.0) as u32),
    })
}

/// Where the task still to do is, nearest `from`, and how near to stand: the
/// beacon, the nearest winch of a gate still open, or the cart. For the
/// arrows at the screen's edge, and for the bots.
pub fn place(world: &World, from: Vec2) -> Option<(Vec2, f32)> {
    let objective = world.objective.as_ref().filter(|objective| !objective.done)?;
    let tuning = &world.tuning.objectives;
    match objective.task {
        Task::Beacon => beacon_at(world).map(|at| (at, tuning.beacon_near)),
        Task::Gates => winches(world)
            .into_iter()
            .enumerate()
            .filter(|(gate, _)| !shut(world, *gate))
            .map(|(_, winch)| winch)
            .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
            .map(|winch| (winch, tuning.gate_near)),
        Task::Cart => cart_at(world).map(|at| (at, tuning.cart_near)),
    }
}

/// The gold of a task's marks.
pub const GOLD: Color = Color::hex(0xe0b040);
const TIMBER: Color = Color::hex(0x80553a);
const DARK: Color = Color::hex(0x140f1f);
const BONE: Color = Color::hex(0xefe6cf);

/// A bar over `top`, `share` of it filled.
fn bar(d: &mut DrawList, top: Vec2, share: f32, tag: (&'static str, u32)) {
    d.rect(Rect::new(top.x - 7.0, top.y, 14.0, 3.0), DARK).tag(tag.0, tag.1);
    let filled = (12.0 * share.clamp(0.0, 1.0)).floor();
    if filled >= 1.0 {
        d.rect(Rect::new(top.x - 6.0, top.y + 1.0, filled, 1.0), GOLD).tag(tag.0, tag.1);
    }
}

/// What a task marks on the ground, under the figures: the ring to stand
/// in, and a winch's post.
pub fn ground(d: &mut DrawList, world: &World) {
    let Some(objective) = world.objective.as_ref().filter(|objective| !objective.done) else {
        return;
    };
    let tuning = &world.tuning.objectives;
    // A ring beats while someone stands in it.
    let beat = |spot: Vec2, near: f32| {
        if attended(world, spot, near) { ((world.tick / 6) % 2) as f32 } else { 0.0 }
    };
    match objective.task {
        Task::Beacon => {
            if let Some(at) = beacon_at(world) {
                let near = tuning.beacon_near + beat(at, tuning.beacon_near);
                d.stroke(&crate::fx::ring(at, near, near * 0.62, 28), 1.0, GOLD.with_alpha(150))
                    .closed()
                    .tag("task_ring", 0);
            }
        }
        Task::Gates => {
            for (gate, winch) in winches(world).into_iter().enumerate() {
                if shut(world, gate) {
                    continue;
                }
                let near = tuning.gate_near + beat(winch, tuning.gate_near);
                d.stroke(&crate::fx::ring(winch, near, near * 0.62, 20), 1.0, GOLD.with_alpha(170))
                    .closed()
                    .tag("task_ring", gate as u32);
                // The winch: a post and its crank.
                d.rect(Rect::new(winch.x - 1.0, winch.y - 5.0, 3.0, 6.0), TIMBER).tag("winch", gate as u32);
                let turned = objective.gates.get(gate).copied().unwrap_or(0);
                let arm = if (turned / 8).is_multiple_of(2) { vec2(3.0, -5.0) } else { vec2(-3.0, -3.0) };
                d.line(winch + vec2(0.0, -4.0), winch + arm, BONE).tag("winch", gate as u32);
            }
        }
        Task::Cart => {
            if let Some(cart) = cart_at(world) {
                let near = tuning.cart_near + beat(cart, tuning.cart_near);
                let stopped = blocked(world, cart, tuning.cart_block);
                let color = if stopped { Color::hex(0xd8463c) } else { GOLD };
                d.stroke(&crate::fx::ring(cart, near, near * 0.62, 22), 1.0, color.with_alpha(150))
                    .closed()
                    .tag("task_ring", 0);
            }
        }
    }
}

/// What a task shows over the figures: how far along each part of it is.
pub fn bars(d: &mut DrawList, world: &World) {
    let Some(objective) = world.objective.as_ref().filter(|objective| !objective.done) else {
        return;
    };
    let tuning = &world.tuning.objectives;
    match objective.task {
        Task::Beacon => {
            if let Some(at) = beacon_at(world) {
                bar(d, at - vec2(0.0, 20.0), share_done(world), ("task_bar", 0));
            }
        }
        Task::Gates => {
            for (gate, winch) in winches(world).into_iter().enumerate() {
                let turned = objective.gates.get(gate).copied().unwrap_or(0);
                if turned == 0 || turned >= tuning.gate_turn {
                    continue;
                }
                let share = turned as f32 / tuning.gate_turn.max(1) as f32;
                bar(d, winch - vec2(0.0, 14.0), share, ("task_bar", gate as u32));
            }
        }
        Task::Cart => {
            if let Some(cart) = cart_at(world) {
                bar(d, cart - vec2(0.0, 13.0), share_done(world), ("task_bar", 0));
            }
        }
    }
}

/// The lights of a task: the beacon as it catches and once it burns, and
/// the cart's lantern.
pub fn lights(d: &mut DrawList, world: &World) {
    let tick = world.tick;
    let flicker = [0.0, 4.0, 1.0, 5.0][((tick / 6) % 4) as usize];
    if let Some(at) = beacon_at(world) {
        let lit = match &world.objective {
            Some(objective) if objective.task == Task::Beacon => {
                if objective.done { 1.0 } else { share_done(world) * 0.6 }
            }
            _ => 0.0,
        };
        if lit > 0.0 {
            d.light(at - vec2(0.0, 8.0), 30.0 + 90.0 * lit + flicker, Color::hex(0xffc24a))
                .bands(5)
                .dither()
                .shadows(&world.map)
                .tag("beacon_light", 0);
        }
    }
    if let Some(cart) = cart_at(world).filter(|_| cart_ends(world)) {
        d.light(cart - vec2(0.0, 8.0), 40.0 + flicker, Color::hex(0xffc24a))
            .bands(4)
            .dither()
            .shadows(&world.map)
            .tag("cart_light", 0);
    }
}

/// The beacon's fire, bright over the dark, as tall as it is lit.
pub fn glow(d: &mut DrawList, world: &World) {
    let Some(at) = beacon_at(world) else {
        return;
    };
    let Some(objective) = world.objective.as_ref().filter(|objective| objective.task == Task::Beacon) else {
        return;
    };
    let lit = if objective.done { 1.0 } else { share_done(world) };
    let tall = (2.0 + 9.0 * lit) as u32;
    for lick in 0..tall {
        let roll = crate::fx::wobble(world.tick / 3 + lick * 5, 7 + lick);
        let x = (roll % 5) as f32 - 2.0;
        let rise = ((world.tick / 2 + lick * 3) % (tall + 2)) as f32;
        let color = if rise > tall as f32 * 0.6 { Color::hex(0xff7a1e) } else { Color::hex(0xffc24a) };
        d.rect(Rect::new(at.x + x, at.y - 9.0 - rise, 1.0, 1.0), color)
            .blend(Blend::Add)
            .tag("beacon_fire", lick);
    }
}
