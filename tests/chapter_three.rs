//! Chapter III (2026-12-20): high ground, and the crossing, its one map so
//! far. A spell reaches what stands on its own level or below, never what
//! stands a level up; bile and arrows the same; a bite only its own level.
//! The crossing's bridge and hill are high ground, its ramps and slope the
//! ways up, its cliff and parapets their edges. The card offers it third.

use engine::assets::Assets;
use engine::prelude::*;
use engine::{Overlay, rasterize_at};
use wizards::heights::{self, Level};
use wizards::{
    Event, Kind, Phase, SEATS, Slot, Spell, Tuning, World, chapters, controls, scenarios,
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

/// A world from `start`, with the card as the game has it.
fn from(start: &str) -> World {
    let tuning = Tuning {
        start: start.to_string(),
        ..Tuning::default()
    };
    World::new(1, tuning)
}

/// Two wizards at the crossing in its lead-in, no wave coming, zombies hard
/// to down, seat 0's first slot holding `spell`.
fn crossing_with(spell: Spell) -> World {
    let mut tuning = Tuning {
        start: "crossing_in".to_string(),
        ..Tuning::default()
    };
    tuning.chapters.lead = 100_000;
    tuning.zombie.health = 1000;
    let mut world = World::new(1, tuning);
    world.zombies.clear();
    world.seats[0].slots[0] = Slot::of(spell);
    run(&mut world, 1, inputs(2, Input::NONE));
    world
}

/// The feet in the middle of the bottom of cell (`col`, `row`).
fn feet(world: &World, col: u32, row: u32) -> Vec2 {
    let rect = world.map.cell_rect(Cell::new(col, row));
    vec2(rect.x + rect.w / 2.0, rect.y + rect.h - 1.0)
}

/// A walker with its feet at `at`; its id. It stands still.
fn walker_at(world: &mut World, at: Vec2) -> u32 {
    let index = scenarios::zombie_at(world, Kind::Walker, at);
    world.zombies[index].health = 1000;
    world.zombies[index].held = 100_000;
    world.zombies[index].id
}

fn health(world: &World, id: u32) -> u32 {
    world
        .zombies
        .iter()
        .find(|zombie| zombie.id == id)
        .map_or(0, |zombie| zombie.health)
}

/// Seat 0 presses its first slot once, aimed at the ground `at`.
fn cast_at(world: &mut World, at: Vec2) -> Vec<Event> {
    let at = at + wizards::wizards::HAND - wizards::view::camera_of(world, 0);
    let mut held = inputs(2, Input::NONE);
    held[0].pointer = Some((at.x as i32, at.y as i32));
    controls::set(&mut held[0], controls::SLOT_1, true);
    let mut events = run(world, 1, held);
    controls::set(&mut held[0], controls::SLOT_1, false);
    events.extend(run(world, 1, held));
    events
}

// The hill's top, its cliff's foot below it, and the bridge's deck.
const HILL_EDGE: (u32, u32) = (38, 24);
const BELOW: (u32, u32) = (38, 27);
const HILL: (u32, u32) = (38, 21);
const DECK: (u32, u32) = (27, 17);

#[test]
fn levels_and_the_rule_of_reach() {
    assert!(heights::reaches(0, Level::GROUND));
    assert!(heights::reaches(1, Level::GROUND));
    assert!(heights::reaches(1, Level::UP));
    assert!(!heights::reaches(0, Level::UP), "never a level up");
    // A ramp is both: reached from below, and reaching up.
    assert!(heights::reaches(0, Level::RAMP));
    assert!(heights::reaches(Level::RAMP.high, Level::UP));
    let world = crossing_with(Spell::Nova);
    let at = |cell: (u32, u32)| heights::at(&world.map, feet(&world, cell.0, cell.1));
    assert_eq!(at(HILL), Level::UP);
    assert_eq!(at(DECK), Level::UP);
    assert_eq!(at(BELOW), Level::GROUND);
    assert_eq!(at((33, 21)), Level::RAMP, "the slope");
    assert_eq!(at((27, 10)), Level::RAMP, "the bridge's north ramp");
    assert_eq!(at((27, 20)), Level::RAMP, "the bridge's south ramp");
}

#[test]
fn a_nova_from_below_does_not_reach_up_the_cliff_but_one_from_above_reaches_down() {
    // From below: the walker on the hill's edge is in reach, and unhurt.
    let mut world = crossing_with(Spell::Nova);
    let below = feet(&world, BELOW.0, BELOW.1);
    scenarios::stand_at(&mut world, 0, below);
    let up = { let at = feet(&world, HILL_EDGE.0, HILL_EDGE.1); walker_at(&mut world, at) };
    let level = walker_at(&mut world, below + vec2(12.0, 0.0));
    let reach = world.tuning.spells.nova.reach;
    assert!(world.zombies[0].body.center().distance(world.seats[0].wizard.center()) <= reach);
    cast_at(&mut world, below + vec2(20.0, 0.0));
    assert_eq!(health(&world, up), 1000, "not a level up");
    assert!(health(&world, level) < 1000, "its own level");
    // From above: the walker below the cliff is hurt.
    let mut world = crossing_with(Spell::Nova);
    let edge = feet(&world, HILL_EDGE.0, HILL_EDGE.1);
    scenarios::stand_at(&mut world, 0, edge);
    let down = { let at = feet(&world, BELOW.0, BELOW.1); walker_at(&mut world, at) };
    cast_at(&mut world, edge + vec2(20.0, 0.0));
    assert!(health(&world, down) < 1000, "a level down");
}

#[test]
fn a_bolt_from_below_bursts_on_the_cliff_and_one_from_the_hill_flies_down_over_it() {
    // From below, straight up at the hill: it bursts on the cliff's face.
    let mut world = crossing_with(Spell::Firebolt);
    let below = feet(&world, 39, 29);
    scenarios::stand_at(&mut world, 0, below);
    let up = { let at = feet(&world, 39, 22); walker_at(&mut world, at) };
    { let at = feet(&world, 39, 22); cast_at(&mut world, at) };
    run(&mut world, 60, inputs(2, Input::NONE));
    assert_eq!(health(&world, up), 1000);
    assert!(world.bolts.is_empty());
    // From the hill, down over the cliff at one below: it strikes.
    let mut world = crossing_with(Spell::Firebolt);
    let edge = feet(&world, 39, 23);
    scenarios::stand_at(&mut world, 0, edge);
    let down = { let at = feet(&world, 39, 30); walker_at(&mut world, at) };
    { let at = feet(&world, 39, 30); cast_at(&mut world, at) };
    run(&mut world, 60, inputs(2, Input::NONE));
    assert!(health(&world, down) < 1000);
}

#[test]
fn a_bolt_up_the_slope_bursts_where_the_hill_begins() {
    let mut world = crossing_with(Spell::Firebolt);
    let foot = feet(&world, 31, 21);
    scenarios::stand_at(&mut world, 0, foot);
    let up = { let at = feet(&world, 38, 21); walker_at(&mut world, at) };
    { let at = feet(&world, 38, 21); cast_at(&mut world, at) };
    run(&mut world, 60, inputs(2, Input::NONE));
    assert_eq!(health(&world, up), 1000, "up the slope it meets the hill");
    // Standing on the slope it reaches up.
    let mut world = crossing_with(Spell::Firebolt);
    let slope = feet(&world, 33, 21);
    scenarios::stand_at(&mut world, 0, slope);
    let up = { let at = feet(&world, 38, 21); walker_at(&mut world, at) };
    { let at = feet(&world, 38, 21); cast_at(&mut world, at) };
    run(&mut world, 60, inputs(2, Input::NONE));
    assert!(health(&world, up) < 1000, "from the slope, up onto the hill");
}

#[test]
fn a_frost_orb_lobbed_from_below_onto_the_hill_hurts_nothing_up_there() {
    let mut world = crossing_with(Spell::Frost);
    let below = feet(&world, BELOW.0, BELOW.1 + 2);
    scenarios::stand_at(&mut world, 0, below);
    let target = feet(&world, HILL_EDGE.0, HILL_EDGE.1 - 1);
    let up = walker_at(&mut world, target);
    cast_at(&mut world, target);
    run(&mut world, 90, inputs(2, Input::NONE));
    assert_eq!(health(&world, up), 1000);
    // Lobbed down from the hill it lands and hurts.
    let mut world = crossing_with(Spell::Frost);
    let edge = feet(&world, HILL_EDGE.0, HILL_EDGE.1);
    scenarios::stand_at(&mut world, 0, edge);
    let target = feet(&world, BELOW.0, BELOW.1 + 2);
    let down = walker_at(&mut world, target);
    cast_at(&mut world, target);
    run(&mut world, 90, inputs(2, Input::NONE));
    assert!(health(&world, down) < 1000);
}

#[test]
fn bodies_come_up_only_by_the_ramps() {
    let world = crossing_with(Spell::Nova);
    // The cliff and the parapets are solid, and the hill's cliff goes all
    // round it, on the river's side too; the river is waded.
    for (col, row) in [(33, 18), (44, 22), (38, 25), (38, 26), (25, 15), (30, 10), (38, 18)] {
        assert!(world.map.is_solid(Cell::new(col, row)), "({col}, {row})");
    }
    assert!(!world.map.is_solid(Cell::new(20, 15)));
    // Every cell of high ground that a body can step from onto another
    // level steps onto a ramp: high ground never meets the ground.
    let map = &world.map;
    for cell in map.cells_in(world.bounds()).iter().map(|(cell, _)| *cell) {
        if heights::of_kind(map.kind(cell)) != Level::UP {
            continue;
        }
        for (dx, dy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (col, row) = (cell.col as i32 + dx, cell.row as i32 + dy);
            if col < 0 || row < 0 {
                continue;
            }
            let next = Cell::new(col as u32, row as u32);
            if map.is_solid(next) || map.kind(next).is_none() {
                continue;
            }
            let level = heights::of_kind(map.kind(next));
            assert!(level.high >= 1, "high ground at {cell} meets the ground at {next}");
        }
    }
}

#[test]
fn a_walker_finds_the_way_up_the_slope_to_a_wizard_on_the_hill() {
    let mut world = crossing_with(Spell::Nova);
    let hill = feet(&world, HILL.0, HILL.1);
    scenarios::stand_at(&mut world, 0, hill);
    scenarios::stand_at(&mut world, 1, hill + vec2(6.0, 0.0));
    let id = { let at = feet(&world, 30, 27); scenarios::zombie_at(&mut world, Kind::Walker, at) };
    let id = world.zombies[id].id;
    let mut on_hill = false;
    for _ in 0..1200 {
        run(&mut world, 1, inputs(2, Input::NONE));
        let Some(zombie) = world.zombies.iter().find(|zombie| zombie.id == id) else {
            break;
        };
        if heights::under(&world.map, zombie.feet()) == Level::UP {
            on_hill = true;
            break;
        }
    }
    assert!(on_hill, "it climbed the slope");
}

#[test]
fn a_bite_reaches_only_its_own_level() {
    let world = crossing_with(Spell::Nova);
    let map = &world.map;
    let edge = feet(&world, HILL_EDGE.0, HILL_EDGE.1);
    // Under the cliff, close enough by distance, but a level down.
    assert!(!heights::level_with(map, edge, edge + vec2(0.0, 17.0)));
    assert!(heights::level_with(map, edge, edge + vec2(4.0, 0.0)));
    // A ramp meets both.
    let ramp = feet(&world, 33, 21);
    assert!(heights::level_with(map, ramp, feet(&world, 31, 21)));
    assert!(heights::level_with(map, ramp, feet(&world, 35, 21)));
}

#[test]
fn a_spitter_on_the_bridge_spits_down_and_one_below_does_not_spit_up() {
    // On the deck, with a wizard on the bank below in its range.
    let mut world = crossing_with(Spell::Nova);
    world.zombies.clear();
    let below = feet(&world, 32, 19);
    scenarios::stand_at(&mut world, 0, below);
    { let at = feet(&world, 10, 32); scenarios::stand_at(&mut world, 1, at) };
    let deck = feet(&world, 28, 17);
    let index = scenarios::zombie_at(&mut world, Kind::Spitter, deck);
    world.zombies[index].held = 100_000;
    let events = run(&mut world, 30, inputs(2, Input::NONE));
    assert!(events.contains(&Event::Spat), "down from the bridge");
    // A spitter below the hill with a wizard on it in range spits nothing.
    let mut world = crossing_with(Spell::Nova);
    world.zombies.clear();
    let hill = feet(&world, HILL_EDGE.0, HILL_EDGE.1);
    scenarios::stand_at(&mut world, 0, hill);
    scenarios::stand_at(&mut world, 1, hill + vec2(6.0, 0.0));
    let index = { let at = feet(&world, BELOW.0, BELOW.1 + 3); scenarios::zombie_at(&mut world, Kind::Spitter, at) };
    world.zombies[index].held = 100_000;
    let events = run(&mut world, 300, inputs(2, Input::NONE));
    assert!(!events.contains(&Event::Spat), "no bile up the cliff");
}

#[test]
fn the_card_offers_chapter_three_and_its_vote_takes_the_team_to_the_crossing() {
    let mut world = World::new(1, Tuning::default());
    let guard = world.tuning.picks.guard;
    run(&mut world, guard + 1, inputs(2, Input::NONE));
    assert!(chapters::choosing(&world));
    assert!(chapters::offers_three(&world));
    let at = chapters::CARD[2].center();
    let mut events = Vec::new();
    for seat in 0..2 {
        let mut held = inputs(2, Input::NONE);
        held[seat].pointer = Some((at.x as i32, at.y as i32));
        controls::set(&mut held[seat], controls::SLOT_1, true);
        events.extend(run(&mut world, 1, held));
        controls::set(&mut held[seat], controls::SLOT_1, false);
        events.extend(run(&mut world, 1, held));
    }
    assert!(events.contains(&Event::Chose { campaign: 2 }), "{events:?}");
    assert_eq!(world.chapter, chapters::CROSSING);
    assert_eq!(chapters::campaign_of(world.chapter), 2);
    assert_eq!(world.waves.phase, Phase::Lead);
}

#[test]
fn a_tuning_without_chapter_three_offers_no_third_panel() {
    let mut tuning = Tuning::default();
    tuning.chapters.crossing = 0;
    let mut world = World::new(1, tuning);
    let guard = world.tuning.picks.guard;
    run(&mut world, guard + 1, inputs(1, Input::NONE));
    assert!(chapters::choosing(&world));
    let at = chapters::CARD[2].center();
    let mut held = inputs(1, Input::NONE);
    held[0].pointer = Some((at.x as i32, at.y as i32));
    controls::set(&mut held[0], controls::SLOT_1, true);
    let events = run(&mut world, 2, held);
    assert!(!events.iter().any(|event| matches!(event, Event::Voted { .. })));
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("panel").count(), 4, "Chapter I and Chapter II");
    // Without Chapter II, the card still offers Chapter III.
    let mut tuning = Tuning::default();
    tuning.chapters.square = 0;
    let mut world = World::new(1, tuning);
    run(&mut world, guard + 1, inputs(1, Input::NONE));
    assert!(chapters::choosing(&world));
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("panel").count(), 4, "Chapter I and Chapter III");
}

#[test]
fn the_crossing_plays_by_the_crypt_s_rules_and_the_lich_rises_on_the_bridge() {
    assert_eq!(chapters::role(chapters::CROSSING), chapters::CRYPT);
    assert!(chapters::ends_an_act(chapters::CROSSING));
    let mut world = from("crossing_lich");
    run(&mut world, 2, inputs(2, Input::NONE));
    let lich = world
        .zombies
        .iter()
        .find(|zombie| zombie.kind == Kind::Lich)
        .expect("the lich rose");
    assert_eq!(heights::under(&world.map, lich.feet()), Level::UP, "on the bridge");
    // Its hexes fly down off the bridge.
    assert!(world.waves.last);
}

#[test]
fn the_crossing_s_dawn_ends_the_run_and_a_new_one_opens_with_the_card() {
    let mut world = from("crossing_lich");
    run(&mut world, 2, inputs(2, Input::NONE));
    for zombie in &mut world.zombies {
        zombie.health = 0;
    }
    world.zombies.clear();
    let events = run(&mut world, 2, inputs(2, Input::NONE));
    assert!(events.contains(&Event::LichDown), "{events:?}");
    assert_eq!(world.waves.phase, Phase::Dawn);
    let dawn = world.waves.timer;
    run(&mut world, dawn + 2, inputs(2, Input::NONE));
    assert_eq!(world.chapter, chapters::FARM);
    assert!(chapters::choosing(&world), "a new run opens with the card");
}

#[test]
fn the_crossing_has_its_starts_gates_lights_and_the_lich_s_place() {
    let world = from("chapter_three");
    assert_eq!(world.chapter, chapters::CROSSING);
    assert_eq!(world.map.spawns_of("start").count(), 4);
    assert!(world.map.spawns_of("gate").count() >= 4);
    assert_eq!(world.map.spawns_of("lich").count(), 1);
    assert!(world.map.spawns_of("brazier").count() >= 2);
    for cell in world.map.spawns_of("start") {
        assert_eq!(heights::of_kind(world.map.kind(cell)), Level::GROUND);
    }
}

/// Pictures of Chapter III's crossing, whole and as a seat sees it, its
/// high ground fought over, the lich on the bridge, and the card, in the
/// folder `SHOTS`.
#[test]
#[ignore]
fn pictures_of_chapter_three() {
    let Ok(folder) = std::env::var("SHOTS") else {
        println!("set SHOTS to a folder for the pictures");
        return;
    };
    std::fs::create_dir_all(&folder).unwrap();
    let mut world = from("chapter_three");
    run(&mut world, 2, inputs(2, Input::NONE));
    let assets = Assets::of::<World>().unwrap();
    let bounds = world.bounds();
    let mut list = DrawList::new();
    list.tiles(&world.map);
    let frame = rasterize_at(&list, assets, (bounds.w as u32, bounds.h as u32), Overlay::Off);
    frame.write_png(format!("{folder}/chapter-three-crossing-whole-map.png"), 2).unwrap();
    shot(&world, &folder, "chapter-three-start");
    let mut world = from("high_ground");
    run(&mut world, 110, inputs(2, Input::NONE));
    shot(&world, &folder, "chapter-three-wizard-on-the-hill");
    let mut world = from("crossing_lich");
    run(&mut world, 150, inputs(2, Input::NONE));
    shot(&world, &folder, "chapter-three-lich-on-the-bridge");
    // The card as a new run opens.
    let mut world = World::new(1, Tuning::default());
    let guard = world.tuning.picks.guard;
    run(&mut world, guard + 1, inputs(2, Input::NONE));
    let at = chapters::CARD[2].center();
    let mut held = inputs(2, Input::NONE);
    held[0].pointer = Some((at.x as i32 - 20, at.y as i32));
    run(&mut world, 1, held);
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    world.draw_cursor(0, held[0].pointer, &mut list);
    let frame = rasterize_at(&list, assets, World::CANVAS_SIZE, Overlay::Off);
    frame.write_png(format!("{folder}/chapter-three-card.png"), 2).unwrap();
}

/// Seat 0's picture of `world` as a PNG in `folder`, named `name`.
fn shot(world: &World, folder: &str, name: &str) {
    let assets = Assets::of::<World>().unwrap();
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    let frame = rasterize_at(&list, assets, World::CANVAS_SIZE, Overlay::Off);
    frame.write_png(format!("{folder}/{name}.png"), 2).unwrap();
}
