//! A run played alone (playtest, 2026-12-21): the window steps the seats no
//! one sits in with an input that holds nothing, not with one that is away,
//! and three wizards stood idle on the farm, holding up the ready and the
//! vote and drawing waves sized for four. A seat comes in with its player's
//! first input: a mouse, a stick or a key.

use engine::prelude::*;
use wizards::controls;
use wizards::saving::{self, Kept};
use wizards::{Event, Phase, SEATS, Tuning, World, waves};

/// A step as the window played alone takes it: the player's input in the
/// first seat, and nothing held in the rest.
fn alone(input: Input) -> [Input; SEATS] {
    std::array::from_fn(|seat| if seat == 0 { input } else { Input::NONE })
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

fn seats_in(world: &World) -> Vec<usize> {
    world.in_play().map(|(seat, _)| seat).collect()
}

#[test]
fn a_run_played_alone_has_one_wizard_who_readies_and_meets_a_lone_wave() {
    let mut world = World::new(1, Tuning::default().chapter_one());
    run(&mut world, 60, alone(Input::NONE));
    assert_eq!(seats_in(&world), [0]);
    assert_eq!(world.waves.phase, Phase::Lead);
    // One press, and the wave comes: nobody else is waited on.
    run(&mut world, 2, alone(Input::NONE.holding(controls::READY)));
    assert_eq!(world.waves.phase, Phase::Wave);
    assert_eq!(world.waves.size, waves::size_of(&world.tuning.waves, 1, 1));
    // Through the wave too: none comes in to watch it.
    run(&mut world, 120, alone(Input::NONE));
    assert!(world.seats[1..].iter().all(|seat| !seat.here));
}

#[test]
fn a_player_comes_in_with_their_first_input_and_stays_when_they_let_go() {
    for first in [
        Input { pointer: Some((160, 90)), ..Input::NONE },
        Input { aim: (0, 127), ..Input::NONE },
        Input { right: true, ..Input::NONE },
    ] {
        let mut world = World::new(1, Tuning::default().chapter_one());
        run(&mut world, 5, alone(Input::NONE));
        let mut held = alone(Input::NONE);
        held[1] = first;
        run(&mut world, 1, held);
        assert_eq!(seats_in(&world), [0, 1], "{first:?}");
        run(&mut world, 60, alone(Input::NONE));
        assert_eq!(seats_in(&world), [0, 1], "{first:?}");
    }
}

#[test]
fn a_run_saved_alone_with_the_idle_three_is_loaded_with_one_wizard() {
    // A save from before the fix: every seat in it was played.
    let mut before = World::new(1, Tuning::default().chapter_one());
    before.chapter = 4;
    let mut kept = Kept::of(&before);
    for seat in &mut kept.seats {
        seat.played = true;
    }
    let mut world = saving::load(World::new(2, Tuning::default().chapter_one()), &kept);
    run(&mut world, 60, alone(Input::NONE));
    assert_eq!(seats_in(&world), [0]);
}
