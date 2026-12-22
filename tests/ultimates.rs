//! The ultimates: a card of three when the farm is held, the one chosen kept
//! for the run, cast by its action (Q or the middle mouse button) on a press when its
//! wait is over, and what each of the five does.

use wizards::controls;
use engine::prelude::*;
use wizards::picks::{Choice, PANELS};
use wizards::{Event, Kind, Phase, SEATS, Slot, Spell, Tuning, Upgrade, World, Zombie};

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

/// Seat `seat` of `seats` clicks panel `panel` of its card, and lets go.
fn click_panel(world: &mut World, seats: usize, seat: usize, panel: usize) -> Vec<Event> {
    let at = PANELS[panel].center();
    let mut held = inputs(seats, Input::NONE);
    held[seat].pointer = Some((at.x as i32, at.y as i32));
    controls::set(&mut held[seat], controls::SLOT_1, true);
    let mut events = run(world, 1, held);
    controls::set(&mut held[seat], controls::SLOT_1, false);
    events.extend(run(world, 1, held));
    events
}

/// Two wizards in the breather after the farm's last wave, each with its
/// card of ultimates up.
fn at_the_card() -> World {
    let tuning = Tuning {
        start: "ultimate_card".into(),
        ..Tuning::default().chapter_one()
    };
    let mut world = World::new(3, tuning);
    run(&mut world, 1, inputs(2, Input::NONE));
    world
}

#[test]
fn the_farm_held_deals_each_seat_a_card_of_three_ultimates_first() {
    let mut world = at_the_card();
    for seat in 0..2 {
        let card = world.seats[seat].card.clone().expect("a card");
        assert!(card.of_ultimates(), "seat {seat}: {card:?}");
        assert_eq!(card.choices.len(), 3);
        let mut spells: Vec<Spell> = card
            .choices
            .iter()
            .map(|choice| match choice {
                Choice::Ultimate { spell } => *spell,
                other => panic!("{other:?}"),
            })
            .collect();
        spells.dedup();
        assert_eq!(spells.len(), 3, "three that differ");
        assert!(spells.iter().all(|spell| spell.ultimate()));
    }
    // The breather holds for it, as for a pick.
    let breather = world.tuning.waves.breather;
    run(&mut world, breather + 10, inputs(2, Input::NONE));
    assert_eq!(world.waves.phase, Phase::Breather);

    // A click takes it, and the pick the level owes comes next.
    let Some(Choice::Ultimate { spell }) = world.seats[0].card.as_ref().map(|card| card.choices[1])
    else {
        panic!("an ultimate on the second panel");
    };
    let picked = world.seats[0].picked;
    let events = click_panel(&mut world, 2, 0, 1);
    assert!(events.iter().any(|event| matches!(event, Event::Picked { by: 0, .. })));
    assert_eq!(world.seats[0].ultimate, Some(spell));
    assert_eq!(world.seats[0].picked, picked, "no pick spent on it");
    let card = world.seats[0].card.as_ref().expect("the pick's card");
    assert!(!card.of_ultimates());
    // It is never dealt again this run.
    assert!(!wizards::picks::owes_ultimate(&world, 0));
}

#[test]
fn no_ultimate_is_dealt_before_the_farm_is_held() {
    let tuning = Tuning {
        start: "breather".into(),
        ..Tuning::default().chapter_one()
    };
    let mut world = World::new(3, tuning);
    world.waves.level = 1;
    run(&mut world, 2, inputs(1, Input::NONE));
    let card = world.seats[0].card.as_ref().expect("a card");
    assert!(!card.of_ultimates());
    assert!(!wizards::picks::owes_ultimate(&world, 0));
}

#[test]
fn a_team_is_dealt_the_ultimates_it_does_not_hold() {
    let mut world = at_the_card();
    world.seats[0].card = None;
    world.seats[0].ultimate = Some(Spell::Meteor);
    world.seats[1].card = None;
    world.seats[1].ultimate = None;
    // Seat 0 holds the meteor and has the blizzard on no card: seat 1 is
    // dealt three of the four others, but with seat 0 holding two, the three
    // left.
    world.seats[0].ultimate = Some(Spell::Meteor);
    world.seats[2].ultimate = Some(Spell::Blizzard);
    world.seats[2].here = true;
    wizards::picks::deal(&mut world);
    let card = world.seats[1].card.as_ref().expect("a card");
    let mut spells: Vec<Spell> = card
        .choices
        .iter()
        .filter_map(|choice| match choice {
            Choice::Ultimate { spell } => Some(*spell),
            _ => None,
        })
        .collect();
    spells.sort_by_key(|spell| spell.name());
    assert_eq!(spells, [Spell::Quake, Spell::Rift, Spell::Tempest]);
}

#[test]
fn the_ultimates_are_on_no_other_card_and_no_upgrade_fits_them() {
    let world = at_the_card();
    let could = wizards::picks::could_deal(&world, 0);
    for spell in Spell::ULTIMATES {
        assert!(!Spell::ALL.contains(&spell));
        assert!(
            !could
                .iter()
                .any(|(choice, _)| *choice == Choice::Spell { spell }),
            "{spell:?}"
        );
        for upgrade in Upgrade::ALL {
            assert!(!upgrade.fits(spell), "{upgrade:?} fits {spell:?}");
        }
    }
}

/// A world whose first wave waits, with seat 0 holding `spell` as its
/// ultimate, and zombies hard to down that stand still.
fn holding(spell: Spell) -> World {
    let mut tuning = Tuning::default().chapter_one();
    tuning.waves.first = 100_000;
    tuning.zombie.health = 1000;
    tuning.zombie.speed = 0.0;
    let mut world = World::new(5, tuning);
    world.seats[0].ultimate = Some(spell);
    run(&mut world, 1, inputs(1, Input::NONE));
    world
}

/// A zombie of `kind` with its middle `offset` from seat 0's wizard; its id.
fn zombie_at(world: &mut World, offset: Vec2, kind: Kind) -> u32 {
    let center = world.seats[0].wizard.center() + offset;
    let cell = world.map.cell_at(center).expect("on the map");
    assert!(!world.map.is_solid(cell), "{offset:?} is in a fence");
    let id = world.ids.next_id();
    let health = world.tuning.zombie.health;
    let mut zombie = Zombie::of(kind, &world.map, cell, id, health, 0);
    zombie.body.x = (center.x - zombie.body.w as f32 / 2.0).round() as i32;
    zombie.body.y = (center.y - zombie.body.h as f32 / 2.0).round() as i32;
    world.zombies.push(zombie);
    id
}

fn zombie(world: &World, id: u32) -> &Zombie {
    world
        .zombies
        .iter()
        .find(|zombie| zombie.id == id)
        .expect("still here")
}

fn lost(world: &World, id: u32) -> u32 {
    world.tuning.zombie.health - zombie(world, id).health
}

/// Seat 0's input aimed at the ground `toward` from its wizard.
fn aimed(world: &World, toward: Vec2) -> [Input; SEATS] {
    let ground = world.seats[0].wizard.center() + toward + wizards::wizards::HAND;
    let at = ground - wizards::view::camera_of(world, 0);
    let mut held = inputs(1, Input::NONE);
    held[0].pointer = Some((at.x.round() as i32, at.y.round() as i32));
    held
}

/// Seat 0 presses its ultimate toward `toward`, and lets it go.
fn ultimate(world: &mut World, toward: Vec2) -> Vec<Event> {
    let mut held = aimed(world, toward);
    controls::set(&mut held[0], controls::ULT, true);
    let mut events = run(world, 1, held);
    controls::set(&mut held[0], controls::ULT, false);
    events.extend(run(world, 1, held));
    events
}

fn casts(events: &[Event], spell: Spell) -> usize {
    events
        .iter()
        .filter(|event| **event == Event::Cast { by: 0, spell })
        .count()
}

#[test]
fn an_ultimate_is_cast_on_a_press_and_then_waits_its_wait() {
    let mut world = holding(Spell::Quake);
    let wait = world.tuning.spells.quake.wait;
    // Held down, it casts once.
    let mut held = aimed(&world, vec2(40.0, 0.0));
    controls::set(&mut held[0], controls::ULT, true);
    let events = run(&mut world, 30, held);
    assert_eq!(casts(&events, Spell::Quake), 1);
    assert_eq!(world.seats[0].wizard.ultimate_wait, wait - 29);
    // Pressed again before its wait is over, nothing.
    let events = ultimate(&mut world, vec2(40.0, 0.0));
    assert_eq!(casts(&events, Spell::Quake), 0);
    run(&mut world, wait, inputs(1, Input::NONE));
    // Pressed again once its wait is over, it casts.
    let mut held = aimed(&world, vec2(40.0, 0.0));
    controls::set(&mut held[0], controls::ULT, true);
    let events = run(&mut world, 1, held);
    assert_eq!(casts(&events, Spell::Quake), 1);
}

#[test]
fn no_ultimate_is_cast_while_down_reading_or_without_one() {
    let mut world = holding(Spell::Quake);
    world.seats[0].codex.open = true;
    let events = ultimate(&mut world, vec2(40.0, 0.0));
    assert_eq!(casts(&events, Spell::Quake), 0);
    world.seats[0].codex.open = false;
    world.seats[0].wizard.down = true;
    world.seats[0].wizard.hearts = 0;
    let events = ultimate(&mut world, vec2(40.0, 0.0));
    assert_eq!(casts(&events, Spell::Quake), 0);
    let mut world = holding(Spell::Quake);
    world.seats[0].ultimate = None;
    let events = ultimate(&mut world, vec2(40.0, 0.0));
    assert!(events.iter().all(|event| !matches!(event, Event::Cast { .. })));
}

#[test]
fn a_fall_takes_the_ultimate_and_a_new_chapter_has_it_ready() {
    let mut world = holding(Spell::Rift);
    world.seats[0].wizard.ultimate_wait = 500;
    wizards::chapters::go_on(&mut world, &mut Vec::new());
    assert_eq!(world.seats[0].ultimate, Some(Spell::Rift));
    assert_eq!(world.seats[0].wizard.ultimate_wait, 0);
    wizards::picks::forget(&mut world);
    assert_eq!(world.seats[0].ultimate, None);
}

#[test]
fn a_meteor_falls_where_the_mouse_is_and_hurts_all_there_through_a_shield() {
    let mut world = holding(Spell::Meteor);
    let meteor = world.tuning.spells.meteor.clone();
    let at = vec2(90.0, 0.0);
    let middle = zombie_at(&mut world, at, Kind::Walker);
    let knight = zombie_at(&mut world, at + vec2(12.0, 6.0), Kind::Knight);
    let index = world.zombies.iter().position(|z| z.id == knight).unwrap();
    world.zombies[index].facing_left = true;
    let far = zombie_at(&mut world, at + vec2(meteor.reach + 20.0, 0.0), Kind::Walker);
    let events = ultimate(&mut world, at);
    assert_eq!(casts(&events, Spell::Meteor), 1);
    assert!(lost(&world, middle) == 0, "it has not landed yet");
    let events = run(&mut world, meteor.flight, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Burst {
        by: 0,
        spell: Spell::Meteor
    }));
    assert!(lost(&world, middle) >= meteor.damage);
    assert!(lost(&world, knight) >= meteor.damage, "from above");
    assert!(zombie(&world, middle).burn > 0);
    assert_eq!(lost(&world, far), 0);
    assert!(world.patches.iter().any(|patch| patch.spell == Spell::Pot), "fire left");
    assert!(world.seats[0].wizard.shake > 0, "the ground shook");
}

#[test]
fn a_blizzard_freezes_all_round_and_leaves_snow_that_slows() {
    let mut world = holding(Spell::Blizzard);
    let blizzard = world.tuning.spells.blizzard.clone();
    let walker = zombie_at(&mut world, vec2(30.0, 0.0), Kind::Walker);
    let brute = zombie_at(&mut world, vec2(-30.0, 10.0), Kind::Brute);
    let lich = zombie_at(&mut world, vec2(0.0, -40.0), Kind::Lich);
    let far = zombie_at(&mut world, vec2(blizzard.reach + 30.0, 0.0), Kind::Walker);
    ultimate(&mut world, vec2(30.0, 0.0));
    let frozen = |world: &World, id: u32| zombie(world, id).frozen;
    assert!(frozen(&world, walker) > blizzard.freeze - 5);
    assert!(frozen(&world, walker) <= zombie(&world, walker).stun);
    let half = (blizzard.freeze as f32 * blizzard.big).round() as u32;
    assert!(frozen(&world, brute) <= half && frozen(&world, brute) > half - 5);
    assert_eq!(frozen(&world, lich), 0);
    assert_eq!(zombie(&world, lich).stun, 0);
    assert_eq!(lost(&world, walker), blizzard.damage);
    assert_eq!(lost(&world, far), 0);
    let snow = world.patches.iter().find(|patch| patch.spell == Spell::Blizzard);
    assert!(snow.is_some(), "snow left");
    run(&mut world, 20, inputs(1, Input::NONE));
    assert!(zombie(&world, walker).slow > 0, "the snow slows");
    run(&mut world, blizzard.freeze, inputs(1, Input::NONE));
    assert_eq!(frozen(&world, walker), 0, "the ice melts");
}

#[test]
fn a_tempest_strikes_one_under_it_at_a_time_for_its_life() {
    let mut world = holding(Spell::Tempest);
    let tempest = world.tuning.spells.tempest.clone();
    let at = vec2(100.0, 0.0);
    let under: Vec<u32> = [vec2(-10.0, 0.0), vec2(10.0, 4.0), vec2(0.0, -12.0)]
        .iter()
        .map(|offset| zombie_at(&mut world, at + *offset, Kind::Knight))
        .collect();
    let out = zombie_at(&mut world, at + vec2(tempest.reach + 20.0, 0.0), Kind::Walker);
    let mut events = ultimate(&mut world, at);
    events.extend(run(&mut world, tempest.steps, inputs(1, Input::NONE)));
    let strikes = events
        .iter()
        .filter(|event| matches!(event, Event::Strike { by: 0 }))
        .count() as u32;
    assert_eq!(strikes, tempest.steps / tempest.every);
    let total: u32 = under.iter().map(|id| lost(&world, *id)).sum();
    assert_eq!(total, strikes * tempest.damage, "every strike whole, through shields");
    assert!(under.iter().all(|id| lost(&world, *id) > 0), "at random, all of them");
    assert_eq!(lost(&world, out), 0);
    assert!(!world.patches.iter().any(|patch| patch.spell == Spell::Tempest));
}

#[test]
fn a_rift_drags_them_in_hurting_them_then_blows_them_out() {
    let mut world = holding(Spell::Rift);
    let rift = world.tuning.spells.rift.clone();
    let at = vec2(100.0, 0.0);
    let id = zombie_at(&mut world, at + vec2(0.0, 40.0), Kind::Walker);
    let far = zombie_at(&mut world, at + vec2(0.0, -(rift.pull_reach + 20.0)), Kind::Walker);
    ultimate(&mut world, at);
    let middle = world.seats[0].wizard.center() + at;
    let before = zombie(&world, id).body.center().distance(middle);
    run(&mut world, rift.steps / 2, inputs(1, Input::NONE));
    let after = zombie(&world, id).body.center().distance(middle);
    assert!(after < before - 10.0, "{before} to {after}");
    assert!(lost(&world, id) > 0, "it hurts as it drags");
    let events = run(&mut world, rift.steps, inputs(1, Input::NONE));
    assert!(events.contains(&Event::Burst {
        by: 0,
        spell: Spell::Rift
    }));
    assert!(lost(&world, id) >= rift.damage);
    assert_eq!(lost(&world, far), 0);
}

#[test]
fn a_quake_runs_out_from_the_wizard_stunning_what_it_passes_under() {
    let mut world = holding(Spell::Quake);
    let quake = world.tuning.spells.quake.clone();
    let near = zombie_at(&mut world, vec2(20.0, 0.0), Kind::Knight);
    let index = world.zombies.iter().position(|z| z.id == near).unwrap();
    world.zombies[index].facing_left = true;
    let edge = zombie_at(&mut world, vec2(-(quake.reach - 6.0), 0.0), Kind::Walker);
    let lich = zombie_at(&mut world, vec2(0.0, 40.0), Kind::Lich);
    let out = zombie_at(&mut world, vec2(quake.reach + 20.0, 0.0), Kind::Walker);
    let held = aimed(&world, vec2(40.0, 0.0));
    run(&mut world, 1, held);
    ultimate(&mut world, vec2(40.0, 0.0));
    // The ring runs its reach in `rise` steps: at a third of them it has
    // passed under the near one, not yet the one at its edge.
    run(&mut world, quake.rise / 3, inputs(1, Input::NONE));
    assert_eq!(lost(&world, near), quake.damage, "from below, under the shield");
    assert_eq!(lost(&world, edge), 0, "the ring has not reached it");
    run(&mut world, quake.rise, inputs(1, Input::NONE));
    assert_eq!(lost(&world, edge), quake.damage, "once only");
    assert!(zombie(&world, edge).stun > 0);
    assert_eq!(zombie(&world, lich).stun, 0);
    assert_eq!(lost(&world, out), 0);
}

#[test]
fn the_ultimate_has_its_square_and_every_slot_keeps_its_button() {
    let mut world = holding(Spell::Blizzard);
    let mut longest = Spell::ALL;
    longest.sort_by_key(|spell| std::cmp::Reverse(spell.word().len()));
    for (slot, spell) in longest.iter().take(3).enumerate() {
        world.seats[0].slots[slot] = Slot::of(*spell);
    }
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("ultimate").count() > 0);
    assert!(list.tagged("ultimate_ready").count() > 0, "it is ready");
    let mut hints = vec![Hint::key("WASD", "walk")];
    for (button, slot) in wizards::spells::BUTTONS.iter().zip(&world.seats[0].slots[..world.seats[0].open()]) {
        hints.push(Hint::key(button, slot.spell.word()));
    }
    let fitted = wizards::view::with_ultimate(hints, Some(Spell::Blizzard));
    let line = wizards::view::BAR.line(&fitted, Device::Keyboard);
    for button in &wizards::spells::BUTTONS[..world.seats[0].open()] {
        let named = buttons::Names::begin(controls::ACTIONS, Device::Keyboard);
        assert!(line.contains(named.named(button).trim()), "{line}");
    }
    // With the starting spells' short words, it is named.
    let mut hints = vec![Hint::key("WASD", "walk")];
    for (button, slot) in wizards::spells::BUTTONS.iter().zip(&Slot::START[..3]) {
        hints.push(Hint::key(button, slot.spell.word()));
    }
    let fitted = wizards::view::with_ultimate(hints, Some(Spell::Meteor));
    // On Q at the keyboard, in a field as wide as a pad's RB.
    let line = wizards::view::BAR.line(&fitted, Device::Keyboard);
    assert!(line.contains("Q  meteor") || line.contains("Q  ult"), "{line}");
    let line = wizards::view::BAR.line(&fitted, Device::Pad);
    assert!(line.contains("RB meteor") || line.contains("RB ult"), "{line}");
}

#[test]
fn each_ultimate_is_drawn() {
    for (spell, tag, steps) in [
        (Spell::Meteor, "meteor", 20),
        (Spell::Blizzard, "snow", 10),
        (Spell::Blizzard, "frozen", 10),
        (Spell::Tempest, "cloud", 20),
        (Spell::Rift, "rift", 20),
        (Spell::Quake, "quake", 10),
        (Spell::Quake, "spike", 16),
    ] {
        let mut world = holding(spell);
        zombie_at(&mut world, vec2(30.0, 0.0), Kind::Walker);
        zombie_at(&mut world, vec2(70.0, 4.0), Kind::Walker);
        ultimate(&mut world, vec2(70.0, 0.0));
        run(&mut world, steps, inputs(1, Input::NONE));
        let mut list = DrawList::new();
        world.draw(&mut list);
        assert!(list.tagged(tag).count() > 0, "{spell:?}: no {tag}");
    }
}

#[test]
fn the_codex_shows_each_ultimate_cast_on_its_stage() {
    let tuning = Tuning::default().chapter_one();
    for spell in Spell::ULTIMATES {
        let show = wizards::codex::show_of(spell);
        let stage = wizards::codex::stage(&tuning, 0, Slot::of(spell), show.steps - 1);
        let health = stage.tuning.zombie.health;
        let hurt = show.zombies.len() - stage.zombies.iter().filter(|z| z.health == health).count();
        assert!(hurt >= 2, "{spell:?}: {hurt} of {} hurt", show.zombies.len());
        for seat in &stage.seats {
            if seat.in_play() {
                assert_eq!(seat.wizard.hearts, stage.tuning.wizard.hearts, "{spell:?}");
            }
        }
    }
}
