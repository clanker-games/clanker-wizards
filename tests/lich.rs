//! The lich: the crypt's held waves bring it to its slab, it stands off and
//! casts hexes that wound, it raises the dead where they fell, it does not
//! come when the crypt has no end, and when it goes down the dead fall with
//! it, the run ends in the dawn, and a new run starts at the farm.

use engine::prelude::*;
use wizards::lich::{self, Hex};
use wizards::{Event, Kind, Phase, SEATS, Tuning, World, zombies};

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

fn starting(start: &str) -> World {
    let tuning = Tuning {
        start: start.into(),
        ..Tuning::default().chapter_one()
    };
    World::new(1, tuning)
}

/// Two wizards in the crypt, its waves held and every pick taken, its last
/// breather about to end.
fn crypt_held(tuning: Tuning) -> World {
    let tuning = Tuning {
        start: "crypt_in".into(),
        ..tuning
    };
    let mut world = World::new(1, tuning);
    let held = world.waves.chapter_from + world.tuning.chapters.crypt;
    world.waves.wave = held;
    world.waves.held = held;
    world.waves.level = held;
    for seat in 0..SEATS {
        world.seats[seat].picked = held;
    }
    world.waves.phase = Phase::Breather;
    world.waves.timer = 1;
    world.waves.in_phase = world.tuning.picks.hold;
    world
}

fn lich_index(world: &World) -> usize {
    (world.zombies.iter())
        .position(|zombie| zombie.kind == Kind::Lich)
        .expect("the lich is on the map")
}

#[test]
fn the_crypt_holds_three_waves_and_then_the_lich_rises_at_its_slab() {
    let tuning = Tuning::default().chapter_one();
    assert_eq!(tuning.chapters.crypt, 3);
    let mut world = crypt_held(tuning);
    let slab = world.map.spawns_of("lich").next().expect("a lich's cell");
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(events.contains(&Event::LichRose), "{events:?}");
    assert_eq!(world.waves.phase, Phase::Wave);
    assert!(world.waves.last);
    let lich = &world.zombies[lich_index(&world)];
    assert!(
        world
            .map
            .cell_rect(slab)
            .center()
            .distance(lich.body.center())
            < 8.0
    );
    let walker = wizards::waves::health_of(&world.tuning, world.waves.wave, Kind::Walker);
    assert!(
        lich.health >= walker * 20,
        "{} against {walker}",
        lich.health
    );
    // The run is fifteen waves, as design.md has it.
    assert_eq!(world.waves.wave, 15);
}

#[test]
fn with_no_end_to_the_crypt_no_lich_comes() {
    let mut tuning = Tuning::default().chapter_one();
    tuning.chapters.crypt = 0;
    let mut world = crypt_held(tuning);
    world.waves.wave += 3;
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(!events.contains(&Event::LichRose));
    assert_eq!(world.waves.phase, Phase::Wave);
    assert!(!world.waves.last);
    assert!(world.zombies.iter().all(|zombie| zombie.kind != Kind::Lich));
}

#[test]
fn the_lich_stands_off_and_its_hexes_wound_a_wizard_who_stands_still() {
    let mut world = starting("lich");
    let events = run(&mut world, 480, inputs(2, Input::NONE));
    let hexed = events.iter().filter(|e| **e == Event::Hexed).count();
    assert!(hexed >= 3, "{hexed} casts");
    assert!(
        events.iter().any(|e| matches!(e, Event::Hurt { .. })),
        "a hex wounds"
    );
    // It stands where it casts, out of a bite's reach of the nearest.
    let lich = &world.zombies[lich_index(&world)];
    let nearest = (world.seats.iter())
        .filter(|seat| seat.in_play())
        .map(|seat| seat.wizard.center().distance(lich.body.center()))
        .fold(f32::INFINITY, f32::min);
    assert!(nearest > 40.0, "{nearest}");
}

#[test]
fn a_hex_fades_at_a_wall_and_at_the_end_of_its_flight() {
    let mut world = starting("lich");
    let at = world.zombies[lich_index(&world)].body.center();
    world.hexes.clear();
    world.hexes.push(Hex {
        id: 90_000,
        pos: at,
        vel: vec2(0.0, 200.0),
        age: 0,
        up: 0,
    });
    world.hexes.push(Hex {
        id: 90_001,
        pos: at,
        vel: Vec2::ZERO,
        age: world.tuning.zombie.cast.hex_life - 2,
        up: 0,
    });
    let index = lich_index(&world);
    world.zombies[index].spit = 10_000;
    run(&mut world, 60, inputs(2, Input::NONE));
    assert!(world.hexes.is_empty(), "{:?}", world.hexes);
}

#[test]
fn the_lich_raises_the_newest_of_the_dead_where_they_fell() {
    let mut world = starting("lich");
    let index = lich_index(&world);
    let at = world.zombies[index].feet();
    let graves: Vec<Vec2> = (0..6)
        .map(|n| at + vec2(-20.0 + 8.0 * n as f32, -24.0))
        .collect();
    world.graves = graves.clone();
    world.zombies[index].raise = 1;
    world.waves.to_come = 0;
    let before = world.zombies.len();
    let events = run(&mut world, 2, inputs(2, Input::NONE));
    let raise = world.tuning.zombie.cast.raise;
    assert!(
        events.contains(&Event::Raised { dead: raise }),
        "{events:?}"
    );
    assert_eq!(world.zombies.len(), before + raise as usize);
    assert_eq!(world.graves, graves[..graves.len() - raise as usize]);
    let newest = graves[graves.len() - 1];
    assert!(
        (world.zombies.iter())
            .any(|zombie| zombie.kind == Kind::Walker && zombie.feet().distance(newest) < 3.0),
        "a walker stands where the newest fell"
    );
}

#[test]
fn a_zombie_that_falls_leaves_a_grave_and_the_lich_none() {
    let mut world = starting("lich");
    let index = lich_index(&world);
    world.zombies[index].spit = 10_000;
    world.graves.clear();
    let id = world.ids.next_id();
    let cell = world.map.spawns_of("gate").next().unwrap();
    let mut dead = wizards::Zombie::at(&world.map, cell, id, 1, 0);
    dead.health = 0;
    dead.last_by = 1;
    let before = world.seats[1].downed;
    let feet = dead.feet();
    world.zombies.push(dead);
    run(&mut world, 1, inputs(2, Input::NONE));
    assert_eq!(world.graves, vec![feet]);
    assert_eq!(world.seats[1].downed, before + 1, "seat 1 is counted it");
}

#[test]
fn spells_do_not_throw_the_lich() {
    let mut world = starting("lich");
    let index = lich_index(&world);
    world.zombies[index].knock = vec2(400.0, 0.0);
    let before = world.zombies[index].body.center();
    run(&mut world, 1, inputs(2, Input::NONE));
    let after = world.zombies[lich_index(&world)].body.center();
    assert!(after.distance(before) < 1.0, "{before:?} to {after:?}");
}

#[test]
fn the_lich_down_takes_the_dead_with_it_and_the_dawn_comes_then_a_new_run() {
    // With no second act, as the run was before 2026-12-16; the step into
    // the fen is `tests/act_two.rs`'s.
    let mut tuning = Tuning {
        start: "lich".into(),
        ..Tuning::default().chapter_one()
    };
    tuning.chapters.fen = 0;
    let mut world = World::new(1, tuning);
    run(&mut world, 200, inputs(2, Input::NONE));
    assert!(world.zombies.len() > 1, "the wave has come in");
    let index = lich_index(&world);
    let before = world.seats[1].downed;
    zombies::hurt(&mut world, index, 1_000_000, 1);
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(events.contains(&Event::LichDown), "{events:?}");
    assert!(
        (events.iter()).any(|e| matches!(e, Event::ZombieDown { by: 1, .. })),
        "seat 1 is told it struck the lich down"
    );
    assert_eq!(world.waves.phase, Phase::Dawn);
    assert_eq!(
        world.seats[1].downed,
        before + 1,
        "the lich, and not its dead"
    );
    assert!(world.zombies.is_empty() && world.hexes.is_empty() && world.biles.is_empty());
    assert_eq!(world.waves.won, 1);
    assert_eq!(world.waves.to_come, 0);
    assert!(
        world
            .seats
            .iter()
            .filter(|s| s.in_play())
            .all(|s| !s.wizard.down)
    );
    // The dark lifts.
    let dark = world.tuning.chapters.crypt_ambient;
    run(&mut world, 300, inputs(2, Input::NONE));
    assert_eq!(
        wizards::chapters::ambient(&world),
        world.tuning.chapters.dawn_ambient
    );
    assert_ne!(dark, world.tuning.chapters.dawn_ambient);
    assert!(world.zombies.is_empty(), "no wave in the dawn");
    let dawn = world.tuning.zombie.cast.dawn;
    run(&mut world, dawn - 300, inputs(2, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Lead);
    assert_eq!(world.chapter, 0);
    assert_eq!(world.waves.wave, 0);
    assert!(!world.waves.last);
    assert_eq!(wizards::chapters::chapter(&world).name, "THE FARM");
    assert!(
        world.seats.iter().all(|seat| seat.downed == 0),
        "a new run's count"
    );
}

#[test]
fn a_fall_in_the_lich_s_wave_starts_the_run_again_at_the_farm() {
    let mut world = starting("lich");
    for seat in 0..2 {
        world.seats[seat].wizard.hearts = 0;
        world.seats[seat].wizard.down = true;
    }
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(events.iter().any(|e| matches!(e, Event::Fallen { .. })));
    let fallen = world.tuning.waves.fallen;
    run(&mut world, fallen, inputs(2, Input::NONE));
    assert_eq!(world.chapter, 0);
    assert!(!world.waves.last);
    assert!(world.hexes.is_empty() && world.graves.is_empty());
    assert!(world.zombies.iter().all(|zombie| zombie.kind != Kind::Lich));
}

#[test]
fn the_lich_casts_from_its_staff_on_the_side_it_faces() {
    let mut world = starting("lich");
    let index = lich_index(&world);
    world.zombies[index].facing_left = false;
    let right = lich::staff_tip(&world.zombies[index]);
    world.zombies[index].facing_left = true;
    let left = lich::staff_tip(&world.zombies[index]);
    let feet = world.zombies[index].feet();
    assert!(right.x < feet.x && left.x > feet.x);
    assert!(right.y < feet.y - 10.0);
}

#[test]
fn a_hex_s_core_is_drawn_over_the_glow_with_a_dark_rim() {
    let mut world = starting("lich");
    let at = world.zombies[lich_index(&world)].body.center();
    world.hexes.clear();
    world.hexes.push(Hex {
        id: 90_000,
        pos: at,
        vel: vec2(0.0, 60.0),
        age: 0,
        up: 0,
    });
    let mut list = DrawList::new();
    world.draw(&mut list);
    let tagged_at = |kind: &str| {
        list.commands()
            .iter()
            .position(|command| command.tag.is_some_and(|tag| tag.kind == kind))
    };
    // Its halo glows with the spells; its core comes after, over the bloom.
    let halo = tagged_at("hex").expect("a halo");
    let glow = tagged_at("glow").expect("the glow layer");
    let core = tagged_at("hex_core").expect("a core");
    assert!(halo < glow && glow < core, "{halo} {glow} {core}");
    // A dark rim, a violet disc and a pale middle.
    assert_eq!(list.tagged("hex_core").count(), 3);
}

#[test]
fn the_lich_s_wave_is_its_share_of_a_whole_wave() {
    let whole = |share: f32| {
        let mut tuning = Tuning::default().chapter_one();
        tuning.zombie.cast.wave_share = share;
        let mut world = crypt_held(tuning);
        let events = run(&mut world, 1, inputs(2, Input::NONE));
        let told = events.iter().find_map(|event| match event {
            Event::WaveStarted { zombies, .. } => Some(*zombies),
            _ => None,
        });
        assert!(events.contains(&Event::LichRose));
        assert_eq!(told, Some(world.waves.size), "the wave is told its size");
        world.waves.size
    };
    let mut world = crypt_held(Tuning::default().chapter_one());
    run(&mut world, 1, inputs(2, Input::NONE));
    let wizards = world.in_play().count() as u32;
    let full = wizards::waves::size_of(&world.tuning.waves, world.waves.wave, wizards);
    assert_eq!(whole(1.0), full, "the whole wave as tuned");
    assert_eq!(whole(0.5), (full as f32 * 0.5).round() as u32);
    // None comes with it but the lich: its wave goes on while it stands, and
    // ends in the dawn when it is down.
    let mut tuning = Tuning::default().chapter_one();
    tuning.zombie.cast.wave_share = 0.0;
    let mut world = crypt_held(tuning);
    run(&mut world, 120, inputs(2, Input::NONE));
    assert_eq!(world.waves.size, 0);
    assert_eq!(
        (world.waves.to_come, world.waves.came),
        (0, 0),
        "none but the lich"
    );
    assert_eq!(
        world.waves.phase,
        Phase::Wave,
        "its wave goes on while it stands"
    );
    let index = lich_index(&world);
    world.zombies[index].health = 1;
    world.zombies[index].burn = 31;
    let events = run(&mut world, 3, inputs(2, Input::NONE));
    assert!(events.contains(&Event::LichDown), "{events:?}");
    assert_eq!(world.waves.phase, Phase::Dawn);
}

/// The crypt's last wave with nothing walking: every kind stands where it
/// comes in, so the wizards are never reached and the wave goes on.
fn crypt_held_still(mut tuning: Tuning) -> World {
    tuning.zombie.speed = 0.0;
    for kind in [
        &mut tuning.zombie.runner,
        &mut tuning.zombie.brute,
        &mut tuning.zombie.spitter,
        &mut tuning.zombie.knight,
        &mut tuning.zombie.lich,
        &mut tuning.zombie.bloater,
        &mut tuning.zombie.archer,
        &mut tuning.zombie.wraith,
    ] {
        kind.speed = 0.0;
    }
    tuning.zombie.bow.range = 0.0;
    tuning.zombie.lunge.most = 0;
    tuning.zombie.cast.raise = 0;
    crypt_held(tuning)
}

fn surges(events: &[Event]) -> Vec<u32> {
    (events.iter())
        .filter_map(|event| match event {
            Event::Surge { zombies } => Some(*zombies),
            _ => None,
        })
        .collect()
}

#[test]
fn the_lich_s_wave_comes_in_surges_till_it_falls() {
    let mut world = crypt_held_still(Tuning::default().chapter_one());
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(events.contains(&Event::LichRose));
    let surge = world.tuning.waves.surge.clone();
    let wizards = world.in_play().count() as u32;
    let whole = wizards::waves::size_of(&world.tuning.waves, world.waves.wave, wizards) as f32;
    let push = world.waves.size;
    assert_eq!(
        push,
        (whole * world.tuning.zombie.cast.wave_share).round() as u32,
        "a push as it rises"
    );
    assert!(push > 0 && (push as f32) < whole / 2.0, "{push} of {whole}");
    assert!(world.waves.boss);
    // Nothing more till the wait is out, then a surge of its share.
    let events = run(&mut world, surge.every - 2, inputs(2, Input::NONE));
    assert!(surges(&events).is_empty(), "{:?}", surges(&events));
    let events = run(&mut world, 2, inputs(2, Input::NONE));
    let share = (whole * surge.share).round() as u32;
    assert_eq!(surges(&events), vec![share]);
    assert_eq!(world.waves.size, push + share);
    // Surge after surge, never more on the map and to come than the most.
    let most = (whole * surge.most).round() as usize;
    for _ in 0..8 {
        let events = run(&mut world, surge.every, inputs(2, Input::NONE));
        let on = world.zombies.len() - 1 + world.waves.to_come as usize;
        assert!(on <= most, "{on} past {most}");
        assert!(surges(&events).iter().all(|&zombies| zombies <= share));
    }
    assert_eq!(world.zombies.len() - 1 + world.waves.to_come as usize, most);
    // At the most, none come.
    let events = run(&mut world, surge.every, inputs(2, Input::NONE));
    assert!(surges(&events).is_empty());
    // When it falls the surges end with the wave.
    let index = lich_index(&world);
    world.zombies[index].health = 1;
    world.zombies[index].burn = 31;
    let events = run(&mut world, 3, inputs(2, Input::NONE));
    assert!(events.contains(&Event::LichDown));
    assert!(!world.waves.boss);
    let events = run(&mut world, surge.every + 1, inputs(2, Input::NONE));
    assert!(surges(&events).is_empty());
    assert!(world.zombies.is_empty());
}

#[test]
fn a_tuning_from_before_surges_brings_none() {
    let mut tuning = Tuning::default().chapter_one();
    tuning.waves.surge = Default::default();
    let mut world = crypt_held_still(tuning);
    let events = run(&mut world, 2000, inputs(2, Input::NONE));
    assert!(surges(&events).is_empty());
}
