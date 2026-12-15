//! The kinds of zombie: the runner outpaces the walker and goes down to one
//! firebolt, the brute takes many and throws a wizard back, and each wave mixes
//! them as `[zombie.runner]` and `[zombie.brute]` say.

use engine::prelude::*;
use wizards::{Event, Kind, Phase, SEATS, Tuning, World, Zombie, waves};

fn inputs(seats: usize, input: Input) -> [Input; SEATS] {
    std::array::from_fn(|seat| if seat < seats { input } else { Input::AWAY })
}

fn run(world: &mut World, steps: u32, held: [Input; SEATS]) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        world.step_players(&held, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("step {}: {problem}", world.tick);
        }
    }
    events
}

/// A world with seat 0 in, whose first wave waits for as long as a test needs.
fn quiet() -> World {
    let mut tuning = Tuning::default();
    tuning.waves.first = 100_000;
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));
    world
}

/// A zombie of `kind` with its middle `offset` from seat 0's wizard.
fn put(world: &mut World, kind: Kind, offset: Vec2) -> usize {
    let center = world.seats[0].wizard.center() + offset;
    let cell = world.map.cell_at(center).expect("on the map");
    let id = world.ids.next_id();
    let health = waves::health_of(&world.tuning, 1, kind);
    world
        .zombies
        .push(Zombie::of(kind, &world.map, cell, id, health, 0));
    world.zombies.len() - 1
}

#[test]
fn a_runner_closes_on_a_wizard_sooner_than_a_walker() {
    let reach = |kind| {
        let mut world = quiet();
        put(&mut world, kind, vec2(-64.0, 0.0));
        let mut steps = 0;
        while world.seats[0].wizard.hearts == world.tuning.wizard.hearts && steps < 600 {
            run(&mut world, 1, inputs(1, Input::NONE));
            steps += 1;
        }
        steps
    };
    let (walker, runner) = (reach(Kind::Walker), reach(Kind::Runner));
    assert!(
        runner < 600 && walker < 600,
        "walker {walker} runner {runner}"
    );
    assert!(runner * 3 < walker * 2, "walker {walker} runner {runner}");
}

#[test]
fn a_runner_goes_down_to_one_firebolt_and_a_brute_takes_many() {
    let tuning = Tuning::default();
    let bolt = tuning.spells.firebolt.damage;
    assert!(waves::health_of(&tuning, 1, Kind::Runner) <= bolt);
    assert!(waves::health_of(&tuning, 1, Kind::Walker) > bolt);
    assert!(waves::health_of(&tuning, 1, Kind::Brute) >= bolt * 10);
}

#[test]
fn a_brute_s_bite_throws_the_wizard_back() {
    let mut world = quiet();
    let before = world.seats[0].wizard.center();
    put(&mut world, Kind::Brute, vec2(10.0, 0.0));
    let mut hurt = false;
    for _ in 0..240 {
        let events = run(&mut world, 1, inputs(1, Input::NONE));
        if events
            .iter()
            .any(|e| matches!(e, Event::Hurt { on: 0, .. }))
        {
            hurt = true;
            break;
        }
    }
    assert!(hurt, "the brute never bit");
    run(&mut world, 30, inputs(1, Input::NONE));
    let after = world.seats[0].wizard.center();
    assert!(after.x < before.x - 8.0, "from {before:?} to {after:?}");
}

#[test]
fn a_walker_s_bite_throws_nobody() {
    let mut world = quiet();
    let before = world.seats[0].wizard.center();
    put(&mut world, Kind::Walker, vec2(8.0, 0.0));
    run(&mut world, 120, inputs(1, Input::NONE));
    assert!(world.seats[0].wizard.hearts < world.tuning.wizard.hearts);
    assert_eq!(world.seats[0].wizard.center(), before);
}

/// The kinds that come in over `wave`, the zombies held off the map's most so
/// they all come.
fn kinds_of_wave(seed: u64, wave: u32) -> Vec<Kind> {
    let mut tuning = Tuning::default();
    tuning.waves.first = 1;
    tuning.waves.every = 1;
    tuning.waves.base = 200;
    tuning.waves.growth = 0;
    let mut world = World::new(seed, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));
    world.waves.wave = wave - 1;
    world.waves.phase = Phase::Breather;
    world.waves.timer = 1;
    world.seats[0].card = None;
    world.seats[0].picked = world.waves.level;
    let mut kinds = Vec::new();
    for _ in 0..400 {
        // Keep the wizard out of reach: the zombies are only counted.
        world.seats[0].wizard.guard = 1_000;
        run(&mut world, 1, inputs(1, Input::NONE));
        for zombie in &world.zombies {
            if kinds.len() <= zombie.id as usize {
                kinds.resize(zombie.id as usize + 1, None);
            }
            kinds[zombie.id as usize] = Some(zombie.kind);
        }
    }
    kinds.into_iter().flatten().collect()
}

#[test]
fn the_first_waves_are_walkers_and_later_ones_mix_by_the_tuning() {
    let early = kinds_of_wave(1, 2);
    assert!(early.len() >= 150, "{}", early.len());
    assert!(early.iter().all(|kind| *kind == Kind::Walker));

    let tuning = Tuning::default();
    let wave = 9;
    let late = kinds_of_wave(1, wave);
    let share = |kind| late.iter().filter(|k| **k == kind).count() as f32 / late.len() as f32;
    let runner = tuning.zombie.runner.share_in(wave);
    let brute = tuning.zombie.brute.share_in(wave);
    assert!(
        (share(Kind::Runner) - runner).abs() < 0.08,
        "runners {}",
        share(Kind::Runner)
    );
    assert!(
        (share(Kind::Brute) - brute).abs() < 0.05,
        "brutes {}",
        share(Kind::Brute)
    );
    assert!(share(Kind::Brute) > 0.0);
}

#[test]
fn one_seed_brings_one_mix() {
    assert_eq!(kinds_of_wave(7, 9), kinds_of_wave(7, 9));
}

#[test]
fn bigger_teams_meet_zombies_sooner_apart() {
    let tuning = Tuning::default().waves;
    let one = waves::gap_of(&tuning, 1, 1);
    let four = waves::gap_of(&tuning, 1, 4);
    assert_eq!(one, tuning.every);
    assert!(four < one);
    // A wave comes in over about the same time for one wizard or four.
    let time = |wizards| waves::size_of(&tuning, 6, wizards) * waves::gap_of(&tuning, 6, wizards);
    let (alone, team) = (time(1) as f32, time(4) as f32);
    assert!((alone - team).abs() / alone < 0.2, "{alone} {team}");
    assert!(waves::gap_of(&tuning, 40, 4) >= tuning.every_least);
}

#[test]
fn the_horde_start_has_every_kind() {
    let tuning = Tuning {
        start: "horde".into(),
        ..Tuning::default()
    };
    let world = World::new(1, tuning);
    for kind in Kind::ALL {
        assert!(
            world.zombies.iter().any(|zombie| zombie.kind == kind),
            "{kind:?}"
        );
    }
}

#[test]
fn every_kind_comes_in_through_every_gate() {
    let world = quiet();
    let gates: Vec<Cell> = world.map.spawns_of("gate").collect();
    assert!(!gates.is_empty());
    for kind in Kind::ALL {
        for gate in &gates {
            // A zombie comes in nudged up to two pixels either way.
            for nudge in -2..=2 {
                let mut world = quiet();
                let id = world.ids.next_id();
                let health = 1_000_000;
                world
                    .zombies
                    .push(Zombie::of(kind, &world.map, *gate, id, health, nudge));
                let start = world.zombies[0].body.center();
                run(&mut world, 360, inputs(1, Input::NONE));
                let moved = world.zombies[0].body.center().distance(start);
                assert!(
                    moved > 32.0,
                    "{kind:?} at {gate:?} nudged {nudge} moved {moved}"
                );
            }
        }
    }
}

#[test]
fn a_zombie_thrown_out_through_a_gate_stays_on_the_map() {
    let world = quiet();
    let bounds = world.bounds();
    let gates: Vec<Cell> = world.map.spawns_of("gate").collect();
    for gate in gates {
        let mut world = quiet();
        let id = world.ids.next_id();
        let mut zombie = Zombie::of(Kind::Brute, &world.map, gate, id, 1_000_000, 0);
        let out = (zombie.body.center() - bounds.center()).normalized();
        zombie.knock = out * 400.0;
        world.zombies.push(zombie);
        run(&mut world, 60, inputs(1, Input::NONE));
        let body = &world.zombies[0].body;
        let inside = bounds.contains_rect(Rect::new(
            body.x as f32,
            body.y as f32,
            body.w as f32,
            body.h as f32,
        ));
        assert!(inside, "at {gate:?} the zombie is at {:?}", body.center());
    }
}
