//! The butcher, the town's boss: it comes in the town's last wave, lowers
//! its head at a wizard it can see and charges through where they stood,
//! throwing them, is dazed by a wall it runs into, slams the ground round a
//! wizard who comes close, and when it falls the rest fall with it, the wave
//! is held, and each wizard is dealt the masteries of its ultimate.

use wizards::controls;
use engine::prelude::*;
use wizards::butcher::{self, Charge};
use wizards::picks::{Choice, PANELS};
use wizards::{Event, Kind, Mastery, Phase, SEATS, Spell, Tuning, World, Zombie};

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

/// Seat 0 alone on the farm, whose first wave waits for as long as a test
/// needs.
fn quiet() -> World {
    let mut tuning = as_before();
    tuning.waves.first = 100_000;
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));
    world
}

/// A butcher with its middle `offset` from seat 0's wizard, hard to down;
/// its place in the list.
fn butcher_at(world: &mut World, offset: Vec2) -> usize {
    let center = world.seats[0].wizard.center() + offset;
    let cell = world.map.cell_at(center).expect("on the map");
    assert!(!world.map.is_solid(cell), "{offset:?} is in a fence");
    let id = world.ids.next_id();
    let mut zombie = Zombie::of(Kind::Butcher, &world.map, cell, id, 100_000, 0);
    zombie.body.x = (center.x - zombie.body.w as f32 / 2.0).round() as i32;
    zombie.body.y = (center.y - zombie.body.h as f32 / 2.0).round() as i32;
    world.zombies.push(zombie);
    world.zombies.len() - 1
}

fn has(events: &[Event], want: &Event) -> bool {
    events.contains(want)
}

#[test]
fn it_lowers_its_head_standing_then_charges_through_the_wizard() {
    let mut world = quiet();
    let tuning = world.tuning.zombie.charge.clone();
    let index = butcher_at(&mut world, vec2(-70.0, 0.0));
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(has(&events, &Event::HeadDown { on: 0 }), "{events:?}");
    let at = world.zombies[index].body.center();
    // Its head down, it stands.
    let events = run(&mut world, tuning.windup - 2, inputs(1, Input::NONE));
    assert_eq!(world.zombies[index].body.center(), at);
    assert_eq!(
        world.zombies[index].charging(&tuning),
        Some(Charge::Windup)
    );
    assert!(!events.iter().any(|event| matches!(event, Event::Hurt { .. })));
    // Then it runs at where they stand, and throws them.
    let hearts = world.seats[0].wizard.hearts;
    let events = run(&mut world, 30, inputs(1, Input::NONE));
    assert!(has(&events, &Event::Charged), "{events:?}");
    assert_eq!(world.seats[0].wizard.hearts, hearts - 1);
    assert!(world.zombies[index].body.center().x > at.x + 40.0);
    // It throws each once a charge, and stands after.
    let events = run(&mut world, tuning.steps + tuning.rest, inputs(1, Input::NONE));
    let hurts = events
        .iter()
        .filter(|event| matches!(event, Event::Hurt { .. }))
        .count();
    assert!(hurts <= 1, "{events:?}");
}

#[test]
fn a_dash_out_of_its_lane_as_it_sets_off_is_never_hit() {
    let mut world = quiet();
    let tuning = world.tuning.zombie.charge.clone();
    butcher_at(&mut world, vec2(-70.0, 0.0));
    run(&mut world, tuning.windup - 4, inputs(1, Input::NONE));
    let hearts = world.seats[0].wizard.hearts;
    // Up and out of its lane with a dash, then on up out of its way.
    let dash = Input {
        up: true,
        shift: true,
        ..Input::NONE
    };
    run(&mut world, 1, inputs(1, dash));
    let up = Input {
        up: true,
        ..Input::NONE
    };
    let events = run(&mut world, 40, inputs(1, up));
    assert!(has(&events, &Event::Charged), "{events:?}");
    assert_eq!(world.seats[0].wizard.hearts, hearts, "{events:?}");
}

#[test]
fn a_charge_into_a_wall_dazes_it() {
    let mut world = quiet();
    let tuning = world.tuning.zombie.charge.clone();
    // Set off at the map's top wall from just under it.
    let index = butcher_at(&mut world, vec2(0.0, -60.0));
    let top = world.map.cell_rect(Cell::new(10, 1)).center();
    let zombie = &mut world.zombies[index];
    zombie.body.x = top.x as i32 - zombie.body.w / 2;
    zombie.body.y = top.y as i32 + 10;
    zombie.charge = tuning.windup;
    zombie.charge_way = vec2(0.0, -1.0);
    zombie.charge_on = 0;
    let events = run(&mut world, 20, inputs(1, Input::NONE));
    assert!(has(&events, &Event::Slammed), "{events:?}");
    let zombie = &world.zombies[index];
    assert!(zombie.stun > tuning.dazed - 20, "{}", zombie.stun);
    assert_eq!(zombie.charging(&tuning), Some(Charge::Rest));
}

#[test]
fn a_wizard_close_is_slammed_once_its_fists_are_up() {
    let mut world = quiet();
    let tuning = world.tuning.zombie.charge.clone();
    let index = butcher_at(&mut world, vec2(-14.0, 0.0));
    let before = world.seats[0].wizard.center();
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(has(&events, &Event::SlamRaised), "{events:?}");
    // Its fists up, it neither moves nor bites.
    let events = run(&mut world, tuning.slam_windup - 1, inputs(1, Input::NONE));
    assert!(!events.iter().any(|event| matches!(event, Event::Hurt { .. })));
    assert!(world.zombies[index].slam > 0);
    let events = run(&mut world, 2, inputs(1, Input::NONE));
    assert!(has(&events, &Event::Slammed), "{events:?}");
    assert!(has(&events, &Event::Hurt { on: 0, hearts: 4 }), "{events:?}");
    run(&mut world, 10, inputs(1, Input::NONE));
    // Thrown out, away from it.
    assert!(world.seats[0].wizard.center().x > before.x + 4.0);
}

#[test]
fn a_stun_ends_its_head_down_and_it_takes_half_a_brute_s() {
    let mut world = quiet();
    let tuning = world.tuning.zombie.charge.clone();
    let index = butcher_at(&mut world, vec2(-70.0, 0.0));
    run(&mut world, 5, inputs(1, Input::NONE));
    assert_eq!(
        world.zombies[index].charging(&tuning),
        Some(Charge::Windup)
    );
    wizards::zombies::stun(&mut world, index, 100, 0.5);
    assert_eq!(
        world.zombies[index].stun,
        (100.0 * 0.5 * tuning.stun_share).round() as u32
    );
    run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(world.zombies[index].charging(&tuning), None);
}

/// Two wizards in the town, its waves held but the last, holding the meteor
/// and the blizzard, the butcher just come.
fn at_the_butcher() -> World {
    let tuning = Tuning {
        start: "butcher".into(),
        ..as_before()
    };
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(2, Input::NONE));
    world
}

#[test]
fn the_town_s_last_wave_is_the_butcher_s() {
    // Held but the last, the breather's end brings it.
    let tuning = Tuning {
        start: "town".into(),
        ..as_before()
    };
    let mut world = World::new(1, tuning);
    let last = world.waves.chapter_from + world.tuning.chapters.town - 1;
    world.waves.wave = last;
    world.waves.held = last;
    world.waves.level = last;
    for seat in 0..SEATS {
        world.seats[seat].picked = last;
    }
    world.waves.phase = Phase::Breather;
    world.waves.timer = 1;
    world.waves.in_phase = world.tuning.picks.hold;
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(has(&events, &Event::ButcherRose), "{events:?}");
    assert!(world.waves.boss && !world.waves.last);
    assert_eq!(world.waves.wave, last + 1);
    let cell = world.map.spawns_of("butcher").next().expect("its cell");
    let rose = butcher::butcher(&world).expect("risen").feet();
    assert!(world.map.cell_rect(cell).center().distance(rose) < 8.0);
    // Without it, the town's last wave is a wave as any other.
    let mut tuning = Tuning {
        start: "town".into(),
        ..as_before()
    };
    tuning.zombie.charge.on = false;
    let mut world = World::new(1, tuning);
    world.waves.wave = last;
    world.waves.phase = Phase::Breather;
    world.waves.timer = 1;
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(!has(&events, &Event::ButcherRose));
    assert!(!world.waves.boss);
}

/// Seat `seat` of two clicks panel `panel` of its card, and lets go.
fn click_panel(world: &mut World, seat: usize, panel: usize) -> Vec<Event> {
    let at = PANELS[panel].center();
    let mut held = inputs(2, Input::NONE);
    held[seat].pointer = Some((at.x as i32, at.y as i32));
    controls::set(&mut held[seat], controls::SLOT_1, true);
    let mut events = run(world, 1, held);
    controls::set(&mut held[seat], controls::SLOT_1, false);
    events.extend(run(world, 1, held));
    events
}

#[test]
fn its_fall_takes_the_rest_holds_the_wave_and_deals_the_masteries() {
    let mut world = at_the_butcher();
    assert!(world.zombies.len() > 1, "a push comes with it");
    let level = world.waves.level;
    let index = (world.zombies.iter())
        .position(|zombie| zombie.kind == Kind::Butcher)
        .expect("risen");
    world.zombies[index].health = 1;
    world.zombies[index].burn = 31;
    world.zombies[index].burn_by = 1;
    let events = run(&mut world, 31, inputs(2, Input::NONE));
    assert!(has(&events, &Event::ButcherDown), "{events:?}");
    assert!(world.zombies.is_empty());
    assert_eq!(world.waves.phase, Phase::Breather);
    assert_eq!(world.waves.level, level + 1);
    assert!(world.waves.butcher_down && !world.waves.boss);
    assert_eq!(world.seats[1].downed, 1, "who downed it is counted");
    // Each is dealt its own ultimate's two masteries first.
    let card = world.seats[0].card.clone().expect("a card");
    assert!(card.of_masteries(), "{card:?}");
    assert_eq!(
        card.choices,
        vec![
            Choice::Mastery {
                mastery: Mastery::GreatMeteor
            },
            Choice::Mastery {
                mastery: Mastery::Starfall
            },
        ]
    );
    let card = world.seats[1].card.clone().expect("a card");
    assert!(
        card.choices.iter().all(|choice| matches!(
            choice,
            Choice::Mastery { mastery } if mastery.ultimate() == Spell::Blizzard
        )),
        "{card:?}"
    );
    // One taken is kept, and is no pick: the level's pick comes after.
    let picked = world.seats[0].picked;
    click_panel(&mut world, 0, 1);
    assert_eq!(world.seats[0].mastery, Some(Mastery::Starfall));
    assert_eq!(world.seats[0].picked, picked);
    let card = world.seats[0].card.clone().expect("the level's pick");
    assert!(!card.of_masteries());
    // No more surges come once it is down.
    let every = world.tuning.waves.surge.every;
    let events = run(&mut world, every + 1, inputs(2, Input::NONE));
    assert!(!events.iter().any(|event| matches!(event, Event::Surge { .. })));
}

#[test]
fn a_fall_of_the_run_takes_the_mastery() {
    let mut world = at_the_butcher();
    world.seats[0].mastery = Some(Mastery::GreatMeteor);
    world.waves.butcher_down = true;
    for seat in 0..2 {
        world.seats[seat].wizard.down = true;
        world.seats[seat].wizard.hearts = 0;
    }
    let fallen = world.tuning.waves.fallen;
    run(&mut world, fallen + 5, inputs(2, Input::NONE));
    assert_eq!(world.chapter, 0);
    assert_eq!(world.seats[0].mastery, None);
    assert!(!world.waves.butcher_down);
}

/// A world whose first wave waits, with seat 0 holding `spell` as its
/// ultimate mastered by `mastery`, if one.
fn mastered(spell: Spell, mastery: Option<Mastery>) -> World {
    let mut tuning = as_before();
    tuning.waves.first = 100_000;
    let mut world = World::new(5, tuning);
    world.seats[0].ultimate = Some(spell);
    world.seats[0].mastery = mastery;
    run(&mut world, 1, inputs(1, Input::NONE));
    world
}

/// Seat 0 presses its ultimate at the ground 50 pixels to its right.
fn cast(world: &mut World) -> Vec<Event> {
    let ground = world.seats[0].wizard.center() + vec2(50.0, 0.0) + wizards::wizards::HAND;
    let at = ground - wizards::view::camera_of(world, 0);
    let mut held = inputs(1, Input::NONE);
    held[0].pointer = Some((at.x.round() as i32, at.y.round() as i32));
    controls::set(&mut held[0], controls::ULT, true);
    run(world, 1, held)
}

#[test]
fn each_mastery_changes_its_ultimate_as_the_tuning_says() {
    let masteries = as_before().masteries;
    // The meteor: one bigger, or three smaller.
    let meteors = |mastery| {
        let mut world = mastered(Spell::Meteor, mastery);
        cast(&mut world);
        world.orbs.iter().map(|orb| (orb.reach, orb.damage)).collect::<Vec<_>>()
    };
    let plain = meteors(None);
    assert_eq!(plain.len(), 1);
    let great = meteors(Some(Mastery::GreatMeteor));
    assert_eq!(great.len(), 1);
    assert_eq!(great[0].0, plain[0].0 * masteries.great_meteor);
    let starfall = meteors(Some(Mastery::Starfall));
    assert_eq!(starfall.len(), masteries.starfall as usize);
    assert!(starfall.iter().all(|(reach, _)| *reach < plain[0].0));

    // The patches the others leave.
    let patch = |spell, mastery| {
        let mut world = mastered(spell, mastery);
        cast(&mut world);
        world
            .patches
            .iter()
            .find(|patch| patch.spell == spell)
            .cloned()
            .expect("its patch")
    };
    let storm = patch(Spell::Tempest, None);
    assert_eq!(patch(Spell::Tempest, Some(Mastery::Forked)).strikes, masteries.forks);
    let long = patch(Spell::Tempest, Some(Mastery::LongStorm));
    assert_eq!(long.life as f32, storm.life as f32 * masteries.long_storm);
    let rift = patch(Spell::Rift, None);
    let deep = patch(Spell::Rift, Some(Mastery::DeepPull));
    assert_eq!(deep.pull_reach, rift.pull_reach * masteries.deep_pull);
    let collapse = patch(Spell::Rift, Some(Mastery::Collapse));
    assert_eq!(
        collapse.damage,
        (rift.damage as f32 * masteries.collapse).round() as u32
    );
    let quake = patch(Spell::Quake, None);
    let fault = patch(Spell::Quake, Some(Mastery::FaultLine));
    assert_eq!(fault.reach, quake.reach * masteries.fault_line);
    let upheaval = patch(Spell::Quake, Some(Mastery::Upheaval));
    assert!(upheaval.stun > quake.stun && upheaval.damage > quake.damage);
    let snow = patch(Spell::Blizzard, None);
    assert_eq!(snow.damage, 0);
    let hail = patch(Spell::Blizzard, Some(Mastery::Hailstorm));
    assert_eq!(hail.damage, masteries.hail_damage);
    assert!(hail.life > snow.life);
    let whiteout = patch(Spell::Blizzard, Some(Mastery::Whiteout));
    assert_eq!(whiteout.reach, snow.reach * masteries.whiteout);
}

#[test]
fn every_ultimate_has_two_masteries_that_fit_a_panel() {
    for spell in Spell::ULTIMATES {
        let two = Mastery::of(spell);
        assert_eq!(two.len(), 2, "{spell:?}");
        for mastery in two {
            assert!(mastery.name().len() <= 12, "{mastery:?}");
            for line in mastery.says() {
                assert!(line.len() <= 12, "{mastery:?}: {line}");
            }
        }
    }
    assert!(Mastery::of(Spell::Firebolt).is_empty());
}

#[test]
fn a_run_with_the_butcher_checks_and_restores() {
    let mut world = at_the_butcher();
    let mut held = inputs(2, Input::NONE);
    controls::set(&mut held[0], controls::SLOT_1, true);
    held[1].up = true;
    for step in 0..600 {
        let snapshot = world.clone();
        let mut again = snapshot.clone();
        let mut events = Vec::new();
        world.step_players(&held, &mut events);
        again.step_players(&held, &mut Vec::new());
        assert_eq!(world, again, "step {step}");
        if let Err(problem) = world.check_invariants() {
            panic!("step {step}: {problem}");
        }
    }
}
