//! Chapter II (2026-12-19): a new run's card of the two campaigns and its
//! vote, the square, the palace and the dungeon, the way on between them,
//! the rules each plays by, the fountain, the bars, and the end in the dawn.

use engine::prelude::*;
use engine::assets::Assets;
use engine::{Overlay, rasterize_at};
use wizards::{Event, Phase, SEATS, Tuning, Wizard, World, chapters, controls};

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

/// Seat `seat`'s wizard stood with its feet in the middle of `cell`.
fn stand_in(world: &mut World, seat: usize, cell: Cell) {
    let square = world.map.cell_rect(cell);
    let hearts = world.seats[seat].wizard.hearts;
    world.seats[seat].wizard = Wizard::new(vec2(square.center().x, square.bottom() - 2.0), hearts);
}

/// A world from `start`, with the card as the game has it.
fn from(start: &str) -> World {
    let tuning = Tuning {
        start: start.to_string(),
        ..Tuning::default()
    };
    World::new(1, tuning)
}

/// Seat 0's picture of `world` as a PNG in `folder`, named `name`.
fn shot(world: &World, folder: &str, name: &str) {
    let assets = Assets::of::<World>().unwrap();
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    let frame = rasterize_at(&list, assets, World::CANVAS_SIZE, Overlay::Off);
    frame.write_png(format!("{folder}/{name}.png"), 2).unwrap();
}

/// The whole of `world`'s map as a PNG in `folder`, its torches lit.
fn map_shot(world: &World, folder: &str, name: &str) {
    let assets = Assets::of::<World>().unwrap();
    let bounds = world.bounds();
    let mut list = DrawList::new();
    list.tiles(&world.map);
    let frame = rasterize_at(&list, assets, (bounds.w as u32, bounds.h as u32), Overlay::Off);
    frame.write_png(format!("{folder}/{name}.png"), 2).unwrap();
}

/// Pictures of Chapter II's maps, whole and as a seat sees them, in the
/// folder `SHOTS`.
#[test]
#[ignore]
fn pictures_of_chapter_two() {
    let Ok(folder) = std::env::var("SHOTS") else {
        println!("set SHOTS to a folder for the pictures");
        return;
    };
    std::fs::create_dir_all(&folder).unwrap();
    for (start, name) in [("chapter_two", "square"), ("palace_in", "palace"), ("dungeon_in", "dungeon")] {
        let mut world = from(start);
        run(&mut world, 2, inputs(2, Input::NONE));
        map_shot(&world, &folder, &format!("{name}-whole"));
        shot(&world, &folder, &format!("{name}-start"));
    }
    for (start, name, steps) in [("palace_boss", "palace-boss-in-the-hall", 100), ("warden", "dungeon-last-boss-in-the-warden-s-hall", 100)] {
        let mut world = from(start);
        run(&mut world, steps, inputs(2, Input::NONE));
        shot(&world, &folder, name);
    }
    // The card as a new run opens, seat 1 having voted for Chapter II.
    let mut world = at_the_card(2);
    vote(&mut world, 2, 1, 1);
    let at = chapters::CARD[1].center();
    let mut held = inputs(2, Input::NONE);
    held[0].pointer = Some((at.x as i32 - 20, at.y as i32));
    run(&mut world, 1, held);
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    world.draw_cursor(0, held[0].pointer, &mut list);
    let assets = Assets::of::<World>().unwrap();
    let frame = rasterize_at(&list, assets, World::CANVAS_SIZE, Overlay::Off);
    frame.write_png(format!("{folder}/card.png"), 2).unwrap();
}

/// A world of `seats` wizards on the farm with the card up, as a new run
/// opens, past the guard on a press.
fn at_the_card(seats: usize) -> World {
    let mut world = World::new(1, Tuning::default());
    let guard = world.tuning.picks.guard;
    run(&mut world, guard + 1, inputs(seats, Input::NONE));
    assert!(chapters::choosing(&world));
    world
}

/// Seat `seat`'s click on panel `panel` of the card: the button down, then up.
fn vote(world: &mut World, seats: usize, seat: usize, panel: usize) -> Vec<Event> {
    let at = chapters::CARD[panel].center();
    let mut held = inputs(seats, Input::NONE);
    held[seat].pointer = Some((at.x as i32, at.y as i32));
    controls::set(&mut held[seat], controls::SLOT_1, true);
    let mut events = run(world, 1, held);
    controls::set(&mut held[seat], controls::SLOT_1, false);
    events.extend(run(world, 1, held));
    events
}

#[test]
fn a_new_run_opens_with_the_card_and_holds_the_farm_s_lead_in() {
    let mut world = World::new(1, Tuning::default());
    assert!(world.tuning.chapters.choose > 0);
    let first = world.tuning.waves.first;
    run(&mut world, first * 3, inputs(1, Input::NONE));
    assert!(chapters::choosing(&world), "the card waits for a vote");
    assert_eq!(world.waves.phase, Phase::Lead);
    assert_eq!(world.chapter, chapters::FARM);
    let mut list = DrawList::new();
    world.draw(&mut list);
    // Three since Chapter III (2026-12-20).
    assert_eq!(list.tagged("panel").count(), 6, "three panels, each filled and outlined");
    // With no vote by its end, the run is Chapter I, and wave 1 comes.
    let left = world.tuning.chapters.choose;
    let events = run(&mut world, left + first + 2, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Chose { campaign: 0 }));
    assert_eq!(world.chapter, chapters::FARM);
    assert_eq!(world.waves.wave, 1);
}

#[test]
fn a_click_on_chapter_two_takes_the_team_to_the_square_and_casts_nothing() {
    let mut world = at_the_card(1);
    let events = vote(&mut world, 1, 0, 1);
    assert!(events.contains(&Event::Voted { by: 0, campaign: 1 }));
    assert!(events.contains(&Event::Chose { campaign: 1 }));
    assert!(!events.iter().any(|event| matches!(event, Event::Cast { .. })));
    assert_eq!(world.chapter, chapters::SQUARE);
    assert_eq!(chapters::chapter(&world).name, "THE SQUARE");
    assert_eq!(world.waves.wave, 0);
    assert_eq!(world.waves.phase, Phase::Lead);
    assert!(world.bolts.is_empty());
    // The run is from scratch: the farm's lead-in again, then wave 1 there.
    let first = world.tuning.waves.first;
    run(&mut world, first + 2, inputs(1, Input::NONE));
    assert_eq!(world.waves.wave, 1);
    assert_eq!(world.chapter, chapters::SQUARE);
}

#[test]
fn the_card_waits_for_every_seat_in_play_and_a_vote_may_change() {
    let mut world = at_the_card(2);
    vote(&mut world, 2, 0, 0);
    vote(&mut world, 2, 0, 1);
    assert!(chapters::choosing(&world), "seat 1 has not voted");
    assert_eq!(world.waves.votes[0], Some(1));
    vote(&mut world, 2, 1, 1);
    assert!(!chapters::choosing(&world));
    assert_eq!(world.chapter, chapters::SQUARE);
    for seat in 0..2 {
        let start = world.start_of(seat);
        let feet = world.seats[seat].wizard.feet();
        let at = world.map.cell_rect(start).center();
        assert!(at.distance(feet) < 16.0, "seat {seat} stands at its start");
    }
}

#[test]
fn the_most_votes_win_and_a_tie_goes_the_lowest_voter_s_way() {
    let mut world = at_the_card(3);
    let seats = [0, 1, 2];
    world.waves.votes = [Some(0), Some(1), None, None];
    assert_eq!(chapters::tally(&world, &seats), 0);
    world.waves.votes = [Some(1), Some(0), None, None];
    assert_eq!(chapters::tally(&world, &seats), 1);
    world.waves.votes = [Some(0), Some(1), Some(1), None];
    assert_eq!(chapters::tally(&world, &seats), 1);
    world.waves.votes = [None; SEATS];
    assert_eq!(chapters::tally(&world, &seats), 0);
}

#[test]
fn a_tuning_without_chapter_two_or_with_choose_0_has_no_card() {
    let mut world = World::new(1, Tuning::default().chapter_one());
    run(&mut world, 2, inputs(1, Input::NONE));
    assert!(!chapters::choosing(&world));
    // With neither Chapter II nor Chapter III (2026-12-20) to offer.
    let mut tuning = Tuning::default();
    tuning.chapters.square = 0;
    tuning.chapters.crossing = 0;
    let mut world = World::new(1, tuning);
    run(&mut world, 2, inputs(1, Input::NONE));
    assert!(!chapters::choosing(&world));
}

#[test]
fn the_square_leads_to_the_palace_and_the_palace_to_the_dungeon() {
    let mut world = from("square_held");
    assert!(chapters::way_open(&world));
    let way = chapters::way_cells(&world);
    assert!(!way.is_empty());
    for seat in 0..2 {
        stand_in(&mut world, seat, way[seat % way.len()]);
    }
    let events = run(&mut world, 2, inputs(2, Input::NONE));
    assert!(events.contains(&Event::WentOn { chapter: chapters::PALACE }));
    assert_eq!(world.chapter, chapters::PALACE);
    assert_eq!(world.waves.chapter_from, world.tuning.chapters.square);
    assert!(world.map.spawns_of("shut_gate").count() > 0, "the gate shuts behind");
    // The palace's waves held, its way down opens and leads to the dungeon.
    let palace = world.tuning.chapters.palace;
    world.waves.wave = world.waves.chapter_from + palace;
    world.waves.butcher_down = true;
    assert!(chapters::done(&world));
    chapters::open(&mut world, &mut Vec::new());
    for seat in 0..2 {
        let way = chapters::way_cells(&world);
        stand_in(&mut world, seat, way[seat % way.len()]);
    }
    run(&mut world, 2, inputs(2, Input::NONE));
    assert_eq!(world.chapter, chapters::DUNGEON);
    assert!(chapters::way_cells(&world).is_empty(), "the dungeon is the end");
    assert!(chapters::ends_an_act(chapters::DUNGEON));
}

#[test]
fn chapter_two_plays_by_chapter_one_s_rules() {
    assert_eq!(chapters::role(chapters::SQUARE), chapters::FARM);
    assert_eq!(chapters::role(chapters::PALACE), chapters::TOWN);
    assert_eq!(chapters::role(chapters::DUNGEON), chapters::CRYPT);
    // The ultimates are dealt in the breather after the square's last wave.
    let world = from("square_held");
    assert!(wizards::picks::owes_ultimate(&world, 0));
    let world = from("chapter_two");
    assert!(!wizards::picks::owes_ultimate(&world, 0));
    // The palace ends in the Mad Regent's wave, the dungeon in the Jailer's.
    let world = from("palace_boss");
    assert!(world.zombies.iter().any(|z| z.kind == wizards::Kind::Regent));
    assert!(!world.zombies.iter().any(|z| z.kind == wizards::Kind::Butcher));
    let world = from("warden");
    assert!(world.zombies.iter().any(|z| z.kind == wizards::Kind::Jailer));
    assert!(!world.zombies.iter().any(|z| z.kind == wizards::Kind::Lich));
    assert!(world.waves.last);
    // The two hearts more come in the dungeon, not before it.
    let tuning = Tuning::default();
    let seat = wizards::Seat::default();
    let square = seat.hearts_most(&tuning, chapters::SQUARE);
    let dungeon = seat.hearts_most(&tuning, chapters::DUNGEON);
    assert_eq!(square, tuning.wizard.hearts);
    assert_eq!(dungeon, tuning.wizard.hearts + tuning.wizard.later_hearts);
    // No fourth slot in Chapter II: that is the second act's.
    let world = from("dungeon_in");
    assert!(!chapters::in_act_two(&world));
    assert!(!wizards::picks::owes_fourth(&world, 0));
}

#[test]
fn the_dungeon_s_dawn_ends_chapter_two_and_a_new_run_opens_with_the_card() {
    let mut world = from("warden");
    for zombie in &mut world.zombies {
        if zombie.kind == wizards::Kind::Jailer {
            zombie.health = 1;
            zombie.burn = 60;
        }
    }
    let events = run(&mut world, 120, inputs(2, Input::NONE));
    assert!(events.iter().any(|event| matches!(event, Event::WaveHeld { .. })));
    assert_eq!(world.waves.phase, Phase::Dawn);
    assert_eq!(world.chapter, chapters::DUNGEON);
    let dawn = world.tuning.zombie.cast.dawn;
    run(&mut world, dawn + 2, inputs(2, Input::NONE));
    assert_eq!(world.chapter, chapters::FARM);
    assert!(chapters::choosing(&world), "a new run, a new card");
}

#[test]
fn a_fall_in_chapter_two_starts_a_new_run_at_the_card() {
    let mut world = from("palace_in");
    run(&mut world, 1, inputs(2, Input::NONE));
    world.waves.phase = Phase::Wave;
    world.waves.to_come = 5;
    for seat in 0..2 {
        world.seats[seat].wizard.down = true;
        world.seats[seat].wizard.hearts = 0;
    }
    let fallen = world.tuning.waves.fallen;
    run(&mut world, fallen + 5, inputs(2, Input::NONE));
    assert_eq!(world.chapter, chapters::FARM);
    assert_eq!(world.seats[0].ultimate, None);
    assert!(chapters::choosing(&world));
}

#[test]
fn spells_fly_over_the_basin_and_between_the_bars_but_bodies_stop() {
    for (start, kind) in [("chapter_two", "basin"), ("dungeon_in", "bars")] {
        let world = from(start);
        assert!(wizards::spells::LOW.contains(&kind));
        let cell = (0..world.map.height())
            .flat_map(|row| (0..world.map.width()).map(move |col| Cell::new(col, row)))
            .find(|cell| world.map.kind(*cell) == Some(kind))
            .unwrap_or_else(|| panic!("{start} has {kind}"));
        assert!(world.map.is_solid(cell), "{kind} stops a body");
    }
}

#[test]
fn the_fountain_s_water_slows_who_wades_it_and_its_statue_stands_in_it() {
    let world = from("chapter_two");
    let statue: Vec<Cell> = (0..world.map.height())
        .flat_map(|row| (0..world.map.width()).map(move |col| Cell::new(col, row)))
        .filter(|cell| world.map.kind(*cell) == Some("statue"))
        .collect();
    assert_eq!(statue.len(), 4);
    let water = (0..world.map.height())
        .flat_map(|row| (0..world.map.width()).map(move |col| Cell::new(col, row)))
        .filter(|cell| world.map.kind(*cell) == Some("water"))
        .count();
    assert!(water > 100, "a very large fountain: {water} cells of water");
    let one = (0..world.map.height())
        .flat_map(|row| (0..world.map.width()).map(move |col| Cell::new(col, row)))
        .find(|cell| world.map.kind(*cell) == Some("water"))
        .unwrap();
    let at = world.map.cell_rect(one).center();
    assert!(wizards::zombies::in_water(&world.map, at));
    assert!(world.tuning.chapters.water < 1.0);
}

#[test]
fn each_chapter_two_map_has_its_starts_gates_and_lights() {
    for (start, name, gates) in [("chapter_two", "THE SQUARE", 8), ("palace_in", "THE PALACE", 4), ("dungeon_in", "THE DUNGEON", 6)] {
        let world = from(start);
        assert_eq!(chapters::chapter(&world).name, name);
        assert!(world.map.spawns_of("start").count() >= 4, "{name}: a start a seat");
        assert_eq!(world.map.spawns_of("gate").count(), gates, "{name}'s gates");
        assert!(world.map.spawns_of("torch").count() >= 6, "{name} is lit");
        assert!(chapters::ambient(&world) != world.tuning.ambient, "{name} has its own dark");
    }
    // The palace's boss rises in its hall, the dungeon's in its warden's hall.
    assert_eq!(from("palace_in").map.spawns_of("regent").count(), 1);
    assert_eq!(from("dungeon_in").map.spawns_of("jailer").count(), 1);
}
