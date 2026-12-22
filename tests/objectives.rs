//! Chapter III's objectives (2026-12-21): the crossing's waves with a task.
//! Such a wave comes in surges and is not held till its task is done; the
//! beacon is lit by standing on the hill, each gate shut by standing at its
//! winch, and the cart rolls over the bridge while a wizard walks beside it
//! and no dead are at it. The cart's wave ends the crossing, its dawn, in
//! place of the lich's.

use engine::prelude::*;
use wizards::objectives::{self, ObjectivesTuning, Task};
use wizards::{Event, Kind, Phase, SEATS, Tuning, World, chapters, heights, lich, scenarios, waves};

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

fn idle(world: &mut World, steps: u32) -> Vec<Event> {
    run(world, steps, inputs(2, Input::NONE))
}

/// Two wizards at the crossing in its lead-in, no zombies.
fn crossing() -> World {
    let mut tuning = Tuning {
        start: "crossing_in".to_string(),
        ..Tuning::default()
    };
    tuning.chapters.lead = 100_000;
    let mut world = World::new(1, tuning);
    world.zombies.clear();
    idle(&mut world, 1);
    world
}

/// The crossing with the wave of `task` just begun, and none of the dead
/// coming: no push and no surges, so only the task is on.
fn quiet(task: Task) -> World {
    let mut world = crossing();
    world.tuning.objectives.wave_share = 0.0;
    world.tuning.waves.surge.every = 0;
    world.tuning.objectives.surge.every = 0;
    let mut events = Vec::new();
    objectives::start(&mut world, task, &mut events);
    assert_eq!(events.last(), Some(&Event::TaskSet { task }));
    assert_eq!(world.waves.phase, Phase::Wave);
    world
}

/// Seat `seat`'s wizard stood with its middle at `at`.
fn stand(world: &mut World, seat: usize, at: Vec2) {
    let half = world.seats[seat].wizard.body.h as f32 / 2.0;
    scenarios::stand_at(world, seat, vec2(at.x, at.y + half - 1.0));
}

fn objective(world: &World) -> &objectives::Objective {
    world.objective.as_ref().expect("a task is on")
}

/// A place on the south road, away from every task.
const ASIDE: Vec2 = vec2(120.0, 270.0);

#[test]
fn the_crossings_waves_have_their_tasks() {
    let mut world = crossing();
    let tuning = world.tuning.objectives.clone();
    let waves = world.tuning.chapters.crossing;
    assert!(tuning.beacon_wave >= 1 && tuning.beacon_wave <= waves);
    assert!(tuning.gates_wave >= 1 && tuning.gates_wave <= waves);
    assert_ne!(tuning.beacon_wave, tuning.gates_wave);
    assert!(tuning.cart);
    for held in 0..=waves {
        world.waves.wave = world.waves.chapter_from + held;
        let want = if held == waves {
            Some(Task::Cart)
        } else if held + 1 == tuning.beacon_wave {
            Some(Task::Beacon)
        } else if held + 1 == tuning.gates_wave {
            Some(Task::Gates)
        } else {
            None
        };
        assert_eq!(objectives::due(&world), want, "after {held} held");
        // The cart ends the crossing: no lich is due there.
        assert!(!lich::due(&world));
    }
    // With no cart in the tuning the lich ends it, as before.
    world.tuning.objectives.cart = false;
    assert_eq!(objectives::due(&world), None);
    assert!(lich::due(&world));
    // A tuning from before them has none.
    world.tuning.objectives = ObjectivesTuning::default();
    for held in 0..=waves {
        world.waves.wave = world.waves.chapter_from + held;
        assert_eq!(objectives::due(&world), None);
    }
    // No other chapter has any.
    let mut farm = World::new(1, Tuning::default().chapter_one());
    for held in 0..8 {
        farm.waves.wave = held;
        assert_eq!(objectives::due(&farm), None);
    }
    // The map has their places: the beacon up on the hill, a winch inside
    // each gate on ground a wizard stands on, and the cart's road over the
    // bridge.
    let world = crossing();
    let beacon = objectives::beacon_at(&world).expect("a beacon");
    assert_eq!(heights::at(&world.map, beacon), heights::Level::UP);
    let winches = objectives::winches(&world);
    assert_eq!(winches.len(), waves::gate_runs(&world.map).len());
    assert!(winches.len() >= 3);
    for winch in &winches {
        let cell = world.map.cell_at(*winch).expect("on the map");
        assert!(!world.map.is_solid(cell), "{cell}");
        assert_eq!(heights::at(&world.map, *winch), heights::Level::GROUND);
    }
    let (from, to) = objectives::road(&world).expect("a road");
    assert_eq!(from.x, to.x, "a straight road");
    assert!(from.y > to.y + 150.0, "south to north");
    let mut deck = false;
    let mut far = 0.0;
    while far <= from.distance(to) {
        let at = from + (to - from).normalized() * far;
        let cell = world.map.cell_at(at).expect("on the map");
        assert!(!world.map.is_solid(cell), "{cell}");
        deck |= world.map.kind(cell) == Some("deck");
        far += 4.0;
    }
    assert!(deck, "over the bridge");
}

#[test]
fn a_task_s_wave_comes_in_surges_and_is_not_held_till_the_task_is_done() {
    let mut world = crossing();
    world.waves.wave = world.waves.chapter_from + 1;
    let wizards = world.in_play().count() as u32;
    let whole = waves::size_of(&world.tuning.waves, world.waves.wave + 1, wizards);
    let mut events = Vec::new();
    objectives::start(&mut world, Task::Beacon, &mut events);
    let share = world.tuning.objectives.wave_share;
    assert!(share > 0.0 && share <= 1.0);
    assert_eq!(world.waves.size, (whole as f32 * share).round() as u32);
    assert!(world.waves.boss, "it comes in surges");
    assert!(!world.waves.last);
    assert!(events.contains(&Event::TaskSet { task: Task::Beacon }));
    // The map clear and none to come: the wave goes on, and a surge comes.
    stand(&mut world, 0, ASIDE);
    stand(&mut world, 1, ASIDE);
    world.zombies.clear();
    world.waves.to_come = 0;
    idle(&mut world, 5);
    assert_eq!(world.waves.phase, Phase::Wave);
    // By its own wait and share, not a boss's.
    let own = world.tuning.objectives.surge.clone();
    assert!(own.every > 0 && own.every < world.tuning.waves.surge.every);
    assert_eq!(world.waves.surge_in, own.every - 5);
    world.tuning.zombie.speed = 0.0;
    let events = idle(&mut world, own.every);
    let surge = ((whole as f32 * own.share).round() as u32).max(1);
    assert!(events.contains(&Event::Surge { zombies: surge }), "{events:?}");
    assert_eq!(world.waves.phase, Phase::Wave);
    // With none of its own, a boss's.
    world.tuning.objectives.surge.every = 0;
    let boss = world.tuning.waves.surge.clone();
    world.zombies.clear();
    world.waves.to_come = 0;
    world.waves.surge_in = 1;
    let events = idle(&mut world, 2);
    let surge = ((whole as f32 * boss.share).round() as u32).max(1);
    assert!(events.contains(&Event::Surge { zombies: surge }), "{events:?}");
    // One of the dead far off, standing, to be the last of the wave.
    scenarios::zombie_at(&mut world, Kind::Walker, vec2(380.0, 270.0));
    // The task done: no more come, and the wave is held once the map is clear.
    let hold = world.tuning.objectives.beacon_hold;
    world.objective.as_mut().expect("a task").held = hold - 1;
    let beacon = objectives::beacon_at(&world).expect("a beacon");
    stand(&mut world, 0, beacon + vec2(8.0, 0.0));
    let events = idle(&mut world, 2);
    assert!(events.contains(&Event::TaskDone { task: Task::Beacon }));
    assert!(!world.waves.boss);
    assert_eq!(world.waves.to_come, 0);
    world.zombies.clear();
    let events = idle(&mut world, 2);
    assert!(events.iter().any(|event| matches!(event, Event::WaveHeld { .. })));
    assert_eq!(world.waves.phase, Phase::Breather);
    assert!(world.objective.is_none(), "the task goes with its wave");
}

#[test]
fn the_beacon_is_lit_by_standing_on_the_hill() {
    let mut world = quiet(Task::Beacon);
    let tuning = world.tuning.objectives.clone();
    let beacon = objectives::beacon_at(&world).expect("a beacon");
    // Nobody by it: nothing.
    stand(&mut world, 0, ASIDE);
    stand(&mut world, 1, ASIDE);
    idle(&mut world, 60);
    assert_eq!(objective(&world).held, 0);
    assert_eq!(world.waves.phase, Phase::Wave, "not held with the task to do");
    // Under the hill's cliff, were that near enough: not up there.
    let below = vec2(beacon.x, beacon.y + 48.0);
    assert_eq!(heights::at(&world.map, below).high, 0);
    world.tuning.objectives.beacon_near = 60.0;
    stand(&mut world, 0, below);
    idle(&mut world, 60);
    assert_eq!(objective(&world).held, 0);
    world.tuning.objectives.beacon_near = tuning.beacon_near;
    // On the hill by it: a step a step, whoever stands there and however many.
    stand(&mut world, 0, beacon + vec2(10.0, 4.0));
    idle(&mut world, 100);
    assert_eq!(objective(&world).held, 100);
    stand(&mut world, 1, beacon + vec2(-10.0, 4.0));
    idle(&mut world, 100);
    assert_eq!(objective(&world).held, 200);
    assert_eq!(objectives::line(&world).expect("a line"), {
        let left = (tuning.beacon_hold - 200).div_ceil(60);
        format!("WAVE {}  LIGHT THE BEACON {left}S", world.waves.wave)
    });
    // Left alone it burns down, a step every `slip`.
    stand(&mut world, 0, ASIDE);
    stand(&mut world, 1, ASIDE);
    idle(&mut world, 100);
    assert_eq!(objective(&world).held, 200 - 100 / tuning.slip);
    // One who is down holds nothing.
    stand(&mut world, 0, beacon + vec2(10.0, 4.0));
    world.seats[0].wizard.down = true;
    world.seats[0].wizard.hearts = 0;
    let before = objective(&world).held;
    idle(&mut world, 20);
    assert!(objective(&world).held < before);
    world.seats[0].wizard.down = false;
    world.seats[0].wizard.hearts = 3;
    // Held to its whole: lit, and with the map clear the wave is held.
    let mut events = Vec::new();
    for _ in 0..tuning.beacon_hold + 10 {
        events.extend(idle(&mut world, 1));
        if world.waves.phase != Phase::Wave {
            break;
        }
    }
    assert!(events.contains(&Event::TaskDone { task: Task::Beacon }), "{events:?}");
    assert_eq!(world.waves.phase, Phase::Breather);
}

#[test]
fn each_gate_is_shut_at_its_winch_and_lets_none_in_after() {
    let mut world = quiet(Task::Gates);
    let tuning = world.tuning.objectives.clone();
    let winches = objectives::winches(&world);
    let runs = waves::gate_runs(&world.map);
    assert_eq!(objective(&world).gates, vec![0; winches.len()]);
    stand(&mut world, 1, ASIDE);
    // At the first winch, short of its whole: it slips back when left.
    stand(&mut world, 0, winches[0]);
    idle(&mut world, 100);
    assert_eq!(objective(&world).gates[0], 100);
    assert!(!objectives::shut(&world, 0));
    stand(&mut world, 0, ASIDE);
    idle(&mut world, 40);
    assert_eq!(objective(&world).gates[0], 100 - 40 / tuning.slip);
    // Held to its whole it shuts, and stays shut.
    stand(&mut world, 0, winches[0]);
    let events = idle(&mut world, tuning.gate_turn);
    assert!(events.contains(&Event::GateShut { gate: 0 }), "{events:?}");
    assert!(objectives::shut(&world, 0));
    stand(&mut world, 0, ASIDE);
    idle(&mut world, 60);
    assert!(objectives::shut(&world, 0));
    assert_eq!(objectives::gates_shut(&world), (1, winches.len()));
    assert_eq!(
        objectives::line(&world).expect("a line"),
        format!("WAVE {}  GATES SHUT 1 OF {}", world.waves.wave, winches.len())
    );
    // None comes in by it: the dead come at the others.
    let open = waves::open_cells(&world);
    assert_eq!(open.len(), world.map.spawns_of("gate").count() - runs[0].len());
    assert!(runs[0].iter().all(|cell| !open.contains(cell)));
    world.tuning.zombie.speed = 0.0;
    world.waves.to_come = 12;
    world.waves.gap = 1;
    idle(&mut world, 30);
    assert_eq!(world.zombies.len(), 12);
    for zombie in &world.zombies {
        let cell = world.map.cell_at(zombie.body.center()).expect("on the map");
        assert!(!runs[0].contains(&cell), "{cell}");
    }
    // The task's place is the nearest winch of a gate still open.
    let (place, near) = objectives::place(&world, winches[0]).expect("a place");
    assert_ne!(place, winches[0]);
    assert!(winches.contains(&place));
    assert_eq!(near, tuning.gate_near);
    // The rest shut: the task is done, and none is left to come.
    world.zombies.clear();
    world.waves.to_come = 40;
    world.waves.gap = 100_000;
    world.waves.next_in = 100_000;
    // One of the dead far off, standing, keeps the wave on.
    scenarios::zombie_at(&mut world, Kind::Walker, vec2(380.0, 270.0));
    let mut events = Vec::new();
    for winch in &winches[1..] {
        stand(&mut world, 0, *winch);
        events.extend(idle(&mut world, tuning.gate_turn));
    }
    assert!(events.contains(&Event::TaskDone { task: Task::Gates }), "{events:?}");
    assert!(objective(&world).done);
    assert_eq!(world.waves.to_come, 0);
    assert!(waves::open_cells(&world).is_empty());
    assert!(objectives::line(&world).is_none());
    // The map clear, the wave is held, and the gates open for the next.
    world.zombies.clear();
    idle(&mut world, 2);
    assert_eq!(world.waves.phase, Phase::Breather);
    assert_eq!(waves::open_cells(&world).len(), world.map.spawns_of("gate").count());
}

#[test]
fn the_cart_rolls_beside_a_wizard_and_stops_for_the_dead() {
    let mut world = quiet(Task::Cart);
    let tuning = world.tuning.objectives.clone();
    let (from, to) = objectives::road(&world).expect("a road");
    assert!(world.waves.last, "the crossing's last wave");
    assert_eq!(objectives::cart_at(&world), Some(from));
    // Nobody by it: it stands.
    stand(&mut world, 0, ASIDE);
    stand(&mut world, 1, ASIDE);
    idle(&mut world, 60);
    assert_eq!(objective(&world).rolled, 0.0);
    assert_eq!(world.waves.phase, Phase::Wave);
    // A wizard beside it: it rolls north at its speed.
    stand(&mut world, 0, from + vec2(12.0, 0.0));
    idle(&mut world, 60);
    let rolled = objective(&world).rolled;
    assert!((rolled - tuning.cart_speed).abs() < 0.01, "{rolled}");
    let cart = objectives::cart_at(&world).expect("a cart");
    assert!((cart.y - (from.y - rolled)).abs() < 0.01 && cart.x == from.x);
    // One of the dead at it: it stops, and rolls again when that is down.
    let at = cart + vec2(0.0, 4.0);
    let index = scenarios::zombie_at(&mut world, Kind::Walker, at);
    world.zombies[index].held = 100_000;
    world.seats[0].wizard.guard = 100_000;
    assert!(objectives::blocked(&world, cart, tuning.cart_block));
    idle(&mut world, 60);
    assert_eq!(objective(&world).rolled, rolled);
    world.zombies.clear();
    idle(&mut world, 60);
    assert!(objective(&world).rolled > rolled);
    assert_eq!(
        objectives::line(&world).expect("a line"),
        format!("WAVE {}  THE CART {}%", world.waves.wave, (objectives::share_done(&world) * 100.0) as u32)
    );
    // On the bridge, a wizard under it in the river is not beside it.
    let length = from.distance(to);
    world.objective.as_mut().expect("a task").rolled = length / 2.0;
    let cart = objectives::cart_at(&world).expect("a cart");
    assert_eq!(heights::at(&world.map, cart), heights::Level::UP, "on the deck");
    let wading = cart + vec2(30.0, 0.0);
    assert_eq!(world.map.kind(world.map.cell_at(wading).expect("on the map")), Some("river"));
    world.tuning.objectives.cart_near = 40.0;
    stand(&mut world, 0, wading);
    idle(&mut world, 30);
    assert_eq!(objective(&world).rolled, length / 2.0);
    world.tuning.objectives.cart_near = tuning.cart_near;
    stand(&mut world, 0, cart + vec2(8.0, 0.0));
    idle(&mut world, 30);
    assert!(objective(&world).rolled > length / 2.0);
}

#[test]
fn the_cart_over_the_river_is_the_dawn() {
    let mut world = quiet(Task::Cart);
    let (from, to) = objectives::road(&world).expect("a road");
    let won = world.waves.won;
    world.objective.as_mut().expect("a task").rolled = from.distance(to) - 0.2;
    stand(&mut world, 0, to + vec2(10.0, 4.0));
    stand(&mut world, 1, to + vec2(-10.0, 4.0));
    let at = to + vec2(60.0, 0.0);
    scenarios::zombie_at(&mut world, Kind::Walker, at);
    let events = idle(&mut world, 4);
    assert!(events.contains(&Event::TaskDone { task: Task::Cart }), "{events:?}");
    assert!(events.iter().any(|event| matches!(event, Event::WaveHeld { .. })));
    assert_eq!(world.waves.phase, Phase::Dawn);
    assert_eq!(world.waves.won, won + 1);
    assert!(world.zombies.is_empty(), "the dead fall with the dawn");
    assert!(!lich::due(&world));
    // After the dawn a new run, with no task left over.
    let dawn = world.waves.timer;
    idle(&mut world, dawn + 2);
    assert_eq!(world.chapter, chapters::FARM);
    assert!(world.objective.is_none());
    assert!(!world.waves.last);
}

#[test]
fn a_fall_ends_the_task_with_the_run() {
    let mut world = quiet(Task::Gates);
    world.tuning.wizard.lone_stands = 0;
    let winch = objectives::winches(&world)[0];
    stand(&mut world, 0, winch);
    idle(&mut world, 50);
    for seat in 0..2 {
        world.seats[seat].wizard.down = true;
        world.seats[seat].wizard.hearts = 0;
    }
    let events = idle(&mut world, 2);
    assert!(events.iter().any(|event| matches!(event, Event::Fallen { .. })));
    let fallen = world.waves.timer;
    idle(&mut world, fallen + 2);
    assert!(world.objective.is_none());
    assert_eq!(world.waves.wave, 0);
}

#[test]
fn the_starts_of_each_task_begin_its_wave() {
    for (start, task) in [("beacon", Task::Beacon), ("winches", Task::Gates), ("cart", Task::Cart)] {
        let tuning = Tuning {
            start: start.to_string(),
            ..Tuning::default()
        };
        let mut world = World::new(1, tuning);
        assert_eq!(world.chapter, chapters::CROSSING, "{start}");
        assert_eq!(objective(&world).task, task, "{start}");
        assert_eq!(world.waves.phase, Phase::Wave);
        let wave = world.waves.wave - world.waves.chapter_from;
        let want = match task {
            Task::Beacon => world.tuning.objectives.beacon_wave,
            Task::Gates => world.tuning.objectives.gates_wave,
            Task::Cart => world.tuning.chapters.crossing + 1,
        };
        assert_eq!(wave, want, "{start}");
        // It draws, with its task's marks, and steps.
        let mut list = DrawList::new();
        world.draw_seat(0, &mut list);
        idle(&mut world, 120);
        assert!(objectives::place(&world, Vec2::ZERO).is_some());
    }
}

#[test]
fn a_wave_with_a_task_steps_the_same_twice() {
    let play = |task: Task| {
        let mut world = crossing();
        let mut events = Vec::new();
        objectives::start(&mut world, task, &mut events);
        let place = objectives::place(&world, Vec2::ZERO).expect("a place").0;
        stand(&mut world, 0, place + vec2(6.0, 4.0));
        let mut held = inputs(2, Input::NONE);
        for step in 0..900u32 {
            held[1] = Input { left: step % 120 < 60, right: step % 120 >= 60, ..Input::NONE };
            run(&mut world, 1, held);
        }
        world
    };
    for task in [Task::Beacon, Task::Gates, Task::Cart] {
        let (a, b) = (play(task), play(task));
        assert!(a == b, "{task:?}");
        assert_eq!(a.objective.as_ref().map(|objective| objective.task), Some(task));
    }
}

/// Pictures of each task in the folder `SHOTS`, by day so they show.
#[test]
#[ignore]
fn pictures_of_the_objectives() {
    let Ok(folder) = std::env::var("SHOTS") else {
        println!("set SHOTS to a folder for the pictures");
        return;
    };
    std::fs::create_dir_all(&folder).unwrap();
    let shot = |world: &World, name: &str| {
        let assets = engine::assets::Assets::of::<World>().unwrap();
        let mut list = DrawList::new();
        world.draw_seat(0, &mut list);
        let frame = engine::rasterize_at(&list, assets, World::CANVAS_SIZE, engine::Overlay::Off);
        frame.write_png(format!("{folder}/{name}.png"), 4).unwrap();
    };
    for (task, name) in [(Task::Beacon, "beacon"), (Task::Gates, "winch"), (Task::Cart, "cart")] {
        let mut world = quiet(task);
        world.tuning.chapters.crossing_ambient = Color::hex(0xd0c8c0);
        let place = objectives::place(&world, vec2(220.0, 0.0)).expect("a place").0;
        stand(&mut world, 0, place + vec2(10.0, 6.0));
        stand(&mut world, 1, place + vec2(-12.0, 8.0));
        idle(&mut world, 30);
        shot(&world, &format!("objectives-{name}-begins"));
        idle(&mut world, 200);
        shot(&world, &format!("objectives-{name}"));
    }
    // By dusk, as it is played.
    let mut world = quiet(Task::Cart);
    let place = objectives::cart_at(&world).expect("a cart");
    stand(&mut world, 0, place + vec2(10.0, 6.0));
    idle(&mut world, 400);
    shot(&world, "objectives-cart-at-dusk");
}
