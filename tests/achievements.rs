//! The achievements (2026-12-25): the list, none in a new run, and each
//! earned by what its sentence says, by the seat that did it and not by
//! another, and not by what comes close to it.

use engine::prelude::*;
use wizards::achievements::{ACHIEVEMENTS, CHAINED, burning_in_chains};
use wizards::objectives::{self, Task};
use wizards::{Event, Kind, Phase, SEATS, Slot, Spell, Tuning, World, Zombie, chapters, controls, zombies};

const FALLEN: &str = "the run did not get there";

fn inputs(seats: usize) -> [Input; SEATS] {
    std::array::from_fn(|seat| if seat < seats { controls::IDLE } else { Input::AWAY })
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

/// `start` with two wizards in it.
fn from(start: &str) -> World {
    let mut world = World::new(1, Tuning { start: start.into(), ..Tuning::default() });
    run(&mut world, 1, inputs(2));
    world
}

/// `seats` wizards on the farm, whose first wave waits.
fn quiet(seats: usize) -> World {
    let mut tuning = Tuning::default().chapter_one();
    tuning.waves.first = 100_000;
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(seats));
    world
}

fn has(world: &World, seat: u32, name: &str) -> bool {
    assert!(ACHIEVEMENTS.iter().any(|one| one.name == name), "no achievement {name:?}");
    Earned::of(world, seat).held().any(|held| held == name)
}

/// The seats of the first two that hold `name`.
fn who(world: &World, name: &str) -> Vec<u32> {
    (0..2).filter(|&seat| has(world, seat, name)).collect()
}

/// A zombie of `kind` with its middle `offset` from seat 0's wizard, hard to
/// down; its place in the list.
fn put(world: &mut World, kind: Kind, offset: Vec2) -> usize {
    let center = world.seats[0].wizard.center() + offset;
    let cell = world.map.cell_at(center).expect("on the map");
    assert!(!world.map.is_solid(cell), "{offset:?} is in a fence");
    let id = world.ids.next_id();
    let mut zombie = Zombie::of(kind, &world.map, cell, id, 100_000, 0);
    zombie.body.x = (center.x - zombie.body.w as f32 / 2.0).round() as i32;
    zombie.body.y = (center.y - zombie.body.h as f32 / 2.0).round() as i32;
    world.zombies.push(zombie);
    world.zombies.len() - 1
}

/// The boss of the start `start` falls: the world a step or two after.
fn fell(start: &str, kind: Kind) -> World {
    let mut world = from(start);
    let boss = world.zombies.iter_mut().find(|zombie| zombie.kind == kind).expect("risen");
    boss.health = 1;
    boss.burn = 31;
    boss.burn_by = 1;
    run(&mut world, 32, inputs(2));
    world
}

/// Seat `seat`'s wizard down where seat 0 stands, a step short of standing.
fn nearly_up(world: &mut World, seat: usize) {
    let at = world.seats[0].wizard.body;
    let steps = world.tuning.wizard.revive_steps;
    let fallen = &mut world.seats[seat].wizard;
    fallen.body = at;
    fallen.hearts = 0;
    fallen.down = true;
    fallen.revive = steps - 1;
}

#[test]
fn the_list_is_the_owner_s_eighteen_the_last_hidden() {
    let names: Vec<_> = ACHIEVEMENTS.iter().map(|one| one.name).collect();
    assert_eq!(
        names,
        [
            "first_wave", "burnt_harvest", "first_ultimate", "butcher_down", "butcher_wall", "regent_down", "cart_home",
            "three_of_a_kind", "chained_fire", "helping_hand", "last_heart", "fire_and_ice", "six_kinds", "lich_down",
            "jailer_down", "witch_down", "never_down", "true_dawn"
        ]
    );
    let hidden: Vec<_> = ACHIEVEMENTS.iter().filter(|one| one.hidden).map(|one| one.name).collect();
    assert_eq!(hidden, ["true_dawn"]);
    let chained = ACHIEVEMENTS.iter().find(|one| one.name == "chained_fire").unwrap();
    assert!(chained.text.contains(&format!(" {CHAINED} ")), "{}", chained.text);
}

#[test]
fn no_seat_has_any_in_a_new_run_whatever_kits_are_dealt() {
    for seed in 0..200 {
        let mut world = World::new(seed, Tuning::default());
        for step in 0..3 {
            for seat in 0..SEATS as u32 {
                let held: Vec<_> = Earned::of(&world, seat).held().collect();
                assert!(held.is_empty(), "seed {seed} step {step} seat {seat}: {held:?}");
            }
            run(&mut world, 1, inputs(4));
        }
    }
}

#[test]
fn a_wave_held_is_every_seat_s() {
    let mut world = World::new(1, Tuning { start: "wave".into(), ..Tuning::default().chapter_one() });
    run(&mut world, 5, inputs(2));
    assert_eq!(world.waves.phase, Phase::Wave);
    assert_eq!(who(&world, "first_wave"), [0; 0]);
    world.waves.to_come = 0;
    world.zombies.clear();
    run(&mut world, 1, inputs(2));
    assert_eq!(who(&world, "first_wave"), [0, 1]);
}

#[test]
fn wheat_lit_is_whose_fire_it_was() {
    let mut world = quiet(2);
    let middles: Vec<Vec2> = (0..world.map.height())
        .flat_map(|row| (0..world.map.width()).map(move |col| Cell::new(col, row)))
        .map(|cell| world.map.cell_rect(cell).center())
        .collect();
    let wheat = middles.into_iter().find(|&at| {
        wizards::fields::ignite(&mut world, at, 1.0, 1);
        !world.fires.is_empty()
    });
    assert!(wheat.is_some(), "no wheat on the farm");
    run(&mut world, 30, inputs(2));
    assert_eq!(who(&world, "burnt_harvest"), [1]);
}

#[test]
fn an_ultimate_cast_is_its_caster_s() {
    let mut world = from("meteor");
    assert_eq!(who(&world, "first_ultimate"), [0; 0]);
    let mut held = inputs(2);
    controls::set(&mut held[0], controls::ULT, true);
    held[0].pointer = Some((180, 90));
    run(&mut world, 1, held);
    assert_eq!(who(&world, "first_ultimate"), [0]);
}

#[test]
fn each_boss_is_its_own_and_the_regent_is_no_butcher() {
    let bosses = ["butcher_down", "regent_down", "lich_down", "jailer_down", "witch_down", "true_dawn"];
    let after = |start, kind| -> Vec<&str> {
        let world = fell(start, kind);
        let held: Vec<_> = bosses.into_iter().filter(|name| has(&world, 0, name)).collect();
        // The team's: the one who stood by has them too.
        assert!(bosses.into_iter().all(|name| has(&world, 1, name) == held.contains(&name)), "{start}");
        held
    };
    assert_eq!(after("butcher", Kind::Butcher), ["butcher_down"]);
    assert_eq!(after("palace_boss", Kind::Regent), ["regent_down"]);
    let lich = after("lich", Kind::Lich);
    assert!(lich.contains(&"lich_down") && !lich.contains(&"true_dawn"), "{lich:?}");
    let jailer = after("warden", Kind::Jailer);
    assert!(jailer.contains(&"jailer_down") && !jailer.contains(&"lich_down"), "{jailer:?}");
    let witch = after("witch", Kind::Witch);
    assert!(witch.contains(&"witch_down") && !witch.contains(&"true_dawn"), "{witch:?}");
    let king = after("king", Kind::King);
    assert!(king.contains(&"true_dawn"), "{king:?}");
}

#[test]
fn a_boss_still_standing_is_nobody_s() {
    for (start, name) in [
        ("butcher", "butcher_down"),
        ("palace_boss", "regent_down"),
        ("lich", "lich_down"),
        ("warden", "jailer_down"),
        ("witch", "witch_down"),
        ("king", "true_dawn"),
    ] {
        assert_eq!(who(&from(start), name), [0; 0], "{start}");
    }
}

#[test]
fn a_run_kept_at_the_fen_has_the_lich_behind_it() {
    let mut world = fell("lich", Kind::Lich);
    for _ in 0..3_000 {
        if world.chapter == chapters::FEN {
            break;
        }
        run(&mut world, 1, inputs(2));
    }
    assert_eq!(world.chapter, chapters::FEN, "{FALLEN}");
    let kept = world.kept.clone().expect("the run is kept");
    let mut back = wizards::saving::load(World::new(2, Tuning::default()), &kept);
    run(&mut back, 1, inputs(1));
    assert!(has(&back, 0, "lich_down"));
    assert!(!has(&back, 0, "never_down") && !back.seats[0].never_down, "not played from wave 1");
}

#[test]
fn a_butcher_led_into_a_wall_is_who_it_charged_at_unless_it_hit_them() {
    let at_the_wall = |struck: u8, kind: Kind| {
        let mut world = quiet(2);
        let index = put(&mut world, kind, vec2(0.0, -60.0));
        let windup = world.tuning.zombie.charge.windup;
        let top = world.map.cell_rect(Cell::new(10, 1)).center();
        let zombie = &mut world.zombies[index];
        zombie.body.x = top.x as i32 - zombie.body.w / 2;
        zombie.body.y = top.y as i32 + 10;
        zombie.charge = windup;
        zombie.charge_way = vec2(0.0, -1.0);
        zombie.charge_on = 1;
        zombie.charge_struck = struck;
        assert_eq!(who(&world, "butcher_wall"), [0; 0], "before the wall");
        let events = run(&mut world, 20, inputs(2));
        assert!(kind != Kind::Butcher || events.contains(&Event::Slammed), "{events:?}");
        who(&world, "butcher_wall")
    };
    assert_eq!(at_the_wall(0, Kind::Butcher), [1]);
    // It threw the one it was after on the way; or the other, who does not
    // take it from them.
    assert_eq!(at_the_wall(0b10, Kind::Butcher), [0; 0]);
    assert_eq!(at_the_wall(0b01, Kind::Butcher), [1]);
    assert_eq!(at_the_wall(0, Kind::Rider), [0; 0]);
}

#[test]
fn the_cart_over_the_river_is_the_crossing_s_dawn() {
    let mut world = from("cart");
    assert_eq!(who(&world, "cart_home"), [0; 0]);
    assert_eq!(world.objective.as_ref().map(|objective| objective.task), Some(Task::Cart));
    let (from, to) = objectives::road(&world).expect("a road");
    world.objective.as_mut().unwrap().rolled = from.distance(to) - 0.2;
    world.zombies.clear();
    world.tuning.objectives.surge.every = 0;
    for (seat, x) in [(0, 10.0), (1, -10.0)] {
        let hearts = world.seats[seat].wizard.hearts;
        world.seats[seat].wizard = wizards::Wizard::new(to + vec2(x, 8.0), hearts);
    }
    run(&mut world, 4, inputs(2));
    assert_eq!(world.waves.phase, Phase::Dawn, "{FALLEN}");
    assert_eq!(who(&world, "cart_home"), [0, 1]);
    assert_eq!(who(&world, "jailer_down"), [0; 0]);
}

#[test]
fn three_of_a_kind_counts_open_slots_alone() {
    let mut world = quiet(2);
    let slots = |spells: [Spell; 4]| spells.map(Slot::of);
    world.seats[1].slots = slots([Spell::Firebolt, Spell::Pot, Spell::Frost, Spell::Breath]);
    assert_eq!(who(&world, "three_of_a_kind"), [0; 0], "the fourth is shut");
    world.seats[1].fourth = true;
    assert_eq!(who(&world, "three_of_a_kind"), [1]);
    world.seats[1].fourth = false;
    world.seats[1].slots = slots([Spell::Frost, Spell::Lance, Spell::Ward, Spell::Firebolt]);
    assert_eq!(who(&world, "three_of_a_kind"), [1]);
}

#[test]
fn chains_and_fire_count_for_whose_fire_it_is() {
    let mut world = quiet(2);
    let spells = &mut world.seats[0].slots;
    spells[1] = Slot::of(Spell::Chains);
    for index in 0..CHAINED {
        put(&mut world, Kind::Walker, vec2(50.0 + index as f32 * 3.0, 0.0));
    }
    let camera = wizards::view::camera_of(&world, 0);
    let to = world.zombies[2].body.center() + wizards::wizards::HAND - camera;
    let mut held = inputs(2);
    held[0].pointer = Some((to.x as i32, to.y as i32));
    controls::set(&mut held[0], controls::SLOT_2, true);
    run(&mut world, 1, held);
    let flight = world.tuning.spells.chains.flight;
    run(&mut world, flight + 12, inputs(2));
    assert!(world.zombies.iter().all(|zombie| zombie.held > 0), "seat 0's chains hold them");
    // Seat 1 burns all but one, then that one too.
    for index in 1..CHAINED {
        zombies::burn(&mut world, index, 120, 1);
    }
    run(&mut world, 1, inputs(2));
    assert_eq!(burning_in_chains(&world, 1), CHAINED - 1);
    assert_eq!(who(&world, "chained_fire"), [0; 0]);
    zombies::burn(&mut world, 0, 120, 1);
    run(&mut world, 1, inputs(2));
    assert_eq!(who(&world, "chained_fire"), [1]);
}

#[test]
fn a_friend_stood_up_is_the_helper_s_and_on_the_last_heart_too_if_it_was() {
    let mut world = quiet(3);
    nearly_up(&mut world, 1);
    // Seat 2 is far off.
    world.seats[2].wizard.body.x += 60;
    world.seats[2].wizard.hearts = 1;
    let events = run(&mut world, 1, inputs(3));
    assert!(events.contains(&Event::Revived { on: 1 }), "{events:?}");
    let now = |world: &World, name: &str| (0..3).filter(|&seat| has(world, seat, name)).collect::<Vec<_>>();
    assert_eq!(now(&world, "helping_hand"), [0]);
    assert_eq!(now(&world, "last_heart"), [0; 0], "seat 0 had all its hearts");

    let mut world = quiet(3);
    nearly_up(&mut world, 1);
    world.seats[0].wizard.hearts = 1;
    assert_eq!(now(&world, "last_heart"), [0; 0], "not up yet");
    run(&mut world, 1, inputs(3));
    assert_eq!(now(&world, "last_heart"), [0]);
    assert_eq!(now(&world, "helping_hand"), [0]);
}

#[test]
fn a_friend_stood_up_as_the_wave_ends_counts_the_last_heart_the_helper_had() {
    let mut world = World::new(1, Tuning { start: "wave".into(), ..Tuning::default().chapter_one() });
    run(&mut world, 2, inputs(2));
    assert_eq!(world.waves.phase, Phase::Wave);
    world.waves.to_come = 0;
    world.zombies.clear();
    nearly_up(&mut world, 1);
    world.seats[0].wizard.hearts = 1;
    let events = run(&mut world, 1, inputs(2));
    assert!(events.contains(&Event::Revived { on: 1 }), "{events:?}");
    assert_eq!(world.waves.phase, Phase::Breather, "{FALLEN}");
    assert!(world.seats[0].wizard.hearts > 1, "the wave held gives the hearts back");
    assert_eq!(who(&world, "last_heart"), [0]);
}

#[test]
fn who_takes_a_seat_after_a_helper_has_their_own_friend_to_stand_up() {
    let mut world = quiet(3);
    nearly_up(&mut world, 1);
    world.seats[0].wizard.hearts = 1;
    run(&mut world, 1, inputs(3));
    assert_eq!(who(&world, "helping_hand"), [0]);
    let mut held = inputs(3);
    held[0] = Input::AWAY;
    run(&mut world, 5, held);
    // The one who comes in finds neither held, and the tally of the run as
    // it was.
    run(&mut world, 1, inputs(3));
    assert!(world.seats[0].in_play());
    assert_eq!(who(&world, "helping_hand"), [0; 0]);
    assert_eq!(who(&world, "last_heart"), [0; 0]);
    assert_eq!(world.seats[0].stood_up, 1);
    nearly_up(&mut world, 1);
    run(&mut world, 1, inputs(3));
    assert_eq!(who(&world, "helping_hand"), [0]);
}

#[test]
fn a_wizard_alone_who_stands_up_by_themselves_helped_nobody() {
    let mut world = World::new(1, Tuning { start: "wave".into(), ..Tuning::default().chapter_one() });
    run(&mut world, 2, inputs(1));
    world.seats[0].wizard.hearts = 1;
    zombies::wound(&mut world, 0, Vec2::ZERO, &mut Vec::new());
    assert!(world.seats[0].wizard.down);
    for _ in 0..world.tuning.wizard.revive_steps + 2 {
        // Nothing comes near meanwhile.
        world.zombies.clear();
        run(&mut world, 1, inputs(1));
        assert_eq!(who(&world, "helping_hand"), [0; 0]);
        assert_eq!(who(&world, "last_heart"), [0; 0]);
    }
    assert!(!world.seats[0].wizard.down);
    assert_eq!(world.seats[0].wizard.hearts, wizards::wizards::STAND_UP_HEARTS);
}

/// Three wizards, seat 0's blizzard cast over a zombie beside it.
fn snowed() -> World {
    let mut world = quiet(3);
    world.seats[0].ultimate = Some(Spell::Blizzard);
    put(&mut world, Kind::Walker, vec2(40.0, 0.0));
    let mut held = inputs(3);
    controls::set(&mut held[0], controls::ULT, true);
    run(&mut world, 1, held);
    assert!(world.zombies[0].frozen > 0);
    world
}

#[test]
fn fire_and_ice_is_both_wizards_and_takes_two() {
    let who = |world: &World| (0..3).filter(|&seat| has(world, seat, "fire_and_ice")).collect::<Vec<_>>();
    let mut world = snowed();
    assert_eq!(who(&world), [0; 0], "frozen alone");
    // Its own fire on its own ice.
    zombies::burn(&mut world, 0, 60, 0);
    assert_eq!(who(&world), [0; 0], "one wizard's fire and ice");
    zombies::burn(&mut world, 0, 120, 1);
    run(&mut world, 1, inputs(3));
    assert_eq!(who(&world), [0, 1]);
    // Both hold a blizzard: whose snow it is tells.
    world.seats[1].ultimate = Some(Spell::Blizzard);
    assert_eq!(who(&world), [0, 1]);
    // Burning in the snow, and no longer frozen.
    world.zombies[0].frozen = 0;
    assert_eq!(who(&world), [0; 0]);
}

#[test]
fn a_blizzard_s_snow_lies_longer_than_its_ice_holds() {
    let tuning = Tuning::default();
    let (snow, whiteout) = (&tuning.spells.blizzard, tuning.masteries.whiteout);
    assert!(snow.snow_steps as f32 > snow.freeze as f32 * whiteout.max(1.0));
    assert!(tuning.masteries.hail_snow >= 1.0);
}

#[test]
fn all_six_kinds_take_the_spells_of_two_wizards_of_this_run() {
    let mut world = quiet(2);
    let hand = |spells: [Spell; 4]| spells.map(Slot::of);
    world.seats[0].slots = hand([Spell::Firebolt, Spell::Frost, Spell::Spark, Spell::Firebolt]);
    world.seats[1].slots = hand([Spell::Nova, Spell::Spikes, Spell::Nova, Spell::Nova]);
    assert_eq!(who(&world, "six_kinds"), [0; 0], "no wind");
    // A seat nobody has played brings nothing.
    world.seats[3].slots = hand([Spell::Gust; 4]);
    assert_eq!(who(&world, "six_kinds"), [0; 0]);
    world.seats[1].slots[2] = Slot::of(Spell::Gust);
    assert_eq!(who(&world, "six_kinds"), [0, 1]);
    // An ultimate counts as a spell in a slot does.
    world.seats[1].slots[1] = Slot::of(Spell::Nova);
    assert_eq!(who(&world, "six_kinds"), [0; 0]);
    world.seats[0].ultimate = Some(Spell::Quake);
    assert_eq!(who(&world, "six_kinds"), [0, 1]);
    // One who leaves after a pick leaves their kinds with the team; the kit
    // their empty seat is dealt as a run starts over is nobody's.
    world.waves.level = 1;
    world.seats[1].picked = 1;
    run(&mut world, 1, inputs(1));
    assert!(has(&world, 0, "six_kinds"));
    world.seats[1].picked = 0;
    assert!(world.seats[1].played);
    assert!(!has(&world, 0, "six_kinds"));
}

/// A run of three from its first wave, held at its start: seat 3 comes in
/// after it began.
fn begun() -> World {
    let mut tuning = Tuning { start: "wave".into(), ..Tuning::default().chapter_one() };
    tuning.waves.base = 0;
    tuning.waves.per_wizard = 0.0;
    let mut world = World::new(1, tuning);
    // In before wave 1, which waits a few steps.
    world.waves.timer = 5;
    run(&mut world, 4, inputs(3));
    assert_eq!(world.waves.wave, 0);
    assert!(world.seats.iter().all(|seat| !seat.never_down), "before the first wave");
    run(&mut world, 2, inputs(3));
    assert_eq!(world.waves.wave, 1, "{FALLEN}");
    world
}

/// The dawn, for `steps` yet.
fn dawn(world: &mut World, steps: u32) {
    world.waves.phase = Phase::Dawn;
    world.waves.timer = steps;
}

#[test]
fn never_down_is_who_played_from_the_first_wave_and_stayed_up_to_the_dawn() {
    let mut world = begun();
    let all = |world: &World| (0..SEATS as u32).filter(|&seat| has(world, seat, "never_down")).collect::<Vec<_>>();
    assert_eq!(world.seats.each_ref().map(|seat| seat.never_down), [true, true, true, false]);
    // Seat 1 goes down and is stood up; seat 2 leaves and comes back; seat 3
    // comes in late.
    world.seats[1].wizard.hearts = 1;
    zombies::wound(&mut world, 1, Vec2::ZERO, &mut Vec::new());
    let mut held = inputs(4);
    held[2] = Input::AWAY;
    run(&mut world, 3, held);
    run(&mut world, 200, inputs(4));
    assert_eq!(world.seats.each_ref().map(|seat| seat.never_down), [true, false, false, false]);
    assert_eq!(all(&world), [0; 0], "no dawn yet");
    dawn(&mut world, 100);
    assert_eq!(all(&world), [0]);
    // A heart lost is not a fall.
    world.seats[0].wizard.hearts = 3;
    zombies::wound(&mut world, 0, Vec2::ZERO, &mut Vec::new());
    assert_eq!(all(&world), [0]);
}

#[test]
fn a_run_that_starts_over_gives_everyone_there_another_try() {
    let mut world = begun();
    world.seats[1].never_down = false;
    world.chapter = chapters::CROSSING;
    dawn(&mut world, 2);
    run(&mut world, 3, inputs(3));
    assert_eq!(world.waves.phase, Phase::Lead, "a new run");
    assert!(world.seats.iter().all(|seat| !seat.never_down));
    world.waves.timer = 1;
    run(&mut world, 2, inputs(3));
    assert_eq!(world.waves.wave, 1);
    assert_eq!(world.seats.each_ref().map(|seat| seat.never_down), [true, true, true, false]);
}
