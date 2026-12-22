//! The second act: the lich's dawn goes on into the fen and keeps the run;
//! a save of it loads into the fen with each seat's kit; the fourth slot;
//! water that slows; the bog dead and the grave knights; the witch doctor's
//! totems, dolls, drum and fall; and the barrow king's throne, sweep, stones,
//! dark and fall, the run's end.

use wizards::controls;
use engine::prelude::*;
use wizards::king::{self, Reign, Stone};
use wizards::picks::{Choice, PANELS};
use wizards::{Event, Kind, Mastery, Phase, SEATS, SLOTS, Spell, Tuning, World, Zombie, chapters, witch};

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

fn start(name: &str) -> World {
    let tuning = Tuning {
        start: name.into(),
        ..as_before()
    };
    World::new(1, tuning)
}

/// Seat 0 alone on the farm, whose first wave waits, with no guard after a
/// hurt and hearts to spare.
fn quiet() -> World {
    let mut tuning = as_before();
    tuning.waves.first = 100_000;
    tuning.wizard.guard = 0;
    tuning.wizard.hearts = 50;
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));
    world
}

/// A zombie of `kind` with its middle `offset` from seat 0's wizard and
/// `health`; its place in the list.
fn put(world: &mut World, kind: Kind, offset: Vec2, health: u32) -> usize {
    let center = world.seats[0].wizard.center() + offset;
    let cell = world.map.cell_at(center).expect("on the map");
    let id = world.ids.next_id();
    let mut zombie = Zombie::of(kind, &world.map, cell, id, health, 0);
    zombie.body.x = (center.x - zombie.body.w as f32 / 2.0).round() as i32;
    zombie.body.y = (center.y - zombie.body.h as f32 / 2.0).round() as i32;
    world.zombies.push(zombie);
    world.zombies.len() - 1
}

fn hurts(events: &[Event], seat: u32) -> usize {
    events
        .iter()
        .filter(|event| matches!(event, Event::Hurt { on, .. } if *on == seat))
        .count()
}

#[test]
fn the_lichs_dawn_goes_on_into_the_fen_and_keeps_the_run() {
    let mut world = start("dawn");
    let mut events = Vec::new();
    for _ in 0..3_000 {
        events.extend(run(&mut world, 1, inputs(2, Input::NONE)));
        if world.chapter == chapters::FEN {
            break;
        }
    }
    assert_eq!(world.chapter, chapters::FEN, "{:?}", world.waves.phase);
    let went = Event::WentOn {
        chapter: chapters::FEN,
    };
    assert!(events.contains(&went));
    assert!(events.iter().any(World::saves), "the step into the fen saves");
    assert_eq!(world.waves.phase, Phase::Lead);
    let kept = world.kept.clone().expect("the run is kept");
    assert_eq!(kept.chapter, chapters::FEN);
    assert_eq!(world.waves.won, 1);
    assert_eq!(world.waves.ended, 0);
    // The ultimates held through the crypt are kept.
    assert_eq!(kept.seats[0].ultimate, world.seats[0].ultimate);
    // The fen's first wave is a wave, not the lich's again.
    let lead = world.tuning.chapters.lead;
    let events = run(&mut world, lead + 60, inputs(2, Input::NONE));
    assert!(!events.contains(&Event::LichDown), "{events:?}");
    assert_eq!(world.waves.phase, Phase::Wave);
    assert_eq!(world.waves.wave, wizards::codex::lich_wave(&world.tuning) + 1);
    assert_eq!(world.waves.won, 1);
}

#[test]
fn with_no_second_act_the_lichs_dawn_starts_the_run_over() {
    let mut tuning = Tuning {
        start: "dawn".into(),
        ..as_before()
    };
    tuning.chapters.fen = 0;
    let mut world = World::new(1, tuning);
    for _ in 0..3_000 {
        run(&mut world, 1, inputs(2, Input::NONE));
        if world.waves.won > 0 && world.waves.phase == Phase::Lead {
            break;
        }
    }
    assert_eq!(world.chapter, 0);
    assert!(world.kept.is_none());
}

#[test]
fn a_saved_run_loads_into_the_fen_with_each_seats_kit() {
    let mut world = start("fen_in");
    run(&mut world, 1, inputs(2, Input::NONE));
    world.seats[1].slots[0] = wizards::Slot::of(Spell::Holy);
    wizards::saving::keep(&mut world);
    let save = world.save().expect("a save");
    let loaded = World::load(7, as_before(), &save).expect("it loads");
    assert_eq!(loaded.chapter, chapters::FEN);
    assert_eq!(loaded.waves.phase, Phase::Lead);
    assert_eq!(loaded.waves.wave, world.waves.wave);
    assert_eq!(loaded.waves.level, world.waves.level);
    assert_eq!(loaded.seats[0].ultimate, Some(Spell::Meteor));
    assert_eq!(loaded.seats[0].mastery, Some(Mastery::GreatMeteor));
    assert_eq!(loaded.seats[1].slots[0].spell, Spell::Holy);
    assert!(loaded.seats[1].played, "seat 1 plays at once when it comes");
    // Saved again, the same.
    assert_eq!(loaded.save(), Some(save));
    // A new game's save loads a new run.
    let fresh = World::new(3, as_before());
    let new = World::load(3, as_before(), &fresh.save().unwrap()).unwrap();
    assert_eq!(new.chapter, 0);
    assert_eq!(fresh.summary().as_deref(), Some("A new run"));
    assert!(loaded.summary().unwrap().starts_with("The fen"));
}

#[test]
fn the_fen_deals_a_spell_for_the_fourth_slot_cast_by_e() {
    let mut world = start("fourth_card");
    run(&mut world, 2, inputs(2, Input::NONE));
    let card = world.seats[0].card.clone().expect("a card");
    assert!(card.fourth, "{card:?}");
    let Choice::Spell { spell } = card.choices[0] else {
        panic!("{card:?}")
    };
    let held = world.seats[0].held();
    assert!(!held.contains(&spell));
    let picked = world.seats[0].picked;
    let click = Input {
        actions: controls::on(controls::SLOT_1, true),
        pointer: Some((PANELS[0].center().x as i32, PANELS[0].center().y as i32)),
        ..Input::NONE
    };
    run(&mut world, 1, inputs(1, click));
    assert!(world.seats[0].fourth);
    assert_eq!(world.seats[0].slots[SLOTS - 1].spell, spell);
    assert_eq!(world.seats[0].picked, picked, "no pick");
    assert_eq!(world.seats[0].open(), 4);
    // A press of E casts it.
    run(&mut world, 30, inputs(1, Input::NONE));
    let one = Input {
        actions: controls::on(controls::SLOT_4, true),
        pointer: Some((200, 90)),
        ..Input::NONE
    };
    let events = run(&mut world, 2, inputs(1, one));
    assert!(
        events.iter().any(|event| matches!(event, Event::Cast { by: 0, spell: cast } if *cast == spell)
            || matches!(event, Event::Pull { by: 0 })),
        "{events:?}"
    );
}

#[test]
fn before_the_second_act_e_casts_nothing_and_the_fourth_is_never_dealt() {
    let mut world = start("breather");
    run(&mut world, 2, inputs(1, Input::NONE));
    if let Some(card) = &world.seats[0].card {
        assert!(!card.fourth);
    }
    let mut world = quiet();
    let one = Input {
        actions: controls::on(controls::SLOT_4, true),
        ..Input::NONE
    };
    let events = run(&mut world, 10, inputs(1, one));
    assert!(!events.iter().any(|event| matches!(event, Event::Cast { .. })));
    assert_eq!(world.seats[0].open(), 3);
}

#[test]
fn water_slows_a_wizard_and_a_walker_but_not_the_bog_dead() {
    let mut world = start("fen_in");
    run(&mut world, 1, inputs(1, Input::NONE));
    let water: Vec<Cell> = (0..world.map.height())
        .flat_map(|row| (0..world.map.width()).map(move |col| Cell::new(col, row)))
        .filter(|cell| world.map.kind(*cell) == Some("water"))
        .filter(|cell| {
            // A run of water to its right.
            (1..6).all(|step| {
                world.map.kind(Cell::new(cell.col + step, cell.row)) == Some("water")
            })
        })
        .collect();
    assert!(!water.is_empty(), "the fen has water");
    let cell = water[0];
    let square = world.map.cell_rect(cell);
    let walk = |world: &mut World, wet: bool| {
        let start = world.map.cell_rect(world.start_of(0));
        let (x, y) = if wet {
            (square.center().x, square.y + square.h - 1.0)
        } else {
            (start.center().x, start.y + start.h - 1.0)
        };
        let wizard = &mut world.seats[0].wizard;
        wizard.body.x = x as i32 - wizard.body.w / 2;
        wizard.body.y = y as i32 + 1 - wizard.body.h;
        wizard.body.rem = Vec2::ZERO;
        let from = wizard.body.x;
        let right = Input {
            right: true,
            ..Input::NONE
        };
        run(world, 20, inputs(1, right));
        world.seats[0].wizard.body.x - from
    };
    let wet = walk(&mut world, true);
    let mut dry_world = start("fen_in");
    run(&mut dry_world, 1, inputs(1, Input::NONE));
    let dry = walk(&mut dry_world, false);
    assert!(wet > 0 && (wet as f32) < dry as f32 * 0.8, "wet {wet} dry {dry}");
    assert!(Kind::Bog.wades() && !Kind::Walker.wades());
}

#[test]
fn the_bog_dead_rise_from_the_fens_water_standing_and_biting_nothing() {
    let mut world = start("fen_in");
    world.waves.wave = world.tuning.zombie.bog.from;
    run(&mut world, 1, inputs(1, Input::NONE));
    let bogs: Vec<Cell> = world.map.spawns_of("bog").collect();
    assert!(!bogs.is_empty(), "the fen has bog cells");
    for bog in &bogs {
        assert_eq!(world.map.kind(*bog), Some("water"), "{bog:?}");
    }
    // One risen beside the wizard stands and does not bite while it rises.
    let mut world = quiet();
    let index = put(&mut world, Kind::Bog, vec2(3.0, 0.0), 1_000);
    world.zombies[index].rise = 60;
    let at = world.zombies[index].body.center();
    let events = run(&mut world, 50, inputs(1, Input::NONE));
    assert_eq!(hurts(&events, 0), 0);
    assert_eq!(world.zombies[index].body.center(), at);
}

#[test]
fn a_grave_knights_shield_turns_all_but_a_scratch_from_the_front() {
    let mut world = quiet();
    let index = put(&mut world, Kind::Grave, vec2(40.0, 0.0), 1_000);
    world.zombies[index].facing_left = true;
    let from_front = world.zombies[index].body.center() + vec2(-20.0, 0.0);
    wizards::zombies::hit(&mut world, index, 100, 0, from_front);
    let front = 1_000 - world.zombies[index].health;
    let behind = world.zombies[index].body.center() + vec2(20.0, 0.0);
    let health = world.zombies[index].health;
    wizards::zombies::hit(&mut world, index, 100, 0, behind);
    let back = health - world.zombies[index].health;
    assert!(front <= 5 && back == 100, "front {front} back {back}");
}

#[test]
fn the_witch_doctor_plants_totems_round_which_the_undead_heal() {
    let mut world = quiet();
    let craft = world.tuning.zombie.witchcraft.clone();
    let witch = put(&mut world, Kind::Witch, vec2(90.0, 0.0), 10_000);
    world.zombies[witch].totem_wait = 1;
    world.zombies[witch].doll_wait = 100_000;
    let events = run(&mut world, 2, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Planted), "{events:?}");
    let totem = world.zombies.iter().find(|z| z.kind == Kind::Totem).expect("a totem");
    let at = totem.body.center();
    assert!(at.distance(world.zombies[witch].body.center()) <= craft.totem_far + 8.0);
    // A walker beside it, hurt, heals to its full and no more.
    let offset = at - world.seats[0].wizard.center() + vec2(4.0, 0.0);
    let walker = put(&mut world, Kind::Walker, offset, 100);
    world.zombies[walker].health = 10;
    world.tuning.zombie.speed = 0.0;
    run(&mut world, craft.heal_every * 30, inputs(1, Input::NONE));
    let walker = world.zombies.iter().find(|z| z.kind == Kind::Walker).unwrap();
    assert_eq!(walker.health, 100);
    // A totem does not walk, nor bite, nor is it thrown.
    let totem = world.zombies.iter().find(|z| z.kind == Kind::Totem).unwrap();
    assert_eq!(totem.body.center(), at);
    assert!(Kind::Totem.planted());
}

#[test]
fn a_hex_doll_pins_who_stands_where_it_lands_but_not_who_dashes() {
    let mut world = quiet();
    let craft = world.tuning.zombie.witchcraft.clone();
    let witch = put(&mut world, Kind::Witch, vec2(90.0, 0.0), 10_000);
    world.zombies[witch].totem_wait = 100_000;
    world.zombies[witch].doll_wait = 1;
    let events = run(&mut world, 2, inputs(1, Input::NONE));
    assert!(events.contains(&Event::DollThrown { on: 0 }), "{events:?}");
    let events = run(&mut world, craft.doll_flight, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Pinned { on: 0 }), "{events:?}");
    // Pinned, it does not walk.
    let at = world.seats[0].wizard.body.x;
    let left = Input {
        left: true,
        ..Input::NONE
    };
    run(&mut world, 20, inputs(1, left));
    assert_eq!(world.seats[0].wizard.body.x, at);
    run(&mut world, craft.pin, inputs(1, left));
    assert!(world.seats[0].wizard.body.x < at, "it walks once the pin is over");
    // One who dashes off as it comes down is not pinned.
    let mut world = quiet();
    let witch = put(&mut world, Kind::Witch, vec2(90.0, 0.0), 10_000);
    world.zombies[witch].totem_wait = 100_000;
    world.zombies[witch].doll_wait = 1;
    run(&mut world, 2, inputs(1, Input::NONE));
    run(&mut world, craft.doll_flight - 4, inputs(1, Input::NONE));
    let dash = Input {
        left: true,
        shift: true,
        ..Input::NONE
    };
    let events = run(&mut world, 6, inputs(1, dash));
    assert!(!events.iter().any(|event| matches!(event, Event::Pinned { .. })), "{events:?}");
}

#[test]
fn at_a_half_and_a_quarter_the_witch_drums_up_a_ring_of_bog_dead() {
    let mut world = quiet();
    let craft = world.tuning.zombie.witchcraft.clone();
    let witch = put(&mut world, Kind::Witch, vec2(100.0, 0.0), 1_000);
    world.zombies[witch].totem_wait = 100_000;
    world.zombies[witch].doll_wait = 100_000;
    world.zombies[witch].health = 490;
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Drumming));
    let at = world.zombies[witch].body.center();
    let events = run(&mut world, craft.drum + 1, inputs(1, Input::NONE));
    assert_eq!(world.zombies[witch].body.center(), at, "it stands as it drums");
    let risen = events.iter().find_map(|event| match event {
        Event::Drummed { dead } => Some(*dead),
        _ => None,
    });
    assert!(risen.is_some_and(|dead| dead > 0), "{events:?}");
    assert!(world.zombies.iter().any(|z| z.kind == Kind::Bog && z.rise > 0));
    // Once at a half; again only at a quarter.
    let events = run(&mut world, 30, inputs(1, Input::NONE));
    assert!(!events.contains(&Event::Drumming));
    world.zombies[witch].health = 240;
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Drumming));
}

#[test]
fn the_witch_doctors_wave_ends_the_fen_and_its_fall_masters_both_ways() {
    let mut world = start("witch");
    run(&mut world, 1, inputs(2, Input::NONE));
    assert!(witch::witch(&world).is_some());
    assert!(world.waves.boss);
    let index = world.zombies.iter().position(|z| z.kind == Kind::Witch).unwrap();
    world.zombies[index].health = 0;
    let events = run(&mut world, 2, inputs(2, Input::NONE));
    assert!(events.contains(&Event::WitchDown), "{events:?}");
    assert!(world.zombies.is_empty());
    assert!(world.waves.witch_down);
    let seat = &world.seats[0];
    assert!(seat.masters(Mastery::GreatMeteor, true) && seat.masters(Mastery::Starfall, true));
    assert!(!seat.masters(Mastery::Whiteout, true));
    // The wave is held, and the fen's way opens after its breather.
    for _ in 0..4_000 {
        run(&mut world, 1, inputs(2, Input::NONE));
        if world.waves.phase == Phase::Way {
            break;
        }
    }
    assert_eq!(world.waves.phase, Phase::Way);
}

#[test]
fn the_king_sits_its_throne_and_sweeps_what_comes_near() {
    let mut world = quiet();
    let reign = world.tuning.zombie.kingship.clone();
    let index = put(&mut world, Kind::King, vec2(30.0, 0.0), 10_000);
    let at = world.zombies[index].body.center();
    assert_eq!(king::reign(&world.zombies[index]), Reign::Throne);
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(events.contains(&Event::SweepRaised { on: 0 }), "{events:?}");
    let events = run(&mut world, reign.sweep_windup + 1, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Swept));
    assert_eq!(hurts(&events, 0), 1);
    assert_eq!(world.zombies[index].body.center(), at, "it keeps its throne");
    // Behind it, out of the arc, nothing.
    let mut world = quiet();
    let index = put(&mut world, Kind::King, vec2(30.0, 0.0), 10_000);
    run(&mut world, 1, inputs(1, Input::NONE));
    world.zombies[index].sweep_way = vec2(1.0, 0.0);
    let events = run(&mut world, reign.sweep_windup + 1, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Swept));
    assert_eq!(hurts(&events, 0), 0);
}

#[test]
fn risen_its_armor_holds_till_a_wizard_breaks_its_stones() {
    let mut world = quiet();
    let reign = world.tuning.zombie.kingship.clone();
    let index = put(&mut world, Kind::King, vec2(200.0, 0.0), 10_000);
    world.zombies[index].health = 6_000;
    let me = world.seats[0].wizard.center();
    world.stones = vec![
        Stone {
            pos: me + vec2(0.0, 4.0),
            held: 0,
            broken: false,
        },
        Stone {
            pos: me + vec2(0.0, 120.0),
            held: 0,
            broken: false,
        },
    ];
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(events.contains(&Event::KingRisen));
    assert_eq!(king::reign(&world.zombies[index]), Reign::Risen);
    let full = king::through(&world, &world.zombies[index], 1_000);
    assert_eq!(full, (1_000.0 * reign.armored).round() as u32);
    let events = run(&mut world, reign.stone_hold, inputs(1, Input::NONE));
    assert!(events.contains(&Event::StoneBroken));
    assert!(world.stones[0].broken && !world.stones[1].broken);
    let half = king::through(&world, &world.zombies[index], 1_000);
    assert!(half > full && half < 1_000, "{full} {half}");
}

#[test]
fn at_bay_the_dark_comes_down_and_wraiths_come_at_its_call() {
    let mut world = quiet();
    world.chapter = chapters::BARROW;
    let index = put(&mut world, Kind::King, vec2(200.0, 0.0), 10_000);
    let dark = chapters::ambient(&world);
    world.zombies[index].health = 3_000;
    let events = run(&mut world, 2, inputs(1, Input::NONE));
    assert!(events.contains(&Event::KingAtBay), "{events:?}");
    assert!(events.contains(&Event::Summoned), "{events:?}");
    assert!(world.zombies.iter().filter(|z| z.kind == Kind::Wraith).count() > 0);
    assert_eq!(chapters::ambient(&world), world.tuning.zombie.kingship.dark);
    assert_ne!(dark, world.tuning.zombie.kingship.dark);
}

#[test]
fn the_kings_fall_is_the_true_dawn_and_the_run_starts_over() {
    let mut world = start("king");
    run(&mut world, 1, inputs(2, Input::NONE));
    assert!(king::king(&world).is_some());
    assert!(!world.stones.is_empty(), "the barrow has stones");
    let index = world.zombies.iter().position(|z| z.kind == Kind::King).unwrap();
    world.zombies[index].health = 0;
    let events = run(&mut world, 2, inputs(2, Input::NONE));
    assert!(events.contains(&Event::KingDown), "{events:?}");
    assert_eq!(world.waves.phase, Phase::Dawn);
    assert_eq!(world.waves.ended, 1);
    let dawn = world.tuning.zombie.cast.dawn;
    run(&mut world, dawn + 2, inputs(2, Input::NONE));
    assert_eq!(world.chapter, 0);
    assert!(!world.seats[0].fourth);
    assert!(world.kept.is_none());
}

#[test]
fn the_second_acts_starts_check_and_restore() {
    for name in ["fen_in", "fourth_card", "witch", "abbey_in", "barrow_in", "king", "king_risen"] {
        let mut world = start(name);
        let mut held = inputs(2, Input::NONE);
        controls::set(&mut held[0], controls::SLOT_1, true);
        held[0].pointer = Some((200, 60));
        held[1].a = true;
        for step in 0..400 {
            let mut again = world.clone();
            world.step_players(&held, &mut Vec::new());
            again.step_players(&held, &mut Vec::new());
            assert_eq!(world, again, "{name} step {step}");
            if let Err(problem) = world.check_invariants() {
                panic!("{name} step {step}: {problem}");
            }
        }
    }
}

#[test]
fn the_witch_drums_on_its_own_every_while_too() {
    let mut world = quiet();
    world.tuning.zombie.witchcraft = Tuning::default().chapter_one().zombie.witchcraft;
    let craft = world.tuning.zombie.witchcraft.clone();
    assert!(craft.drum_every > 0);
    let witch = put(&mut world, Kind::Witch, vec2(100.0, 0.0), 1_000);
    world.zombies[witch].totem_wait = 100_000;
    world.zombies[witch].doll_wait = 100_000;
    world.zombies[witch].drum_wait = craft.drum_every;
    // At full health, no drum till its wait is out; then one, and a ring.
    let events = run(&mut world, craft.drum_every - 2, inputs(1, Input::NONE));
    assert!(!events.contains(&Event::Drumming));
    let events = run(&mut world, craft.drum + 4, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Drumming));
    assert!(events.iter().any(|event| matches!(event, Event::Drummed { dead } if *dead > 0)));
    // A drum on its own counts for no half: at a half it drums again.
    world.zombies[witch].drum_wait = 100_000;
    world.zombies[witch].health = 490;
    let events = run(&mut world, 2, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Drumming));
}

#[test]
fn the_witch_doctors_surges_bring_fewer_at_the_gates() {
    let mut tuning = Tuning {
        start: "witch".into(),
        ..Tuning::default().chapter_one()
    };
    tuning.waves.surge.every = 2;
    let surge_of = |tuning: Tuning| {
        let mut world = World::new(1, tuning);
        let events = run(&mut world, 4, inputs(2, Input::NONE));
        events
            .iter()
            .find_map(|event| match event {
                Event::Surge { zombies } => Some(*zombies),
                _ => None,
            })
            .unwrap_or(0)
    };
    let mut whole = tuning.clone();
    whole.zombie.witchcraft.surge_share = 1.0;
    let (fewer, more) = (surge_of(tuning.clone()), surge_of(whole));
    assert!(fewer > 0 && fewer < more, "{fewer} against {more}");
    tuning.zombie.witchcraft.surge_share = 0.0;
    assert_eq!(surge_of(tuning), 0);
}

#[test]
fn an_arrow_at_the_screen_s_edge_points_to_a_boss_off_it() {
    let mut world = start("witch");
    run(&mut world, 1, inputs(2, Input::NONE));
    let index = world.zombies.iter().position(|z| z.kind == Kind::Witch).unwrap();
    let mut list = DrawList::new();
    // Far off: an arrow; beside the wizard: none.
    world.zombies[index].body.x = world.seats[0].wizard.body.x + 300;
    world.draw_seat(0, &mut list);
    assert!(list.tagged("boss_arrow").count() > 0);
    world.zombies[index].body = world.seats[0].wizard.body;
    world.zombies[index].body.x += 20;
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    assert_eq!(list.tagged("boss_arrow").count(), 0);
}

#[test]
fn from_the_crypt_on_every_wizard_has_two_hearts_more() {
    let tuning = Tuning::default().chapter_one();
    let (hearts, more) = (tuning.wizard.hearts, tuning.wizard.later_hearts);
    assert_eq!(more, 2);
    let keep = start("keep_in");
    assert_eq!(keep.seats[0].hearts_most(&keep.tuning, keep.chapter), hearts);
    assert_eq!(keep.seats[0].wizard.hearts, hearts);
    for name in ["crypt_in", "fen_in"] {
        let mut world = start(name);
        run(&mut world, 1, inputs(2, Input::NONE));
        for seat in 0..2 {
            assert_eq!(world.seats[seat].hearts_most(&world.tuning, world.chapter), hearts + more);
            assert_eq!(world.seats[seat].wizard.hearts, hearts + more, "{name} seat {seat}");
        }
    }
}

#[test]
fn the_abbey_s_gravestones_are_walked_among() {
    let world = start("abbey_in");
    let map = &world.map;
    let mut graves = 0;
    for row in 0..map.height() {
        for col in 0..map.width() {
            let cell = Cell { col, row };
            if map.kind(cell) == Some("grave") {
                graves += 1;
                assert!(!map.is_solid(cell), "{cell:?}");
            }
        }
    }
    assert!(graves > 20, "{graves}");
}
