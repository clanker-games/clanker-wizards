//! The run's chapters: the way on opens only once the farm's waves are held,
//! a shut way keeps wizards out, the team goes on to the town together or a
//! while after the first one gets there, the town leads on to the keep, and a
//! fall in the town starts the run again at the farm.

use engine::prelude::*;
use wizards::{Event, Phase, SEATS, Tuning, Wizard, World, chapters};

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

/// A world of `seats` wizards with the farm's waves held and its last
/// breather about to end.
fn farm_held(seats: usize) -> World {
    let mut world = World::new(1, Tuning::default().chapter_one());
    run(&mut world, 1, inputs(seats, Input::NONE));
    let farm = world.tuning.chapters.farm;
    world.waves.wave = farm;
    world.waves.phase = Phase::Breather;
    world.waves.timer = 1;
    world.waves.in_phase = world.tuning.picks.hold;
    world
}

/// Seat `seat`'s wizard stood with its feet in the middle of `cell`.
fn stand_in(world: &mut World, seat: usize, cell: Cell) {
    let square = world.map.cell_rect(cell);
    let hearts = world.seats[seat].wizard.hearts;
    world.seats[seat].wizard = Wizard::new(vec2(square.center().x, square.bottom() - 2.0), hearts);
}

#[test]
fn the_farm_holds_three_waves_by_default_and_the_town_has_its_own_map() {
    let tuning = Tuning::default().chapter_one();
    assert_eq!(tuning.chapters.farm, 3);
    let mut world = World::new(1, tuning);
    assert_eq!(chapters::chapter(&world).name, "THE FARM");
    assert!(
        !chapters::way_cells(&world).is_empty(),
        "the farm has a way on"
    );
    world.chapter = 1;
    chapters::load(&mut world);
    assert_eq!(chapters::chapter(&world).name, "THE TOWN");
    let starts: Vec<Cell> = world.map.spawns_of("start").collect();
    assert!(starts.len() >= 4, "the town has a start for every seat");
    assert!(
        world.map.spawns_of("gate").count() >= 2,
        "zombies come into the town"
    );
    assert!(world.map.spawns_of("torch").count() >= 4, "the town is lit");
}

#[test]
fn the_way_opens_when_the_last_breather_ends_and_not_before() {
    let mut world = farm_held(1);
    world.waves.wave -= 1;
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(
        world.waves.phase,
        Phase::Wave,
        "a wave short, the next wave comes"
    );
    assert!(!events.iter().any(|e| matches!(e, Event::WayOpen { .. })));

    let mut world = farm_held(1);
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Way);
    assert!(chapters::way_open(&world));
    assert!(events.contains(&Event::WayOpen { chapter: 0 }));
    // With the way open no zombies come, however long the team waits.
    run(&mut world, 600, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Way);
    assert!(world.zombies.is_empty());
}

#[test]
fn a_farm_of_no_waves_never_opens_the_way() {
    let mut tuning = Tuning::default().chapter_one();
    tuning.chapters.farm = 0;
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));
    world.waves.wave = 9;
    world.waves.phase = Phase::Breather;
    world.waves.timer = 1;
    world.waves.in_phase = world.tuning.picks.hold;
    run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Wave);
}

#[test]
fn a_shut_way_keeps_a_wizard_out() {
    let mut world = World::new(1, Tuning::default().chapter_one());
    world.tuning.waves.first = 100_000;
    run(&mut world, 1, inputs(1, Input::NONE));
    let way = chapters::way_cells(&world);
    let short = Cell::new(way[0].col - 2, way[0].row);
    stand_in(&mut world, 0, short);
    let toward = Input {
        right: true,
        ..Input::NONE
    };
    run(&mut world, 120, inputs(1, toward));
    assert!(
        !chapters::touches_way(&world, &world.seats[0].wizard.body, &way),
        "the wizard walked into the shut way"
    );
}

#[test]
fn an_open_way_lets_a_wizard_in_and_the_team_goes_on_to_the_town() {
    let mut world = farm_held(1);
    run(&mut world, 1, inputs(1, Input::NONE));
    assert!(chapters::way_open(&world));
    let way = chapters::way_cells(&world);
    let short = Cell::new(way[0].col - 2, way[0].row);
    stand_in(&mut world, 0, short);
    let toward = Input {
        right: true,
        ..Input::NONE
    };
    let mut went = false;
    for _ in 0..120 {
        if run(&mut world, 1, inputs(1, toward)).contains(&Event::WentOn { chapter: 1 }) {
            went = true;
            break;
        }
    }
    assert!(went, "never went on");
    assert_eq!(world.chapter, 1);
    assert_eq!(chapters::chapter(&world).name, "THE TOWN");
    assert_eq!(world.waves.phase, Phase::Lead);
    assert_eq!(world.waves.chapter_from, world.tuning.chapters.farm);
    let start = world.map.cell_rect(world.start_of(0));
    assert!(
        world.seats[0].wizard.center().distance(start.center()) < 40.0,
        "the wizard starts the town at its start"
    );
}

#[test]
fn the_team_waits_for_stragglers_but_not_for_ever() {
    let mut world = farm_held(2);
    run(&mut world, 1, inputs(2, Input::NONE));
    let way = chapters::way_cells(&world);
    stand_in(&mut world, 0, way[0]);
    let gather = world.tuning.chapters.gather;
    let events = run(&mut world, gather - 10, inputs(2, Input::NONE));
    assert!(
        !events.iter().any(|e| matches!(e, Event::WentOn { .. })),
        "went on without seat 1"
    );
    let events = run(&mut world, 20, inputs(2, Input::NONE));
    assert!(
        events.contains(&Event::WentOn { chapter: 1 }),
        "never went on"
    );
    assert!(
        world.seats[1]
            .wizard
            .center()
            .distance(world.seats[0].wizard.center())
            < 200.0,
        "the straggler is brought along"
    );
}

#[test]
fn the_town_s_waves_go_on_from_where_the_farm_left_off() {
    let mut world = farm_held(1);
    run(&mut world, 1, inputs(1, Input::NONE));
    let mut events = Vec::new();
    chapters::go_on(&mut world, &mut events);
    world.waves.timer = 1;
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Wave);
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::WaveStarted { .. }))
    );
    assert_eq!(world.waves.wave, world.tuning.chapters.farm + 1);
}

#[test]
fn a_fall_in_the_town_starts_the_run_again_at_the_farm() {
    let mut world = farm_held(1);
    run(&mut world, 1, inputs(1, Input::NONE));
    let mut events = Vec::new();
    chapters::go_on(&mut world, &mut events);
    world.waves.phase = Phase::Fallen;
    world.waves.timer = 1;
    run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(world.chapter, 0);
    assert_eq!(chapters::chapter(&world).name, "THE FARM");
    assert_eq!(world.waves.wave, 0);
    assert_eq!(world.waves.chapter_from, 0);
    assert_eq!(world.waves.phase, Phase::Lead);
}

#[test]
fn the_town_holds_four_waves_then_the_way_to_the_keep_opens() {
    let mut world = farm_held(1);
    run(&mut world, 1, inputs(1, Input::NONE));
    let mut events = Vec::new();
    chapters::go_on(&mut world, &mut events);
    assert!(
        !chapters::way_cells(&world).is_empty(),
        "the town has a way on"
    );
    let town = world.tuning.chapters.town;
    assert_eq!(town, 4);
    world.waves.wave = world.waves.chapter_from + town;
    world.waves.phase = Phase::Breather;
    world.waves.timer = 1;
    world.waves.in_phase = world.tuning.picks.hold;
    world.waves.level = world.waves.wave;
    world.waves.held = world.waves.wave;
    world.seats[0].picked = world.waves.wave;
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(events.contains(&Event::WayOpen { chapter: 1 }));
    let mut events = Vec::new();
    chapters::go_on(&mut world, &mut events);
    assert_eq!(chapters::chapter(&world).name, "THE KEEP");
    assert_eq!(world.waves.chapter_from, world.tuning.chapters.farm + town);
}

#[test]
fn the_keep_has_three_ways_in_and_a_way_down_to_the_crypt() {
    let mut world = World::new(1, Tuning::default().chapter_one());
    world.chapter = 2;
    chapters::load(&mut world);
    assert!(world.map.spawns_of("start").count() >= 4);
    assert!(world.map.spawns_of("torch").count() >= 4, "the keep is lit");
    assert_eq!(world.tuning.chapters.keep, 4);
    assert!(!chapters::way_cells(&world).is_empty(), "the tower's door");
    // The gates fall in three groups, in the west, east and north walls
    // (2026-12-19: the sally port behind the tower).
    let gates: Vec<Cell> = world.map.spawns_of("gate").collect();
    let west = gates.iter().filter(|g| g.col == 0).count();
    let east = gates
        .iter()
        .filter(|g| g.col + 1 == world.map.width())
        .count();
    let north = gates.iter().filter(|g| g.row == 0).count();
    assert!(
        west > 0 && east > 0 && north > 0 && west + east + north == gates.len(),
        "{gates:?}"
    );
    assert_eq!(wizards::waves::gate_runs(&world.map).len(), 3);
    // Every start reaches both ways in.
    let open = world.map.open_kinds();
    for start in world.map.spawns_of("start") {
        let field = world.map.distance_field(&[start], &open, Neighbors::Eight);
        for gate in &gates {
            assert!(
                field.distance(*gate).is_some(),
                "{start} cannot reach {gate}"
            );
        }
    }
}

#[test]
fn the_crypt_is_the_last_chapter_and_has_no_way_on() {
    let mut world = World::new(1, Tuning::default().chapter_one());
    world.chapter = 3;
    chapters::load(&mut world);
    assert_eq!(chapters::chapter(&world).name, "THE CRYPT");
    assert!(world.map.spawns_of("start").count() >= 4);
    assert!(world.map.spawns_of("gate").count() >= 4);
    assert!(chapters::way_cells(&world).is_empty());
    world.waves.wave = 99;
    world.tuning.chapters.crypt = 3;
    assert!(!chapters::done(&world), "nothing comes after the crypt");
    // The crypt is the darkest.
    let lum = |c: Color| u32::from(c.r) + u32::from(c.g) + u32::from(c.b);
    assert!(lum(chapters::ambient(&world)) < lum(world.tuning.chapters.keep_ambient));
    // It fills the canvas: the camera never shows past its sides.
    assert!(world.bounds().w >= 320.0 && world.bounds().h >= 180.0);
}

#[test]
fn every_chapter_s_map_lets_its_zombies_reach_its_starts() {
    let mut world = World::new(1, Tuning::default().chapter_one());
    for chapter in 0..chapters::CHAPTERS.len() as u32 {
        world.chapter = chapter;
        chapters::load(&mut world);
        let open = world.map.open_kinds();
        let starts: Vec<Cell> = world.map.spawns_of("start").collect();
        let field = world.map.distance_field(&starts, &open, Neighbors::Eight);
        for gate in world.map.spawns_of("gate") {
            assert!(
                field.distance(gate).is_some(),
                "{}: gate {gate} is cut off",
                chapters::chapter(&world).name
            );
        }
        for cell in chapters::way_cells(&world) {
            assert!(
                field.distance(cell).is_some(),
                "the way at {cell} is cut off"
            );
        }
    }
}

/// From every gate a body two cells wide reaches the starts and every room
/// of the map with ground of its own: two of the dead going through one
/// gap one cell wide push each other into its sides and stand there, as a
/// bloater and a spitter did in the abbey's cloister till its arcade was
/// widened. A two-by-two square of open cells is a place for such a body;
/// two such places are joined if they are side by side.
#[test]
fn every_chapter_s_map_lets_two_of_the_dead_through_together() {
    let mut world = World::new(1, Tuning::default().chapter_one());
    for chapter in 0..chapters::CHAPTERS.len() as u32 {
        world.chapter = chapter;
        chapters::load(&mut world);
        let name = chapters::chapter(&world).name;
        let map = &world.map;
        let (cols, rows) = (map.width() as i32, map.height() as i32);
        let open = |col: i32, row: i32| {
            (0..cols).contains(&col)
                && (0..rows).contains(&row)
                && !map.is_solid(Cell::new(col as u32, row as u32))
        };
        let place = |col: i32, row: i32| {
            open(col, row) && open(col + 1, row) && open(col, row + 1) && open(col + 1, row + 1)
        };
        // The places a body two wide reaches from the starts.
        let mut reached = vec![false; (cols * rows) as usize];
        let mut queue: Vec<(i32, i32)> = Vec::new();
        for start in map.spawns_of("start") {
            let (col, row) = (start.col as i32, start.row as i32);
            for (dc, dr) in [(0, 0), (-1, 0), (0, -1), (-1, -1)] {
                if place(col + dc, row + dr) && !reached[((row + dr) * cols + col + dc) as usize] {
                    reached[((row + dr) * cols + col + dc) as usize] = true;
                    queue.push((col + dc, row + dr));
                }
            }
        }
        while let Some((col, row)) = queue.pop() {
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (c, r) = (col + dc, row + dr);
                if place(c, r) && !reached[(r * cols + c) as usize] {
                    reached[(r * cols + c) as usize] = true;
                    queue.push((c, r));
                }
            }
        }
        let covered = |col: i32, row: i32| {
            [(0, 0), (-1, 0), (0, -1), (-1, -1)].iter().any(|(dc, dr)| {
                let (c, r) = (col + dc, row + dr);
                (0..cols).contains(&c) && (0..rows).contains(&r) && reached[(r * cols + c) as usize]
            })
        };
        // Every gate's cell, or the one inside it, is reached.
        for gate in map.spawns_of("gate") {
            let (col, row) = (gate.col as i32, gate.row as i32);
            let inside = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];
            assert!(
                inside.iter().any(|(dc, dr)| covered(col + dc, row + dr)),
                "{name}: from gate {gate}, two cannot pass together"
            );
        }
        // Every place two wide is reached: no room is behind a gap of one.
        for row in 0..rows {
            for col in 0..cols {
                assert!(
                    !place(col, row) || reached[(row * cols + col) as usize],
                    "{name}: the room at {col},{row} is behind a gap one cell wide"
                );
            }
        }
    }
}

#[test]
fn the_keep_s_yard_is_lit_by_braziers() {
    let mut world = World::new(1, Tuning::default().chapter_one());
    world.chapter = 2;
    chapters::load(&mut world);
    // Four in the yard, and one either side of the tower's door.
    assert_eq!(world.map.spawns_of("brazier").count(), 6);
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("brazier").count(), 6);
    assert_eq!(list.tagged("brazier_light").count(), 6);
    assert!(
        chapters::ambient(&world) != world.tuning.ambient,
        "the keep is darker than the farm"
    );
}

#[test]
fn a_friend_who_joins_while_the_way_is_open_comes_along() {
    let mut world = farm_held(1);
    run(&mut world, 1, inputs(1, Input::NONE));
    assert!(chapters::way_open(&world));
    run(&mut world, 1, inputs(2, Input::NONE));
    assert!(world.seats[1].in_play(), "the friend comes straight in");
    let way = chapters::way_cells(&world);
    stand_in(&mut world, 0, way[0]);
    let gather = world.tuning.chapters.gather;
    let events = run(&mut world, gather + 5, inputs(2, Input::NONE));
    assert!(events.contains(&Event::WentOn { chapter: 1 }));
    assert!(world.seats[1].in_play());
    let start = world.map.cell_rect(world.start_of(1));
    assert!(world.seats[1].wizard.center().distance(start.center()) < 40.0);
}

#[test]
fn the_way_waits_while_nobody_is_in_play() {
    let mut world = farm_held(1);
    run(&mut world, 1, inputs(1, Input::NONE));
    run(&mut world, 600, inputs(0, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Way);
    assert_eq!(world.chapter, 0);
}

#[test]
fn each_kind_comes_in_its_own_chapter_as_the_tuning_stands() {
    // design.md, Zombies: runners and brutes are the town's, spitters and
    // bone knights the keep's. Their `from` is a wave of the run, so a
    // change to how many waves a chapter holds moves them: this test says
    // which `from` to move with it.
    let tuning = Tuning::default().chapter_one();
    let chapters = &tuning.chapters;
    let first_of =
        |chapter: u32| -> u32 { (0..chapter).map(|c| chapters.waves_of(c)).sum::<u32>() + 1 };
    let (town, keep, crypt) = (first_of(1), first_of(2), first_of(3));
    for (name, from, start, end) in [
        ("runner", tuning.zombie.runner.from, town, keep),
        ("brute", tuning.zombie.brute.from, town, keep),
        ("spitter", tuning.zombie.spitter.from, keep, crypt),
        ("knight", tuning.zombie.knight.from, keep, crypt),
    ] {
        assert!(
            (start..end).contains(&from),
            "{name} comes from wave {from}, outside its chapter's waves {start} to {}",
            end - 1
        );
    }
}
