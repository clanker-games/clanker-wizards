//! The storm: four wizards casting every spell as fast as the rules let, into a
//! wave of a hundred zombies, for the cost of a frame with the most spells,
//! sparks and lights the game can have at once; and the lich casting at its
//! most, its hexes in the air at their cap.
//!
//! `cargo test --release --test stress -- --ignored --nocapture` prints what a
//! frame costs: the step, the draw list, and the pixels.

// The one place a clock is read: what a frame costs is the question here.
#![allow(clippy::disallowed_types)]

use wizards::controls;
use std::time::{Duration, Instant};

use engine::assets::Assets;
use engine::prelude::*;
use engine::{Overlay, rasterize_at};
use wizards::{SEATS, Slot, Spell, Tuning, World};

/// The tuning these tests were written for, before the playtest of
/// 2026-12-16: each seat's first spells fixed, firebolt, frost orb and nova;
/// a card that takes a click as soon as it is up, and no wait kept after the
/// last pick; the witch doctor drumming only at a half and a quarter. Each
/// of those has its own tests in `picks.rs` and `act_two.rs`.
fn as_before() -> Tuning {
    let mut tuning = Tuning::default().chapter_one();
    tuning.picks.kit.clear();
    tuning.picks.guard = 0;
    tuning.picks.ready = 0;
    tuning.zombie.witchcraft.drum_every = 0;
    tuning
}

/// A storm that lasts: zombies that take a while to put down, and, when
/// `no_waits`, spells cast nearly every step, so the air stays as full as the
/// game's limits on bolts and orbs let it.
fn storm(no_waits: bool) -> World {
    let mut tuning = Tuning {
        start: "storm".into(),
        ..as_before()
    };
    if no_waits {
        tuning.spells.firebolt.wait = 1;
        tuning.spells.frost.wait = 4;
        tuning.spells.nova.wait = 30;
    }
    tuning.zombie.health = 4000;
    World::new(1, tuning)
}

/// The storm with every seat holding a mix of the seven spells, each at the
/// most of every upgrade that fits it.
fn ranked(no_waits: bool) -> World {
    let mut world = storm(no_waits);
    if no_waits {
        world.tuning.spells.spark.wait = 1;
        world.tuning.spells.lance.wait = 2;
        world.tuning.spells.pot.wait = 4;
        world.tuning.spells.holy.wait = 30;
    }
    let kits = [
        [Spell::Firebolt, Spell::Frost, Spell::Nova],
        [Spell::Spark, Spell::Pot, Spell::Holy],
        [Spell::Lance, Spell::Frost, Spell::Holy],
        [Spell::Spark, Spell::Pot, Spell::Nova],
    ];
    for (seat, kit) in kits.iter().enumerate() {
        for (slot, spell) in kit.iter().enumerate() {
            world.seats[seat].slots[slot] = Slot::of(*spell);
        }
    }
    wizards::scenarios::rank_up(&mut world);
    world
}

/// The lich's wave with all four wizards in at full ranks, the lich casting
/// every step it may (so the hexes stay at their most) and lasting.
fn lich_storm() -> World {
    let mut tuning = Tuning {
        start: "lich".into(),
        ..as_before()
    };
    tuning.zombie.cast.wait = 1;
    tuning.zombie.cast.raise_wait = 30;
    tuning.zombie.lich.health = 100_000.0;
    let mut world = World::new(1, tuning);
    for seat in 0..SEATS {
        if !world.seats[seat].here {
            wizards::wizards::bring_in(&mut world, seat);
        }
    }
    wizards::scenarios::rank_up(&mut world);
    world
}

/// What seat `seat` holds at frame `frame`: every spell's button, and a mouse
/// that goes round the wizard, so the bolts fan out over the crowd.
fn held(seat: usize, frame: u32) -> Input {
    let turn = frame as f32 * 0.07 + seat as f32 * 1.57;
    let around = Vec2::from_angle(turn) * 70.0;
    Input {
        actions: controls::on(controls::SLOT_1, true) | controls::on(controls::SLOT_2, true),
        a: true,
        pointer: Some((160 + around.x as i32, 90 + around.y as i32)),
        ..Input::NONE
    }
}

#[test]
fn the_storm_at_full_ranks_keeps_its_invariants() {
    let mut world = ranked(true);
    let mut events = Vec::new();
    for frame in 0..240 {
        let inputs: Vec<Input> = (0..SEATS).map(|seat| held(seat, frame)).collect();
        world.step_players(&inputs, &mut events);
        world.check_invariants().unwrap();
    }
    assert!(!world.patches.is_empty());
    assert!(world.bolts.len() >= 40, "bolts {}", world.bolts.len());
}

#[test]
fn the_storm_keeps_its_invariants() {
    let mut world = storm(true);
    let mut events = Vec::new();
    let mut most = 0;
    for frame in 0..240 {
        let inputs: Vec<Input> = (0..SEATS).map(|seat| held(seat, frame)).collect();
        world.step_players(&inputs, &mut events);
        world.check_invariants().unwrap();
        most = most.max(world.bolts.len());
    }
    assert_eq!(world.in_play().count(), SEATS);
    // The most in flight at once: any one frame's count hangs on what a bolt
    // happened to meet.
    assert!(most >= 45, "bolts {most}");
    assert!(!world.orbs.is_empty());
}

/// Middle, 95th and largest of some times, in milliseconds.
fn spread(times: &mut [Duration]) -> String {
    times.sort();
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    let middle = times[times.len() / 2];
    let p95 = times[times.len() * 95 / 100];
    let most = times[times.len() - 1];
    format!("{:.2} / {:.2} / {:.2}", ms(middle), ms(p95), ms(most))
}

/// Steps and draws `frames` frames of `world` with every seat holding what
/// `hold` gives, and prints what they cost. The first frame is left out of the
/// times: it is the first the assets are drawn with.
fn measure(name: &str, mut world: World, frames: u32, hold: fn(usize, u32) -> Input) {
    let assets = Assets::of::<World>().unwrap();
    let mut events = Vec::new();
    let (mut steps, mut lists, mut pixels) = (Vec::new(), Vec::new(), Vec::new());
    let (mut most_bolts, mut most_orbs, mut most_blasts, mut most_bursts) = (0, 0, 0, 0);
    let (mut most_particles, mut most_lights, mut most_commands) = (0, 0, 0);
    let (mut most_patches, mut most_hexes) = (0, 0);
    for frame in 0..frames {
        let inputs: Vec<Input> = (0..SEATS).map(|seat| hold(seat, frame)).collect();
        let began = Instant::now();
        world.step_players(&inputs, &mut events);
        steps.push(began.elapsed());
        events.clear();

        let began = Instant::now();
        let mut list = DrawList::new();
        world.draw_seat(0, &mut list);
        lists.push(began.elapsed());

        let began = Instant::now();
        let frame_pixels = rasterize_at(&list, assets, World::CANVAS_SIZE, Overlay::Off);
        if frame > 0 {
            pixels.push(began.elapsed());
        }
        std::hint::black_box(frame_pixels);

        let particles: usize = (world.bursts.iter())
            .map(|burst| burst.particles(world.tick).len())
            .sum();
        let lights = (list.commands().iter())
            .filter(|command| matches!(command.op, engine::Op::Light { .. }))
            .count();
        most_bolts = most_bolts.max(world.bolts.len());
        most_orbs = most_orbs.max(world.orbs.len());
        most_patches = most_patches.max(world.patches.len());
        most_hexes = most_hexes.max(world.hexes.len());
        most_blasts = most_blasts.max(world.blasts.len());
        most_bursts = most_bursts.max(world.bursts.len());
        most_particles = most_particles.max(particles);
        most_lights = most_lights.max(lights);
        most_commands = most_commands.max(list.len());
    }
    println!(
        "{name}: {frames} frames, 4 wizards, {} zombies at the end",
        world.zombies.len()
    );
    println!(
        "most at once: {most_bolts} bolts, {most_orbs} orbs, {most_patches} patches, {most_hexes} hexes, {most_blasts} blasts, \
         {most_bursts} bursts, {most_particles} sparks, {most_lights} lights, \
         {most_commands} draw commands"
    );
    println!("ms, middle / 95th / most:");
    println!("  step   {}", spread(&mut steps));
    println!("  draw   {}", spread(&mut lists));
    println!("  pixels {}", spread(&mut pixels));
}

/// Every button held, and the mouse going round.
fn casting(seat: usize, frame: u32) -> Input {
    held(seat, frame)
}

/// Nothing held but the mouse: the farm at dusk with its crowd, and no spells.
fn idle(seat: usize, frame: u32) -> Input {
    Input {
        actions: controls::on(controls::SLOT_1, false) | controls::on(controls::SLOT_2, false),
        a: false,
        ..held(seat, frame)
    }
}

#[test]
#[ignore = "a measure, not a check: run it in release with --ignored --nocapture"]
fn what_a_storm_frame_costs() {
    measure("no spells", storm(false), 300, idle);
    measure("the game's own waits", storm(false), 900, casting);
    measure("no waits", storm(true), 900, casting);
    measure(
        "full ranks, the game's own waits",
        ranked(false),
        900,
        casting,
    );
    measure("full ranks, no waits", ranked(true), 900, casting);
    measure(
        "the lich casting at its most, full ranks",
        lich_storm(),
        900,
        casting,
    );
}

/// A reader's frame on the codex's page of spells works the chosen spell's
/// stage from its start: the most that costs, for each spell, is its show's
/// last step.
#[test]
#[ignore = "a measure, not a check: run it in release with --ignored --nocapture"]
fn what_a_codex_stage_costs() {
    let tuning = as_before();
    for spell in Spell::ALL {
        let steps = wizards::codex::show_of(spell).steps;
        let rounds = 200;
        let began = Instant::now();
        for _ in 0..rounds {
            let stage = wizards::codex::stage(&tuning, 0, Slot::of(spell), steps);
            std::hint::black_box(stage);
        }
        let each = began.elapsed().as_secs_f64() * 1000.0 / f64::from(rounds);
        println!("{spell:?}: {steps} steps in {each:.3} ms");
    }
}
