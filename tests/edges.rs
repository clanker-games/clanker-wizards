//! Going over the edges of high ground (2026-12-21), on the crossing: the
//! river waded, slower than its ford; a wizard's dash from high ground down
//! over a cliff or a parapet, never up, and blink held to the same; the
//! light dead dropping down after a wizard where the heavy go round; and
//! the ghoul, which climbs an edge and is knocked off its climb by a hit.

use engine::prelude::*;
use wizards::heights::{self, Goes};
use wizards::{Event, Kind, SEATS, Slot, Spell, Tuning, World, controls, scenarios, waves, zombies};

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

/// Two wizards at the crossing in its lead-in, no wave coming and no
/// zombies, which are hard to down.
fn crossing() -> World {
    let mut tuning = Tuning {
        start: "crossing_in".to_string(),
        ..Tuning::default()
    };
    tuning.chapters.lead = 100_000;
    tuning.zombie.health = 1000;
    let mut world = World::new(1, tuning);
    world.zombies.clear();
    run(&mut world, 1, inputs(2, Input::NONE));
    world
}

/// The feet in the middle of the bottom of cell (`col`, `row`).
fn feet(world: &World, cell: (u32, u32)) -> Vec2 {
    let rect = world.map.cell_rect(Cell::new(cell.0, cell.1));
    vec2(rect.x + rect.w / 2.0, rect.y + rect.h - 1.0)
}

/// Both wizards stood at `a` and `b`.
fn stand(world: &mut World, a: (u32, u32), b: (u32, u32)) {
    let (a, b) = (feet(world, a), feet(world, b));
    scenarios::stand_at(world, 0, a);
    scenarios::stand_at(world, 1, b);
}

fn wizard_level(world: &World, seat: usize) -> heights::Level {
    heights::under(&world.map, world.seats[seat].wizard.feet())
}

fn level_of(world: &World, index: usize) -> heights::Level {
    heights::under(&world.map, world.zombies[index].feet())
}

/// Seat 0 presses Shift once with `keys` held, then lets go for `steps`.
fn dash(world: &mut World, keys: Input, steps: u32) {
    let press = Input { shift: true, ..keys };
    let mut held = inputs(2, Input::NONE);
    held[0] = press;
    run(world, 1, held);
    run(world, steps, inputs(2, Input::NONE));
}

const DOWN: Input = Input { down: true, ..Input::NONE };
const UP: Input = Input { up: true, ..Input::NONE };
const RIGHT: Input = Input { right: true, ..Input::NONE };
const LEFT: Input = Input { left: true, ..Input::NONE };

// The hill's top by its south cliff and the ground under that cliff; the
// deck by its east parapet and the river beside it; open ground, the ford
// and the river.
const HILL_EDGE: (u32, u32) = (38, 24);
const BELOW: (u32, u32) = (38, 27);
const HILL: (u32, u32) = (39, 21);
const DECK_EDGE: (u32, u32) = (29, 15);
const GROUND: (u32, u32) = (15, 30);
const FORD: (u32, u32) = (7, 15);
const RIVER: (u32, u32) = (15, 15);

#[test]
fn the_river_is_waded_slower_than_its_ford() {
    let walked = |from: (u32, u32)| {
        let mut world = crossing();
        stand(&mut world, from, GROUND);
        let before = world.seats[0].wizard.center().x;
        let mut held = inputs(2, Input::NONE);
        held[0] = RIGHT;
        run(&mut world, 30, held);
        world.seats[0].wizard.center().x - before
    };
    let (dry, ford, river) = (walked((10, 33)), walked(FORD), walked(RIVER));
    let tuning = crossing().tuning.chapters.clone();
    assert!(tuning.deep < tuning.water && tuning.water < 1.0);
    assert!(river > 0.0, "the river is waded");
    assert!((ford - dry * tuning.water).abs() <= 1.5, "{ford} of {dry}");
    assert!((river - dry * tuning.deep).abs() <= 1.5, "{river} of {dry}");

    // The dead wade it as slowly.
    let mut world = crossing();
    stand(&mut world, (40, 15), (40, 15));
    let at = feet(&world, RIVER);
    let index = scenarios::zombie_at(&mut world, Kind::Walker, at);
    let share = zombies::wade_share(&world.map, world.zombies[index].feet(), &world.tuning.chapters);
    assert_eq!(share, world.tuning.chapters.deep);
    assert!(zombies::in_water(&world.map, world.zombies[index].feet()));
    let before = world.zombies[index].body.center();
    run(&mut world, 120, inputs(2, Input::NONE));
    let went = world.zombies[index].body.center().distance(before);
    let whole = world.tuning.zombie.speed * 2.0;
    assert!(went > 2.0 && went < whole * 0.6, "{went} of {whole}");
}

#[test]
fn a_dash_from_high_ground_goes_down_over_the_edge() {
    // Off the hill, over its cliff two cells thick.
    let mut world = crossing();
    stand(&mut world, HILL_EDGE, GROUND);
    assert_eq!(wizard_level(&world, 0), heights::Level::UP);
    let mut held = inputs(2, Input::NONE);
    held[0] = Input { shift: true, ..DOWN };
    run(&mut world, 1, held);
    let mut flew = 0;
    for _ in 0..40 {
        run(&mut world, 1, inputs(2, Input::NONE));
        let wizard = &world.seats[0].wizard;
        if wizard.hop.is_some() {
            flew += 1;
            assert!(wizard.guarded(), "nothing hurts it in the air");
        }
    }
    assert!(flew > 0, "it went over the cliff");
    let wizard = &world.seats[0].wizard;
    assert!(wizard.hop.is_none());
    assert_eq!(wizard_level(&world, 0), heights::Level::GROUND);
    let cell = world.map.cell_at(wizard.center()).expect("on the map");
    assert_eq!((cell.col, cell.row), BELOW);
    assert!(!world.map.blocks(wizard.body.rect()));

    // Off the bridge, over its parapet, into the river.
    let mut world = crossing();
    stand(&mut world, DECK_EDGE, GROUND);
    dash(&mut world, RIGHT, 30);
    let wizard = &world.seats[0].wizard;
    let cell = world.map.cell_at(wizard.center()).expect("on the map");
    assert_eq!(world.map.kind(cell), Some("river"), "{cell}");
    assert_eq!(cell.col, 31);

    // The next dash waits as after any.
    let mut world = crossing();
    stand(&mut world, HILL_EDGE, GROUND);
    let mut held = inputs(2, Input::NONE);
    held[0] = Input { shift: true, ..DOWN };
    run(&mut world, 1, held);
    while world.seats[0].wizard.hop.is_some() || world.seats[0].wizard.dash > 0 {
        run(&mut world, 1, inputs(2, Input::NONE));
    }
    assert_eq!(world.seats[0].wizard.dash_wait, world.tuning.wizard.dash.wait);
}

#[test]
fn no_dash_goes_up_and_none_goes_over_with_no_drop_in_the_tuning() {
    // From under the cliff, and from the river under the parapet.
    for (from, keys) in [(BELOW, UP), ((31, 15), LEFT), ((45, 21), LEFT)] {
        let mut world = crossing();
        stand(&mut world, from, GROUND);
        dash(&mut world, keys, 30);
        let wizard = &world.seats[0].wizard;
        assert_eq!(wizard_level(&world, 0), heights::Level::GROUND, "{from:?}");
        let cell = world.map.cell_at(wizard.center()).expect("on the map");
        assert_eq!((cell.col, cell.row), from);
    }
    // A dash on the hill that does not reach the edge stays up.
    let mut world = crossing();
    stand(&mut world, HILL, GROUND);
    dash(&mut world, DOWN, 30);
    assert_eq!(wizard_level(&world, 0), heights::Level::UP);
    // With no `drop`, as a tuning from before it, a dash stops at the edge.
    let mut world = crossing();
    world.tuning.wizard.dash.drop = 0.0;
    stand(&mut world, HILL_EDGE, GROUND);
    dash(&mut world, DOWN, 30);
    assert_eq!(wizard_level(&world, 0), heights::Level::UP);
    let old: wizards::wizards::DashTuning = Default::default();
    assert_eq!(old.drop, 0.0);
}

/// Seat 0 presses its first slot once, aimed at the ground `at`.
fn cast_at(world: &mut World, at: Vec2) {
    let at = at + wizards::wizards::HAND - wizards::view::camera_of(world, 0);
    let mut held = inputs(2, Input::NONE);
    held[0].pointer = Some((at.x as i32, at.y as i32));
    controls::set(&mut held[0], controls::SLOT_1, true);
    run(world, 1, held);
    controls::set(&mut held[0], controls::SLOT_1, false);
    run(world, 1, held);
}

#[test]
fn blink_lands_on_its_level_or_below_never_a_level_up() {
    // From under the cliff at the hill's top: it stays below.
    let mut world = crossing();
    world.seats[0].slots[0] = Slot::of(Spell::Blink);
    stand(&mut world, BELOW, GROUND);
    let target = feet(&world, HILL);
    cast_at(&mut world, target);
    assert_eq!(wizard_level(&world, 0), heights::Level::GROUND);
    // From the hill's top down past its cliff: it lands on the ground.
    let mut world = crossing();
    world.seats[0].slots[0] = Slot::of(Spell::Blink);
    stand(&mut world, HILL_EDGE, GROUND);
    let target = feet(&world, (38, 29));
    cast_at(&mut world, target);
    assert_eq!(wizard_level(&world, 0), heights::Level::GROUND);
    let cell = world.map.cell_at(world.seats[0].wizard.center()).expect("on the map");
    assert!(cell.row >= 27, "{cell}");
    // And along the hill's top it stays up.
    let mut world = crossing();
    world.seats[0].slots[0] = Slot::of(Spell::Blink);
    stand(&mut world, (36, 21), GROUND);
    let target = feet(&world, (42, 21));
    cast_at(&mut world, target);
    assert_eq!(wizard_level(&world, 0), heights::Level::UP);
    let cell = world.map.cell_at(world.seats[0].wizard.center()).expect("on the map");
    assert!(cell.col >= 40, "{cell}");
}

#[test]
fn a_walker_drops_down_after_a_wizard_and_a_brute_goes_round() {
    assert_eq!(Kind::Walker.goes(), Goes::Down);
    assert_eq!(Kind::Runner.goes(), Goes::Down);
    assert_eq!(Kind::Ghoul.goes(), Goes::Up);
    for kind in [Kind::Brute, Kind::Knight, Kind::Bloater, Kind::Spitter, Kind::Archer] {
        assert_eq!(kind.goes(), Goes::Round, "{kind:?}");
    }

    let mut world = crossing();
    stand(&mut world, (38, 29), (39, 29));
    let at = feet(&world, HILL_EDGE);
    let index = scenarios::zombie_at(&mut world, Kind::Walker, at);
    let (mut flew, mut stood) = (0, 0);
    for _ in 0..90 {
        let events = run(&mut world, 1, inputs(2, Input::NONE));
        let walker = &world.zombies[index];
        if walker.hop.is_some() {
            flew += 1;
        }
        if walker.land > 0 {
            stood += 1;
            // It stands where it landed, and bites nothing.
            assert_eq!(walker.vel, Vec2::ZERO);
            assert!(!events.iter().any(|event| matches!(event, Event::Hurt { .. })));
        }
        if flew > 0 && walker.hop.is_none() && walker.land == 0 {
            break;
        }
    }
    assert!(flew > 0, "it came down over the cliff");
    assert_eq!(stood as u32, world.tuning.zombie.climb.land);
    assert_eq!(level_of(&world, index), heights::Level::GROUND);
    let cell = world.map.cell_at(world.zombies[index].body.center()).expect("on the map");
    assert_eq!((cell.col, cell.row), BELOW);

    // A brute there goes round by the slope, never over.
    let mut world = crossing();
    stand(&mut world, (38, 29), (39, 29));
    let index = scenarios::zombie_at(&mut world, Kind::Brute, at);
    let before = world.zombies[index].body.center();
    let mut sloped = false;
    for _ in 0..400 {
        run(&mut world, 1, inputs(2, Input::NONE));
        assert!(world.zombies[index].hop.is_none());
        sloped |= level_of(&world, index) == heights::Level::RAMP;
    }
    assert!(sloped, "it came down by the slope");

    // With no drop in the tuning, as one from before it, a walker goes round.
    let mut world = crossing();
    world.tuning.zombie.climb = heights::ClimbTuning::default();
    stand(&mut world, (38, 29), (39, 29));
    let index = scenarios::zombie_at(&mut world, Kind::Walker, at);
    for _ in 0..240 {
        run(&mut world, 1, inputs(2, Input::NONE));
        assert!(world.zombies[index].hop.is_none());
    }
    assert!(world.zombies[index].body.center().x < before.x - 8.0);
}

#[test]
fn a_ghoul_climbs_the_cliff_and_a_hit_knocks_it_off() {
    // Both wizards on the hill; a ghoul under its cliff.
    let ghoul_under = |world: &mut World| {
        stand(world, (38, 22), (40, 22));
        let at = feet(world, BELOW);
        scenarios::zombie_at(world, Kind::Ghoul, at)
    };
    let mut world = crossing();
    let index = ghoul_under(&mut world);
    let mut climbed = 0;
    for _ in 0..400 {
        run(&mut world, 1, inputs(2, Input::NONE));
        let ghoul = &world.zombies[index];
        if let Some(hop) = ghoul.hop {
            assert!(hop.up);
            climbed += 1;
        } else if climbed > 0 {
            break;
        }
    }
    // Two cells of cliff, each `steps` of climbing.
    assert_eq!(climbed as u32, world.tuning.zombie.climb.steps * 2);
    assert_eq!(level_of(&world, index), heights::Level::UP);

    // A hit as it climbs: back where it started, and stunned.
    let mut world = crossing();
    let index = ghoul_under(&mut world);
    while world.zombies[index].hop.is_none() {
        run(&mut world, 1, inputs(2, Input::NONE));
    }
    let from = world.zombies[index].hop.expect("climbing").from;
    run(&mut world, 30, inputs(2, Input::NONE));
    assert!(world.zombies[index].hop.is_some());
    zombies::hurt(&mut world, index, 1, 0);
    let ghoul = &world.zombies[index];
    assert!(ghoul.hop.is_none());
    assert_eq!(ghoul.stun, world.tuning.zombie.climb.fall_stun);
    assert_eq!(vec2(ghoul.body.x as f32, ghoul.body.y as f32), from);
    assert_eq!(level_of(&world, index), heights::Level::GROUND);
    assert!(!world.map.blocks(ghoul.body.rect()));

    // A walker under the cliff goes round by the slope.
    let mut world = crossing();
    stand(&mut world, (38, 22), (40, 22));
    let at = feet(&world, BELOW);
    let index = scenarios::zombie_at(&mut world, Kind::Walker, at);
    let before = world.zombies[index].body.center();
    for _ in 0..240 {
        run(&mut world, 1, inputs(2, Input::NONE));
        assert!(world.zombies[index].hop.is_none());
    }
    assert!(world.zombies[index].body.center().distance(before) > 8.0);
    assert_eq!(level_of(&world, index), heights::Level::GROUND);
}

#[test]
fn the_ghoul_comes_only_where_there_is_an_edge_to_climb() {
    let rolled = |world: &mut World| {
        world.waves.wave = world.tuning.zombie.ghoul.from + 1;
        (0..400).filter(|_| waves::kind_for(world) == Kind::Ghoul).count()
    };
    let mut world = crossing();
    assert!(heights::has_edges(&world.map));
    assert!(rolled(&mut world) > 20);
    let mut farm = World::new(1, Tuning::default().chapter_one());
    assert!(!heights::has_edges(&farm.map));
    assert_eq!(rolled(&mut farm), 0);
    // It has its page in the codex.
    assert!(wizards::codex::KINDS.contains(&Kind::Ghoul));
    assert!(Kind::ALL.contains(&Kind::Ghoul));
}

/// The kinds of the cells on the way from `from` to the goal.
fn kinds_on(world: &World, ways: &heights::Ways, from: (u32, u32)) -> Vec<String> {
    let mut cell = Cell::new(from.0, from.1);
    let mut kinds = Vec::new();
    for _ in 0..400 {
        kinds.push(world.map.kind(cell).unwrap_or("").to_string());
        match ways.step_from(cell) {
            Some(next) => cell = next,
            None => break,
        }
    }
    assert_eq!(ways.distance(cell), Some(0), "the way ends on the goal");
    kinds
}

#[test]
fn the_dead_take_the_bridge_when_it_is_near_and_wade_when_it_is_far() {
    let world = crossing();
    let links = heights::links(&world.map);
    assert!(!links.is_empty());
    let chapters = &world.tuning.chapters;
    let ways = |goal: (u32, u32), goes| {
        heights::ways(&world.map, &[Cell::new(goal.0, goal.1)], goes, &links, chapters)
    };
    // From the north road to the south road: over the bridge.
    let round = ways((27, 26), Goes::Round);
    let near = kinds_on(&world, &round, (27, 5));
    assert!(near.iter().any(|kind| kind == "deck"), "{near:?}");
    assert!(!near.iter().any(|kind| kind == "river"));
    // From far east of it to the bank across: through the river.
    let east = ways((50, 22), Goes::Round);
    let far = kinds_on(&world, &east, (48, 8));
    assert!(far.iter().any(|kind| kind == "river"), "{far:?}");
    assert!(!far.iter().any(|kind| kind == "deck"));

    // To a wizard under the hill's cliff from its top: a walker's way goes
    // straight over, a brute's round by the slope.
    let top = (HILL_EDGE.0, HILL_EDGE.1);
    let down = ways(BELOW, Goes::Down);
    let over = down.step_from(Cell::new(top.0, top.1)).expect("a way");
    assert_eq!((over.col, over.row), BELOW);
    let round = ways(BELOW, Goes::Round);
    let slope = kinds_on(&world, &round, top);
    assert!(slope.iter().any(|kind| kind == "slope"), "{slope:?}");
    assert!(down.distance(Cell::new(top.0, top.1)) < round.distance(Cell::new(top.0, top.1)));
    // To a wizard on the hill from under its cliff: only a ghoul's goes up it.
    let up = ways(top, Goes::Up);
    let climb = up.step_from(Cell::new(BELOW.0, BELOW.1)).expect("a way");
    assert_eq!((climb.col, climb.row), top);
    let down = ways(top, Goes::Down);
    let walk = down.step_from(Cell::new(BELOW.0, BELOW.1)).expect("a way");
    assert!(walk.row >= 27, "{walk}");
}

#[test]
fn a_fight_over_the_edges_steps_the_same_twice() {
    let fight = || {
        let mut world = crossing();
        stand(&mut world, (38, 22), (38, 29));
        for (kind, at) in [
            (Kind::Ghoul, (36, 28)),
            (Kind::Ghoul, (46, 22)),
            (Kind::Walker, (40, 23)),
            (Kind::Runner, (37, 20)),
            (Kind::Brute, (41, 20)),
            (Kind::Walker, (20, 15)),
        ] {
            let at = feet(&world, at);
            scenarios::zombie_at(&mut world, kind, at);
        }
        let mut held = inputs(2, Input::NONE);
        for step in 0..600u32 {
            held[0] = Input { shift: step % 90 == 0, down: step % 180 < 90, up: step % 180 >= 90, ..Input::NONE };
            run(&mut world, 1, held);
        }
        world
    };
    let (a, b) = (fight(), fight());
    assert!(a == b);
    assert!(a.zombies.len() == 6 || a.seats.iter().any(|seat| seat.wizard.down));
}

/// What the dead's ways cost a step on the crossing, each field of the three:
/// `cargo test --release --test edges what_the_ways_cost -- --ignored
/// --nocapture`.
#[test]
#[ignore]
#[allow(clippy::disallowed_types)]
fn what_the_ways_cost() {
    let world = crossing();
    let goals: Vec<Cell> = [(27, 26), (38, 22), (10, 30), (45, 8)]
        .into_iter()
        .map(|(col, row)| Cell::new(col, row))
        .collect();
    let rounds = 2_000;
    let started = std::time::Instant::now();
    for _ in 0..rounds {
        std::hint::black_box(heights::links(&world.map));
    }
    println!("links: {:.1} us", started.elapsed().as_secs_f64() * 1e6 / rounds as f64);
    let links = heights::links(&world.map);
    for goes in [Goes::Round, Goes::Down, Goes::Up] {
        let started = std::time::Instant::now();
        for _ in 0..rounds {
            std::hint::black_box(heights::ways(&world.map, &goals, goes, &links, &world.tuning.chapters));
        }
        println!("{goes:?}: {:.1} us", started.elapsed().as_secs_f64() * 1e6 / rounds as f64);
    }
    let open = world.map.open_kinds();
    let started = std::time::Instant::now();
    for _ in 0..rounds {
        std::hint::black_box(world.map.distance_field(&goals, &open, Neighbors::Eight));
    }
    println!("the engine's field: {:.1} us", started.elapsed().as_secs_f64() * 1e6 / rounds as f64);
}

/// Seat 0's picture of `world` as a PNG in `folder`, named `name`.
fn shot(world: &World, folder: &str, name: &str) {
    let assets = engine::assets::Assets::of::<World>().unwrap();
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    let frame = engine::rasterize_at(&list, assets, World::CANVAS_SIZE, engine::Overlay::Off);
    frame.write_png(format!("{folder}/{name}.png"), 4).unwrap();
}

/// Pictures of the edges in the folder `SHOTS`: a wizard in the air off the
/// hill, a walker coming down after it, ghouls on the cliff, and a wizard
/// in the river.
#[test]
#[ignore]
fn pictures_of_the_edges() {
    let Ok(folder) = std::env::var("SHOTS") else {
        println!("set SHOTS to a folder for the pictures");
        return;
    };
    std::fs::create_dir_all(&folder).unwrap();
    // By day, to see it, and past the chapter's name.
    let crossing = || {
        let mut world = crossing();
        world.tuning.chapters.crossing_ambient = Color::hex(0xd0c8c0);
        run(&mut world, 400, inputs(2, Input::NONE));
        world
    };
    // The dash down, a few steps into the air.
    let mut world = crossing();
    stand(&mut world, HILL_EDGE, (40, 29));
    let mut held = inputs(2, Input::NONE);
    held[0] = Input { shift: true, ..DOWN };
    run(&mut world, 1, held);
    while world.seats[0].wizard.hop.is_none_or(|hop| hop.t() < 0.5) {
        run(&mut world, 1, inputs(2, Input::NONE));
    }
    shot(&world, &folder, "edges-dash-down");
    // Walkers coming down after a wizard below.
    let mut world = crossing();
    stand(&mut world, (38, 29), (40, 29));
    for col in [36, 38, 40] {
        let at = feet(&world, (col, 24));
        scenarios::zombie_at(&mut world, Kind::Walker, at);
    }
    while !world.zombies.iter().any(|zombie| zombie.hop.is_some_and(|hop| hop.t() > 0.4)) {
        run(&mut world, 1, inputs(2, Input::NONE));
    }
    shot(&world, &folder, "edges-walkers-drop");
    // Ghouls on the cliff, wizards on the hill.
    let mut world = crossing();
    stand(&mut world, (38, 22), (40, 22));
    for col in [36, 39, 42] {
        let at = feet(&world, (col, 28));
        scenarios::zombie_at(&mut world, Kind::Ghoul, at);
    }
    run(&mut world, 20, inputs(2, Input::NONE));
    shot(&world, &folder, "edges-ghouls-come");
    while !world.zombies.iter().any(|zombie| zombie.hop.is_some_and(|hop| hop.t() > 0.5)) {
        run(&mut world, 1, inputs(2, Input::NONE));
    }
    shot(&world, &folder, "edges-ghouls-climb");
    // A wizard in the river by the bridge.
    let mut world = crossing();
    stand(&mut world, (22, 15), (20, 20));
    run(&mut world, 2, inputs(2, Input::NONE));
    shot(&world, &folder, "edges-in-the-river");
}
