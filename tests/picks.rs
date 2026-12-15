//! The picks of M2: a wave held raises the team's level, each seat in play is
//! dealt a card of choices that differ and fit, a click on a panel takes one
//! and changes the numbers its spell is cast with, a card left stays the
//! same, the breather holds for a pick, and a fall takes it all.

use engine::prelude::*;
use wizards::picks::{self, PANELS};
use wizards::{Choice, Event, Phase, SEATS, Slot, Spell, Tuning, Upgrade, World, Zombie};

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

/// A world whose first wave waits for as long as a test needs.
fn quiet(seed: u64) -> World {
    let mut tuning = Tuning::default();
    tuning.waves.first = 100_000;
    World::new(seed, tuning)
}

/// The wave on the map is held, with `seats` seats played: they come in, then
/// the wave is held on the next step.
fn hold_a_wave(world: &mut World, seats: usize) -> Vec<Event> {
    run(world, 1, inputs(seats, Input::NONE));
    world.waves.phase = Phase::Wave;
    world.waves.to_come = 0;
    world.zombies.clear();
    run(world, 1, inputs(seats, Input::NONE))
}

/// The middle of panel `index` on the canvas.
fn over(index: usize) -> Option<(i32, i32)> {
    let center = PANELS[index].center();
    Some((center.x as i32, center.y as i32))
}

/// A press of the left button over panel `index`, after a step with it up.
fn click(world: &mut World, seat: usize, seats: usize, index: usize) -> Vec<Event> {
    let mut held = inputs(seats, Input::NONE);
    held[seat].pointer = over(index);
    let mut events = run(world, 1, held);
    held[seat].mouse_left = true;
    events.extend(run(world, 1, held));
    held[seat].mouse_left = false;
    events.extend(run(world, 1, held));
    events
}

fn choices(world: &World, seat: usize) -> Vec<Choice> {
    let card = world.seats[seat].card.as_ref().expect("a card");
    card.choices.clone()
}

#[test]
fn a_wave_held_deals_each_seat_in_play_three_choices_that_differ_and_fit() {
    let mut world = quiet(1);
    run(&mut world, 1, inputs(3, Input::NONE));
    assert_eq!(world.waves.level, 0);
    assert!(world.seats.iter().all(|seat| seat.card.is_none()));
    hold_a_wave(&mut world, 3);
    assert_eq!(world.waves.level, 1);
    for seat in 0..3 {
        assert_eq!(picks::owed(&world, seat), 1);
        let dealt = choices(&world, seat);
        assert_eq!(dealt.len(), 3, "seat {seat}: {dealt:?}");
        for (index, choice) in dealt.iter().enumerate() {
            assert!(!dealt[..index].contains(choice), "{dealt:?}");
            let Choice::Upgrade { slot, upgrade } = *choice;
            let held = world.seats[seat].slots[slot as usize];
            assert!(upgrade.fits(held.spell), "{upgrade:?} on {:?}", held.spell);
        }
    }
    // A seat away is dealt nothing.
    assert!(world.seats[3].card.is_none());
}

#[test]
fn reach_never_goes_on_a_fired_spell() {
    assert!(!Upgrade::Reach.fits(Spell::Firebolt));
    assert!(Upgrade::Reach.fits(Spell::Frost) && Upgrade::Reach.fits(Spell::Nova));
    assert!(
        Upgrade::ALL
            .iter()
            .all(|upgrade| upgrade.name().len() <= 12)
    );
    assert!(
        (Upgrade::ALL.iter())
            .flat_map(|upgrade| upgrade.says())
            .all(|line| line.len() <= 12)
    );
    assert!(Spell::ALL.iter().all(|spell| spell.name().len() <= 12));
}

/// The bolts it takes seat 0's firebolt to down a walker.
fn bolts_to_down(slot: Slot) -> u32 {
    let world = quiet(1);
    let health = world.tuning.zombie.health;
    let damage = slot.damage(&world.tuning, world.tuning.spells.firebolt.damage);
    health.div_ceil(damage)
}

#[test]
fn a_click_takes_a_panel_and_its_number_changes() {
    let mut world = quiet(1);
    // Only Power on the firebolt can be dealt, so the card is that and no more.
    world.tuning.upgrades.quick_hands.weight = 0;
    world.tuning.upgrades.reach.weight = 0;
    world.seats[0].slots = [Slot::of(Spell::Firebolt); 3];
    hold_a_wave(&mut world, 1);
    let dealt = choices(&world, 0);
    assert_eq!(dealt.len(), 3);
    assert!(dealt.iter().all(|choice| matches!(
        choice,
        Choice::Upgrade {
            upgrade: Upgrade::Power,
            ..
        }
    )));
    let before = bolts_to_down(world.seats[0].slots[0]);

    // A press over nothing takes nothing.
    let mut held = inputs(1, Input::NONE);
    held[0].pointer = Some((2, 150));
    held[0].mouse_left = true;
    run(&mut world, 1, held);
    assert!(world.seats[0].card.is_some());
    run(&mut world, 1, inputs(1, Input::NONE));

    let events = click(&mut world, 0, 1, 0);
    let Choice::Upgrade { slot, .. } = dealt[0];
    assert!(events.contains(&Event::Picked {
        by: 0,
        choice: dealt[0]
    }));
    assert!(world.seats[0].card.is_none());
    assert_eq!(world.seats[0].picked, 1);
    let held = world.seats[0].slots[slot as usize];
    assert_eq!(held.rank(Upgrade::Power), 1);
    // Power to its most downs a walker in fewer bolts than none.
    let mut most = Slot::of(Spell::Firebolt);
    most.ranks[Upgrade::Power.index()] = world.tuning.upgrades.power.most;
    assert!(
        bolts_to_down(most) < before,
        "{} of {before}",
        bolts_to_down(most)
    );

    // And a bolt cast from it carries the damage.
    let damage = held.damage(&world.tuning, world.tuning.spells.firebolt.damage);
    assert_eq!(damage, 25);
    let mut cast = inputs(1, Input::NONE);
    cast[0].pointer = Some((300, 90));
    cast[0].mouse_left = true;
    world.seats[0].slots[0] = held;
    run(&mut world, 1, cast);
    assert_eq!(world.bolts.last().map(|bolt| bolt.damage), Some(25));
}

#[test]
fn quick_hands_shortens_the_wait_and_reach_widens_the_burst() {
    let world = quiet(1);
    let tuning = &world.tuning;
    let mut slot = Slot::of(Spell::Nova);
    let wait = slot.wait_of(tuning);
    let reach = slot.reach(tuning, tuning.spells.nova.reach);
    slot.ranks[Upgrade::QuickHands.index()] = 2;
    slot.ranks[Upgrade::Reach.index()] = 1;
    assert_eq!(slot.wait_of(tuning), wait * 3 / 4);
    assert!(slot.reach(tuning, tuning.spells.nova.reach) > reach * 1.15);
}

#[test]
fn a_rank_never_passes_its_most() {
    let mut world = quiet(2);
    world.tuning.upgrades.power.weight = 0;
    world.tuning.upgrades.reach.weight = 0;
    world.seats[0].slots = [Slot::of(Spell::Firebolt); 3];
    let most = world.tuning.upgrades.quick_hands.most as u32;
    // Every pick there is: three slots, each to its most of Quick hands.
    for _ in 0..3 * most + 2 {
        hold_a_wave(&mut world, 1);
        if world.seats[0].card.is_some() {
            click(&mut world, 0, 1, 0);
        }
    }
    for slot in world.seats[0].slots {
        assert_eq!(slot.rank(Upgrade::QuickHands) as u32, most);
    }
    // With nothing left to deal, what is owed is made empty: no card, no hold.
    assert!(world.seats[0].card.is_none());
    assert_eq!(picks::owed(&world, 0), 0);
}

#[test]
fn a_card_left_stays_the_same_card_at_the_next_breather() {
    let mut world = quiet(3);
    hold_a_wave(&mut world, 1);
    let dealt = choices(&world, 0);
    // The breather runs out with no pick; the wave comes, and the card waits.
    let hold = world.tuning.picks.hold;
    run(&mut world, hold, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Wave);
    assert!(!picks::card_up(&world, 0));
    assert_eq!(choices(&world, 0), dealt);
    world.zombies.clear();
    world.waves.to_come = 0;
    run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Breather);
    assert_eq!(world.waves.level, 2);
    assert_eq!(choices(&world, 0), dealt);
    assert_eq!(picks::owed(&world, 0), 2);

    // Taking it deals the next at once.
    click(&mut world, 0, 1, 1);
    assert_eq!(picks::owed(&world, 0), 1);
    assert!(world.seats[0].card.is_some());
}

#[test]
fn no_cast_while_the_card_is_up_nor_from_the_press_that_took_it() {
    let mut world = quiet(4);
    hold_a_wave(&mut world, 1);
    let casts = |events: &[Event]| {
        events
            .iter()
            .filter(|event| matches!(event, Event::Cast { .. }))
            .count()
    };
    // Every button held with the card up casts nothing.
    let mut held = inputs(1, Input::NONE);
    held[0].pointer = Some((2, 150));
    held[0].a = true;
    held[0].mouse_right = true;
    assert_eq!(casts(&run(&mut world, 30, held)), 0);
    held[0].a = false;
    held[0].mouse_right = false;
    run(&mut world, 1, held);

    // The press that takes it, held on, casts nothing.
    held[0].pointer = over(2);
    run(&mut world, 1, held);
    held[0].mouse_left = true;
    let events = run(&mut world, 30, held);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Picked { .. }))
    );
    assert!(world.seats[0].card.is_none());
    assert_eq!(casts(&events), 0);
    // Let go and pressed again, it casts.
    held[0].mouse_left = false;
    run(&mut world, 1, held);
    held[0].mouse_left = true;
    assert_eq!(casts(&run(&mut world, 1, held)), 1);
}

#[test]
fn the_breather_holds_for_a_pick_and_comes_when_it_is_taken() {
    let mut world = quiet(5);
    hold_a_wave(&mut world, 2);
    let breather = world.tuning.waves.breather;
    // Seat 0 picks at once; seat 1 has not, so the breather holds past its own.
    click(&mut world, 0, 2, 0);
    run(&mut world, breather + 60, inputs(2, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Breather);
    let events = click(&mut world, 1, 2, 2);
    let started = events
        .iter()
        .any(|event| matches!(event, Event::WaveStarted { .. }));
    assert!(started, "{events:?}");
}

#[test]
fn a_fall_takes_the_level_and_the_picks() {
    let mut world = quiet(6);
    hold_a_wave(&mut world, 1);
    click(&mut world, 0, 1, 0);
    hold_a_wave(&mut world, 1);
    assert!(world.seats[0].card.is_some());
    assert!(
        world.seats[0]
            .slots
            .iter()
            .any(|slot| slot.ranks.iter().any(|rank| *rank > 0))
    );

    // Down in a wave: the farm falls, and starts over.
    world.waves.phase = Phase::Wave;
    world.waves.to_come = 5;
    let center = world.seats[0].wizard.center();
    let cell = world.map.cell_at(center).unwrap();
    let id = world.ids.next_id();
    world.zombies.push(Zombie::at(&world.map, cell, id, 40, 0));
    world.seats[0].wizard.hearts = 0;
    world.seats[0].wizard.down = true;
    let fallen = world.tuning.waves.fallen;
    run(&mut world, fallen + 1, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Lead);
    assert_eq!(world.waves.level, 0);
    let seat = &world.seats[0];
    assert_eq!(seat.picked, 0);
    assert!(seat.card.is_none());
    assert_eq!(seat.slots, Slot::START);
}

#[test]
fn one_seed_deals_one_card() {
    let deal = |seed| {
        let mut world = quiet(seed);
        hold_a_wave(&mut world, 4);
        (0..4).map(|seat| choices(&world, seat)).collect::<Vec<_>>()
    };
    assert_eq!(deal(7), deal(7));
    let many: Vec<_> = (1..8).map(deal).collect();
    assert!(many.windows(2).any(|pair| pair[0] != pair[1]));
}

#[test]
fn the_card_is_drawn_on_the_seat_s_own_picture_and_lit_under_the_mouse() {
    let mut world = quiet(8);
    hold_a_wave(&mut world, 2);
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    assert_eq!(list.tagged("panel").count(), 3 * 2);
    world.draw_cursor(0, over(1), &mut list);
    assert!(
        list.tagged("panel_lit")
            .all(|command| command.tag.is_some_and(|tag| tag.id == 1))
    );
    assert!(list.tagged("panel_lit").count() > 0);

    // Once its card is taken, seat 0 sees no panels, and seat 1 still does.
    click(&mut world, 0, 2, 0);
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    assert_eq!(list.tagged("panel").count(), 0);
    let mut list = DrawList::new();
    world.draw_seat(1, &mut list);
    assert_eq!(list.tagged("panel").count(), 3 * 2);
}
