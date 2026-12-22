//! The bloater, the bone archer and the wraith: a bloater down leaves gas
//! that hurts who stands in it, an archer stands off, draws and looses
//! straight at where its wizard stood, and a wraith drifts through what is
//! solid and, faded, is neither hit nor bites.

use wizards::controls;
use engine::prelude::*;
use wizards::undead::{self, ARROW_REACH};
use wizards::{Event, Kind, Phase, SEATS, Tuning, World, Zombie, waves};

fn inputs(seats: usize, input: Input) -> [Input; SEATS] {
    let input = if input == Input::NONE { wizards::controls::IDLE } else { input };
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

/// Seat 0 alone on the farm, whose first wave waits, with no guard after a
/// hurt, so each hurt counts.
fn quiet() -> World {
    let mut tuning = Tuning::default().chapter_one();
    tuning.waves.first = 100_000;
    tuning.wizard.guard = 0;
    tuning.wizard.hearts = 50;
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));
    world.seats[0].wizard.hearts = 50;
    world
}

/// A zombie of `kind` with its middle `offset` from seat 0's wizard; its
/// place in the list.
fn put(world: &mut World, kind: Kind, offset: Vec2) -> usize {
    let center = world.seats[0].wizard.center() + offset;
    let cell = world.map.cell_at(center).expect("on the map");
    let id = world.ids.next_id();
    let health = waves::health_of(&world.tuning, 12, kind);
    let mut zombie = Zombie::of(kind, &world.map, cell, id, health, 0);
    zombie.body.x = (center.x - zombie.body.w as f32 / 2.0).round() as i32;
    zombie.body.y = (center.y - zombie.body.h as f32 / 2.0).round() as i32;
    world.zombies.push(zombie);
    world.zombies.len() - 1
}

fn hurts(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|event| matches!(event, Event::Hurt { on: 0, .. }))
        .count()
}

#[test]
fn a_bloater_down_bursts_in_gas_that_hurts_who_stands_in_it() {
    let mut world = quiet();
    let gas = world.tuning.zombie.gas.clone();
    let index = put(&mut world, Kind::Bloater, vec2(6.0, 0.0));
    world.zombies[index].health = 1;
    world.zombies[index].burn = 31;
    let events = run(&mut world, 31, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Popped), "{events:?}");
    assert_eq!(world.gases.len(), 1);
    // Standing in it, a hurt every so many steps for as long as it lasts.
    let events = run(&mut world, gas.life + 5, inputs(1, Input::NONE));
    let every = gas.every.max(1);
    let most = gas.life.div_ceil(every) as usize;
    let hurt = hurts(&events);
    assert!(hurt + 1 >= most && hurt <= most, "{hurt} of {most}");
    assert!(world.gases.is_empty(), "it goes");
    // Out of it, none: another pops far off.
    let index = put(&mut world, Kind::Bloater, vec2(60.0, 0.0));
    world.zombies[index].health = 1;
    world.zombies[index].burn = 31;
    let events = run(&mut world, 40, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Popped));
    assert_eq!(hurts(&events), 0);
}

#[test]
fn an_archer_stands_draws_and_looses_at_where_its_wizard_stood() {
    let mut world = quiet();
    let bow = world.tuning.zombie.bow.clone();
    let index = put(&mut world, Kind::Archer, vec2(-80.0, 0.0));
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Drew { on: 0 }), "{events:?}");
    let at = world.zombies[index].body.center();
    let events = run(&mut world, bow.draw, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Loosed), "{events:?}");
    assert_eq!(world.zombies[index].body.center(), at, "it stands to shoot");
    // Stood still, the arrow strikes.
    let flight = (80.0 / bow.speed / DT).ceil() as u32 + 4;
    let events = run(&mut world, flight, inputs(1, Input::NONE));
    assert_eq!(hurts(&events), 1, "{events:?}");
    assert!(world.arrows.is_empty());
    // Stepping aside after the loose, it misses.
    let mut world = quiet();
    put(&mut world, Kind::Archer, vec2(-80.0, 0.0));
    run(&mut world, bow.draw + 1, inputs(1, Input::NONE));
    assert_eq!(world.arrows.len(), 1);
    let up = Input {
        up: true,
        ..Input::NONE
    };
    let events = run(&mut world, flight, inputs(1, up));
    assert_eq!(hurts(&events), 0, "{events:?}");
}

#[test]
fn an_arrow_falls_at_a_wall_and_an_archer_draws_on_none_it_cannot_see() {
    let mut world = quiet();
    let bow = world.tuning.zombie.bow.clone();
    let index = put(&mut world, Kind::Archer, vec2(-60.0, 0.0));
    // Through a wall it never draws: a wall cell on its line.
    let middle = world.seats[0].wizard.center() + vec2(-30.0, 0.0);
    let cell = world.map.cell_at(middle).expect("on the map");
    world.map.set(cell, "wall");
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(!events.contains(&Event::Drew { on: 0 }), "{events:?}");
    assert_eq!(world.zombies[index].draw, 0);
    // (It walks round to where it can see, as any other walks.)
    world.zombies.clear();
    // An arrow loosed at it falls there.
    let from = world.seats[0].wizard.center() + vec2(-50.0, 0.0);
    let id = world.ids.next_id();
    world.arrows.push(undead::Arrow {
        id,
        pos: from,
        vel: vec2(bow.speed, 0.0),
        age: 0,
        up: 0,
    });
    let events = run(&mut world, 30, inputs(1, Input::NONE));
    assert_eq!(hurts(&events), 0);
    assert!(world.arrows.is_empty());
    let _ = ARROW_REACH;
}

#[test]
fn a_wraith_drifts_through_a_wall_and_faded_is_neither_hurt_nor_bites() {
    let mut world = quiet();
    let fade = world.tuning.zombie.fade.clone();
    // A wall of three cells straight between them.
    let center = world.seats[0].wizard.center();
    for dy in [-8.0, 0.0, 8.0] {
        let cell = world.map.cell_at(center + vec2(-24.0, dy)).expect("on");
        world.map.set(cell, "wall");
    }
    let index = put(&mut world, Kind::Wraith, vec2(-48.0, 0.0));
    let start = world.zombies[index].body.center();
    run(&mut world, 60, inputs(1, Input::NONE));
    let now = world.zombies[index].body.center();
    assert!(now.x > start.x + 15.0, "it came through: {start:?} to {now:?}");
    // Faded or shown by its turn: faded, a hurt does nothing.
    let id = world.zombies[index].id;
    let tick_faded = (0..fade.shown + fade.hidden)
        .map(|step| world.tick + step)
        .find(|&tick| undead::faded(&world.zombies[index], tick, &fade))
        .expect("a faded step in its turn");
    let wait = tick_faded - world.tick;
    run(&mut world, wait, inputs(1, Input::NONE));
    let index = (world.zombies.iter())
        .position(|zombie| zombie.id == id)
        .expect("still here");
    assert!(undead::faded(&world.zombies[index], world.tick, &fade));
    let health = world.zombies[index].health;
    wizards::zombies::hurt(&mut world, index, 5, 0);
    assert_eq!(world.zombies[index].health, health, "faded, not hurt");
    // At the wizard and faded, it bites nothing.
    let mut world = quiet();
    let index = put(&mut world, Kind::Wraith, vec2(3.0, 0.0));
    let faded_for = (0..fade.shown + fade.hidden)
        .filter(|step| undead::faded(&world.zombies[index], world.tick + step + 1, &fade))
        .count();
    let mut bites_faded = 0;
    for _ in 0..fade.shown + fade.hidden {
        let faded = undead::faded(&world.zombies[0], world.tick + 1, &fade);
        let events = run(&mut world, 1, inputs(1, Input::NONE));
        if faded {
            bites_faded += hurts(&events);
        }
    }
    assert!(faded_for > 0);
    assert_eq!(bites_faded, 0);
}

#[test]
fn the_three_come_in_from_their_waves() {
    let tuning = Tuning::default().chapter_one();
    for (kind, from) in [(Kind::Bloater, 4), (Kind::Archer, 10), (Kind::Wraith, 12)] {
        let own = tuning.zombie.of(kind).expect("its numbers");
        assert_eq!(own.from, from, "{kind:?}");
        assert_eq!(own.share_in(from - 1), 0.0);
        assert!(own.share_in(from) > 0.0);
    }
    // Every share of the last wave together leaves walkers in it.
    let wave = 15;
    // The ghoul comes only on a map with an edge to climb: none of these.
    let all: f32 = (wizards::Kind::ALL.iter())
        .filter(|kind| **kind != wizards::Kind::Ghoul)
        .filter_map(|kind| tuning.zombie.of(*kind))
        .map(|kind| kind.share_in(wave))
        .sum();
    assert!(all < 0.95, "{all}");
    // A tuning from before them brings none.
    let mut old = Tuning::default().chapter_one();
    old.zombie.bloater = Default::default();
    assert_eq!(old.zombie.bloater.share_in(20), 0.0);
}

#[test]
fn a_crowd_of_the_three_checks_and_restores() {
    let tuning = Tuning {
        start: "new_undead".into(),
        ..Tuning::default().chapter_one()
    };
    let mut world = World::new(2, tuning);
    let mut held = inputs(2, Input::NONE);
    controls::set(&mut held[0], controls::SLOT_1, true);
    held[0].pointer = Some((160, 40));
    held[1].left = true;
    for step in 0..600 {
        let mut again = world.clone();
        world.step_players(&held, &mut Vec::new());
        again.step_players(&held, &mut Vec::new());
        assert_eq!(world, again, "step {step}");
        if let Err(problem) = world.check_invariants() {
            panic!("step {step}: {problem}");
        }
        if world.waves.phase != Phase::Wave {
            break;
        }
    }
}
