//! The game: its assets load, wizards walk and are stopped, each spell hurts,
//! waves grow, are held and fall, a wizard who is down is stood up, and seats
//! come and go.

use std::path::Path;

use engine::assets::check_folder;
use engine::prelude::*;
use wizards::{Event, Phase, SEATS, Spell, Tuning, World, Zombie, waves, zombies};

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

/// The inputs of a step: `seats` of them played with `input`, the rest away.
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

/// The game's tuning, from the start `name`.
fn starting(name: &str) -> Tuning {
    Tuning {
        start: name.into(),
        ..Tuning::default()
    }
}

/// A world whose first wave waits for as long as a test needs.
fn quiet() -> World {
    let mut tuning = Tuning::default();
    tuning.waves.first = 100_000;
    World::new(1, tuning)
}

/// Where on the canvas a point of the map is drawn for seat 0.
fn on_screen(world: &World, at: Vec2) -> (i32, i32) {
    let camera = wizards::view::camera_of(world, 0);
    let at = at - camera;
    (at.x as i32, at.y as i32)
}

/// A zombie with its middle `offset` from seat 0's wizard.
fn zombie_near(world: &mut World, offset: Vec2) -> usize {
    let center = world.seats[0].wizard.center() + offset;
    let cell = world.map.cell_at(center).expect("on the map");
    let id = world.ids.next_id();
    let hearts = world.tuning.zombie.hearts;
    world
        .zombies
        .push(Zombie::at(&world.map, cell, id, hearts, 0));
    world.zombies.len() - 1
}

#[test]
fn the_first_frame_shows_the_farm_and_the_host_s_wizard() {
    let world = World::new(1, Tuning::default());
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("farm").next().is_some());
    assert_eq!(list.tagged("wizard").count(), 1);
    assert!(list.tagged("torch").count() >= 4);
    assert_eq!(world.waves.phase, Phase::Lead);
}

#[test]
fn a_wizard_walks_and_the_farm_s_wall_stops_it() {
    let mut world = quiet();
    let start = world.seats[0].wizard.feet();
    let right = Input {
        right: true,
        ..Input::NONE
    };
    run(&mut world, 60, inputs(1, right));
    let walked = world.seats[0].wizard.feet().x - start.x;
    assert!(
        (58.0..=61.0).contains(&walked),
        "walked {walked} in a second"
    );

    // Up for ten seconds ends against the wall round the farm, or a fence.
    let up = Input {
        up: true,
        ..Input::NONE
    };
    run(&mut world, 600, inputs(1, up));
    let feet = world.seats[0].wizard.feet();
    assert!(
        feet.y > 8.0,
        "the wizard walked through the wall to {feet:?}"
    );
}

#[test]
fn a_diagonal_moves_both_axes_a_pixel_at_a_time_together() {
    let mut world = quiet();
    let way = Input {
        right: true,
        down: true,
        ..Input::NONE
    };
    let mut events = Vec::new();
    let mut last = world.seats[0].wizard.feet();
    for _ in 0..40 {
        world.step_players(&inputs(1, way), &mut events);
        let feet = world.seats[0].wizard.feet();
        let moved = feet - last;
        assert_eq!(moved.x, moved.y, "a step moved {moved:?}");
        last = feet;
    }
}

#[test]
fn each_spell_hurts_a_zombie_in_its_way() {
    for (spell, offset) in [
        (Spell::Firebolt, vec2(40.0, 0.0)),
        (Spell::Frost, vec2(40.0, 8.0)),
        (Spell::Nova, vec2(12.0, 0.0)),
    ] {
        let mut world = quiet();
        let index = zombie_near(&mut world, offset);
        let target = world.zombies[index].body.center() + wizards::wizards::HAND;
        let pointer = Some(on_screen(&world, target));
        let cast = Input {
            pointer,
            mouse_left: spell == Spell::Firebolt,
            mouse_right: spell == Spell::Frost,
            a: spell == Spell::Nova,
            ..Input::NONE
        };
        let events = run(&mut world, 1, inputs(1, cast));
        assert!(events.contains(&Event::Cast { by: 0, spell }), "{spell:?}");
        let rest = Input {
            pointer,
            ..Input::NONE
        };
        run(&mut world, 40, inputs(1, rest));
        let hearts = world.tuning.zombie.hearts;
        let zombie = world.zombies.iter().find(|zombie| zombie.id == 0);
        let left = zombie.map_or(0, |zombie| zombie.hearts);
        assert!(
            left < hearts,
            "{spell:?} left the zombie {left} of {hearts}"
        );
    }
}

/// The kinds of the tagged commands of `world`'s frame for seat 0.
fn drawn(world: &World) -> Vec<&'static str> {
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    let mut kinds: Vec<&'static str> = (list.commands().iter())
        .filter_map(|command| command.tag.map(|tag| tag.kind))
        .collect();
    kinds.sort_unstable();
    kinds.dedup();
    kinds
}

#[test]
fn each_spell_shows_its_light_its_glow_and_its_sparks() {
    for (spell, mid_flight, after) in [
        (
            Spell::Firebolt,
            vec!["bolt", "bolt_light", "cast", "cast_light"],
            vec!["flash", "blast_light"],
        ),
        (
            Spell::Frost,
            vec!["orb", "orb_light", "orb_mark", "shard"],
            vec!["ice_ring", "frosted"],
        ),
        (
            Spell::Nova,
            vec!["nova_ring", "rune", "shockwave", "blast_light"],
            vec!["particle"],
        ),
    ] {
        let mut world = quiet();
        let index = zombie_near(&mut world, vec2(40.0, 4.0));
        let target = world.zombies[index].body.center() + wizards::wizards::HAND;
        let pointer = Some(on_screen(&world, target));
        let cast = Input {
            pointer,
            mouse_left: spell == Spell::Firebolt,
            mouse_right: spell == Spell::Frost,
            a: spell == Spell::Nova,
            ..Input::NONE
        };
        run(&mut world, 1, inputs(1, cast));
        run(
            &mut world,
            2,
            inputs(
                1,
                Input {
                    pointer,
                    ..Input::NONE
                },
            ),
        );
        let kinds = drawn(&world);
        for kind in &mid_flight {
            assert!(
                kinds.contains(kind),
                "{spell:?} in flight draws no {kind}: {kinds:?}"
            );
        }
        // Until it strikes or lands, then a little after.
        let mut seen = Vec::new();
        for _ in 0..40 {
            run(
                &mut world,
                1,
                inputs(
                    1,
                    Input {
                        pointer,
                        ..Input::NONE
                    },
                ),
            );
            seen.extend(drawn(&world));
        }
        for kind in &after {
            assert!(
                seen.contains(kind),
                "{spell:?} never drew a {kind} after: {seen:?}"
            );
        }
        // A frame draws the same each time it is drawn, as a rollback needs.
        let (mut first, mut again) = (DrawList::new(), DrawList::new());
        world.draw_seat(0, &mut first);
        world.draw_seat(0, &mut again);
        assert_eq!(first.commands(), again.commands());
    }
}

#[test]
fn a_frost_orb_slows_and_a_nova_throws_back() {
    let mut world = quiet();
    let index = zombie_near(&mut world, vec2(10.0, 0.0));
    let before = world.zombies[index].body.center();
    let nova = Input {
        a: true,
        ..Input::NONE
    };
    run(&mut world, 1, inputs(1, nova));
    run(&mut world, 10, inputs(1, Input::NONE));
    let after = world.zombies[index].body.center();
    assert!(
        after.x > before.x + 6.0,
        "thrown from {before:?} only to {after:?}"
    );

    let mut world = quiet();
    let index = zombie_near(&mut world, vec2(50.0, 0.0));
    let target = world.zombies[index].body.center() + wizards::wizards::HAND;
    let frost = Input {
        pointer: Some(on_screen(&world, target)),
        mouse_right: true,
        ..Input::NONE
    };
    run(&mut world, 1, inputs(1, frost));
    let steps = world.tuning.spells.frost.flight + 2;
    run(&mut world, steps, inputs(1, Input::NONE));
    assert!(world.zombies[index].slow > 0);
}

#[test]
fn a_wave_grows_with_its_number_and_the_wizards_in_play() {
    let tuning = Tuning::default().waves;
    assert_eq!(waves::size_of(&tuning, 1, 1), tuning.base);
    assert!(waves::size_of(&tuning, 2, 1) > waves::size_of(&tuning, 1, 1));
    assert!(waves::size_of(&tuning, 1, 4) > waves::size_of(&tuning, 1, 2));
    let four = waves::size_of(&tuning, 1, 4) as f32;
    let expected = tuning.base as f32 * (1.0 + 3.0 * tuning.per_wizard);
    assert_eq!(four, expected.round());
}

#[test]
fn zombies_come_in_at_the_gates_and_walk_to_the_wizard() {
    let tuning = starting("wave");
    let mut world = World::new(1, tuning);
    let events = run(&mut world, 2, inputs(1, Input::NONE));
    assert!(matches!(events[0], Event::WaveStarted { wave: 1, .. }));
    assert_eq!(world.zombies.len(), 1);
    let wizard = world.seats[0].wizard.center();
    let first = world.zombies[0].body.center().distance(wizard);
    run(&mut world, 600, inputs(1, Input::NONE));
    let near = (world.zombies.iter())
        .map(|zombie| zombie.body.center().distance(wizard))
        .fold(f32::INFINITY, f32::min);
    assert!(
        near < first - 100.0,
        "the nearest is {near} away, the first came in {first} away"
    );
}

/// Downs every zombie on the map, as if a spell had.
fn down_them_all(world: &mut World) {
    for index in 0..world.zombies.len() {
        zombies::hurt(world, index, 100, 0);
    }
}

#[test]
fn a_wave_held_gives_a_breather_and_the_hearts_back_and_the_next_is_bigger() {
    let mut tuning = starting("wave");
    tuning.waves.every = 1;
    let mut world = World::new(1, tuning);
    world.seats[0].wizard.hearts = 2;
    let size = world.tuning.waves.base;
    run(&mut world, size + 1, inputs(1, Input::NONE));
    assert_eq!(world.waves.to_come, 0);
    down_them_all(&mut world);
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(events.contains(&Event::WaveHeld { wave: 1 }), "{events:?}");
    assert_eq!(world.waves.phase, Phase::Breather);
    assert_eq!(world.seats[0].wizard.hearts, world.tuning.wizard.hearts);

    let steps = world.tuning.waves.breather;
    let events = run(&mut world, steps, inputs(1, Input::NONE));
    let started = events.iter().find_map(|event| match *event {
        Event::WaveStarted { wave, zombies, .. } => Some((wave, zombies)),
        _ => None,
    });
    assert_eq!(
        started,
        Some((2, waves::size_of(&world.tuning.waves, 2, 1)))
    );
}

#[test]
fn every_wizard_down_is_a_fall_and_the_farm_starts_over() {
    let tuning = starting("wave");
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));
    world.seats[0].wizard.hearts = 1;
    zombie_near(&mut world, vec2(0.0, 0.0));
    let events = run(&mut world, 2, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Downed { on: 0 }), "{events:?}");
    assert!(events.contains(&Event::Fallen { wave: 1 }), "{events:?}");
    assert_eq!(world.waves.phase, Phase::Fallen);

    let steps = world.tuning.waves.fallen;
    run(&mut world, steps, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Lead);
    assert_eq!(world.waves.wave, 0);
    assert!(world.zombies.is_empty());
    let wizard = &world.seats[0].wizard;
    assert!(!wizard.down);
    assert_eq!(wizard.hearts, world.tuning.wizard.hearts);
}

#[test]
fn a_teammate_beside_a_wizard_who_is_down_stands_them_up() {
    let mut world = quiet();
    run(&mut world, 1, inputs(2, Input::NONE));
    assert!(world.seats[1].in_play());
    // Seat 1 is down where seat 0 stands.
    let at = world.seats[0].wizard.body;
    let fallen = &mut world.seats[1].wizard;
    fallen.body = at;
    fallen.hearts = 0;
    fallen.down = true;
    let steps = world.tuning.wizard.revive_steps;
    let events = run(&mut world, steps - 1, inputs(2, Input::NONE));
    assert!(!events.contains(&Event::Revived { on: 1 }));
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(events.contains(&Event::Revived { on: 1 }), "{events:?}");
    assert!(world.seats[1].wizard.hearts > 0);
    assert_eq!(world.waves.revives, 1);
}

#[test]
fn a_new_seat_watches_a_wave_out_and_one_who_left_comes_straight_back() {
    let mut tuning = starting("wave");
    tuning.waves.every = 1;
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));

    // Seat 1 comes in during wave 1: it watches.
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(events.contains(&Event::Watching { seat: 1 }), "{events:?}");
    assert!(!world.seats[1].in_play());

    // The wave held, it comes in.
    let steps = world.tuning.waves.base;
    run(&mut world, steps, inputs(2, Input::NONE));
    down_them_all(&mut world);
    let events = run(&mut world, 2, inputs(2, Input::NONE));
    assert!(events.contains(&Event::Joined { seat: 1 }), "{events:?}");
    assert!(world.seats[1].in_play());

    // It leaves, and its wizard is gone.
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Left { seat: 1 }));
    assert!(!world.seats[1].in_play());

    // During wave 2 it comes back, and plays at once.
    let steps = world.tuning.waves.breather;
    run(&mut world, steps, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Wave);
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(events.contains(&Event::Joined { seat: 1 }), "{events:?}");
    assert!(world.seats[1].in_play());
}

#[test]
fn every_start_builds_and_holds_its_invariants() {
    for start in wizards::scenarios::STARTS {
        let mut world = World::new(3, starting(start));
        world.check_invariants().unwrap();
        run(&mut world, 120, inputs(1, Input::NONE));
    }
}

/// The frame lights the farm under the engine's most, as Logger does: however
/// many lights overlap, a pixel gets no more than `light_max` over the dusk and
/// part of `light_room` past it.
#[test]
fn the_light_layer_holds_overlapping_lights_at_the_most() {
    let world = quiet();
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    let layers: Vec<(Color, Option<Color>, Option<Color>)> = (list.commands().iter())
        .filter_map(|command| match command.op {
            engine::Op::Lights { ambient, max, room } => Some((ambient, max, room)),
            _ => None,
        })
        .collect();
    assert_eq!(
        layers,
        vec![(
            world.tuning.ambient,
            Some(world.tuning.light_max),
            Some(world.tuning.light_room)
        )],
        "one light layer, with the most and room past it"
    );
}
