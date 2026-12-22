//! Chapter II's bosses (2026-12-19): the Mad Regent at the end of the
//! palace, with its decrees that march down a band of the floor, its purses
//! of gold that draw the dead, its sceptre and its fall that deals the
//! masteries; and the Jailer at the end of the dungeon, with its keys that
//! open the cells, its chain and hook, its flood, and its fall, the dawn.

use engine::prelude::*;
use wizards::controls;
use wizards::picks::PANELS;
use wizards::{Event, Kind, Phase, SEATS, Tuning, Wizard, World, Zombie, jailer, regent};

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

/// `start` with nothing but its boss on the map, no surges, and the boss
/// hard to down; the boss's place in the list.
fn alone_with(start: &str, kind: Kind) -> (World, usize) {
    let mut world = from(start);
    world.tuning.waves.surge.every = 0;
    world.waves.to_come = 0;
    world.zombies.retain(|zombie| zombie.kind == kind);
    let index = world.zombies.iter().position(|zombie| zombie.kind == kind).expect("risen");
    world.zombies[index].health = 100_000;
    world.zombies[index].full = 100_000;
    (world, index)
}

/// Seat `seat`'s wizard stood with its middle `offset` from zombie `index`'s.
fn stand_off(world: &mut World, seat: usize, index: usize, offset: Vec2) {
    let at = world.zombies[index].body.center() + offset;
    let cell = world.map.cell_at(at).expect("on the map");
    assert!(!world.map.is_solid(cell), "{offset:?} is in a wall");
    let hearts = world.seats[seat].wizard.hearts;
    let mut wizard = Wizard::new(vec2(at.x, at.y), hearts);
    let off = wizard.center() - at;
    wizard = Wizard::new(vec2(at.x, at.y) - off, hearts);
    world.seats[seat].wizard = wizard;
}

fn has(events: &[Event], want: &Event) -> bool {
    events.contains(want)
}

fn count(events: &[Event], want: &Event) -> usize {
    events.iter().filter(|event| *event == want).count()
}

/// A world of `start` with its chapter's waves held but its boss's, in the
/// breather's last step.
fn before_the_boss(start: &str, waves: u32) -> World {
    let mut world = from(start);
    let last = world.waves.chapter_from + waves;
    world.waves.wave = last;
    world.waves.held = last;
    world.waves.level = last;
    for seat in 0..SEATS {
        world.seats[seat].picked = last;
    }
    world.waves.phase = Phase::Breather;
    world.waves.timer = 1;
    world.waves.in_phase = world.tuning.picks.hold;
    world
}

#[test]
fn the_palace_s_last_wave_is_the_mad_regent_s_on_the_dais() {
    let waves = Tuning::default().chapters.palace;
    let mut world = before_the_boss("palace_in", waves - 1);
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(has(&events, &Event::RegentRose), "{events:?}");
    assert!(world.waves.boss && !world.waves.last);
    assert!(!world.zombies.iter().any(|zombie| zombie.kind == Kind::Butcher));
    let cell = world.map.spawns_of("regent").next().expect("its cell");
    let rose = regent::regent(&world).expect("risen").feet();
    assert!(world.map.cell_rect(cell).center().distance(rose) < 10.0);
    // With it off, the butcher stands in as it did.
    let mut world = before_the_boss("palace_in", waves - 1);
    world.tuning.zombie.regency.on = false;
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(has(&events, &Event::ButcherRose), "{events:?}");
    assert!(regent::regent(&world).is_none());
}

#[test]
fn it_sits_the_throne_till_it_is_hurt_to_half_then_walks() {
    let (mut world, index) = alone_with("palace_boss", Kind::Regent);
    world.zombies[index].decree_wait = 100_000;
    world.zombies[index].gold_wait = 100_000;
    stand_off(&mut world, 0, index, vec2(0.0, 60.0));
    let at = world.zombies[index].body.center();
    run(&mut world, 60, inputs(1, Input::NONE));
    assert_eq!(world.zombies[index].body.center(), at, "seated");
    let rise_at = world.tuning.zombie.regency.rise_at;
    world.zombies[index].health = (100_000.0 * rise_at) as u32 - 1;
    let events = run(&mut world, 60, inputs(1, Input::NONE));
    assert!(has(&events, &Event::RegentRisen), "{events:?}");
    assert!(world.zombies[index].body.center().distance(at) > 4.0, "it walks");
    // Healed, it does not sit again.
    world.zombies[index].health = 100_000;
    let at = world.zombies[index].body.center();
    run(&mut world, 30, inputs(1, Input::NONE));
    assert!(world.zombies[index].body.center() != at);
}

#[test]
fn a_decree_marks_a_band_then_marches_down_it_throwing_who_stands_in_it() {
    let (mut world, index) = alone_with("palace_boss", Kind::Regent);
    let tuning = world.tuning.zombie.regency.clone();
    world.zombies[index].gold_wait = 100_000;
    world.zombies[index].decree_wait = 1;
    stand_off(&mut world, 0, index, vec2(0.0, 60.0));
    let hearts = world.seats[0].wizard.hearts;
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(has(&events, &Event::Decreed { on: 0 }), "{events:?}");
    let decree = world.decrees[0].clone();
    assert!((decree.y - world.seats[0].wizard.center().y).abs() < 1.0);
    // The band runs wall to wall, either side of the wizard.
    let x = world.seats[0].wizard.center().x;
    assert!(decree.x0 < x - 16.0 && decree.x1 > x + 16.0, "{decree:?}");
    // While it is only marked, nothing is hurt.
    let events = run(&mut world, tuning.decree_windup - 2, inputs(1, Input::NONE));
    assert!(!events.iter().any(|event| matches!(event, Event::Hurt { .. })));
    // Then its front comes down the band and throws them out of it.
    let events = run(&mut world, 200, inputs(1, Input::NONE));
    assert!(has(&events, &Event::Marched), "{events:?}");
    assert_eq!(count(&events, &Event::Hurt { on: 0, hearts: hearts - 1 }), 1, "once");
    assert!(world.decrees.is_empty(), "gone at the band's end");
}

#[test]
fn a_wizard_who_leaves_the_band_is_never_struck() {
    let (mut world, index) = alone_with("palace_boss", Kind::Regent);
    let tuning = world.tuning.zombie.regency.clone();
    world.zombies[index].gold_wait = 100_000;
    world.zombies[index].decree_wait = 1;
    stand_off(&mut world, 0, index, vec2(0.0, 60.0));
    let hearts = world.seats[0].wizard.hearts;
    run(&mut world, 1, inputs(1, Input::NONE));
    // Down out of the band while it is marked, before it marches.
    let down = Input {
        down: true,
        ..Input::NONE
    };
    run(&mut world, 40, inputs(1, down));
    world.zombies[index].decree_wait = 100_000;
    let events = run(&mut world, tuning.decree_windup + 200, inputs(1, Input::NONE));
    assert!(has(&events, &Event::Marched), "{events:?}");
    assert_eq!(world.seats[0].wizard.hearts, hearts, "{events:?}");
}

#[test]
fn its_gold_lands_by_a_wizard_and_draws_the_dead_to_it() {
    let (mut world, index) = alone_with("palace_boss", Kind::Regent);
    let tuning = world.tuning.zombie.regency.clone();
    world.zombies[index].decree_wait = 100_000;
    world.zombies[index].gold_wait = 1;
    stand_off(&mut world, 0, index, vec2(0.0, 60.0));
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(has(&events, &Event::GoldThrown), "{events:?}");
    let to = world.golds[0].to;
    assert!(to.distance(world.seats[0].wizard.center()) <= tuning.gold_near + 1.0);
    let events = run(&mut world, tuning.gold_flight + 1, inputs(1, Input::NONE));
    assert!(has(&events, &Event::GoldLanded), "{events:?}");
    // A walker near the coins goes to them, not to the wizard, and stays.
    world.seats[0].wizard.guard = 100_000;
    let open = [vec2(-40.0, 0.0), vec2(40.0, 0.0), vec2(0.0, 40.0), vec2(0.0, -40.0)]
        .into_iter()
        .map(|off| to + off)
        .find(|at| world.map.cell_at(*at).is_some_and(|cell| !world.map.is_solid(cell)))
        .expect("room by the coins");
    let cell = world.map.cell_at(open).unwrap();
    let id = world.ids.next_id();
    world.zombies.push(Zombie::of(Kind::Walker, &world.map, cell, id, 1000, 0));
    let walker = world.zombies.len() - 1;
    run(&mut world, 120, inputs(1, Input::NONE));
    let gold = world.golds[0].to;
    let near = world.zombies[walker].body.center().distance(gold);
    assert!(near < regent::GATHER + 6.0, "{near} from the coins");
    // The coins lie their steps, then are gone.
    run(&mut world, tuning.gold_last, inputs(1, Input::NONE));
    assert!(world.golds.is_empty());
}

#[test]
fn its_sceptre_is_raised_at_a_wizard_close_then_swung_and_a_stun_lowers_it() {
    let (mut world, index) = alone_with("palace_boss", Kind::Regent);
    let tuning = world.tuning.zombie.regency.clone();
    world.zombies[index].decree_wait = 100_000;
    world.zombies[index].gold_wait = 100_000;
    stand_off(&mut world, 0, index, vec2(0.0, 16.0));
    let hearts = world.seats[0].wizard.hearts;
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert!(has(&events, &Event::SceptreRaised), "{events:?}");
    let events = run(&mut world, tuning.swing_windup + 1, inputs(1, Input::NONE));
    assert!(has(&events, &Event::Swung), "{events:?}");
    assert!(world.seats[0].wizard.hearts < hearts, "{events:?}");
    // Raised again once its wait is out, and a stun lowers it.
    let mut world2 = alone_with("palace_boss", Kind::Regent);
    let index2 = world2.1;
    stand_off(&mut world2.0, 0, index2, vec2(0.0, 16.0));
    world2.0.zombies[index2].decree_wait = 100_000;
    world2.0.zombies[index2].gold_wait = 100_000;
    run(&mut world2.0, 5, inputs(1, Input::NONE));
    assert!(world2.0.zombies[index2].slam > 0);
    world2.0.zombies[index2].stun = 30;
    let events = run(&mut world2.0, 1, inputs(1, Input::NONE));
    assert_eq!(world2.0.zombies[index2].slam, 0);
    let more = run(&mut world2.0, tuning.swing_windup, inputs(1, Input::NONE));
    assert!(!has(&events, &Event::Swung) && !has(&more, &Event::Swung), "{more:?}");
}

/// Seat `seat` of two clicks panel `panel` of its card, and lets go.
fn click_panel(world: &mut World, seat: usize, panel: usize) {
    let at = PANELS[panel].center();
    let mut held = inputs(2, Input::NONE);
    held[seat].pointer = Some((at.x as i32, at.y as i32));
    controls::set(&mut held[seat], controls::SLOT_1, true);
    run(world, 1, held);
    controls::set(&mut held[seat], controls::SLOT_1, false);
    run(world, 1, held);
}

#[test]
fn its_fall_takes_the_rest_clears_its_marks_and_deals_the_masteries() {
    let mut world = from("palace_boss");
    run(&mut world, 1, inputs(2, Input::NONE));
    let index = (world.zombies.iter())
        .position(|zombie| zombie.kind == Kind::Regent)
        .expect("risen");
    world.zombies[index].decree_wait = 1;
    world.zombies[index].gold_wait = 1;
    run(&mut world, 2, inputs(2, Input::NONE));
    assert!(!world.decrees.is_empty() && !world.golds.is_empty());
    let level = world.waves.level;
    world.zombies[index].health = 1;
    world.zombies[index].burn = 31;
    world.zombies[index].burn_by = 1;
    let events = run(&mut world, 31, inputs(2, Input::NONE));
    assert!(has(&events, &Event::RegentDown), "{events:?}");
    assert!(world.zombies.is_empty() && world.decrees.is_empty() && world.golds.is_empty());
    assert_eq!(world.waves.phase, Phase::Breather);
    assert_eq!(world.waves.level, level + 1);
    let card = world.seats[0].card.clone().expect("a card");
    assert!(card.of_masteries(), "{card:?}");
    let guard = world.tuning.picks.guard;
    run(&mut world, guard + 1, inputs(2, Input::NONE));
    click_panel(&mut world, 0, 0);
    assert!(world.seats[0].mastery.is_some());
}

#[test]
fn the_dungeon_s_last_wave_is_the_jailer_s_in_the_warden_s_hall() {
    let waves = Tuning::default().chapters.dungeon;
    let mut world = before_the_boss("dungeon_in", waves);
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(has(&events, &Event::JailerRose), "{events:?}");
    assert!(world.waves.last && world.waves.boss);
    assert!(!world.zombies.iter().any(|zombie| zombie.kind == Kind::Lich));
    let cell = world.map.spawns_of("jailer").next().expect("its cell");
    let rose = jailer::jailer(&world).expect("risen").feet();
    assert!(world.map.cell_rect(cell).center().distance(rose) < 10.0);
    // With it off, the lich stands in as it did.
    let mut world = before_the_boss("dungeon_in", waves);
    world.tuning.zombie.jail.on = false;
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(events.iter().any(|event| matches!(event, Event::LichRose)), "{events:?}");
    assert!(jailer::jailer(&world).is_none());
}

#[test]
fn its_keys_open_cells_whose_dead_get_up_off_the_straw() {
    let (mut world, index) = alone_with("warden", Kind::Jailer);
    let tuning = world.tuning.zombie.jail.clone();
    world.zombies[index].chain_wait = 100_000;
    world.zombies[index].keys_wait = 1;
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    let dead = tuning.keys_cells * tuning.keys_dead;
    assert!(has(&events, &Event::KeysTurned { dead }), "{events:?}");
    let cells: Vec<Vec2> = world.map.spawns_of("cell").map(|cell| world.map.cell_rect(cell).center()).collect();
    assert!(cells.len() >= 4, "cells along the corridor");
    let risen: Vec<&Zombie> = world.zombies.iter().filter(|zombie| zombie.kind != Kind::Jailer).collect();
    assert_eq!(risen.len(), dead as usize);
    for zombie in risen {
        assert!(zombie.rise > 0, "it lies a while getting up");
        let near = cells.iter().map(|cell| cell.distance(zombie.feet())).fold(f32::MAX, f32::min);
        assert!(near < 12.0, "out of a cell: {near}");
    }
    // Not again till its wait is out.
    let events = run(&mut world, tuning.keys_every - 2, inputs(2, Input::NONE));
    assert!(!events.iter().any(|event| matches!(event, Event::KeysTurned { .. })));
}

/// The Jailer alone with seat 0 off it the way `way` at `distance`, where
/// nothing stands between: the offset used.
fn in_its_sight(world: &mut World, index: usize, distance: f32) -> Vec2 {
    let from = world.zombies[index].body.center();
    for way in [vec2(0.0, 1.0), vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, -1.0)] {
        let offset = way * distance;
        let clear = (0..=(distance as i32 / 4)).all(|step| {
            let point = from + way * (step as f32 * 4.0);
            world.map.cell_at(point).is_some_and(|cell| !world.map.is_solid(cell))
        });
        if clear {
            stand_off(world, 0, index, offset);
            return offset;
        }
    }
    panic!("no open line from the jailer");
}

#[test]
fn its_chain_is_swung_at_a_wizard_in_sight_then_its_hook_drags_them_in() {
    let (mut world, index) = alone_with("warden", Kind::Jailer);
    let tuning = world.tuning.zombie.jail.clone();
    world.zombies[index].keys_wait = 100_000;
    world.zombies[index].chain_wait = 1;
    world.tuning.zombie.jailer.speed = 0.0;
    in_its_sight(&mut world, index, 60.0);
    let hearts = world.seats[0].wizard.hearts;
    let events = run(&mut world, 2, inputs(1, Input::NONE));
    assert!(has(&events, &Event::ChainSwung { on: 0 }), "{events:?}");
    let events = run(&mut world, tuning.chain_windup + 1, inputs(1, Input::NONE));
    assert!(has(&events, &Event::HookThrown), "{events:?}");
    let before = world.seats[0].wizard.center().distance(world.zombies[index].body.center());
    let events = run(&mut world, 30, inputs(1, Input::NONE));
    assert!(has(&events, &Event::Hooked { on: 0 }), "{events:?}");
    assert_eq!(world.seats[0].wizard.hearts, hearts - 1);
    let after = world.seats[0].wizard.center().distance(world.zombies[index].body.center());
    assert!(after < before - 10.0, "dragged in: {before} to {after}");
    assert!(world.hooks.is_empty());
}

#[test]
fn a_dash_off_the_chain_s_line_as_it_is_thrown_clears_the_hook() {
    let (mut world, index) = alone_with("warden", Kind::Jailer);
    let tuning = world.tuning.zombie.jail.clone();
    world.zombies[index].keys_wait = 100_000;
    world.zombies[index].chain_wait = 1;
    let offset = in_its_sight(&mut world, index, 70.0);
    let hearts = world.seats[0].wizard.hearts;
    run(&mut world, 2, inputs(1, Input::NONE));
    run(&mut world, tuning.chain_windup - 4, inputs(1, Input::NONE));
    assert!(world.hooks.is_empty() && world.zombies[index].chain > 0);
    // Across the line, the way that is open.
    let across = vec2(offset.y, offset.x).normalized();
    let at = world.seats[0].wizard.center();
    let side = [across, -across]
        .into_iter()
        .find(|way| {
            (1..=6).all(|step| {
                let point = at + *way * (step as f32 * 5.0);
                world.map.cell_at(point).is_some_and(|cell| !world.map.is_solid(cell))
            })
        })
        .expect("room to dash");
    let mut dash = Input {
        shift: true,
        ..Input::NONE
    };
    dash.left = side.x < -0.5;
    dash.right = side.x > 0.5;
    dash.up = side.y < -0.5;
    dash.down = side.y > 0.5;
    let walk = Input { shift: false, ..dash };
    run(&mut world, 1, inputs(1, dash));
    let events = run(&mut world, 40, inputs(1, walk));
    assert!(has(&events, &Event::HookThrown), "{events:?}");
    assert!(!events.iter().any(|event| matches!(event, Event::Hooked { .. })), "{events:?}");
    assert_eq!(world.seats[0].wizard.hearts, hearts);
}

#[test]
fn hurt_to_its_flood_share_it_floods_the_corridor_once() {
    let (mut world, index) = alone_with("warden", Kind::Jailer);
    let tuning = world.tuning.zombie.jail.clone();
    let floods: Vec<Cell> = world.map.spawns_of("flood").collect();
    assert!(floods.len() > 20, "a corridor to flood");
    assert!(floods.iter().all(|cell| world.map.kind(*cell) != Some("water")));
    let events = run(&mut world, 5, inputs(2, Input::NONE));
    assert!(!has(&events, &Event::Flooded));
    world.zombies[index].health = (100_000.0 * tuning.flood_at) as u32 - 1;
    let events = run(&mut world, 1, inputs(2, Input::NONE));
    assert!(has(&events, &Event::Flooded), "{events:?}");
    assert!(floods.iter().all(|cell| world.map.kind(*cell) == Some("water")));
    let events = run(&mut world, 30, inputs(2, Input::NONE));
    assert!(!has(&events, &Event::Flooded), "once");
}

#[test]
fn each_boss_has_its_bar_its_banner_its_light_and_its_marks() {
    let mut world = from("palace_boss");
    run(&mut world, 1, inputs(2, Input::NONE));
    let index = world.zombies.iter().position(|zombie| zombie.kind == Kind::Regent).unwrap();
    world.zombies[index].decree_wait = 1;
    world.zombies[index].gold_wait = 1;
    let flight = world.tuning.zombie.regency.gold_flight;
    run(&mut world, flight + 2, inputs(2, Input::NONE));
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    for tag in ["regent_light", "decree", "gold", "gold_ring"] {
        assert!(list.tagged(tag).count() > 0, "{tag}");
    }
    let mut world = from("warden");
    run(&mut world, 1, inputs(2, Input::NONE));
    let index = world.zombies.iter().position(|zombie| zombie.kind == Kind::Jailer).unwrap();
    in_its_sight(&mut world, index, 60.0);
    world.zombies[index].chain_wait = 1;
    run(&mut world, 5, inputs(1, Input::NONE));
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    for tag in ["jailer_light", "chain_line", "hook"] {
        assert!(list.tagged(tag).count() > 0, "{tag}");
    }
}

#[test]
fn a_run_with_each_boss_checks_and_restores() {
    for start in ["palace_boss", "warden"] {
        let mut world = from(start);
        let mut held = inputs(2, Input::NONE);
        controls::set(&mut held[0], controls::SLOT_1, true);
        held[1].up = true;
        for step in 0..600 {
            let mut again = world.clone();
            world.step_players(&held, &mut Vec::new());
            again.step_players(&held, &mut Vec::new());
            assert_eq!(world, again, "{start} step {step}");
            if let Err(problem) = world.check_invariants() {
                panic!("{start} step {step}: {problem}");
            }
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

/// Pictures of both fights in the folder `SHOTS`: the Mad Regent on its
/// dais with a band marked, then its march and its gold, and the Jailer
/// swinging its chain, its hook in the air, and the corridor flooded.
#[test]
#[ignore]
fn pictures_of_the_city_bosses() {
    let folder = std::env::var("SHOTS").unwrap_or_else(|_| "out/shots".into());
    std::fs::create_dir_all(&folder).unwrap();
    let (mut world, index) = alone_with("palace_boss", Kind::Regent);
    world.zombies[index].decree_wait = 100_000;
    world.zombies[index].gold_wait = 100_000;
    stand_off(&mut world, 0, index, vec2(-20.0, 52.0));
    stand_off(&mut world, 1, index, vec2(30.0, 70.0));
    // Past the banner, and its rise put off.
    world.tuning.zombie.regency.rise_after = 0;
    run(&mut world, 160, inputs(2, Input::NONE));
    stand_off(&mut world, 0, index, vec2(-20.0, 52.0));
    stand_off(&mut world, 1, index, vec2(30.0, 70.0));
    world.zombies[index].decree_wait = 1;
    world.zombies[index].gold_wait = 1;
    run(&mut world, 40, inputs(2, Input::NONE));
    println!("decrees {:?} golds {:?}", world.decrees, world.golds);
    shot(&world, &folder, "regent-decree-marked");
    let windup = world.tuning.zombie.regency.decree_windup;
    run(&mut world, windup - 40 + 20, inputs(2, Input::NONE));
    println!("decrees {:?} golds {:?}", world.decrees, world.golds);
    shot(&world, &folder, "regent-march-and-gold");
    let mut world = from("palace_boss");
    run(&mut world, 300, inputs(2, Input::NONE));
    shot(&world, &folder, "regent-fight");

    let (mut world, index) = alone_with("warden", Kind::Jailer);
    world.tuning.zombie.jailer.speed = 0.0;
    world.zombies[index].chain_wait = 100_000;
    run(&mut world, 160, inputs(1, Input::NONE));
    world.zombies[index].keys_wait = 1;
    in_its_sight(&mut world, index, 70.0);
    world.zombies[index].chain_wait = 1;
    let windup = world.tuning.zombie.jail.chain_windup;
    run(&mut world, windup - 10, inputs(1, Input::NONE));
    shot(&world, &folder, "jailer-chain-swung");
    run(&mut world, 13, inputs(1, Input::NONE));
    shot(&world, &folder, "jailer-hook-thrown");
    let mut world = from("warden");
    run(&mut world, 200, inputs(2, Input::NONE));
    let index = world.zombies.iter().position(|zombie| zombie.kind == Kind::Jailer).unwrap();
    let full = world.zombies[index].full;
    world.zombies[index].health = full / 3;
    run(&mut world, 60, inputs(2, Input::NONE));
    // Seat 0 wading the corridor.
    let flood: Vec<Cell> = world.map.spawns_of("flood").collect();
    let cell = flood[flood.len() / 2];
    let feet = world.map.cell_rect(cell).center() + vec2(0.0, 3.0);
    let hearts = world.seats[0].wizard.hearts;
    world.seats[0].wizard = Wizard::new(feet, hearts);
    run(&mut world, 2, inputs(2, Input::NONE));
    shot(&world, &folder, "jailer-flooded");
    let assets = engine::assets::Assets::of::<World>().unwrap();
    let bounds = world.bounds();
    let mut list = DrawList::new();
    list.tiles(&world.map);
    let frame = engine::rasterize_at(&list, assets, (bounds.w as u32, bounds.h as u32), engine::Overlay::Off);
    frame.write_png(format!("{folder}/dungeon-flooded-map.png"), 1).unwrap();
}
