//! The dash: a press of Shift sends a wizard `[wizard.dash] pixels` over its
//! steps, the way its keys walk or, standing, the way it aims; then it waits.
//! Walls and the map's edge stop it, nothing hurts the wizard for its `guard`
//! steps, and a wizard down or reading the codex does not dash.

use engine::prelude::*;
use wizards::{Event, SEATS, Tuning, World};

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

/// A world with seat 0 in, whose first wave waits for as long as a test needs.
fn quiet() -> World {
    let mut tuning = Tuning::default().chapter_one();
    tuning.waves.first = 100_000;
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));
    world
}

const SHIFT: Input = Input {
    shift: true,
    ..Input::NONE
};

fn dashes(events: &[Event]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, Event::Dashed { by: 0 }))
        .count()
}

fn at(world: &World) -> Vec2 {
    world.seats[0].wizard.center()
}

/// Seat 0 aims at a point `toward` from its wizard: the pointer is where the
/// mouse is on the canvas, so this finds the canvas point over it.
fn aiming(world: &World, toward: Vec2) -> Input {
    let camera = wizards::view::camera_of(world, 0);
    let on = at(world) + wizards::wizards::HAND + toward - camera;
    Input {
        pointer: Some((on.x.round() as i32, on.y.round() as i32)),
        ..Input::NONE
    }
}

#[test]
fn a_press_of_shift_dashes_the_way_the_keys_walk() {
    let mut world = quiet();
    let dash = world.tuning.wizard.dash.clone();
    let from = at(&world);
    let press = Input {
        shift: true,
        left: true,
        ..Input::NONE
    };
    let events = run(&mut world, 1, inputs(1, press));
    assert_eq!(dashes(&events), 1);
    run(&mut world, dash.steps - 1, inputs(1, Input::NONE));
    let went = at(&world) - from;
    assert!(
        (went.x + dash.pixels).abs() <= 1.0 && went.y.abs() < 0.5,
        "went {went:?}"
    );
    // Far quicker than a walk over the same steps.
    let walk = world.tuning.wizard.speed * dash.steps as f32 / 60.0;
    assert!(dash.pixels > walk * 2.0, "dash {} walk {walk}", dash.pixels);
}

#[test]
fn standing_it_dashes_the_way_it_aims() {
    let mut world = quiet();
    let dash = world.tuning.wizard.dash.clone();
    let aim = aiming(&world, vec2(0.0, 40.0));
    run(&mut world, 1, inputs(1, aim));
    let from = at(&world);
    let press = Input { shift: true, ..aim };
    run(&mut world, dash.steps, inputs(1, press));
    let went = at(&world) - from;
    assert!(
        went.y >= dash.pixels - 1.0 && went.x.abs() <= 1.0,
        "went {went:?}"
    );
}

#[test]
fn holding_shift_dashes_once_and_the_next_waits() {
    let mut world = quiet();
    let dash = world.tuning.wizard.dash.clone();
    let events = run(&mut world, dash.steps + dash.wait + 30, inputs(1, SHIFT));
    assert_eq!(dashes(&events), 1, "held, it dashed again");

    // A press while it waits is lost; one after, dashes.
    let mut world = quiet();
    let mut events = run(&mut world, 1, inputs(1, SHIFT));
    events.extend(run(&mut world, dash.steps + 2, inputs(1, Input::NONE)));
    events.extend(run(&mut world, 1, inputs(1, SHIFT)));
    assert_eq!(dashes(&events), 1, "it dashed in its wait");
    run(&mut world, dash.wait, inputs(1, Input::NONE));
    let events = run(&mut world, 1, inputs(1, SHIFT));
    assert_eq!(dashes(&events), 1, "after its wait it dashes");
}

#[test]
fn a_wall_stops_a_dash() {
    let mut world = quiet();
    let dash = world.tuning.wizard.dash.clone();
    let (cols, rows) = (world.map.width(), world.map.height());
    // A solid cell with open ground on its right, near which nothing else is.
    let wall = (2..rows - 2)
        .flat_map(|row| (2..cols - 3).map(move |col| Cell::new(col, row)))
        .find(|cell| {
            let open = |dc: u32, row: u32| !world.map.is_solid(Cell::new(cell.col + dc, row));
            world.map.is_solid(*cell)
                && (1..=2).all(|dc| (cell.row - 1..=cell.row + 1).all(|row| open(dc, row)))
        })
        .expect("a wall with open ground on its right");
    let face = world.map.cell_rect(wall).right();
    let middle = world.map.cell_rect(wall).center().y;
    let wizard = &mut world.seats[0].wizard;
    wizard.body.x = face as i32 + 4;
    wizard.body.y = middle as i32 - wizard.body.h / 2;
    let from = at(&world);
    let press = Input {
        shift: true,
        left: true,
        ..Input::NONE
    };
    run(&mut world, dash.steps, inputs(1, press));
    let went = from.x - at(&world).x;
    assert!(went < dash.pixels - 4.0, "it went {went} into {wall:?}");
    assert_eq!(
        world.seats[0].wizard.body.x, face as i32,
        "it stops at its face"
    );
}

#[test]
fn a_dash_guards_for_its_time_and_does_not_blink() {
    let mut world = quiet();
    let dash = world.tuning.wizard.dash.clone();
    assert!(dash.guard >= dash.steps, "the guard lasts the dash");
    // A walker on the wizard bites at once, but not one that is dashing.
    let center = world.seats[0].wizard.center();
    let cell = world.map.cell_at(center).expect("on the map");
    let id = world.ids.next_id();
    let mut walker = wizards::Zombie::at(&world.map, cell, id, 40, 0);
    walker.body.x = center.x as i32 - walker.body.w / 2;
    walker.body.y = center.y as i32 - walker.body.h / 2;
    world.zombies.push(walker);
    let hearts = world.seats[0].wizard.hearts;
    run(&mut world, 1, inputs(1, SHIFT));
    assert!(world.seats[0].wizard.guarded());
    assert_eq!(world.seats[0].wizard.guard, 0, "no blink: the dash's own guard");
    assert_eq!(world.seats[0].wizard.hearts, hearts, "bitten as it dashed");
    run(&mut world, dash.guard, inputs(1, Input::NONE));
    assert!(!world.seats[0].wizard.guarded(), "the guard is over");
}

#[test]
fn no_dash_while_down_or_reading() {
    let mut world = quiet();
    world.seats[0].wizard.down = true;
    world.seats[0].wizard.hearts = 0;
    let from = at(&world);
    let events = run(&mut world, 1, inputs(1, SHIFT));
    assert_eq!(dashes(&events), 0);
    assert_eq!(at(&world), from);

    let mut world = quiet();
    let start = Input {
        start: true,
        ..Input::NONE
    };
    run(&mut world, 1, inputs(1, start));
    assert!(world.seats[0].codex.open);
    run(&mut world, 1, inputs(1, Input::NONE));
    let from = at(&world);
    let events = run(&mut world, 1, inputs(1, SHIFT));
    assert_eq!(dashes(&events), 0);
    assert_eq!(at(&world), from);
}

#[test]
fn the_hud_shows_the_dash_coming_back_and_names_it_between_waves() {
    let mut world = quiet();
    let drawn = |world: &World, tag: &str| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        list.tagged(tag).count()
    };
    assert_eq!(drawn(&world, "dash"), 0, "ready, no line");
    assert!(drawn(&world, "dash_word") > 0, "named before the wave");
    let dash = world.tuning.wizard.dash.clone();
    run(&mut world, 1, inputs(1, SHIFT));
    assert!(drawn(&world, "dash_ghost") > 0, "ghosts behind it");
    run(&mut world, dash.steps + 5, inputs(1, Input::NONE));
    assert!(drawn(&world, "dash") > 0, "a line while it comes back");
    run(&mut world, dash.wait, inputs(1, Input::NONE));
    assert_eq!(drawn(&world, "dash"), 0, "ready again");
}

#[test]
fn the_game_reads_shift_and_the_touch_screen_has_its_button() {
    const { assert!(<World as Game>::KEYS) };
    const { assert!(<World as Game>::TOUCH_SHIFT) };
    assert_eq!(World::sound_seat(&Event::Dashed { by: 2 }, 2), Some("dash"));
    assert_eq!(World::sound_seat(&Event::Dashed { by: 2 }, 0), None);
}
