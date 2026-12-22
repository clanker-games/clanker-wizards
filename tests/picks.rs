//! The picks of M2: a wave held raises the team's level, each seat in play is
//! dealt a card of choices that differ and fit, a click on a panel takes one
//! and changes the numbers its spell is cast with, a card left stays the
//! same, the breather holds for a pick, and a fall takes it all.

use wizards::controls;
use engine::prelude::*;
use wizards::picks::{self, PANELS};
use wizards::{Choice, Event, Phase, SEATS, Slot, Spell, Tuning, Upgrade, World, Zombie};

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

/// A world whose first wave waits for as long as a test needs, and whose
/// cards deal upgrades and boons only: `with_spells` deals new spells too.
fn quiet(seed: u64) -> World {
    let mut world = with_spells(seed);
    world.tuning.picks.spell_weight = 0;
    world
}

fn with_spells(seed: u64) -> World {
    let mut tuning = as_before();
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
    controls::set(&mut held[seat], controls::SLOT_1, true);
    events.extend(run(world, 1, held));
    controls::set(&mut held[seat], controls::SLOT_1, false);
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
            if let Choice::Upgrade { slot, upgrade } = *choice {
                let held = world.seats[seat].slots[slot as usize];
                assert!(upgrade.fits(held.spell), "{upgrade:?} on {:?}", held.spell);
            }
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
    world.tuning.upgrades.only(Upgrade::Power);
    world.seats[0].slots = [Slot::of(Spell::Firebolt); wizards::SLOTS];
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
    controls::set(&mut held[0], controls::SLOT_1, true);
    run(&mut world, 1, held);
    assert!(world.seats[0].card.is_some());
    run(&mut world, 1, inputs(1, Input::NONE));

    let events = click(&mut world, 0, 1, 0);
    let Choice::Upgrade { slot, .. } = dealt[0] else {
        panic!("{dealt:?}");
    };
    assert!(events.contains(&Event::Picked {
        by: 0,
        choice: dealt[0],
        slot: None,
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
    controls::set(&mut cast[0], controls::SLOT_1, true);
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
    assert_eq!(slot.wait_of(tuning), (wait as f32 * 0.75).round() as u32);
    assert!(slot.reach(tuning, tuning.spells.nova.reach) > reach * 1.15);
}

#[test]
fn a_rank_never_passes_its_most() {
    let mut world = quiet(2);
    world.tuning.upgrades.only(Upgrade::QuickHands);
    world.seats[0].slots = [Slot::of(Spell::Firebolt); wizards::SLOTS];
    let most = world.tuning.upgrades.quick_hands.most as u32;
    // Every pick there is: three slots, each to its most of Quick hands.
    for _ in 0..3 * most + 2 {
        hold_a_wave(&mut world, 1);
        if world.seats[0].card.is_some() {
            click(&mut world, 0, 1, 0);
        }
    }
    for slot in &world.seats[0].slots[..world.seats[0].open()] {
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
    controls::set(&mut held[0], controls::SLOT_2, true);
    assert_eq!(casts(&run(&mut world, 30, held)), 0);
    held[0].a = false;
    controls::set(&mut held[0], controls::SLOT_2, false);
    run(&mut world, 1, held);

    // The press that takes it, held on, casts nothing.
    held[0].pointer = over(2);
    run(&mut world, 1, held);
    controls::set(&mut held[0], controls::SLOT_1, true);
    let events = run(&mut world, 30, held);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Picked { .. }))
    );
    assert!(world.seats[0].card.is_none());
    assert_eq!(casts(&events), 0);
    // Let go and pressed again, it casts.
    controls::set(&mut held[0], controls::SLOT_1, false);
    run(&mut world, 1, held);
    controls::set(&mut held[0], controls::SLOT_1, true);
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
    // Alone, with the chapter's own stand-up spent: down is a fall.
    world.waves.lone_stood = world.tuning.wizard.lone_stands;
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

/// A zombie with its middle `offset` from seat 0's wizard.
fn zombie_near(world: &mut World, offset: Vec2) -> usize {
    let center = world.seats[0].wizard.center() + offset;
    let cell = world.map.cell_at(center).expect("on the map");
    let id = world.ids.next_id();
    let health = world.tuning.zombie.health;
    world
        .zombies
        .push(Zombie::at(&world.map, cell, id, health, 0));
    world.zombies.len() - 1
}

/// Where on the canvas a point of the map is drawn for seat 0.
fn on_screen(world: &World, at: Vec2) -> (i32, i32) {
    let at = at - wizards::view::camera_of(world, 0);
    (at.x as i32, at.y as i32)
}

/// Seat 0's slot 0 holds `spell` with `rank` of `upgrade`.
fn with(world: &mut World, spell: Spell, upgrade: Upgrade, rank: u8) {
    let mut slot = Slot::of(spell);
    slot.ranks[upgrade.index()] = rank;
    world.seats[0].slots[0] = slot;
}

/// Seat 0 casts slot 0 once, at the ground `toward` from its wizard.
fn cast_at(world: &mut World, toward: Vec2) -> Vec<Event> {
    let ground = world.seats[0].wizard.center() + toward;
    let mut held = inputs(1, Input::NONE);
    held[0].pointer = Some(on_screen(world, ground + wizards::wizards::HAND));
    controls::set(&mut held[0], controls::SLOT_1, true);
    run(world, 1, held)
}

#[test]
fn twin_casts_two_bolts_in_a_fan_and_two_orbs_side_by_side() {
    let mut world = quiet(9);
    with(&mut world, Spell::Firebolt, Upgrade::Twin, 1);
    cast_at(&mut world, vec2(80.0, 0.0));
    assert_eq!(world.bolts.len(), 2);
    let (a, b) = (world.bolts[0].vel, world.bolts[1].vel);
    assert!(
        a.y < 0.0 && b.y > 0.0 || a.y > 0.0 && b.y < 0.0,
        "{a:?} {b:?}"
    );
    assert!((a.y + b.y).abs() < 0.01 && a.x > 150.0);

    let mut world = quiet(9);
    with(&mut world, Spell::Frost, Upgrade::Twin, 2);
    cast_at(&mut world, vec2(60.0, 0.0));
    assert_eq!(world.orbs.len(), 3);
    let mut ys: Vec<f32> = world.orbs.iter().map(|orb| orb.to.y).collect();
    ys.sort_by(f32::total_cmp);
    assert!(ys[0] < ys[1] && ys[1] < ys[2], "{ys:?}");
}

#[test]
fn bolts_of_twin_count_toward_the_most_in_the_air() {
    let mut world = quiet(9);
    with(&mut world, Spell::Firebolt, Upgrade::Twin, 2);
    world.seats[0].slots[1] = world.seats[0].slots[0];
    world.seats[0].slots[2] = world.seats[0].slots[0];
    let mut held = inputs(1, Input::NONE);
    held[0].pointer = Some((300, 20));
    controls::set(&mut held[0], controls::SLOT_1, true);
    controls::set(&mut held[0], controls::SLOT_2, true);
    held[0].a = true;
    for _ in 0..60 {
        run(&mut world, 1, held);
        assert!(world.bolts.len() <= wizards::spells::MOST_BOLTS);
    }
}

#[test]
fn pierce_hurts_two_in_a_row_with_one_bolt() {
    for (rank, hurt) in [(0, 1), (1, 2)] {
        let mut world = quiet(10);
        with(&mut world, Spell::Firebolt, Upgrade::Pierce, rank);
        let first = zombie_near(&mut world, vec2(32.0, 0.0));
        let second = zombie_near(&mut world, vec2(64.0, 0.0));
        let health = world.tuning.zombie.health;
        let (a, b) = (world.zombies[first].id, world.zombies[second].id);
        cast_at(&mut world, vec2(100.0, 0.0));
        run(&mut world, 40, inputs(1, Input::NONE));
        let hurt_now = [a, b]
            .iter()
            .filter(|id| {
                world
                    .zombies
                    .iter()
                    .find(|zombie| zombie.id == **id)
                    .is_none_or(|zombie| zombie.health < health)
            })
            .count();
        assert_eq!(hurt_now, hurt, "rank {rank}");
    }
}

#[test]
fn burning_hurts_a_zombie_after_the_hit() {
    let mut world = quiet(11);
    with(&mut world, Spell::Firebolt, Upgrade::Burning, 1);
    world.tuning.zombie.health = 1000;
    let index = zombie_near(&mut world, vec2(30.0, 0.0));
    world.zombies[index].health = 1000;
    cast_at(&mut world, vec2(60.0, 0.0));
    run(&mut world, 20, inputs(1, Input::NONE));
    let zombie = &world.zombies[index];
    assert!(zombie.burn > 0, "it burns");
    let after_hit = zombie.health;
    assert_eq!(after_hit, 1000 - world.tuning.spells.firebolt.damage);
    run(&mut world, 200, inputs(1, Input::NONE));
    let burned = after_hit - world.zombies[index].health;
    let ticks = 180 / world.tuning.zombie.burn_every;
    assert_eq!(burned, ticks * world.tuning.zombie.burn_damage);
    assert_eq!(world.zombies[index].burn, 0);
    // And the burning shows.
    let mut world2 = world.clone();
    world2.zombies[index].burn = 40;
    let mut list = DrawList::new();
    world2.draw(&mut list);
    assert!(list.tagged("burning").count() > 0);
}

#[test]
fn deep_chill_slows_longer_and_slower_and_force_throws_farther() {
    let land = |rank: u8| {
        let mut world = quiet(12);
        with(&mut world, Spell::Frost, Upgrade::DeepChill, rank);
        cast_at(&mut world, vec2(40.0, 0.0));
        (world.orbs[0].slow_steps, world.orbs[0].slow)
    };
    let (steps, share) = land(0);
    let (deep_steps, deep_share) = land(2);
    assert!(
        deep_steps > steps && deep_share < share,
        "{deep_steps} {deep_share}"
    );

    let thrown = |rank: u8| {
        let mut world = quiet(13);
        with(&mut world, Spell::Nova, Upgrade::Force, rank);
        world.tuning.zombie.health = 1000;
        let index = zombie_near(&mut world, vec2(16.0, 0.0));
        world.zombies[index].health = 1000;
        let start = world.zombies[index].body.center();
        cast_at(&mut world, vec2(40.0, 0.0));
        run(&mut world, 20, inputs(1, Input::NONE));
        world.zombies[index].body.center().distance(start)
    };
    let (plain, forced) = (thrown(0), thrown(3));
    assert!(forced > plain * 1.3, "{forced} against {plain}");
}

#[test]
fn a_heart_more_is_a_heart_more_and_full_at_once() {
    let mut world = quiet(14);
    world.tuning.upgrades.only(Upgrade::Power);
    world.tuning.upgrades.heart.weight = 1;
    world.tuning.upgrades.power.weight = 0;
    hold_a_wave(&mut world, 1);
    let dealt = choices(&world, 0);
    assert_eq!(
        dealt,
        [Choice::Boon {
            boon: wizards::Boon::Heart
        }]
    );
    world.seats[0].wizard.hearts = 1;
    click(&mut world, 0, 1, 0);
    let most = world.tuning.wizard.hearts + 1;
    assert_eq!(world.seats[0].wizard.hearts, most);
    assert_eq!(world.seats[0].hearts_most(&world.tuning, world.chapter), most);
}

#[test]
fn waves_get_tougher() {
    let tuning = as_before();
    let first = wizards::waves::health_in(&tuning, 1);
    assert_eq!(first, tuning.zombie.health);
    let fifth = wizards::waves::health_in(&tuning, 5);
    assert!(fifth > first + first / 3, "{fifth}");
}

/// A world whose cards deal new spells only: one choice a card.
fn spells_only(seed: u64) -> World {
    let mut world = with_spells(seed);
    for upgrade in Upgrade::ALL {
        world.tuning.upgrades.of_mut(upgrade).weight = 0;
    }
    for boon in wizards::Boon::ALL {
        world.tuning.upgrades.of_boon_mut(boon).weight = 0;
    }
    world
}

/// A press of `button` (0 the left, 1 the right, 2 Space) at `pointer`, after
/// a step without it, then let go.
fn press(world: &mut World, button: usize, pointer: Option<(i32, i32)>) -> Vec<Event> {
    let mut held = inputs(1, Input::NONE);
    held[0].pointer = pointer;
    let mut events = run(world, 1, held);
    match button {
        0 => controls::set(&mut held[0], controls::SLOT_1, true),
        1 => controls::set(&mut held[0], controls::SLOT_2, true),
        _ => held[0].a = true,
    }
    events.extend(run(world, 1, held));
    events
}

#[test]
fn a_new_spell_goes_in_the_slot_whose_button_was_pressed() {
    for (button, pointer, slot) in [
        (1, Some((160, 20)), 1),
        (2, Some((160, 20)), 2),
        (0, Some((160, 20)), 0),
        // The left button on a slot's box puts it in that slot.
        (0, Some((260, 140)), 2),
    ] {
        let mut world = spells_only(20);
        hold_a_wave(&mut world, 1);
        let dealt = choices(&world, 0);
        let [Choice::Spell { spell }] = dealt[..] else {
            panic!("{dealt:?}");
        };
        assert!(!Slot::START.iter().any(|held| held.spell == spell));
        // The first press chooses it: nothing changes yet.
        click(&mut world, 0, 1, 0);
        assert_eq!(world.seats[0].slots, Slot::START);
        let card = world.seats[0].card.as_ref().expect("still up");
        assert_eq!(card.chosen_spell(), Some(spell));
        // The second puts it in the slot.
        let events = press(&mut world, button, pointer);
        assert_eq!(world.seats[0].slots[slot].spell, spell, "button {button}");
        assert!(events.contains(&Event::Picked {
            by: 0,
            choice: Choice::Spell { spell },
            slot: Some(slot as u8),
        }));
        assert!(world.seats[0].card.is_none());
        // And the press that put it casts nothing while it is held.
        let mut held = inputs(1, Input::NONE);
        held[0].pointer = pointer;
        controls::set(&mut held[0], controls::SLOT_1, button == 0);
        controls::set(&mut held[0], controls::SLOT_2, button == 1);
        held[0].a = button == 2;
        let events = run(&mut world, 30, held);
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, Event::Cast { .. })),
            "{events:?}"
        );
    }
}

#[test]
fn the_ranks_that_fit_the_new_spell_stay_and_the_rest_go() {
    let mut firebolt = Slot::of(Spell::Firebolt);
    for (upgrade, rank) in [
        (Upgrade::Power, 2),
        (Upgrade::Pierce, 1),
        (Upgrade::Burning, 2),
        (Upgrade::Twin, 1),
        (Upgrade::QuickHands, 3),
    ] {
        firebolt.ranks[upgrade.index()] = rank;
    }
    let lance = firebolt.with(Spell::Lance);
    assert_eq!(lance.spell, Spell::Lance);
    assert_eq!(lance.rank(Upgrade::Power), 2);
    assert_eq!(lance.rank(Upgrade::Pierce), 1);
    assert_eq!(lance.rank(Upgrade::Twin), 1);
    assert_eq!(lance.rank(Upgrade::QuickHands), 3);
    assert_eq!(
        lance.rank(Upgrade::Burning),
        0,
        "burning is lost from fire to frost"
    );
    let holy = firebolt.with(Spell::Holy);
    assert_eq!(holy.rank(Upgrade::Pierce), 0);
    assert_eq!(holy.rank(Upgrade::Twin), 0);
    assert_eq!(holy.rank(Upgrade::Power), 2);

    // And through the card.
    let mut world = spells_only(21);
    world.seats[0].slots[0] = firebolt;
    hold_a_wave(&mut world, 1);
    let Choice::Spell { spell } = choices(&world, 0)[0] else {
        panic!();
    };
    click(&mut world, 0, 1, 0);
    press(&mut world, 0, Some((160, 20)));
    assert_eq!(world.seats[0].slots[0], firebolt.with(spell));
}

#[test]
fn a_click_on_another_panel_changes_the_choice() {
    let mut world = with_spells(22);
    world.tuning.upgrades.only(Upgrade::Power);
    world.tuning.picks.spell_weight = 50;
    hold_a_wave(&mut world, 1);
    let dealt = choices(&world, 0);
    let spell_at = dealt
        .iter()
        .position(|choice| matches!(choice, Choice::Spell { .. }))
        .expect("a spell on the card");
    let other = (spell_at + 1) % dealt.len();
    click(&mut world, 0, 1, spell_at);
    assert!(world.seats[0].card.as_ref().unwrap().chosen.is_some());
    let events = click(&mut world, 0, 1, other);
    assert!(events.contains(&Event::Picked {
        by: 0,
        choice: dealt[other],
        slot: None,
    }));
    assert_eq!(
        world.seats[0].slots.map(|slot| slot.spell),
        Slot::START.map(|slot| slot.spell)
    );
}

#[test]
fn a_seat_is_never_dealt_a_spell_it_holds_and_a_card_has_one_spell_at_most() {
    for seed in 0..60 {
        let mut world = with_spells(seed);
        world.tuning.picks.spell_weight = 20;
        world.seats[0].slots[1] = Slot::of(Spell::Pot);
        hold_a_wave(&mut world, 1);
        let dealt = choices(&world, 0);
        let spells: Vec<Spell> = dealt
            .iter()
            .filter_map(|choice| match choice {
                Choice::Spell { spell } => Some(*spell),
                _ => None,
            })
            .collect();
        assert!(spells.len() <= 1, "seed {seed}: {dealt:?}");
        for spell in spells {
            assert!(
                !world.seats[0].slots.iter().any(|slot| slot.spell == spell),
                "seed {seed}: dealt {spell:?}, which it holds"
            );
        }
    }
}

#[test]
fn the_new_spells_of_one_breather_differ_seat_to_seat() {
    for seed in 0..20 {
        let mut world = spells_only(seed);
        hold_a_wave(&mut world, 4);
        let mut dealt: Vec<Choice> = (0..4).map(|seat| choices(&world, seat)[0]).collect();
        dealt.sort_by_key(|choice| format!("{choice:?}"));
        dealt.dedup();
        assert_eq!(dealt.len(), 4, "seed {seed}");
    }
}

#[test]
fn the_slots_stand_under_the_card_while_a_spell_is_chosen() {
    let mut world = spells_only(23);
    world.seats[0].slots[0].ranks[Upgrade::Burning.index()] = 2;
    hold_a_wave(&mut world, 1);
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    assert_eq!(list.tagged("slot_box").count(), 0);
    click(&mut world, 0, 1, 0);
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    assert!(list.tagged("slot_box").count() >= 3);
}

/// Seat 0 holds `waves` waves alone, taking panel 0 at each breather.
fn hold_alone(world: &mut World, waves: u32) {
    for _ in 0..waves {
        hold_a_wave(world, 1);
        click(world, 0, 1, 0);
    }
}

#[test]
fn a_late_joiner_owes_the_level_and_is_dealt_card_after_card() {
    let mut world = quiet(30);
    hold_alone(&mut world, 3);
    assert_eq!(world.waves.level, 3);
    assert_eq!(world.waves.phase, Phase::Breather);
    // Seat 1 comes in, in the breather, never played: it owes all three.
    run(&mut world, 1, inputs(2, Input::NONE));
    assert!(world.seats[1].in_play());
    assert_eq!(picks::owed(&world, 1), 3);
    assert!(picks::card_up(&world, 1));
    assert!(wizards::waves::held_for_a_pick(&world));
    for left in (0..3).rev() {
        click(&mut world, 1, 2, 1);
        assert_eq!(picks::owed(&world, 1), left);
        // The next card is up at once while it still owes.
        assert_eq!(picks::card_up(&world, 1), left > 0, "{left} left");
    }
    assert_eq!(world.seats[1].picked, 3);
}

#[test]
fn the_breather_holds_for_a_late_joiner_only_to_its_most() {
    let mut world = quiet(31);
    hold_alone(&mut world, 2);
    run(&mut world, 1, inputs(2, Input::NONE));
    let hold = world.tuning.picks.hold;
    let events = run(&mut world, hold + 5, inputs(2, Input::NONE));
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::WaveStarted { .. })),
        "the wave comes at the most"
    );
    // What it still owes waits on its card for the next breather.
    assert_eq!(picks::owed(&world, 1), 2);
    assert!(world.seats[1].card.is_some());
    assert!(!picks::card_up(&world, 1));
}

#[test]
fn a_seat_that_comes_back_has_its_slots_and_owes_what_it_missed() {
    let mut world = quiet(32);
    world.tuning.upgrades.only(Upgrade::Power);
    hold_a_wave(&mut world, 2);
    click(&mut world, 0, 2, 0);
    click(&mut world, 1, 2, 0);
    let kept = world.seats[1].slots;
    assert_ne!(kept, Slot::START);
    // Seat 1 goes for two waves.
    let mut away = inputs(2, Input::NONE);
    away[1] = Input::AWAY;
    run(&mut world, 1, away);
    assert!(!world.seats[1].here);
    for _ in 0..2 {
        world.waves.phase = Phase::Wave;
        world.waves.to_come = 0;
        world.zombies.clear();
        run(&mut world, 1, away);
        click_alone(&mut world);
    }
    assert_eq!(world.waves.level, 3);
    // It comes back, in the breather, with what it had, two picks behind.
    run(&mut world, 1, inputs(2, Input::NONE));
    assert!(world.seats[1].in_play());
    assert_eq!(world.seats[1].slots, kept);
    assert_eq!(picks::owed(&world, 1), 2);
    assert!(picks::card_up(&world, 1));
}

/// Seat 0 takes panel 0 while seat 1 is away.
fn click_alone(world: &mut World) {
    let mut held = inputs(2, Input::NONE);
    held[1] = Input::AWAY;
    held[0].pointer = over(0);
    run(world, 1, held);
    controls::set(&mut held[0], controls::SLOT_1, true);
    run(world, 1, held);
}

#[test]
fn teammates_see_who_is_choosing_and_what_each_took() {
    let mut world = quiet(33);
    world.tuning.upgrades.only(Upgrade::Power);
    hold_a_wave(&mut world, 2);
    let took = |world: &World, seat: u32| {
        let mut list = DrawList::new();
        world.draw_seat(seat, &mut list);
        list.tagged("took").count()
    };
    assert_eq!(took(&world, 1), 0);
    click(&mut world, 0, 2, 0);
    assert!(took(&world, 1) > 0, "seat 1 sees what seat 0 took");
    assert_eq!(took(&world, 0), 0, "but not seat 0 itself");
    let seat_0 = world.seats[0].took.expect("a pick");
    assert_eq!(seat_0.choice.name(), "POWER");
    run(&mut world, picks::TOOK_SHOWS, inputs(2, Input::NONE));
    assert_eq!(took(&world, 1), 0, "and only for a few seconds");
}

/// How far seat 0's wizard walks right in a second with `rank` of Swift feet.
fn walked_in_a_second(rank: u8) -> f32 {
    let mut world = quiet(15);
    run(&mut world, 1, inputs(1, Input::NONE));
    world.seats[0].boons[wizards::Boon::SwiftFeet.index()] = rank;
    let start = world.seats[0].wizard.feet();
    let right = Input {
        right: true,
        ..Input::NONE
    };
    run(&mut world, 60, inputs(1, right));
    world.seats[0].wizard.feet().x - start.x
}

#[test]
fn swift_feet_walks_a_tenth_faster_a_rank() {
    let speed = as_before().wizard.speed;
    let plain = walked_in_a_second(0);
    assert!((plain - speed).abs() <= 2.0, "walked {plain}");
    for rank in 1..=2 {
        let swift = walked_in_a_second(rank);
        let want = speed * (1.0 + 0.1 * f32::from(rank));
        assert!(
            (swift - want).abs() <= 2.0,
            "rank {rank} walked {swift}, not {want}"
        );
    }
}

/// The steps seat 1's wizard, down where seat 0 stands, takes to stand up,
/// with `rank` of Steady hands on seat 0.
fn steps_to_stand_up(rank: u8) -> u32 {
    let mut world = quiet(16);
    run(&mut world, 1, inputs(2, Input::NONE));
    world.seats[0].boons[wizards::Boon::SteadyHands.index()] = rank;
    let at = world.seats[0].wizard.body;
    let fallen = &mut world.seats[1].wizard;
    fallen.body = at;
    fallen.hearts = 0;
    fallen.down = true;
    for step in 1..=1_000 {
        if run(&mut world, 1, inputs(2, Input::NONE)).contains(&Event::Revived { on: 1 }) {
            return step;
        }
    }
    panic!("never stood up");
}

#[test]
fn steady_hands_stands_a_friend_up_in_half_the_time() {
    let steps = as_before().wizard.revive_steps;
    assert_eq!(steps_to_stand_up(0), steps);
    assert_eq!(steps_to_stand_up(1), steps / 2);
}

#[test]
fn the_three_boons_are_dealt_each_to_its_most_and_no_further() {
    use wizards::Boon;
    let mut world = quiet(17);
    world.tuning.upgrades.only(Upgrade::Power);
    world.tuning.upgrades.power.weight = 0;
    for boon in Boon::ALL {
        world.tuning.upgrades.of_boon_mut(boon).weight = 1;
    }
    hold_a_wave(&mut world, 1);
    let mut dealt = choices(&world, 0);
    dealt.sort_by_key(|choice| match choice {
        Choice::Boon { boon } => boon.index(),
        _ => usize::MAX,
    });
    let all: Vec<Choice> = Boon::ALL.map(|boon| Choice::Boon { boon }).to_vec();
    assert_eq!(dealt, all);

    for boon in Boon::ALL {
        let most = world.tuning.upgrades.of_boon(boon).most;
        world.seats[0].boons[boon.index()] = most;
    }
    let could = picks::could_deal(&world, 0);
    assert!(could.is_empty(), "{could:?}");
}

#[test]
fn a_spell_s_own_upgrade_is_dealt_only_once_its_slot_holds_two_ranks() {
    let own = |ranks: u8| {
        let mut world = quiet(18);
        run(&mut world, 1, inputs(1, Input::NONE));
        world.seats[0].slots[0].ranks[Upgrade::Power.index()] = ranks;
        picks::could_deal(&world, 0)
            .into_iter()
            .filter_map(|(choice, _)| match choice {
                Choice::Upgrade { upgrade, .. } if upgrade.own() => Some(upgrade),
                _ => None,
            })
            .collect::<Vec<Upgrade>>()
    };
    assert_eq!(own(0), []);
    assert_eq!(own(1), []);
    // The firebolt's slot has two ranks: its burst is dealt, and the frost
    // orb's rime and the nova's pull are not, their slots having none.
    assert_eq!(own(2), [Upgrade::Burst]);
    for (upgrade, spell) in [
        (Upgrade::Burst, Spell::Firebolt),
        (Upgrade::Rime, Spell::Frost),
        (Upgrade::Pull, Spell::Nova),
    ] {
        let fits: Vec<Spell> = Spell::ALL
            .into_iter()
            .filter(|other| upgrade.fits(*other))
            .collect();
        assert_eq!(fits, [spell], "{upgrade:?}");
    }
}

#[test]
fn burst_hurts_what_stands_round_the_zombie_a_firebolt_strikes() {
    for (rank, hurt) in [(0, 1), (2, 2)] {
        let mut world = quiet(19);
        with(&mut world, Spell::Firebolt, Upgrade::Burst, rank);
        let first = zombie_near(&mut world, vec2(32.0, 0.0));
        let beside = zombie_near(&mut world, vec2(32.0, 10.0));
        let health = world.tuning.zombie.health;
        let (a, b) = (world.zombies[first].id, world.zombies[beside].id);
        cast_at(&mut world, vec2(100.0, 0.0));
        run(&mut world, 20, inputs(1, Input::NONE));
        let health_of = |id: u32| {
            world
                .zombies
                .iter()
                .find(|zombie| zombie.id == id)
                .map_or(0, |zombie| zombie.health)
        };
        let hurt_now = [a, b].iter().filter(|id| health_of(**id) < health).count();
        assert_eq!(hurt_now, hurt, "rank {rank}");
        if rank == 2 {
            // A rank is half the bolt's damage: two, all of it.
            let damage = world.tuning.spells.firebolt.damage;
            assert_eq!(health_of(b), health - damage);
        }
    }
}

#[test]
fn rime_leaves_ice_that_slows_what_walks_onto_it_later() {
    for rank in [0, 1] {
        let mut world = quiet(20);
        with(&mut world, Spell::Frost, Upgrade::Rime, rank);
        cast_at(&mut world, vec2(40.0, 0.0));
        let flight = world.tuning.spells.frost.flight;
        run(&mut world, flight + 1, inputs(1, Input::NONE));
        let ice: Vec<_> = world
            .patches
            .iter()
            .filter(|patch| patch.spell == Spell::Frost)
            .collect();
        if rank == 0 {
            assert!(ice.is_empty());
            continue;
        }
        assert_eq!(ice.len(), 1);
        assert_eq!(ice[0].life, world.tuning.spells.frost.rime_steps);
        // A zombie put on the ice after it landed is slowed.
        let at = ice[0].pos;
        let index = zombie_near(&mut world, vec2(40.0, 0.0));
        let center = world.zombies[index].body.center();
        world.zombies[index].body.x += (at.x - center.x).round() as i32;
        world.zombies[index].body.y += (at.y - center.y).round() as i32;
        assert_eq!(world.zombies[index].slow, 0);
        // A deep chill that has long run out leaves no mark on how hard the
        // ice slows it.
        world.zombies[index].slow_share = 0.1;
        let (every, steps) = (
            world.tuning.spells.frost.rime_every,
            world.tuning.spells.frost.rime_steps,
        );
        run(&mut world, every, inputs(1, Input::NONE));
        assert!(world.zombies[index].slow > 0, "slowed on the ice");
        assert_eq!(
            world.zombies[index].slow_share,
            world.tuning.spells.frost.slow
        );
        // And it melts.
        run(&mut world, steps, inputs(1, Input::NONE));
        assert!(
            world
                .patches
                .iter()
                .all(|patch| patch.spell != Spell::Frost)
        );
        // The ice shows.
        let mut world2 = quiet(20);
        with(&mut world2, Spell::Frost, Upgrade::Rime, 1);
        cast_at(&mut world2, vec2(40.0, 0.0));
        run(&mut world2, flight + 1, inputs(1, Input::NONE));
        let mut list = DrawList::new();
        world2.draw(&mut list);
        assert!(list.tagged("ice_patch").count() > 0);
    }
}

#[test]
fn pull_draws_in_what_stands_beyond_the_nova_then_throws_it() {
    let mut world = quiet(21);
    with(&mut world, Spell::Nova, Upgrade::Pull, 2);
    world.tuning.zombie.health = 1000;
    let reach = world.tuning.spells.nova.reach;
    // Beyond the nova's reach, within the pull's.
    let index = zombie_near(&mut world, vec2(reach * 1.6, 0.0));
    world.zombies[index].health = 1000;
    world.tuning.zombie.speed = 0.0;
    let wizard = world.seats[0].wizard.center();
    let before = world.zombies[index].body.center().distance(wizard);
    let events = cast_at(&mut world, vec2(40.0, 0.0));
    assert!(events.contains(&Event::Pull { by: 0 }), "{events:?}");
    assert_eq!(world.zombies[index].health, 1000, "no throw yet");
    // The wizard drew them onto itself: nothing hurts it through the pull
    // and the throw.
    let pulling = world.tuning.spells.nova.pull_steps;
    let guard = world.tuning.spells.nova.pull_guard;
    assert!(guard > pulling, "the guard outlasts the pull");
    assert!(world.seats[0].wizard.guarded());
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("pull_ring").count() > 0);
    run(&mut world, pulling - 2, inputs(1, Input::NONE));
    let pulled = world.zombies[index].body.center().distance(wizard);
    assert!(pulled < before - 4.0, "pulled from {before} to {pulled}");
    let events = run(&mut world, 3, inputs(1, Input::NONE));
    assert!(world.zombies[index].health < 1000, "thrown and hurt");
    assert!(world.seats[0].wizard.guarded(), "guarded as they fly");
    let throw = Event::Burst {
        by: 0,
        spell: Spell::Nova,
    };
    assert!(events.contains(&throw), "{events:?}");
    // Each is heard: the pull's sound, then the nova's.
    let sounds = std::fs::read_to_string("assets/sounds.toml").unwrap();
    for event in [Event::Pull { by: 0 }, throw] {
        let sound = World::sound_seat(&event, 0).expect("a sound");
        assert!(sounds.contains(&format!("[{sound}]")), "{sound}");
    }
    run(&mut world, 20, inputs(1, Input::NONE));
    let thrown = world.zombies[index].body.center().distance(wizard);
    assert!(thrown > pulled, "thrown out to {thrown}");
}

#[test]
fn a_slot_s_ranks_show_as_pips_over_its_square() {
    let mut world = quiet(22);
    run(&mut world, 1, inputs(1, Input::NONE));
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("slot_ranks").count(), 0);
    world.seats[0].slots[1].ranks[Upgrade::Power.index()] = 3;
    let mut list = DrawList::new();
    world.draw(&mut list);
    // Its backing and a pip a rank, on slot 1 alone.
    assert_eq!(list.tagged("slot_ranks").count(), 1 + 3);
}

/// The top line of the HUD as seat 0 sees it.
fn top_line(world: &World) -> String {
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    list.tagged("wave")
        .filter_map(|command| match &command.op {
            engine::Op::Text { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

#[test]
fn while_anyone_picks_the_breather_counts_nothing_till_its_last_seconds() {
    let mut world = quiet(5);
    hold_a_wave(&mut world, 2);
    assert!(top_line(&world).ends_with("PICKING"), "{}", top_line(&world));
    let hold = world.tuning.picks.hold;
    assert!(hold >= 60 * 60, "a minute to pick, at least");
    let to = hold - 300 - world.waves.in_phase;
    run(&mut world, to, inputs(2, Input::NONE));
    assert!(top_line(&world).ends_with("PICK IN 5"), "{}", top_line(&world));
    // Both pick: the breather's own count is shown, or the wave comes.
    click(&mut world, 0, 2, 0);
    click(&mut world, 1, 2, 0);
    assert!(!top_line(&world).contains("PICK"), "{}", top_line(&world));
}

#[test]
fn a_spell_given_up_is_not_dealt_again_till_the_run_starts_over() {
    let mut world = spells_only(20);
    hold_a_wave(&mut world, 1);
    let dealt = choices(&world, 0);
    let [Choice::Spell { spell }] = dealt[..] else {
        panic!("{dealt:?}");
    };
    // It takes the place of the firebolt, on the left button.
    click(&mut world, 0, 1, 0);
    press(&mut world, 0, Some((160, 20)));
    assert_eq!(world.seats[0].slots[0].spell, spell);
    assert_eq!(world.seats[0].given_up, vec![Spell::Firebolt]);
    let dealt_now = |world: &World| -> Vec<Spell> {
        picks::could_deal(world, 0)
            .into_iter()
            .filter_map(|(choice, _)| match choice {
                Choice::Spell { spell } => Some(spell),
                _ => None,
            })
            .collect()
    };
    let could = dealt_now(&world);
    assert!(!could.contains(&Spell::Firebolt), "{could:?}");
    assert!(!could.contains(&spell), "it holds it");
    // A run that starts over may deal it again.
    picks::forget(&mut world);
    assert!(world.seats[0].given_up.is_empty());
    assert!(!dealt_now(&world).contains(&Spell::Firebolt), "the start holds it");
    world.seats[0].slots[0] = Slot::of(Spell::Pot);
    assert!(dealt_now(&world).contains(&Spell::Firebolt));
}

/// A press of the left button on slot `slot`'s square in the HUD, then let go.
fn click_square(world: &mut World, slot: usize) -> Vec<Event> {
    let center = picks::SLOT_SQUARES[slot].center();
    let at = Some((center.x as i32, center.y as i32));
    let mut events = press(world, 0, at);
    let mut held = inputs(1, Input::NONE);
    held[0].pointer = at;
    events.extend(run(world, 1, held));
    events
}

#[test]
fn between_waves_two_clicks_on_the_slots_swap_their_spells_and_ranks() {
    let mut world = quiet(3);
    run(&mut world, 1, inputs(1, Input::NONE));
    world.seats[0].slots[0].ranks[Upgrade::Power.index()] = 2;
    let start = world.seats[0].slots;
    let mut events = click_square(&mut world, 0);
    assert_eq!(world.seats[0].swap_from, Some(0));
    events.extend(click_square(&mut world, 2));
    let slots = world.seats[0].slots;
    assert_eq!((slots[0], slots[1], slots[2]), (start[2], start[1], start[0]));
    assert_eq!(world.seats[0].swap_from, None);
    assert!(events.contains(&Event::Swapped { by: 0, from: 0, to: 2 }));
    assert!(
        !events.iter().any(|event| matches!(event, Event::Cast { .. })),
        "a click on a square casts nothing: {events:?}"
    );
    // A click on the one taken up puts it down.
    click_square(&mut world, 1);
    click_square(&mut world, 1);
    assert_eq!(world.seats[0].swap_from, None);
    assert_eq!(world.seats[0].slots, slots);

    // In a wave the squares are no buttons.
    world.waves.phase = Phase::Wave;
    world.waves.to_come = 50;
    click_square(&mut world, 0);
    click_square(&mut world, 1);
    assert_eq!(world.seats[0].slots, slots);
    assert_eq!(world.seats[0].swap_from, None);
}

#[test]
fn no_swap_while_the_card_is_up() {
    let mut world = quiet(3);
    hold_a_wave(&mut world, 1);
    assert!(world.seats[0].card.is_some());
    assert!(!picks::may_swap(&world, 0));
    let slots = world.seats[0].slots;
    click_square(&mut world, 0);
    click_square(&mut world, 1);
    assert_eq!(world.seats[0].slots, slots);
}

/// The playtest of 2026-12-16's tuning, as the game plays: the click guard,
/// the wait after the last pick and the kit drawn from the bottom tier.
fn as_played(seed: u64) -> World {
    let mut tuning = Tuning::default().chapter_one();
    tuning.waves.first = 100_000;
    tuning.picks.spell_weight = 0;
    World::new(seed, tuning)
}

#[test]
fn a_card_takes_no_click_in_the_breather_s_first_moments() {
    let mut world = as_played(5);
    let guard = world.tuning.picks.guard;
    assert!(guard > 0);
    hold_a_wave(&mut world, 1);
    assert!(world.seats[0].card.is_some());
    // A click still meant for the wave's last zombie, as the card comes up.
    let events = click(&mut world, 0, 1, 0);
    assert!(!events.iter().any(|event| matches!(event, Event::Picked { .. })));
    assert!(world.seats[0].card.is_some());
    // Nor is the panel lit under the mouse yet.
    let mut list = DrawList::new();
    wizards::view::cursor(&world, 0, over(0), &mut list);
    assert_eq!(list.tagged("panel_lit").count(), 0);
    // Past the guard, a click takes it.
    run(&mut world, guard, inputs(1, Input::NONE));
    let events = click(&mut world, 0, 1, 0);
    assert!(events.iter().any(|event| matches!(event, Event::Picked { .. })));
}

#[test]
fn the_last_pick_leaves_time_to_swap_before_the_wave() {
    let mut world = as_played(5);
    let (breather, ready) = (world.tuning.waves.breather, world.tuning.picks.ready);
    assert!(ready > 0);
    hold_a_wave(&mut world, 2);
    let guard = world.tuning.picks.guard;
    run(&mut world, guard, inputs(2, Input::NONE));
    click(&mut world, 0, 2, 0);
    // Seat 1 takes its card after the breather's own time has run out.
    run(&mut world, breather + 60, inputs(2, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Breather);
    let events = click(&mut world, 1, 2, 2);
    assert!(events.iter().any(|event| matches!(event, Event::Picked { by: 1, .. })));
    assert!(!events.iter().any(|event| matches!(event, Event::WaveStarted { .. })));
    // The team has the ready time to swap in, and then the wave comes.
    assert!(world.waves.timer + 3 >= ready, "{}", world.waves.timer);
    let left = world.waves.timer;
    let events = run(&mut world, left - 1, inputs(2, Input::NONE));
    assert!(!events.iter().any(|event| matches!(event, Event::WaveStarted { .. })));
    assert!(wizards::picks::may_swap(&world, 1));
    let events = run(&mut world, 2, inputs(2, Input::NONE));
    assert!(events.iter().any(|event| matches!(event, Event::WaveStarted { .. })));
}

#[test]
fn each_seat_starts_with_a_fired_spell_and_two_others_of_the_bottom_tier() {
    let kit = Tuning::default().chapter_one().picks.kit;
    assert!(!kit.is_empty());
    let mut kits = std::collections::BTreeSet::new();
    for seed in 1..=12 {
        let world = World::new(seed, Tuning::default().chapter_one());
        for seat in &world.seats {
            let spells: Vec<Spell> = seat.slots[..3].iter().map(|slot| slot.spell).collect();
            assert_eq!(spells[0].shape(), wizards::Shape::Fired, "{spells:?}");
            assert!(spells.iter().all(|spell| kit.contains(spell)), "{spells:?}");
            assert!(spells[0] != spells[1] && spells[1] != spells[2] && spells[0] != spells[2]);
            assert!(seat.slots.iter().all(|slot| slot.ranks.iter().all(|rank| *rank == 0)));
            kits.insert(format!("{spells:?}"));
        }
    }
    // At random: seeds and seats do not all start alike.
    assert!(kits.len() > 4, "{kits:?}");
    // The same seed starts the same.
    assert_eq!(
        World::new(3, Tuning::default().chapter_one()).seats[1].slots,
        World::new(3, Tuning::default().chapter_one()).seats[1].slots
    );
}

#[test]
fn a_fall_draws_each_seat_a_new_kit_of_the_bottom_tier() {
    let mut world = as_played(6);
    let kit = world.tuning.picks.kit.clone();
    world.waves.phase = Phase::Wave;
    world.waves.to_come = 5;
    // Alone, with the chapter's own stand-up spent: down is a fall.
    world.waves.lone_stood = world.tuning.wizard.lone_stands;
    world.seats[0].wizard.hearts = 0;
    world.seats[0].wizard.down = true;
    let fallen = world.tuning.waves.fallen;
    run(&mut world, fallen + 1, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Lead);
    let slots = world.seats[0].slots;
    assert_eq!(slots[0].spell.shape(), wizards::Shape::Fired);
    assert!(slots[..3].iter().all(|slot| kit.contains(&slot.spell)));
}

#[test]
fn with_no_kit_every_seat_starts_with_firebolt_frost_orb_and_nova() {
    let world = World::new(4, as_before());
    assert!(world.seats.iter().all(|seat| seat.slots == Slot::START));
}
