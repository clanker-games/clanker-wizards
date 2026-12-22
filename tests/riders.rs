//! The keep's changes of 2026-12-19: its third gate, the sally port behind
//! the tower, and its gates taking turns, two open at once; and the Hollow
//! Rider, one in the keep's wave before its last and three to six in its
//! last, which wheels round at a wizard with its lance lowered, gallops
//! through them bending after them, stumbles at a wall, and is unhorsed to
//! fight on as a bone knight.

use engine::prelude::*;
use wizards::rider::{self, Pass};
use wizards::{
    Event, Kind, Mastery, Phase, SEATS, Spell, Tuning, Wizard, World, chapters, waves, zombies,
};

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

fn from(start: &str) -> World {
    let tuning = Tuning {
        start: start.to_string(),
        ..Tuning::default()
    };
    World::new(1, tuning)
}

fn has(events: &[Event], want: &Event) -> bool {
    events.contains(want)
}

fn count(events: &[Event], pick: impl Fn(&Event) -> bool) -> usize {
    events.iter().filter(|event| pick(event)).count()
}

/// The keep two wizards just came into, its waves held through `held` of
/// its own and every pick of them taken, and a breather about to end.
fn keep_held(held: u32) -> World {
    let mut world = from("keep_gates");
    let wave = world.waves.chapter_from + held;
    world.waves.wave = wave;
    world.waves.held = wave;
    world.waves.level = wave;
    for seat in 0..SEATS {
        world.seats[seat].picked = wave;
    }
    // The ultimates and their masteries the town left them with.
    world.waves.butcher_down = true;
    for (seat, (spell, mastery)) in [
        (Spell::Meteor, Mastery::GreatMeteor),
        (Spell::Blizzard, Mastery::Whiteout),
    ]
    .into_iter()
    .enumerate()
    {
        world.seats[seat].ultimate = Some(spell);
        world.seats[seat].mastery = Some(mastery);
    }
    world.waves.phase = Phase::Breather;
    world.waves.timer = 1;
    world.waves.in_phase = 0;
    world
}

/// Seat `seat`'s wizard with its feet at `feet`.
fn stand_at(world: &mut World, seat: usize, feet: Vec2) {
    let cell = world.map.cell_at(feet - vec2(0.0, 2.0)).expect("on the map");
    assert!(!world.map.is_solid(cell), "{feet:?} is in a wall");
    let hearts = world.seats[seat].wizard.hearts;
    world.seats[seat].wizard = Wizard::new(feet, hearts);
}

/// The riders' wave with nothing on the map but one rider, its middle at
/// `at`, hard to down; no surges, no more riders to come, and seat 0 alone.
fn one_rider_at(at: Vec2) -> (World, usize) {
    let mut world = from("riders");
    run(&mut world, 1, inputs(1, Input::NONE));
    world.tuning.waves.surge.every = 0;
    world.waves.to_come = 0;
    world.waves.riders = 0;
    world.zombies.retain(|zombie| zombie.kind == Kind::Rider);
    world.zombies.truncate(1);
    let rider = &mut world.zombies[0];
    rider.health = 100_000;
    rider.charge_wait = 0;
    rider.body.x = (at.x - rider.body.w as f32 / 2.0).round() as i32;
    rider.body.y = (at.y - rider.body.h as f32 / 2.0).round() as i32;
    (world, 0)
}

/// A cell's middle in the keep's yard, south of the well, open all round.
const YARD: Vec2 = vec2(100.0, 186.0);

#[test]
fn the_keep_has_a_third_gate_and_its_gates_take_turns_two_at_once() {
    let mut world = from("keep_gates");
    world.tuning.waves.turns.every = 200;
    world.tuning.waves.turns.warn = 60;
    assert!(waves::turning(&world));
    let runs = waves::gate_runs(&world.map);
    assert_eq!(runs.len(), 3);
    run(&mut world, 2, inputs(2, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Wave);
    let open = waves::open_runs(&world);
    assert_eq!(open.len(), 2);
    let shut = (0..3).find(|run| !open.contains(run)).unwrap();
    // The dead come in only at the gates open.
    let mut seen: Vec<u32> = Vec::new();
    let mut came_at = vec![0u32; 3];
    let mut horn = None;
    for _ in 0..140 {
        let events = run(&mut world, 1, inputs(2, Input::NONE));
        for event in &events {
            if let Event::Horn { gate } = event {
                horn = Some(*gate);
            }
        }
        for zombie in &world.zombies {
            if seen.contains(&zombie.id) {
                continue;
            }
            seen.push(zombie.id);
            let at = zombie.body.center();
            let gate = (0..3)
                .find(|&run| {
                    runs[run]
                        .iter()
                        .any(|cell| world.map.cell_rect(*cell).center().distance(at) < 10.0)
                })
                .expect("it came in at a gate");
            came_at[gate] += 1;
        }
    }
    assert!(came_at[shut] == 0, "{came_at:?}, {shut} shut");
    assert!(open.iter().all(|run| came_at[*run] > 0), "{came_at:?}");
    // The horn sounded for the shut gate, `warn` steps before it opens.
    assert_eq!(horn, Some(shut as u32));
    assert_eq!(waves::opening(&world), Some((shut, open[0])));
    let events = run(&mut world, 60, inputs(2, Input::NONE));
    assert!(
        has(
            &events,
            &Event::GatesTurned {
                gate: shut as u32,
                shut: open[0] as u32
            }
        ),
        "{events:?}"
    );
    let now = waves::open_runs(&world);
    assert!(now.contains(&shut) && !now.contains(&open[0]), "{now:?}");
    assert_eq!(waves::opening(&world), None);
}

#[test]
fn each_wave_begins_at_a_gate_of_its_own() {
    let world = keep_held(0);
    let first = waves::open_runs(&world);
    let world = keep_held(1);
    let second = waves::open_runs(&world);
    assert_ne!(first, second);
}

#[test]
fn no_other_map_s_gates_turn_and_their_order_is_the_map_s() {
    let mut world = World::new(1, Tuning::default().chapter_one());
    for chapter in 0..chapters::CHAPTERS.len() as u32 {
        if chapter == chapters::KEEP {
            continue;
        }
        world.chapter = chapter;
        chapters::load(&mut world);
        assert!(!waves::turning(&world), "{}", chapters::chapter(&world).name);
        let cells: Vec<Cell> = world.map.spawns_of("gate").collect();
        assert_eq!(waves::open_cells(&world), cells);
    }
    // With `every` 0 the keep's are all open too.
    world.chapter = chapters::KEEP;
    chapters::load(&mut world);
    assert!(waves::turning(&world));
    world.tuning.waves.turns.every = 0;
    assert!(!waves::turning(&world));
    assert_eq!(waves::open_runs(&world).len(), 3);
}

#[test]
fn the_wave_before_the_last_brings_one_rider_at_the_first_gate_to_open() {
    let keep = Tuning::default().chapters.keep;
    let mut world = keep_held(keep - 2);
    let events = run(&mut world, 2, inputs(2, Input::NONE));
    assert!(events.iter().any(|event| matches!(event, Event::WaveStarted { .. })));
    assert!(!world.waves.boss, "an ordinary wave");
    assert_eq!(world.waves.riders, 1);
    assert_eq!(rider::on_horse(&world), 0);
    let every = world.tuning.waves.turns.every;
    let events = run(&mut world, every, inputs(2, Input::NONE));
    assert!(has(&events, &Event::RidersCame { riders: 1 }), "{events:?}");
    assert_eq!(world.waves.riders, 0);
    assert_eq!(rider::on_horse(&world), 1);
    // It came in at the gate that opened.
    let opened = events
        .iter()
        .find_map(|event| match event {
            Event::GatesTurned { gate, .. } => Some(*gate as usize),
            _ => None,
        })
        .unwrap();
    let cells = &waves::gate_runs(&world.map)[opened];
    let rider = world.zombies.iter().find(|zombie| zombie.kind == Kind::Rider).unwrap();
    let near = cells
        .iter()
        .map(|cell| world.map.cell_rect(*cell).center().distance(rider.body.center()))
        .fold(f32::INFINITY, f32::min);
    assert!(near < 24.0, "{near}");
    // The waves before it bring none.
    let mut world = keep_held(0);
    run(&mut world, 2, inputs(2, Input::NONE));
    assert_eq!(world.waves.riders, 0);
}

#[test]
fn the_last_wave_is_the_riders_two_now_and_two_at_each_gate_that_opens() {
    let keep = Tuning::default().chapters.keep;
    let mut world = keep_held(keep - 1);
    assert!(rider::due(&world));
    let events = run(&mut world, 2, inputs(2, Input::NONE));
    assert!(world.waves.boss && rider::riders_wave(&world));
    let riding = world.tuning.zombie.riding.clone();
    // Two wizards: four riders, two come now at the two gates open.
    assert_eq!(rider::last_riders(&world), riding.last[1]);
    assert_eq!(count(&events, |event| matches!(event, Event::RidersCame { .. })), 2);
    assert_eq!(rider::on_horse(&world), riding.first);
    assert_eq!(world.waves.riders, riding.last[1] - riding.first);
    let every = world.tuning.waves.turns.every;
    let events = run(&mut world, every, inputs(2, Input::NONE));
    assert!(has(&events, &Event::RidersCame { riders: riding.per_turn }), "{events:?}");
    assert_eq!(world.waves.riders, 0);
    assert_eq!(rider::on_horse(&world), riding.last[1]);
    // The count grows with the wizards: three alone, six for four.
    world.seats[1].here = false;
    assert_eq!(rider::last_riders(&world), 3);
    for seat in 1..SEATS {
        wizards::wizards::bring_in(&mut world, seat);
    }
    assert_eq!(rider::last_riders(&world), 6);
}

#[test]
fn a_rider_wheels_at_a_wizard_with_its_lance_down_then_gallops_through_them() {
    let (mut world, index) = one_rider_at(YARD);
    let tuning = world.tuning.zombie.riding.clone();
    stand_at(&mut world, 0, YARD + vec2(80.0, 2.0));
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(has(&events, &Event::Lowered { on: 0 }), "{events:?}");
    assert_eq!(world.zombies[index].pass(), Some(Pass::Wheel));
    // It wheels slowly round, and does not bite.
    let at = world.zombies[index].body.center();
    let events = run(&mut world, tuning.wheel - 2, inputs(1, Input::NONE));
    assert!(world.zombies[index].body.center().distance(at) < 30.0);
    assert!(!events.iter().any(|event| matches!(event, Event::Hurt { .. })));
    // Then gallops, and rides them down, once.
    let hearts = world.seats[0].wizard.hearts;
    let events = run(&mut world, 60, inputs(1, Input::NONE));
    assert!(has(&events, &Event::Galloped { on: 0 }), "{events:?}");
    assert!(has(&events, &Event::Trampled { on: 0 }), "{events:?}");
    assert_eq!(world.seats[0].wizard.hearts, hearts - 1);
    assert_eq!(count(&events, |event| matches!(event, Event::Hurt { .. })), 1);
    // It rides on past them.
    let wizard = world.seats[0].wizard.center();
    assert!(world.zombies[index].body.center().x > wizard.x, "it passed them");
}

#[test]
fn its_gallop_bends_after_a_wizard_who_walks_aside() {
    let (mut world, index) = one_rider_at(YARD);
    let tuning = world.tuning.zombie.riding.clone();
    stand_at(&mut world, 0, YARD + vec2(100.0, 2.0));
    run(&mut world, tuning.wheel + 4, inputs(1, Input::NONE));
    assert_eq!(world.zombies[index].pass(), Some(Pass::Gallop));
    let up = Input {
        up: true,
        ..Input::NONE
    };
    run(&mut world, 20, inputs(1, up));
    assert!(world.zombies[index].charge_way.y < -0.1, "{:?}", world.zombies[index].charge_way);
}

#[test]
fn a_dash_across_its_gallop_as_it_comes_is_never_ridden_down() {
    let (mut world, index) = one_rider_at(YARD);
    let tuning = world.tuning.zombie.riding.clone();
    stand_at(&mut world, 0, YARD + vec2(100.0, 2.0));
    run(&mut world, tuning.wheel + 2, inputs(1, Input::NONE));
    let hearts = world.seats[0].wizard.hearts;
    // Stand till it is close, then dash up across its way and walk on.
    let mut events = Vec::new();
    for _ in 0..60 {
        let near = world.zombies[index].body.center().distance(world.seats[0].wizard.center());
        if near < 22.0 {
            break;
        }
        events.extend(run(&mut world, 1, inputs(1, Input::NONE)));
    }
    let dash = Input {
        up: true,
        shift: true,
        ..Input::NONE
    };
    events.extend(run(&mut world, 1, inputs(1, dash)));
    let up = Input {
        up: true,
        ..Input::NONE
    };
    events.extend(run(&mut world, 40, inputs(1, up)));
    assert!(has(&events, &Event::Dashed { by: 0 }), "{events:?}");
    assert_eq!(world.seats[0].wizard.hearts, hearts, "{events:?}");
}

#[test]
fn a_wall_ahead_stumbles_it_and_a_stun_or_chains_end_its_pass() {
    // Galloping west at the yard's west wall.
    let (mut world, index) = one_rider_at(vec2(72.0, 186.0));
    stand_at(&mut world, 0, YARD + vec2(120.0, 2.0));
    let tuning = world.tuning.zombie.riding.clone();
    let zombie = &mut world.zombies[index];
    zombie.charge = tuning.wheel + 1;
    zombie.charge_ran = 1;
    zombie.charge_done = true;
    zombie.charge_way = vec2(-1.0, 0.0);
    let events = run(&mut world, 20, inputs(1, Input::NONE));
    assert!(has(&events, &Event::Stumbled), "{events:?}");
    assert!(world.zombies[index].stun > 0);
    assert_eq!(world.zombies[index].pass(), None);

    // A stun stops a gallop where it is.
    let (mut world, index) = one_rider_at(YARD);
    stand_at(&mut world, 0, YARD + vec2(100.0, 2.0));
    run(&mut world, tuning.wheel + 4, inputs(1, Input::NONE));
    assert_eq!(world.zombies[index].pass(), Some(Pass::Gallop));
    zombies::stun(&mut world, index, 60, 0.5);
    assert!(world.zombies[index].stun > 0, "a brute's share of it");
    run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(world.zombies[index].pass(), None);
    let at = world.zombies[index].body.center();
    run(&mut world, 5, inputs(1, Input::NONE));
    assert!(world.zombies[index].body.center().distance(at) < 1.5);

    // So do chains: a rider is no boss.
    let (mut world, index) = one_rider_at(YARD);
    stand_at(&mut world, 0, YARD + vec2(100.0, 2.0));
    run(&mut world, tuning.wheel + 4, inputs(1, Input::NONE));
    zombies::hold(&mut world, index, 60);
    run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(world.zombies[index].pass(), None);
    let at = world.zombies[index].body.center();
    run(&mut world, 5, inputs(1, Input::NONE));
    assert!(world.zombies[index].body.center().distance(at) < 1.5);
}

#[test]
fn brought_down_it_gets_up_on_foot_as_a_bone_knight() {
    let (mut world, index) = one_rider_at(YARD);
    stand_at(&mut world, 0, YARD + vec2(60.0, 30.0));
    let id = world.zombies[index].id;
    world.zombies[index].health = 3;
    zombies::hurt(&mut world, index, 10, 0);
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(has(&events, &Event::Unhorsed { by: 0 }), "{events:?}");
    let zombie = world.zombies.iter().find(|zombie| zombie.id == id).expect("still there");
    assert_eq!(zombie.kind, Kind::Knight);
    let knight = waves::health_of(&world.tuning, world.waves.wave, Kind::Knight) as f32;
    let foot = (knight * world.tuning.zombie.riding.foot_health).round() as u32;
    assert_eq!(zombie.health, foot);
    assert!(!events.iter().any(|event| matches!(event, Event::ZombieDown { .. })));
}

#[test]
fn the_riders_wave_surges_till_the_last_is_unhorsed_then_is_held_when_clear() {
    let mut world = from("riders");
    run(&mut world, 1, inputs(2, Input::NONE));
    // Its push thinned out, the surges come.
    world.zombies.retain(|zombie| zombie.kind == Kind::Rider);
    world.waves.to_come = 0;
    let every = world.tuning.waves.surge.every;
    let events = run(&mut world, every + 1, inputs(2, Input::NONE));
    assert!(events.iter().any(|event| matches!(event, Event::Surge { .. })), "surges");
    assert!(world.waves.boss);
    // Every rider brought down, and none to come.
    world.waves.riders = 0;
    for zombie in &mut world.zombies {
        if zombie.kind == Kind::Rider {
            zombie.health = 0;
        }
    }
    let events = run(&mut world, 2, inputs(2, Input::NONE));
    assert!(has(&events, &Event::RidersDown), "{events:?}");
    assert!(!world.waves.boss);
    assert_eq!(world.waves.phase, Phase::Wave, "the dead on foot fight on");
    assert!(world.zombies.iter().any(|zombie| zombie.kind == Kind::Knight));
    // The rest down, the wave is held and the way down opens after.
    for zombie in &mut world.zombies {
        zombie.health = 0;
    }
    world.waves.to_come = 0;
    let events = run(&mut world, 2, inputs(2, Input::NONE));
    assert!(events.iter().any(|event| matches!(event, Event::WaveHeld { .. })), "{events:?}");
    assert_eq!(world.waves.phase, Phase::Breather);
    assert!(chapters::done(&world));
}

#[test]
fn the_keep_draws_its_barred_gate_the_horn_s_gate_and_a_rider_s_lane() {
    let mut world = from("keep_gates");
    world.tuning.waves.turns.every = 200;
    world.tuning.waves.turns.warn = 60;
    run(&mut world, 150, inputs(2, Input::NONE));
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    assert!(list.tagged("gate").count() > 0, "a barred gate");
    // Only the gate whose horn sounded is marked.
    assert!(waves::opening(&world).is_some());
    let marks: Vec<u32> = list.tagged("gate_warn").map(|command| command.tag.unwrap().id).collect();
    let (opening, _) = waves::opening(&world).unwrap();
    assert!(!marks.is_empty() && marks.iter().all(|gate| *gate == opening as u32), "{marks:?}");

    let (mut world, index) = one_rider_at(YARD);
    stand_at(&mut world, 0, YARD + vec2(80.0, 2.0));
    run(&mut world, 10, inputs(1, Input::NONE));
    assert_eq!(world.zombies[index].pass(), Some(Pass::Wheel));
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    assert!(list.tagged("ride_lane").count() > 0);
    run(&mut world, 40, inputs(1, Input::NONE));
    assert_eq!(world.zombies[index].pass(), Some(Pass::Gallop));
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    assert!(list.tagged("ride_dust").count() > 0);
}

#[test]
fn a_run_through_the_riders_wave_checks_and_restores() {
    let mut world = from("riders");
    let mut held = inputs(2, Input::NONE);
    wizards::controls::set(&mut held[0], wizards::controls::SLOT_1, true);
    held[1].up = true;
    for step in 0..900 {
        let mut again = world.clone();
        world.step_players(&held, &mut Vec::new());
        again.step_players(&held, &mut Vec::new());
        assert_eq!(world, again, "step {step}");
        if let Err(problem) = world.check_invariants() {
            panic!("step {step}: {problem}");
        }
    }
}

/// Seat 0's picture of `world` as a PNG in `folder`, named `name`.
fn shot(world: &World, folder: &str, name: &str) {
    let assets = engine::assets::Assets::of::<World>().unwrap();
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    let frame = engine::rasterize_at(&list, assets, World::CANVAS_SIZE, engine::Overlay::Off);
    frame.write_png(format!("{folder}/{name}.png"), 2).unwrap();
}

/// Pictures in the folder `SHOTS`: a rider wheeling with its lance down and
/// its lane shown, then galloping; the keep with a gate barred and the
/// horn's gate marked; and the riders' wave a while in.
#[test]
#[ignore]
fn pictures_of_the_riders() {
    let folder = std::env::var("SHOTS").unwrap_or_else(|_| "out/shots".into());
    std::fs::create_dir_all(&folder).unwrap();
    let (mut world, _) = one_rider_at(YARD);
    // Past the banner.
    world.waves.in_phase = 200;
    stand_at(&mut world, 0, YARD + vec2(90.0, -20.0));
    run(&mut world, 24, inputs(1, Input::NONE));
    shot(&world, &folder, "rider-wheel");
    run(&mut world, 34, inputs(1, Input::NONE));
    shot(&world, &folder, "rider-gallop");
    let mut world = from("keep_gates");
    world.tuning.waves.turns.every = 400;
    world.tuning.waves.turns.warn = 120;
    run(&mut world, 300, inputs(2, Input::NONE));
    shot(&world, &folder, "keep-gates");
    let mut world = from("riders");
    run(&mut world, 600, inputs(2, Input::NONE));
    shot(&world, &folder, "riders-wave");
}
