//! Ready up between waves (playtest, 2026-12-20): a wizard that owes no pick
//! presses `ready` (R, a pad's B), and once every wizard in play has, the
//! next wave comes at once. A wizard alone goes on as soon as it readies;
//! with friends, the wait holds for each player still to ready, as it did.

use engine::assets::Assets;
use engine::prelude::*;
use engine::{Overlay, rasterize_at};
use wizards::controls;
use wizards::picks::{self, PANELS};
use wizards::waves;
use wizards::{Event, Phase, SEATS, Tuning, World};

fn tuning() -> Tuning {
    let mut tuning = Tuning::default().chapter_one();
    tuning.picks.kit.clear();
    tuning.picks.spell_weight = 0;
    tuning
}

fn inputs(seats: usize) -> [Input; SEATS] {
    std::array::from_fn(|seat| {
        if seat < seats {
            controls::IDLE
        } else {
            Input::AWAY
        }
    })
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

/// The wave on the map is held by `seats` seats, and the breather is past its
/// card's guard.
fn hold_a_wave(world: &mut World, seats: usize) {
    run(world, 1, inputs(seats));
    world.waves.phase = Phase::Wave;
    world.waves.to_come = 0;
    world.zombies.clear();
    run(world, 1, inputs(seats));
    assert_eq!(world.waves.phase, Phase::Breather);
    run(world, world.tuning.picks.guard + 1, inputs(seats));
}

/// Seat `seat` takes the first panel of each card it is dealt till it owes
/// nothing.
fn pick_all(world: &mut World, seat: usize, seats: usize) {
    let center = PANELS[0].center();
    for _ in 0..20 {
        if !picks::owes(world, seat) {
            return;
        }
        let mut held = inputs(seats);
        held[seat].pointer = Some((center.x as i32, center.y as i32));
        run(world, 1, held);
        controls::set(&mut held[seat], controls::SLOT_1, true);
        run(world, 1, held);
        controls::set(&mut held[seat], controls::SLOT_1, false);
        run(world, 1, held);
    }
    assert!(!picks::owes(world, seat), "seat {seat} still owes a pick");
}

/// Seat `seat` presses ready and lets go.
fn ready(world: &mut World, seat: usize, seats: usize) {
    let mut held = inputs(seats);
    controls::set(&mut held[seat], controls::READY, true);
    run(world, 1, held);
    run(world, 1, inputs(seats));
}

#[test]
fn a_wizard_alone_goes_on_as_soon_as_it_readies() {
    let mut world = World::new(1, tuning());
    hold_a_wave(&mut world, 1);
    let wave = world.waves.wave;
    pick_all(&mut world, 0, 1);
    assert_eq!(world.waves.phase, Phase::Breather);
    assert!(world.waves.timer > 60, "the breather still had its wait");
    ready(&mut world, 0, 1);
    assert_eq!(world.waves.phase, Phase::Wave);
    assert_eq!(world.waves.wave, wave + 1);
}

#[test]
fn ready_is_not_taken_while_a_pick_is_owed() {
    let mut world = World::new(2, tuning());
    hold_a_wave(&mut world, 1);
    assert!(picks::owes(&world, 0));
    assert!(!waves::may_ready(&world, 0));
    ready(&mut world, 0, 1);
    assert!(!world.waves.ready[0]);
    assert_eq!(world.waves.phase, Phase::Breather);
}

#[test]
fn without_ready_the_breather_keeps_its_wait() {
    let mut world = World::new(3, tuning());
    hold_a_wave(&mut world, 1);
    pick_all(&mut world, 0, 1);
    let left = world.waves.timer;
    run(&mut world, left - 1, inputs(1));
    assert_eq!(world.waves.phase, Phase::Breather);
    run(&mut world, 2, inputs(1));
    assert_eq!(world.waves.phase, Phase::Wave);
}

#[test]
fn with_friends_the_wait_holds_for_each_player_still_to_ready() {
    let mut world = World::new(4, tuning());
    hold_a_wave(&mut world, 2);
    pick_all(&mut world, 0, 2);
    pick_all(&mut world, 1, 2);
    ready(&mut world, 0, 2);
    assert!(world.waves.ready[0] && !world.waves.ready[1]);
    assert_eq!(waves::not_ready(&world), 1);
    run(&mut world, 30, inputs(2));
    assert_eq!(world.waves.phase, Phase::Breather);
    ready(&mut world, 1, 2);
    assert_eq!(world.waves.phase, Phase::Wave);
}

#[test]
fn a_friend_still_picking_holds_the_ready_team() {
    let mut world = World::new(5, tuning());
    hold_a_wave(&mut world, 2);
    pick_all(&mut world, 0, 2);
    ready(&mut world, 0, 2);
    assert!(picks::owes(&world, 1));
    run(&mut world, 30, inputs(2));
    assert_eq!(world.waves.phase, Phase::Breather);
}

#[test]
fn the_lead_in_ends_when_everyone_readies() {
    let mut tuning = tuning();
    tuning.waves.first = 100_000;
    let mut world = World::new(6, tuning);
    run(&mut world, 2, inputs(1));
    assert_eq!(world.waves.phase, Phase::Lead);
    ready(&mut world, 0, 1);
    assert_eq!(world.waves.phase, Phase::Wave);
    assert_eq!(world.waves.wave, 1);
}

#[test]
fn ready_is_cleared_for_the_next_breather() {
    let mut world = World::new(7, tuning());
    hold_a_wave(&mut world, 1);
    pick_all(&mut world, 0, 1);
    ready(&mut world, 0, 1);
    assert_eq!(world.waves.phase, Phase::Wave);
    assert!(!world.waves.ready[0]);
}

#[test]
fn the_ready_button_is_named_in_the_corner_once_the_picks_are_made() {
    let mut world = World::new(8, tuning());
    hold_a_wave(&mut world, 1);
    let drawn = |world: &World| {
        let mut d = DrawList::new();
        world.draw_seat(0, &mut d);
        d.tagged("ready_word").count() > 0
    };
    assert!(!drawn(&world), "no ready word while a card is up");
    pick_all(&mut world, 0, 1);
    assert!(drawn(&world));
}

/// With `SHOTS=dir`, a lone wizard's breather after its picks, the ready
/// button in the corner.
#[test]
#[ignore]
fn picture_of_ready() {
    let Ok(folder) = std::env::var("SHOTS") else {
        return;
    };
    let mut world = World::new(9, tuning());
    hold_a_wave(&mut world, 1);
    pick_all(&mut world, 0, 1);
    let assets = Assets::of::<World>().unwrap();
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    let frame = rasterize_at(&list, assets, World::CANVAS_SIZE, Overlay::Off);
    frame
        .write_png(format!("{folder}/ready-in-the-corner.png"), 2)
        .unwrap();
}
