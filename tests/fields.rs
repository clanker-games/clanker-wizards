//! The farm's fields burn (playtest, 2026-12-16): fire that lands on wheat
//! lights it, the fire catches the wheat round it, sets the undead in it
//! burning and leaves stubble that never burns again; the wizards walk
//! through it unhurt.

use wizards::controls;
use engine::prelude::*;
use wizards::fields::{FIELD, STUBBLE};
use wizards::{Event, Kind, Patch, SEATS, Slot, Spell, Tuning, World, Zombie};

fn inputs(input: Input) -> [Input; SEATS] {
    std::array::from_fn(|seat| if seat == 0 { input } else { Input::AWAY })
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

/// Seat 0 alone on the farm, with the first wave far off and hearts to spare.
fn farm() -> World {
    let mut tuning = Tuning::default().chapter_one();
    tuning.waves.first = 100_000;
    tuning.picks.kit.clear();
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(Input::NONE));
    world
}

/// A cell of wheat with wheat on all four sides.
fn deep_in_a_field(world: &World) -> Cell {
    let map = &world.map;
    for row in 1..map.height() - 1 {
        for col in 1..map.width() - 1 {
            let all = [(0, 0), (1, 0), (0, 1), (2, 1), (1, 2)].iter().all(|(dx, dy)| {
                map.kind(Cell {
                    col: col + dx - 1,
                    row: row + dy - 1,
                }) == Some(FIELD)
            });
            if all {
                return Cell { col, row };
            }
        }
    }
    panic!("the farm has a field");
}

fn burning(world: &World, cell: Cell) -> bool {
    world.fires.iter().any(|fire| fire.cell() == cell)
}

#[test]
fn burning_ground_lights_the_wheat_under_it() {
    let mut world = farm();
    let cell = deep_in_a_field(&world);
    let at = world.map.cell_rect(cell).center();
    world.patches.push(Patch {
        id: 900,
        pos: at,
        life: 30,
        every: 10,
        burn: 30,
        ..Patch::new(Spell::Pot, 0, 6.0)
    });
    run(&mut world, 2, inputs(Input::NONE));
    assert!(burning(&world, cell));
    // Frost on the wheat lights nothing.
    let mut world = farm();
    world.patches.push(Patch {
        id: 900,
        pos: at,
        life: 30,
        every: 10,
        slow_steps: 30,
        slow: 0.5,
        ..Patch::new(Spell::Frost, 0, 6.0)
    });
    run(&mut world, 2, inputs(Input::NONE));
    assert!(world.fires.is_empty());
}

#[test]
fn a_firebolt_lights_the_wheat_where_it_ends() {
    let mut world = farm();
    let cell = deep_in_a_field(&world);
    world.seats[0].slots[0] = Slot::of(Spell::Firebolt);
    let at = world.map.cell_rect(cell).center();
    // The wizard stands in the wheat; a zombie in the next cell is struck.
    let feet = vec2(at.x - 16.0, at.y + 4.0);
    let wizard = &mut world.seats[0].wizard;
    wizard.body.x = (feet.x - wizard.body.w as f32 / 2.0) as i32;
    wizard.body.y = (feet.y - wizard.body.h as f32) as i32;
    let id = world.ids.next_id();
    let mut zombie = Zombie::of(Kind::Walker, &world.map, cell, id, 10_000, 0);
    zombie.stun = 100_000;
    world.zombies.push(zombie);
    let target = world.zombies[0].body.center();
    let camera = wizards::view::camera_of(&world, 0);
    let pointer = target + wizards::wizards::HAND - camera;
    let held = Input {
        actions: controls::on(controls::SLOT_1, true),
        pointer: Some((pointer.x as i32, pointer.y as i32)),
        ..Input::NONE
    };
    run(&mut world, 20, inputs(held));
    assert!(!world.fires.is_empty(), "a fire in the wheat");
}

#[test]
fn a_field_fire_spreads_burns_the_dead_in_it_and_leaves_stubble() {
    let mut world = farm();
    let cell = deep_in_a_field(&world);
    let at = world.map.cell_rect(cell).center();
    wizards::fields::ignite(&mut world, at, 1.0, 0);
    assert_eq!(world.fires.len(), 1);
    // A walker standing in it burns.
    let id = world.ids.next_id();
    let mut zombie = Zombie::of(Kind::Walker, &world.map, cell, id, 10_000, 0);
    zombie.stun = 100_000;
    world.zombies.push(zombie);
    run(&mut world, 2, inputs(Input::NONE));
    assert!(world.zombies[0].burn > 0);
    // It catches the wheat round it.
    let fields = world.tuning.fields.clone();
    let mut most = 0;
    for _ in 0..fields.life {
        run(&mut world, 1, inputs(Input::NONE));
        most = most.max(world.fires.len());
    }
    assert!(most > 1, "it spread: {most}");
    // Burned out: stubble, which nothing lights again.
    assert_eq!(world.map.kind(cell), Some(STUBBLE));
    assert!(!burning(&world, cell));
    wizards::fields::ignite(&mut world, at, 1.0, 0);
    assert!(!burning(&world, cell));
}

#[test]
fn the_wizards_walk_through_burning_wheat_unhurt() {
    let mut world = farm();
    let cell = deep_in_a_field(&world);
    let at = world.map.cell_rect(cell).center();
    wizards::fields::ignite(&mut world, at, 20.0, 0);
    let wizard = &mut world.seats[0].wizard;
    wizard.body.x = (at.x - wizard.body.w as f32 / 2.0) as i32;
    wizard.body.y = (at.y - wizard.body.h as f32 / 2.0) as i32;
    let hearts = world.seats[0].wizard.hearts;
    let events = run(&mut world, 120, inputs(Input::NONE));
    assert!(!events.iter().any(|event| matches!(event, Event::Hurt { .. })));
    assert_eq!(world.seats[0].wizard.hearts, hearts);
}

#[test]
fn a_field_fire_is_drawn_and_lit_and_a_fall_brings_the_wheat_back() {
    let mut world = farm();
    let cell = deep_in_a_field(&world);
    let at = world.map.cell_rect(cell).center();
    wizards::fields::ignite(&mut world, at, 12.0, 0);
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    assert!(list.tagged("field_flame").count() > 0);
    // A field burned to stubble is wheat again when the run starts over.
    world.map.set(cell, STUBBLE);
    world.waves.phase = wizards::Phase::Wave;
    world.waves.to_come = 5;
    // Alone, with the chapter's own stand-up spent: down is a fall.
    world.waves.lone_stood = world.tuning.wizard.lone_stands;
    world.seats[0].wizard.hearts = 0;
    world.seats[0].wizard.down = true;
    let fallen = world.tuning.waves.fallen;
    run(&mut world, fallen + 1, inputs(Input::NONE));
    assert_eq!(world.map.kind(cell), Some(FIELD));
    assert!(world.fires.is_empty());
}
