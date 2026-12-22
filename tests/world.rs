//! The game: its assets load, wizards walk and are stopped, each spell hurts,
//! a button casts the spell in its slot, waves grow, are held and fall, a
//! wizard who is down is stood up, and seats come and go.

use wizards::controls;
use std::path::Path;

use engine::assets::check_folder;
use engine::prelude::*;
use wizards::{Event, Phase, SEATS, SLOTS, Slot, Spell, Tuning, World, Zombie, waves, zombies};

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

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

/// The inputs of a step: `seats` of them played with `input`, the rest away.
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

/// The game's tuning, from the start `name`.
fn starting(name: &str) -> Tuning {
    Tuning {
        start: name.into(),
        ..as_before()
    }
}

/// A world whose first wave waits for as long as a test needs.
fn quiet() -> World {
    let mut tuning = as_before();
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
    let health = world.tuning.zombie.health;
    world
        .zombies
        .push(Zombie::at(&world.map, cell, id, health, 0));
    world.zombies.len() - 1
}

#[test]
fn the_first_frame_shows_the_farm_and_the_host_s_wizard() {
    let world = World::new(1, as_before());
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
fn a_wizard_walks_into_a_gate_and_stops_at_the_map_s_edge() {
    let farm = quiet();
    let (width, height) = (farm.map.width(), farm.map.height());
    let bounds = farm.bounds();
    let gates: Vec<Cell> = farm.map.spawns_of("gate").collect();
    for edge in ["up", "down", "left", "right"] {
        let cell = gates
            .iter()
            .copied()
            .find(|cell| match edge {
                "up" => cell.row == 0,
                "down" => cell.row == height - 1,
                "left" => cell.col == 0,
                _ => cell.col == width - 1,
            })
            .unwrap_or_else(|| panic!("no gate on the {edge} edge"));
        let mut world = quiet();
        let rect = world.map.cell_rect(cell);
        let body = &mut world.seats[0].wizard.body;
        (body.x, body.y) = (rect.x as i32, rect.y as i32);
        let out = Input {
            up: edge == "up",
            down: edge == "down",
            left: edge == "left",
            right: edge == "right",
            ..Input::NONE
        };
        // `run` fails at once on a wizard off the map.
        run(&mut world, 60, inputs(1, out));
        let body = world.seats[0].wizard.body.rect();
        let flush = match edge {
            "up" => body.y == bounds.y,
            "down" => body.bottom() == bounds.bottom(),
            "left" => body.x == bounds.x,
            _ => body.right() == bounds.right(),
        };
        assert!(
            flush,
            "the wizard stopped short of the {edge} edge at {body:?}"
        );
    }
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
            actions: controls::on(controls::SLOT_1, spell == Spell::Firebolt) | controls::on(controls::SLOT_2, spell == Spell::Frost),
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
        let health = world.tuning.zombie.health;
        let zombie = world.zombies.iter().find(|zombie| zombie.id == 0);
        let left = zombie.map_or(0, |zombie| zombie.health);
        assert!(
            left < health,
            "{spell:?} left the zombie {left} of {health}"
        );
    }
}

/// A seat's slots, from the spell on each button.
/// The three slots of act one holding `spells`; the fourth, not open, as a
/// new seat's.
fn slots(spells: [Spell; 3]) -> [Slot; SLOTS] {
    let mut slots = Slot::START;
    for (slot, spell) in slots.iter_mut().zip(spells) {
        *slot = Slot::of(spell);
    }
    slots
}

/// The spells of the three slots of act one.
fn three(slots: [Slot; SLOTS]) -> [Spell; 3] {
    [slots[0].spell, slots[1].spell, slots[2].spell]
}

/// The spells seat 0 cast, in the order of `events`.
fn casts(events: &[Event]) -> Vec<Spell> {
    (events.iter())
        .filter_map(|event| match *event {
            Event::Cast { by: 0, spell } => Some(spell),
            _ => None,
        })
        .collect()
}

#[test]
fn a_wizard_starts_with_one_spell_of_each_shape() {
    let world = quiet();
    let spells = three(world.seats[0].slots);
    assert_eq!(spells, [Spell::Firebolt, Spell::Frost, Spell::Nova]);
    assert_eq!(world.seats[0].open(), 3, "the fourth opens in the second act");
    let mut shapes = spells.map(|spell| format!("{:?}", spell.shape()));
    shapes.sort();
    assert_eq!(shapes, ["Blast", "Fired", "Lobbed"]);
}

#[test]
fn a_button_casts_the_spell_in_its_slot() {
    let mut world = quiet();
    world.seats[0].slots = slots([Spell::Nova, Spell::Firebolt, Spell::Frost]);
    let pointer = Some((260, 90));
    let left = Input {
        pointer,
        actions: controls::on(controls::SLOT_1, true),
        ..Input::NONE
    };
    let events = run(&mut world, 1, inputs(1, left));
    assert_eq!(casts(&events), [Spell::Nova]);
    assert!(world.bolts.is_empty() && world.orbs.is_empty());
    // The wait is the spell's own, on the slot that cast it.
    let waits = world.seats[0].wizard.waits;
    assert_eq!(waits, [world.tuning.spells.nova.wait, 0, 0, 0]);

    let right = Input {
        pointer,
        actions: controls::on(controls::SLOT_2, true),
        ..Input::NONE
    };
    let events = run(&mut world, 1, inputs(1, right));
    assert_eq!(casts(&events), [Spell::Firebolt]);
    assert_eq!((world.bolts.len(), world.orbs.len()), (1, 0));

    let space = Input {
        pointer,
        a: true,
        ..Input::NONE
    };
    let events = run(&mut world, 1, inputs(1, space));
    assert_eq!(casts(&events), [Spell::Frost]);
    assert_eq!((world.bolts.len(), world.orbs.len()), (1, 1));
}

#[test]
fn one_spell_in_two_slots_is_cast_by_each_on_its_own_wait() {
    let mut world = quiet();
    world.seats[0].slots = slots([Spell::Firebolt, Spell::Firebolt, Spell::Nova]);
    let both = Input {
        pointer: Some((260, 90)),
        actions: controls::on(controls::SLOT_1, true) | controls::on(controls::SLOT_2, true),
        ..Input::NONE
    };
    let events = run(&mut world, 1, inputs(1, both));
    assert_eq!(casts(&events), [Spell::Firebolt, Spell::Firebolt]);
    assert_eq!(world.bolts.len(), 2);
    let wait = world.tuning.spells.firebolt.wait;
    assert_eq!(world.seats[0].wizard.waits, [wait, wait, 0, 0]);
}

#[test]
fn the_slots_are_the_seat_s_and_the_hud_shows_them() {
    let mut world = quiet();
    run(&mut world, 1, inputs(2, Input::NONE));
    world.seats[1].slots = slots([Spell::Frost, Spell::Nova, Spell::Firebolt]);

    // Seat 1 sees its own spells on its buttons, and seat 0 its own.
    let hints = |world: &World, seat: u32| {
        let mut list = DrawList::new();
        world.draw_seat(seat, &mut list);
        let texts: Vec<String> = (list.commands().iter())
            .filter_map(|command| match &command.op {
                engine::Op::Text { text, .. } => Some(text.to_string()),
                _ => None,
            })
            .collect();
        texts.join(" ")
    };
    let order = |bar: &str| {
        let mut words = ["fire", "frost", "nova"].map(|word| (bar.find(word), word));
        assert!(words.iter().all(|(at, _)| at.is_some()), "the bar: {bar}");
        words.sort();
        words.map(|(_, word)| word)
    };
    assert_eq!(order(&hints(&world, 1)), ["frost", "nova", "fire"]);
    assert_eq!(order(&hints(&world, 0)), ["fire", "frost", "nova"]);

    // The seat leaves and comes back: the slots are as it left them.
    run(&mut world, 1, inputs(1, Input::NONE));
    assert!(!world.seats[1].here);
    run(&mut world, 1, inputs(2, Input::NONE));
    assert!(world.seats[1].in_play());
    let spells = three(world.seats[1].slots);
    assert_eq!(spells, [Spell::Frost, Spell::Nova, Spell::Firebolt]);
}

#[test]
fn a_spell_in_the_air_keeps_the_numbers_it_was_cast_with() {
    // A bolt cast before the tuning changed does the damage it was cast with.
    let mut world = quiet();
    let index = zombie_near(&mut world, vec2(40.0, 0.0));
    let target = world.zombies[index].body.center() + wizards::wizards::HAND;
    let pointer = Some(on_screen(&world, target));
    let cast = Input {
        pointer,
        actions: controls::on(controls::SLOT_1, true),
        ..Input::NONE
    };
    run(&mut world, 1, inputs(1, cast));
    let damage = world.tuning.spells.firebolt.damage;
    assert_eq!(world.bolts[0].damage, damage);
    let mut tuning = world.tuning.clone();
    tuning.spells.firebolt.damage = 1;
    tuning.spells.firebolt.life = 1;
    world.set_tuning(tuning);
    let rest = Input {
        pointer,
        ..Input::NONE
    };
    run(&mut world, 40, inputs(1, rest));
    let health = world.tuning.zombie.health;
    assert_eq!(world.zombies[index].health, health - damage);

    // And an orb lands when, where and as hard as it was thrown to.
    let mut world = quiet();
    let index = zombie_near(&mut world, vec2(50.0, 0.0));
    let target = world.zombies[index].body.center() + wizards::wizards::HAND;
    let throw = Input {
        pointer: Some(on_screen(&world, target)),
        actions: controls::on(controls::SLOT_2, true),
        ..Input::NONE
    };
    run(&mut world, 1, inputs(1, throw));
    let frost = world.tuning.spells.frost.clone();
    let mut tuning = world.tuning.clone();
    tuning.spells.frost.damage = 1;
    tuning.spells.frost.reach = 0.0;
    tuning.spells.frost.flight = 1000;
    tuning.spells.frost.slow_steps = 0;
    world.set_tuning(tuning);
    run(&mut world, frost.flight, inputs(1, Input::NONE));
    assert!(world.orbs.is_empty(), "the orb flies on past its flight");
    let zombie = &world.zombies[index];
    assert_eq!(zombie.health, health - frost.damage);
    assert!(zombie.slow > frost.slow_steps - 5, "slowed {}", zombie.slow);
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
            actions: controls::on(controls::SLOT_1, spell == Spell::Firebolt) | controls::on(controls::SLOT_2, spell == Spell::Frost),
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
        actions: controls::on(controls::SLOT_2, true),
        ..Input::NONE
    };
    run(&mut world, 1, inputs(1, frost));
    let steps = world.tuning.spells.frost.flight + 2;
    run(&mut world, steps, inputs(1, Input::NONE));
    assert!(world.zombies[index].slow > 0);
}

#[test]
fn a_wave_grows_with_its_number_and_the_wizards_in_play() {
    let tuning = as_before().waves;
    let alone = (tuning.base as f32 * tuning.lone).round() as u32;
    assert_eq!(waves::size_of(&tuning, 1, 1), alone);
    assert!(waves::size_of(&tuning, 2, 1) > waves::size_of(&tuning, 1, 1));
    assert!(waves::size_of(&tuning, 1, 4) > waves::size_of(&tuning, 1, 2));
    let four = waves::size_of(&tuning, 1, 4) as f32;
    let expected = tuning.base as f32 * (1.0 + 3.0 * tuning.per_wizard);
    assert_eq!(four, expected.round());
}

/// A wizard alone meets `[waves] lone` of a wave and comes through as slowly;
/// a team's wave, and a boss's health for one or for more, are not moved by
/// it; and a tuning from before it has the whole wave.
#[test]
fn a_wizard_alone_meets_a_smaller_wave_and_a_team_the_same() {
    let tuning = as_before();
    let waves_of = tuning.waves.clone();
    assert!(waves_of.lone > 0.0 && waves_of.lone < 1.0, "{}", waves_of.lone);
    let mut whole = waves_of.clone();
    whole.lone = 1.0;
    for wave in [1, 4, 7, 11, 15, 27] {
        let one = waves::size_of(&whole, wave, 1) as f32;
        assert_eq!(
            waves::size_of(&waves_of, wave, 1),
            (one * waves_of.lone).round() as u32
        );
        assert!(waves::size_of(&waves_of, wave, 1) < waves::size_of(&waves_of, wave, 2));
        for wizards in 2..=4 {
            assert_eq!(
                waves::size_of(&waves_of, wave, wizards),
                waves::size_of(&whole, wave, wizards)
            );
            assert_eq!(
                waves::gap_of(&waves_of, wave, wizards),
                waves::gap_of(&whole, wave, wizards)
            );
        }
    }
    // The wave a world starts is that size, alone and with a friend.
    for seats in [1, 2] {
        let mut world = World::new(1, starting("wave"));
        run(&mut world, 2, inputs(seats, Input::NONE));
        assert_eq!(world.waves.wave, 1);
        assert_eq!(world.waves.size, waves::size_of(&waves_of, 1, seats as u32));
    }
    // A boss is as tough for one alone as it was, and tougher for two (the
    // lich has a table of its own: `tests/lich.rs`).
    for (seats, more) in [(1, 1.0), (2, 1.0 + waves_of.per_wizard)] {
        let mut world = World::new(1, tuning.clone());
        run(&mut world, 1, inputs(seats, Input::NONE));
        let butcher = waves::health_of(&world.tuning, 7, wizards::Kind::Butcher) as f32;
        assert_eq!(wizards::butcher::health_in(&world, 7), (butcher * more).round() as u32);
        assert_eq!(
            wizards::butcher::boss_health(&world, wizards::Kind::Jailer, 11),
            (waves::health_of(&world.tuning, 11, wizards::Kind::Jailer) as f32 * more).round() as u32
        );
    }
    // A tuning written before `lone` has the whole wave for one alone.
    let now = include_str!("../tuning.toml");
    let before: Vec<&str> = now.lines().filter(|line| !line.starts_with("lone = ")).collect();
    assert_eq!(before.len() + 1, now.lines().count());
    let before: Tuning = parse_tuning(&before.join("\n")).expect("a tuning with no `lone`");
    assert_eq!(before.waves.lone, 1.0);
    assert_eq!(waves::size_of(&before.waves, 1, 1), before.waves.base);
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
        zombies::hurt(world, index, u32::MAX, 0);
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

    // Nobody takes a pick, so the breather holds to its most, then the wave comes.
    let steps = world.tuning.picks.hold;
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
    // Alone, with the chapter's own stand-up spent: down is a fall.
    world.waves.lone_stood = world.tuning.wizard.lone_stands;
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
fn a_fall_puts_the_starting_spells_back_in_every_seat() {
    let mut world = World::new(1, starting("wave"));
    run(&mut world, 1, inputs(1, Input::NONE));
    world.seats[0].slots = slots([Spell::Nova, Spell::Nova, Spell::Nova]);
    world.seats[2].slots = slots([Spell::Frost, Spell::Frost, Spell::Frost]);
    // Alone, with the chapter's own stand-up spent: down is a fall.
    world.waves.lone_stood = world.tuning.wizard.lone_stands;
    world.seats[0].wizard.hearts = 1;
    zombie_near(&mut world, vec2(0.0, 0.0));
    let steps = world.tuning.waves.fallen + 2;
    run(&mut world, steps, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Lead);
    for seat in &world.seats {
        assert_eq!(seat.slots, Slot::START);
    }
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
    // The stand-up is seat 0's, for the screens at the run's end.
    assert_eq!(world.seats[0].stood_up, 1);
    assert_eq!(world.seats[1].stood_up, 0);
    world.waves.phase = Phase::Fallen;
    let mut list = DrawList::new();
    world.draw(&mut list);
    let stood: Vec<u32> = list
        .tagged("tally_stood_up")
        .filter_map(|command| command.tag.map(|tag| tag.id))
        .collect();
    assert!(
        !stood.is_empty() && stood.iter().all(|&seat| seat == 0),
        "{stood:?}"
    );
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
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Joined { seat: 1, .. })),
        "{events:?}"
    );
    assert!(world.seats[1].in_play());

    // It leaves, and its wizard is gone.
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Left { seat: 1 }));
    assert!(!world.seats[1].in_play());

    // During wave 2 it comes back, and plays at once. The breather holds to
    // its most for the pick nobody takes.
    let steps = world.tuning.picks.hold;
    run(&mut world, steps, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Wave);
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Joined { seat: 1, .. })),
        "{events:?}"
    );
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

#[test]
fn a_hurt_wizard_s_view_shakes_a_little_then_settles() {
    for shake in [2.0, 0.0] {
        let mut world = quiet();
        world.tuning.wizard.shake = shake;
        run(&mut world, 2, inputs(2, Input::NONE));
        let still = wizards::view::camera_of(&world, 0);
        let other = wizards::view::camera_of(&world, 1);
        zombies::wound(&mut world, 0, Vec2::ZERO, &mut Vec::new());
        let steps = world.tuning.wizard.shake_steps;
        let mut moved = 0;
        for _ in 0..steps {
            let off = wizards::view::camera_of(&world, 0) - still;
            assert!(off.x.abs() <= 2.0 && off.y.abs() <= 2.0, "{off:?}");
            if off != Vec2::ZERO {
                moved += 1;
            }
            // Only the hurt wizard's player's view shakes.
            assert_eq!(wizards::view::camera_of(&world, 1), other);
            run(&mut world, 1, inputs(2, Input::NONE));
        }
        if shake > 0.0 {
            assert!(moved > steps / 2, "shook in {moved} of {steps}");
        } else {
            assert_eq!(moved, 0);
        }
        assert_eq!(wizards::view::camera_of(&world, 0), still);
    }
}

#[test]
fn a_cast_aimed_while_the_view_shakes_goes_where_the_pointer_was_drawn() {
    let mut world = quiet();
    run(&mut world, 2, inputs(1, Input::NONE));
    zombies::wound(&mut world, 0, Vec2::ZERO, &mut Vec::new());
    // To a step where the view is off its still place.
    while wizards::view::shake_of(&world, 0) == Vec2::ZERO {
        assert!(world.seats[0].wizard.shake > 0, "never shook");
        run(&mut world, 1, inputs(1, Input::NONE));
    }
    // The pointer is put on a point of the ground as this frame draws it.
    let target = world.seats[0].wizard.center() + vec2(40.0, 10.0);
    let mut held = inputs(1, Input::NONE);
    held[0].pointer = Some(on_screen(&world, target + wizards::wizards::HAND));
    run(&mut world, 1, held);
    let aim = world.seats[0].wizard.aim_ground();
    assert!(
        aim.distance(target) < 1.5,
        "aimed at {aim:?}, not {target:?}"
    );
}

#[test]
fn a_friend_down_off_the_screen_is_pointed_to_in_their_robe_s_color() {
    let mut world = quiet();
    run(&mut world, 1, inputs(2, Input::NONE));
    let arrows = |world: &World| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        list.tagged("friend_arrow").count()
    };
    // Up and far off: nothing to point to.
    let far = world.bounds().right() - 20.0 - world.seats[1].wizard.center().x;
    world.seats[1].wizard.body.x += far as i32;
    assert!(on_screen(&world, world.seats[1].wizard.center()).0 > 320);
    assert_eq!(arrows(&world), 0);
    // Down and far off: three strokes and a heart.
    world.seats[1].wizard.down = true;
    world.seats[1].wizard.hearts = 0;
    assert_eq!(arrows(&world), 4);
    // Down beside seat 0, on the screen: no arrow, the wizard shows.
    world.seats[1].wizard.body = world.seats[0].wizard.body;
    assert_eq!(arrows(&world), 0);
}

#[test]
fn a_wizard_on_its_last_heart_sees_it_beat() {
    let mut world = quiet();
    run(&mut world, 1, inputs(1, Input::NONE));
    let beats = |world: &World| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        list.tagged("last_heart").count()
    };
    let beat = wizards::view::BEAT_EVERY;
    // On a beat's step: none at two hearts, a heart and the screen's red
    // edge at one.
    world.tick = beat * 10;
    world.seats[0].wizard.hearts = 2;
    assert_eq!(beats(&world), 0);
    world.seats[0].wizard.hearts = 1;
    assert_eq!(beats(&world), 1 + 4);
    // Between beats, nothing.
    world.tick = beat * 10 + wizards::view::BEAT_SHOWS;
    assert_eq!(beats(&world), 0);
    // Nor once down.
    world.tick = beat * 10;
    world.seats[0].wizard.down = true;
    assert_eq!(beats(&world), 0);
}

#[test]
fn the_gates_a_wave_comes_by_are_marked_before_it_comes() {
    let mut world = quiet();
    run(&mut world, 1, inputs(1, Input::NONE));
    let gates = wizards::view::gates(&world);
    assert!(gates.len() >= 2, "{gates:?}");
    let marks = |world: &World| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        let mut marked: Vec<u32> = list
            .tagged("gate_warn")
            .filter_map(|command| command.tag.map(|tag| tag.id))
            .collect();
        marked.dedup();
        marked
    };
    // Long before the wave: no marks.
    world.waves.timer = wizards::view::WARN_BEFORE + 1;
    assert!(!wizards::view::warning(&world));
    assert!(marks(&world).is_empty());
    // In its last seconds: every gate, on the screen or pointed to.
    world.waves.timer = wizards::view::WARN_BEFORE;
    assert!(wizards::view::warning(&world));
    assert_eq!(marks(&world), (0..gates.len() as u32).collect::<Vec<_>>());
    // Into the wave a moment, then gone.
    world.waves.phase = Phase::Wave;
    world.waves.size = 10;
    world.waves.in_phase = wizards::view::WARN_INTO - 1;
    assert_eq!(marks(&world).len(), gates.len());
    // A wave with nobody in it (the lich's, at a share of none) marks nothing.
    world.waves.size = 0;
    assert!(marks(&world).is_empty());
    world.waves.size = 10;
    world.waves.in_phase = wizards::view::WARN_INTO;
    assert!(marks(&world).is_empty());
}

#[test]
fn a_friend_stood_up_in_the_same_step_is_not_counted_as_a_helper() {
    let mut world = quiet();
    run(&mut world, 1, inputs(3, Input::NONE));
    let at = world.seats[0].wizard.body;
    for seat in [1, 2] {
        let fallen = &mut world.seats[seat].wizard;
        fallen.body = at;
        fallen.hearts = 0;
        fallen.down = true;
    }
    let steps = world.tuning.wizard.revive_steps;
    let events = run(&mut world, steps, inputs(3, Input::NONE));
    assert!(events.contains(&Event::Revived { on: 1 }));
    assert!(events.contains(&Event::Revived { on: 2 }));
    let stood: Vec<u32> = world.seats.iter().map(|seat| seat.stood_up).collect();
    assert_eq!(stood[..3], [2, 0, 0]);
}

#[test]
fn the_gates_are_marked_while_a_run_out_breather_waits_on_a_pick_but_not_before_the_way() {
    let tuning = Tuning {
        start: "picks".into(),
        ..as_before()
    };
    let mut world = World::new(1, tuning);
    // Nobody picks: the breather runs out and holds for the cards.
    let steps = world.tuning.waves.breather + 10;
    run(&mut world, steps, inputs(4, Input::NONE));
    assert!(wizards::waves::held_for_a_pick(&world));
    assert_eq!(world.waves.timer, 0);
    assert!(wizards::view::warning(&world));
    // The farm's last wave held: the way opens, no wave comes by the gates.
    let mut world = quiet();
    world.waves.phase = Phase::Breather;
    world.waves.wave = world.tuning.chapters.waves_of(0);
    world.waves.held = world.waves.wave;
    world.waves.timer = 10;
    assert!(wizards::chapters::done(&world));
    assert!(!wizards::view::warning(&world));
}

/// One wizard in a wave with a zombie at their feet, at one heart.
fn alone_and_bitten(lone_stands: u32, seats: usize) -> World {
    let mut tuning = starting("wave");
    tuning.wizard.lone_stands = lone_stands;
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(seats, Input::NONE));
    for seat in 0..seats {
        world.seats[seat].wizard.hearts = 1;
        world.seats[seat].wizard.guard = 0;
        world.seats[seat].wizard.body = world.seats[0].wizard.body;
    }
    zombie_near(&mut world, vec2(0.0, 0.0));
    world
}

fn fell(events: &[Event]) -> bool {
    events
        .iter()
        .any(|event| matches!(event, Event::Fallen { .. }))
}

#[test]
fn a_wizard_alone_stands_up_once_a_chapter_when_the_tuning_says() {
    let mut world = alone_and_bitten(1, 1);
    let events = run(&mut world, 2, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Downed { on: 0 }), "{events:?}");
    assert!(!fell(&events), "{events:?}");
    assert_eq!(world.waves.phase, Phase::Wave);
    // On the ground for a friend's stand-up time, the bar over them filling.
    let steps = world.tuning.wizard.revive_steps;
    let mut lay = 0;
    let mut events = Vec::new();
    while !events.contains(&Event::Revived { on: 0 }) {
        assert!(lay <= steps, "still down after {lay} steps");
        assert!(world.seats[0].wizard.down);
        events = run(&mut world, 1, inputs(1, Input::NONE));
        assert!(!fell(&events), "{events:?}");
        lay += 1;
        if lay == steps / 2 {
            assert!(world.waves.lone_down > 0);
            let mut list = DrawList::new();
            world.draw(&mut list);
            assert_eq!(list.tagged("revive").count(), 2, "the bar fills");
        }
    }
    assert!(lay + 2 >= steps, "stood up after {lay} of {steps}");
    // What stood over them is thrown back as they rise.
    let at = world.seats[0].wizard.center();
    let thrown = world.zombies.iter().any(|zombie| {
        zombie.knock.length() > 0.0 && zombie.knock.dot(zombie.body.center() - at) >= 0.0
    });
    assert!(thrown, "the crowd round them is thrown back");
    let wizard = &world.seats[0].wizard;
    assert!(!wizard.down);
    assert_eq!(wizard.hearts, wizards::wizards::STAND_UP_HEARTS);
    assert_eq!(world.waves.lone_stood, 1);
    // The one stand-up of the chapter is spent: the next fall is a fall.
    world.seats[0].wizard.hearts = 1;
    world.seats[0].wizard.guard = 0;
    zombie_near(&mut world, vec2(0.0, 0.0));
    let events = run(&mut world, 3, inputs(1, Input::NONE));
    assert!(fell(&events), "{events:?}");
    // A new chapter gives it back.
    wizards::chapters::load(&mut world);
    assert_eq!(world.waves.lone_stood, 0);
}

#[test]
fn a_lone_stand_up_is_for_a_wizard_alone_and_once_a_chapter_as_built() {
    assert_eq!(as_before().wizard.lone_stands, 1);
    let mut world = alone_and_bitten(0, 1);
    let events = run(&mut world, 2, inputs(1, Input::NONE));
    assert!(
        fell(&events),
        "with none in the tuning, one down alone has lost: {events:?}"
    );
    // Two down fall, stand-ups for one alone or not: a friend already down,
    // and the last one up bitten.
    let mut world = alone_and_bitten(3, 2);
    world.seats[1].wizard.hearts = 0;
    world.seats[1].wizard.down = true;
    let events = run(&mut world, 3, inputs(2, Input::NONE));
    assert!(fell(&events), "{events:?}");
}

#[test]
fn every_sound_an_event_makes_is_in_the_sounds_and_every_sound_is_made() {
    use wizards::{Boon, Choice};
    let events = [
        Event::Cast {
            by: 0,
            spell: Spell::Firebolt,
        },
        Event::Pull { by: 0 },
        Event::Burst {
            by: 0,
            spell: Spell::Frost,
        },
        Event::Burst {
            by: 0,
            spell: Spell::Nova,
        },
        Event::Burst {
            by: 0,
            spell: Spell::Pot,
        },
        Event::Burst {
            by: 0,
            spell: Spell::Thunder,
        },
        Event::Burst {
            by: 0,
            spell: Spell::Chains,
        },
        Event::ZombieDown { by: 0, zombie: 1 },
        Event::Hurt { on: 0, hearts: 1 },
        Event::Dashed { by: 0 },
        Event::Lunge { on: 0, zombie: 1 },
        Event::Downed { on: 0 },
        Event::Revived { on: 1 },
        Event::WaveStarted {
            wave: 1,
            zombies: 8,
            wizards: 1,
        },
        Event::WaveHeld { wave: 1 },
        Event::Fallen { wave: 1 },
        Event::Joined {
            seat: 1,
            heard: true,
        },
        Event::Watching { seat: 1 },
        Event::Left { seat: 1 },
        Event::WayOpen { chapter: 0 },
        Event::WentOn { chapter: 1 },
        Event::Warded { on: 0, by: 1 },
        Event::Strike { by: 0 },
        Event::Slam { by: 0 },
        Event::Clink { by: 0 },
        Event::Spat,
        Event::Splat,
        Event::LichRose,
        Event::Hexed,
        Event::Raised { dead: 2 },
        Event::LichDown,
        Event::ButcherRose,
        Event::HeadDown { on: 0 },
        Event::Charged,
        Event::SlamRaised,
        Event::Slammed,
        Event::ButcherDown,
        Event::Popped,
        Event::Drew { on: 0 },
        Event::Loosed,
        Event::WitchRose,
        Event::Planted,
        Event::DollThrown { on: 0 },
        Event::Pinned { on: 0 },
        Event::Drumming,
        Event::Drummed { dead: 4 },
        Event::WitchDown,
        Event::KingRose,
        Event::SweepRaised { on: 0 },
        Event::Swept,
        Event::StampRaised,
        Event::Stamped,
        Event::StoneBroken,
        Event::KingRisen,
        Event::KingAtBay,
        Event::Summoned,
        Event::KingDown,
        Event::RegentRose,
        Event::Decreed { on: 0 },
        Event::Marched,
        Event::GoldThrown,
        Event::GoldLanded,
        Event::SceptreRaised,
        Event::Swung,
        Event::RegentRisen,
        Event::RegentDown,
        Event::JailerRose,
        Event::KeysTurned { dead: 4 },
        Event::ChainSwung { on: 0 },
        Event::HookThrown,
        Event::Hooked { on: 0 },
        Event::Flooded,
        Event::JailerDown,
        Event::Horn { gate: 0 },
        Event::GatesTurned { gate: 1, shut: 2 },
        Event::Lowered { on: 0 },
        Event::Galloped { on: 0 },
        Event::Stumbled,
        Event::Unhorsed { by: 0 },
        Event::RidersDown,
        Event::Picked {
            by: 0,
            choice: Choice::Boon {
                boon: Boon::SwiftFeet,
            },
            slot: None,
        },
    ];
    let mut made: Vec<&str> = events
        .iter()
        .map(|event| World::sound_seat(event, 0).unwrap_or_else(|| panic!("{event:?} is silent")))
        .collect();
    // The ultimates' landings, heard by all.
    for spell in [Spell::Meteor, Spell::Rift] {
        let burst = Event::Burst { by: 1, spell };
        made.push(World::sound_seat(&burst, 0).expect("an ultimate's burst is heard"));
    }
    // A tornado's roar, where it lands.
    let burst = Event::Burst { by: 0, spell: Spell::Tornado };
    made.push(World::sound_seat(&burst, 0).expect("a tornado is heard"));
    made.extend(Spell::ALL.iter().chain(&Spell::ULTIMATES).map(|&spell| {
        World::sound_seat(&Event::Cast { by: 0, spell }, 0).expect("each cast is heard")
    }));
    let text = std::fs::read_to_string("assets/sounds.toml").unwrap();
    // A sound's own table, `[name]`: not one of its layers, `[[name.layer]]`.
    let named: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix('[')?.strip_suffix(']'))
        .filter(|name| !name.starts_with('['))
        .collect();
    for sound in &made {
        assert!(named.contains(sound), "{sound} is not in sounds.toml");
    }
    for sound in &named {
        assert!(made.contains(sound), "nothing makes {sound}");
    }
}

/// The owner heard the engine's sfxr presets as "retro space arcadey"
/// (2026-12-15): every sound is layers or a preset named for a thing.
#[test]
fn no_sound_is_an_arcade_preset() {
    // A Windows checkout may have the file's lines end in CRLF.
    let text = std::fs::read_to_string("assets/sounds.toml")
        .unwrap()
        .replace("\r\n", "\n");
    for (number, line) in text.lines().enumerate() {
        let Some(preset) = line.trim().strip_prefix("preset = ") else {
            continue;
        };
        let preset = preset.trim_matches('"');
        assert!(
            !["pickup", "laser", "explosion", "powerup", "hit", "jump", "blip"].contains(&preset),
            "sounds.toml:{}: `{preset}` is sfxr's, an 8-bit sound",
            number + 1
        );
    }
    // The firebolt is cast most of all, so no cast or burst is louder in a
    // second of it: its energy is the least of the spells'.
    let energy = |name: &str| -> f32 {
        let from = text.find(&format!("\n[{name}]\n")).expect(name);
        let line = (text[from..].lines().skip(2))
            .take_while(|line| !line.starts_with('['))
            .find_map(|line| line.strip_prefix("energy = "))
            .unwrap_or_else(|| panic!("{name} has no energy"));
        line.parse().unwrap()
    };
    for other in ["frost_throw", "nova", "spark", "lance", "pot_throw", "holy", "blink", "ward"] {
        assert!(energy("firebolt") < energy(other), "{other}");
    }
}

#[test]
fn a_lone_stand_up_is_not_hurried_by_a_friend_coming_and_going() {
    // Seat 1 played before, so it comes back at once in a wave.
    let mut world = alone_and_bitten(1, 2);
    world.seats[1].wizard.hearts = 5;
    run(&mut world, 2, inputs(1, Input::NONE));
    assert!(!world.seats[1].in_play(), "seat 1 left");
    assert!(world.seats[0].wizard.down);
    let steps = world.tuning.wizard.revive_steps;
    run(&mut world, steps - 10, inputs(1, Input::NONE));
    assert_eq!(world.waves.lone_stood, 0, "spent only on standing");
    // A friend comes in, far off, and goes: the lying down starts over, and
    // the stand-up is still there to have.
    run(&mut world, 1, inputs(2, Input::NONE));
    assert!(world.seats[1].in_play());
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(!fell(&events), "{events:?}");
    let events = run(&mut world, steps - 10, inputs(1, Input::NONE));
    assert!(
        !events.contains(&Event::Revived { on: 0 }),
        "not hurried: {events:?}"
    );
    let events = run(&mut world, 12, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Revived { on: 0 }), "{events:?}");
    assert_eq!(world.waves.lone_stood, 1);
}

#[test]
fn a_wizard_down_who_leaves_comes_back_down_in_the_same_wave() {
    // Two in a wave; seat 1 goes down to the zombie, and seat 0, guarded,
    // stays up so the wave goes on.
    let mut world = alone_and_bitten(0, 2);
    world.seats[0].wizard.hearts = 5;
    world.seats[0].wizard.guard = 100_000;
    let mut downed = false;
    for _ in 0..30 {
        let events = run(&mut world, 1, inputs(2, Input::NONE));
        downed |= events.contains(&Event::Downed { on: 1 });
        if downed {
            break;
        }
    }
    assert!(downed, "seat 1 went down");
    let lay = world.seats[1].wizard.center();
    // It leaves and comes back: still down where it lay, not stood up whole.
    let away = [Input::NONE, Input::AWAY, Input::AWAY, Input::AWAY];
    run(&mut world, 1, away);
    assert!(world.seats[1].left_down);
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Joined { seat: 1, .. })),
        "{events:?}"
    );
    let wizard = &world.seats[1].wizard;
    assert!(world.seats[1].in_play() && wizard.down, "still down");
    assert_eq!(wizard.center(), lay);
    // Once the wave is over, it stands with the rest.
    world.zombies.clear();
    world.waves.to_come = 0;
    run(&mut world, 1, inputs(2, Input::NONE));
    assert!(!world.seats[1].wizard.down);
}

/// Two in a wave, seat 1 down and gone while seat 0 holds on, guarded.
fn one_left_down() -> World {
    let mut world = alone_and_bitten(0, 2);
    world.seats[0].wizard.hearts = 5;
    world.seats[0].wizard.guard = 100_000;
    for _ in 0..30 {
        let events = run(&mut world, 1, inputs(2, Input::NONE));
        if events.contains(&Event::Downed { on: 1 }) {
            break;
        }
    }
    assert!(world.seats[1].wizard.down, "seat 1 went down");
    let away = [Input::NONE, Input::AWAY, Input::AWAY, Input::AWAY];
    run(&mut world, 1, away);
    assert!(world.seats[1].left_down);
    world
}

#[test]
fn one_who_leaves_down_comes_back_whole_once_the_wave_is_held() {
    let mut world = one_left_down();
    let away = [Input::NONE, Input::AWAY, Input::AWAY, Input::AWAY];
    world.zombies.clear();
    world.waves.to_come = 0;
    let events = run(&mut world, 1, away);
    assert!(events.contains(&Event::WaveHeld { wave: 1 }), "{events:?}");
    assert!(!world.seats[1].left_down);
    // It comes back once the next wave is on, where a stale mark would
    // bring it back down.
    for _ in 0..4000 {
        if world.waves.phase == Phase::Wave {
            break;
        }
        run(&mut world, 1, away);
    }
    assert_eq!(world.waves.phase, Phase::Wave);
    assert_eq!(world.waves.wave, 2);
    run(&mut world, 1, inputs(2, Input::NONE));
    let seat = &world.seats[1];
    assert!(seat.in_play() && !seat.wizard.down, "back standing");
    assert_eq!(seat.wizard.hearts, seat.hearts_most(&world.tuning, world.chapter));
}

#[test]
fn one_who_leaves_down_comes_back_whole_after_a_fall() {
    let mut world = one_left_down();
    let away = [Input::NONE, Input::AWAY, Input::AWAY, Input::AWAY];
    // Seat 0 falls too, alone: the run falls and starts over.
    world.seats[0].wizard.guard = 0;
    world.seats[0].wizard.hearts = 1;
    let mut fallen = false;
    for _ in 0..600 {
        fallen |= fell(&run(&mut world, 1, away));
        if fallen && world.waves.phase != Phase::Fallen {
            break;
        }
    }
    assert!(fallen, "the run fell");
    assert!(!world.seats[1].left_down);
    // Back once the new run's first wave is on.
    for _ in 0..4000 {
        if world.waves.phase == Phase::Wave {
            break;
        }
        run(&mut world, 1, away);
    }
    assert_eq!(world.waves.phase, Phase::Wave);
    run(&mut world, 1, inputs(2, Input::NONE));
    let seat = &world.seats[1];
    assert!(seat.in_play() && !seat.wizard.down, "back standing");
    assert_eq!(seat.wizard.hearts, seat.hearts_most(&world.tuning, world.chapter));
}

#[test]
fn a_lone_lie_down_is_not_handed_to_one_who_comes_back_as_another_goes() {
    // Seat 1 left down; seat 0 then lies down alone, and its stand-up
    // nears. In one step seat 0 goes and seat 1 comes back down: the one
    // wizard in play is another, and its lying down starts at nothing.
    let mut world = one_left_down();
    world.tuning.wizard.lone_stands = 1;
    world.seats[0].wizard.guard = 0;
    world.seats[0].wizard.hearts = 1;
    let away = [Input::NONE, Input::AWAY, Input::AWAY, Input::AWAY];
    for _ in 0..600 {
        run(&mut world, 1, away);
        if world.seats[0].wizard.down {
            break;
        }
    }
    assert!(world.seats[0].wizard.down, "seat 0 lies down alone");
    let steps = world.tuning.wizard.revive_steps;
    run(&mut world, steps - 10, away);
    assert!(
        world.waves.lone_down > steps - 20,
        "{}",
        world.waves.lone_down
    );
    let swap = [Input::AWAY, controls::IDLE, Input::AWAY, Input::AWAY];
    run(&mut world, 1, swap);
    assert!(world.seats[1].in_play() && world.seats[1].wizard.down);
    assert!(world.waves.lone_down <= 1, "{}", world.waves.lone_down);
    let events = run(&mut world, steps - 10, swap);
    assert!(
        !events.contains(&Event::Revived { on: 1 }),
        "not hurried: {events:?}"
    );
}

#[test]
fn one_drop_in_is_heard_once_and_a_match_s_start_not_at_all() {
    let heard = |events: &[Event]| {
        (events.iter())
            .filter(|event| World::sound_seat(event, 0) == Some("joined"))
            .count()
    };
    // Two at the start: no drop-in sound.
    let mut world = quiet();
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert_eq!(heard(&events), 0, "{events:?}");
    // A second comes in a wave to watch: heard then, not again when it plays.
    let mut world = World::new(1, starting("wave"));
    run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Wave);
    let mut events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(events.contains(&Event::Watching { seat: 1 }), "{events:?}");
    world.zombies.clear();
    world.waves.to_come = 0;
    events.extend(run(&mut world, 2, inputs(2, Input::NONE)));
    assert!(world.seats[1].in_play());
    assert_eq!(heard(&events), 1, "{events:?}");
}

#[test]
fn each_seat_sees_its_own_hearts_under_its_own_wizard_and_no_other() {
    let world = World::new(1, starting("storm"));
    for seat in 0..SEATS {
        let mut list = DrawList::new();
        world.draw_seat(seat as u32, &mut list);
        let rows: Vec<u32> = list.tagged("own_hearts").filter_map(|c| c.tag).map(|t| t.id).collect();
        assert_eq!(rows, vec![seat as u32], "seat {seat} sees {rows:?}");
        let most = world.seats[seat].hearts_most(&world.tuning, world.chapter) as usize;
        assert_eq!(list.tagged("own_heart").count(), most);
    }
    // One who is down has the stand-up's bar there instead.
    let mut world = world;
    world.seats[1].wizard.down = true;
    let mut list = DrawList::new();
    world.draw_seat(1, &mut list);
    assert_eq!(list.tagged("own_hearts").count(), 0);
}

/// A walker held still with its middle `offset` from seat 0's wizard, to the
/// pixel; seat 0 fires a firebolt straight right, and whether it is struck.
fn bolt_right_strikes(offset: Vec2) -> bool {
    let mut world = quiet();
    run(&mut world, 1, inputs(1, Input::NONE));
    let center = world.seats[0].wizard.center() + offset;
    let cell = world.map.cell_at(center).expect("on the map");
    let id = world.ids.next_id();
    let health = world.tuning.zombie.health;
    let mut zombie = Zombie::at(&world.map, cell, id, health, 0);
    zombie.body.x = (center.x - zombie.body.w as f32 / 2.0).round() as i32;
    zombie.body.y = (center.y - zombie.body.h as f32 / 2.0).round() as i32;
    zombie.stun = 1000;
    world.zombies.push(zombie);
    let ahead = world.seats[0].wizard.center() + wizards::wizards::HAND + vec2(80.0, 0.0);
    let pointer = Some(on_screen(&world, ahead));
    let fire = Input {
        pointer,
        actions: controls::on(controls::SLOT_1, true),
        ..Input::NONE
    };
    run(&mut world, 1, inputs(1, fire));
    let rest = Input {
        pointer,
        ..Input::NONE
    };
    run(&mut world, 40, inputs(1, rest));
    world
        .zombies
        .iter()
        .find(|zombie| zombie.id == id)
        .is_none_or(|zombie| zombie.health < health)
}

#[test]
fn a_bolt_strikes_what_it_is_drawn_across_and_not_past_it() {
    // A bolt is drawn 9 pixels over its ground, and a walker's body's middle
    // is 2 over its feet: one whose middle is 5 over the bolt's ground is
    // crossed at its middle, 9 over at its legs, 2 under at the top of its
    // head. 20 over, the bolt passes under its feet; 8 under, over its head.
    assert!(bolt_right_strikes(vec2(30.0, -5.0)), "across its middle");
    assert!(bolt_right_strikes(vec2(30.0, -9.0)), "across its legs");
    assert!(bolt_right_strikes(vec2(30.0, 2.0)), "across its head");
    assert!(!bolt_right_strikes(vec2(30.0, -20.0)), "under its feet");
    assert!(!bolt_right_strikes(vec2(30.0, 8.0)), "over its head");
}

#[test]
fn a_teammate_s_cast_is_heard_from_where_it_stood_and_one_s_own_in_full() {
    let mut world = World::new(1, starting("storm"));
    let toward = world.seats[1].wizard.center() + wizards::wizards::HAND + vec2(40.0, 0.0);
    let camera = wizards::view::camera_of(&world, 1);
    let at = toward - camera;
    let mut held = [Input::NONE; SEATS];
    held[1] = Input {
        pointer: Some((at.x as i32, at.y as i32)),
        actions: controls::on(controls::SLOT_1, true),
        ..Input::NONE
    };
    let events = run(&mut world, 1, held);
    let spell = world.seats[1].slots[0].spell;
    let cast = Event::Cast { by: 1, spell };
    assert!(events.contains(&cast), "{events:?}");
    let heard = events
        .iter()
        .find(|event| matches!(event, Event::Heard { by: 1, .. }))
        .expect("heard by the others");
    let sound = wizards::spells::cast_sound(spell);
    // The caster hears its cast in full and not again; the others hear it placed.
    assert_eq!(World::sound_seat(&cast, 1), Some(sound));
    assert_eq!(World::sound_seat(heard, 1), None);
    assert_eq!(World::sound_seat(&cast, 0), None);
    assert_eq!(World::sound_seat(heard, 0), Some(sound));
    let place = World::sound_at(heard).expect("a place");
    let stood = world.seats[1].wizard.center();
    assert!(vec2(place.0, place.1).distance(stood) < 4.0, "{place:?} {stood:?}");
    assert!(world.ear(0).is_some());
}
