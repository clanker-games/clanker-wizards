//! The sweeps, spells cast over the ground in front of the wizard with nothing
//! that flies: stone spikes, which break out of the ground in a line and stun
//! what they come up under, and fire breath, a cone of fire held on the
//! button till its breath runs out.

use wizards::controls;
use engine::prelude::*;
use wizards::{Event, Kind, SEATS, Shape, Slot, Spell, Tuning, Upgrade, World, Zombie};

fn inputs(input: Input) -> [Input; SEATS] {
    std::array::from_fn(|seat| if seat == 0 { input } else { Input::AWAY })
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

/// A world whose first wave waits, with seat 0's slot 0 holding `spell` at
/// `rank` of `upgrade`, and zombies hard to down that stand still.
fn world_with(spell: Spell, upgrade: Upgrade, rank: u8) -> World {
    let mut tuning = Tuning::default().chapter_one();
    tuning.waves.first = 100_000;
    tuning.zombie.health = 1000;
    tuning.zombie.speed = 0.0;
    let mut world = World::new(5, tuning);
    let mut slot = Slot::of(spell);
    slot.ranks[upgrade.index()] = rank;
    world.seats[0].slots[0] = slot;
    run(&mut world, 1, inputs(Input::NONE));
    world
}

/// A zombie of `kind` with its middle `offset` from seat 0's wizard, to the
/// pixel; its id.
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

fn hurt(world: &World, id: u32) -> bool {
    zombie(world, id).health < world.tuning.zombie.health
}

/// Seat 0's input aimed at the ground `toward` from its wizard, holding the
/// left button or not.
fn aimed(world: &World, toward: Vec2, left: bool) -> [Input; SEATS] {
    let ground = world.seats[0].wizard.center() + toward + wizards::wizards::HAND;
    let at = ground - wizards::view::camera_of(world, 0);
    let mut held = inputs(Input::NONE);
    held[0].pointer = Some((at.x.round() as i32, at.y.round() as i32));
    controls::set(&mut held[0], controls::SLOT_1, left);
    held
}

/// Seat 0 aims at the ground `toward` from its wizard for `steps`, holding
/// the left button or not.
fn hold(world: &mut World, steps: u32, toward: Vec2, left: bool) -> Vec<Event> {
    let held = aimed(world, toward, left);
    run(world, steps, held)
}

/// Seat 0 presses the left button once toward `toward`, and lets it go.
fn cast_at(world: &mut World, toward: Vec2) -> Vec<Event> {
    let mut events = hold(world, 1, toward, true);
    events.extend(hold(world, 1, toward, false));
    events
}

#[test]
fn the_sweeps_are_their_own_shape_and_take_the_upgrades_that_fit_it() {
    assert_eq!(Spell::Spikes.shape(), Shape::Sweep);
    assert_eq!(Spell::Breath.shape(), Shape::Sweep);
    for spell in [Spell::Spikes, Spell::Breath] {
        assert!(Upgrade::Power.fits(spell));
        assert!(Upgrade::QuickHands.fits(spell));
        assert!(Upgrade::Reach.fits(spell), "a longer sweep");
        assert!(!Upgrade::Twin.fits(spell), "nothing flies to double");
        assert!(!Upgrade::Pierce.fits(spell));
    }
    // Earth's own upgrade, and fire's: by glow, as every upgrade goes.
    assert!(Upgrade::Tremor.fits(Spell::Spikes));
    assert!(!Upgrade::Tremor.fits(Spell::Breath));
    assert!(Upgrade::Burning.fits(Spell::Breath));
    assert!(!Upgrade::Burning.fits(Spell::Spikes));
}

#[test]
fn spikes_hurt_and_stun_what_stands_in_their_line_and_nothing_beside_it() {
    let mut world = world_with(Spell::Spikes, Upgrade::Power, 0);
    let spikes = world.tuning.spells.spikes.clone();
    let near = zombie_at(&mut world, vec2(10.0, 0.0), Kind::Walker);
    let far = zombie_at(&mut world, vec2(spikes.length - 6.0, 3.0), Kind::Walker);
    let beside = zombie_at(&mut world, vec2(30.0, 24.0), Kind::Walker);
    let past = zombie_at(&mut world, vec2(spikes.length + 24.0, 0.0), Kind::Walker);
    let behind = zombie_at(&mut world, vec2(-30.0, 0.0), Kind::Walker);
    let events = cast_at(&mut world, vec2(200.0, 0.0));
    assert!(events.contains(&Event::Cast {
        by: 0,
        spell: Spell::Spikes
    }));
    assert_eq!(world.spikes.len(), 1);
    // The front runs out: the near one is struck now, the far one not yet.
    assert!(hurt(&world, near));
    assert!(!hurt(&world, far), "the front has not reached it");
    run(&mut world, spikes.rise, inputs(Input::NONE));
    let full = world.tuning.zombie.health;
    for id in [near, far] {
        assert_eq!(zombie(&world, id).health, full - spikes.damage, "once only");
        assert!(zombie(&world, id).stun > 0, "zombie {id} is stunned");
    }
    for id in [beside, past, behind] {
        assert!(!hurt(&world, id), "zombie {id} is out of the line");
        assert_eq!(zombie(&world, id).stun, 0);
    }
    run(&mut world, spikes.life, inputs(Input::NONE));
    assert!(world.spikes.is_empty(), "they crumble");
}

#[test]
fn a_stunned_zombie_stands_and_does_not_bite_till_the_stun_wears_off() {
    let mut world = world_with(Spell::Spikes, Upgrade::Power, 0);
    world.tuning.zombie.speed = 22.0;
    let id = zombie_at(&mut world, vec2(7.0, 0.0), Kind::Walker);
    let hearts = world.seats[0].wizard.hearts;
    cast_at(&mut world, vec2(60.0, 0.0));
    let stun = zombie(&world, id).stun;
    assert!(stun > 10, "{stun}");
    let at = zombie(&world, id).body;
    run(&mut world, stun - 2, inputs(Input::NONE));
    assert_eq!(zombie(&world, id).body, at, "it stood");
    assert_eq!(world.seats[0].wizard.hearts, hearts, "and did not bite");
    run(&mut world, 60, inputs(Input::NONE));
    assert!(world.seats[0].wizard.hearts < hearts, "then it bites");
}

#[test]
fn brutes_and_knights_shake_a_stun_off_sooner_and_the_lich_never_feels_it() {
    // Each struck on the same step, as the front passes it.
    let stun_of = |kind: Kind| {
        let mut world = world_with(Spell::Spikes, Upgrade::Power, 0);
        let id = zombie_at(&mut world, vec2(20.0, 0.0), kind);
        hold(&mut world, Tuning::default().chapter_one().spells.spikes.rise, vec2(60.0, 0.0), true);
        assert!(hurt(&world, id), "{kind:?} is struck");
        zombie(&world, id).stun
    };
    let tuning = Tuning::default().chapter_one().spells.spikes;
    let walker = stun_of(Kind::Walker);
    assert!(walker > 0);
    let shaken = tuning.stun - (tuning.stun as f32 * tuning.big).round() as u32;
    assert_eq!(stun_of(Kind::Brute), walker - shaken);
    assert_eq!(stun_of(Kind::Knight), walker - shaken);
    assert_eq!(stun_of(Kind::Lich), 0);
}

#[test]
fn tremor_stuns_longer_and_reach_lengthens_the_line() {
    let cast = |upgrade: Upgrade, rank: u8| {
        let mut world = world_with(Spell::Spikes, upgrade, rank);
        let id = zombie_at(&mut world, vec2(20.0, 0.0), Kind::Walker);
        hold(&mut world, 1, vec2(200.0, 0.0), true);
        let length = world.spikes[0].length;
        run(&mut world, Tuning::default().chapter_one().spells.spikes.rise, inputs(Input::NONE));
        (zombie(&world, id).stun, length)
    };
    let (stun, length) = cast(Upgrade::Power, 0);
    assert!(cast(Upgrade::Tremor, 3).0 > stun * 3 / 2);
    assert!(cast(Upgrade::Reach, 3).1 > length * 1.4);
}

#[test]
fn spikes_come_up_under_a_knights_shield() {
    let mut world = world_with(Spell::Spikes, Upgrade::Power, 0);
    let id = zombie_at(&mut world, vec2(20.0, 0.0), Kind::Knight);
    // It faces the wizard: its shield is toward the cast.
    let index = world.zombies.iter().position(|z| z.id == id).unwrap();
    world.zombies[index].facing_left = true;
    hold(&mut world, 1, vec2(60.0, 0.0), true);
    run(&mut world, Tuning::default().chapter_one().spells.spikes.rise, inputs(Input::NONE));
    let full = world.tuning.zombie.health;
    let damage = world.tuning.spells.spikes.damage;
    assert_eq!(zombie(&world, id).health, full - damage);
    assert_eq!(zombie(&world, id).clink, 0);
}

#[test]
fn spikes_stop_at_a_wall() {
    let tuning = Tuning {
        start: "town".into(),
        ..Tuning::default().chapter_one()
    };
    let mut world = World::new(1, tuning);
    world.seats[0].slots[0] = Slot::of(Spell::Spikes);
    // Along the town's south wall, then square into it.
    let body = &mut world.seats[0].wizard.body;
    body.x = 240 - body.w / 2;
    body.y = 256 - body.h / 2;
    hold(&mut world, 1, vec2(0.0, 60.0), true);
    let length = world.spikes[0].length;
    assert!(length < 12.0, "{length}");
    run(&mut world, 200, inputs(Input::NONE));
    hold(&mut world, 1, vec2(60.0, 0.0), true);
    let length = world.spikes[0].length;
    assert!(length >= world.tuning.spells.spikes.length - 5.0, "{length}");
}

#[test]
fn fire_breath_burns_all_in_its_cone_while_it_is_held() {
    let mut world = world_with(Spell::Breath, Upgrade::Power, 0);
    let breath = world.tuning.spells.breath.clone();
    let ahead = zombie_at(&mut world, vec2(20.0, 0.0), Kind::Walker);
    let edge = zombie_at(&mut world, vec2(breath.range - 4.0, 8.0), Kind::Walker);
    let wide = zombie_at(&mut world, vec2(10.0, 24.0), Kind::Walker);
    let past = zombie_at(&mut world, vec2(breath.range + 20.0, 0.0), Kind::Walker);
    let behind = zombie_at(&mut world, vec2(-20.0, 0.0), Kind::Walker);
    let held = aimed(&world, vec2(60.0, 0.0), true);
    let events = run(&mut world, 30, held);
    let puffs = events
        .iter()
        .filter(|event| **event == Event::Cast { by: 0, spell: Spell::Breath })
        .count() as u32;
    assert_eq!(puffs, 30 / breath.every, "a puff every {} steps", breath.every);
    for id in [ahead, edge] {
        assert!(hurt(&world, id), "zombie {id} is in the fire");
        assert!(zombie(&world, id).burn > 0, "and burns");
    }
    for id in [wide, past, behind] {
        assert!(!hurt(&world, id), "zombie {id} is out of it");
    }
    assert!(wizards::spells::breathing(&world, 0));
}

#[test]
fn a_breath_runs_out_held_or_let_go_and_then_its_slot_waits() {
    let mut world = world_with(Spell::Breath, Upgrade::Power, 0);
    let breath = world.tuning.spells.breath.clone();
    let held = aimed(&world, vec2(60.0, 0.0), true);
    // Held past its breath: it ends, and the slot waits its wait.
    let events = run(&mut world, breath.steps + 1, held);
    let puffs = events
        .iter()
        .filter(|event| matches!(event, Event::Cast { .. }))
        .count() as u32;
    assert_eq!(puffs, breath.steps / breath.every);
    assert!(!wizards::spells::breathing(&world, 0));
    let wait = world.seats[0].wizard.waits[0];
    assert!(wait >= breath.wait - breath.every, "{wait}");
    // Held through the wait, it breathes again after it.
    let events = run(&mut world, breath.wait, held);
    assert!(events.contains(&Event::Cast { by: 0, spell: Spell::Breath }));
    // Pressed once and let go: it breathes on to its end all the same, every
    // puff of it, and then the slot waits.
    while wizards::spells::breathing(&world, 0) || world.seats[0].wizard.waits[0] > 0 {
        hold(&mut world, 1, vec2(60.0, 0.0), false);
    }
    let mut events = hold(&mut world, 1, vec2(60.0, 0.0), true);
    events.extend(hold(&mut world, 1, vec2(60.0, 0.0), false));
    assert!(wizards::spells::breathing(&world, 0), "let go, it breathes on");
    events.extend(hold(&mut world, breath.steps, vec2(60.0, 0.0), false));
    let puffs = events
        .iter()
        .filter(|event| matches!(event, Event::Cast { .. }))
        .count() as u32;
    assert_eq!(puffs, breath.steps / breath.every, "the whole breath");
    assert!(!wizards::spells::breathing(&world, 0));
    assert!(world.seats[0].wizard.waits[0] > 0, "and the slot waits");
}

#[test]
fn fire_breath_does_not_go_through_a_wall() {
    let mut world = world_with(Spell::Breath, Upgrade::Power, 0);
    // A stone wall two cells thick and three tall, a cell past the wizard's
    // own, on the farm's open ground; a zombie on the cell past it.
    let here = world.map.cell_at(world.seats[0].wizard.center()).expect("on the map");
    for col in here.col + 2..=here.col + 3 {
        for row in here.row - 1..=here.row + 1 {
            assert!(!world.map.is_solid(Cell::new(col, row)), "open ground");
            world.map.set(Cell::new(col, row), "wall");
        }
    }
    let right = world.map.cell_rect(Cell::new(here.col + 4, here.row)).center();
    assert!(!world.map.is_solid(Cell::new(here.col + 4, here.row)));
    let offset = right - world.seats[0].wizard.center();
    assert!(offset.length() < world.tuning.spells.breath.range);
    let across = zombie_at(&mut world, offset, Kind::Walker);
    hold(&mut world, 30, offset, true);
    assert!(wizards::spells::breathing(&world, 0));
    assert!(!hurt(&world, across), "the wall is in the way");
}

#[test]
fn fire_breath_goes_over_a_fence() {
    let mut world = world_with(Spell::Breath, Upgrade::Power, 0);
    // The farm's fences: one with open ground either side of it in a row.
    let map = &world.map;
    let open = |col: u32, row: u32| !map.is_solid(Cell::new(col, row));
    let (col, row) = (0..map.height())
        .flat_map(|row| (2..map.width() - 2).map(move |col| (col, row)))
        .find(|&(col, row)| {
            map.kind(Cell::new(col, row)) == Some("fence")
                && open(col - 1, row)
                && open(col + 1, row)
                && open(col - 2, row)
        })
        .expect("a fence on open ground");
    let left = world.map.cell_rect(Cell::new(col - 1, row)).center();
    let right = world.map.cell_rect(Cell::new(col + 1, row)).center();
    let body = &mut world.seats[0].wizard.body;
    body.x = (left.x - body.w as f32 / 2.0).round() as i32;
    body.y = (left.y - body.h as f32 / 2.0).round() as i32;
    let offset = right - world.seats[0].wizard.center();
    let across = zombie_at(&mut world, offset, Kind::Walker);
    hold(&mut world, 30, offset, true);
    assert!(hurt(&world, across), "the breath goes over the fence");
}

#[test]
fn a_knights_shield_turns_the_breath_but_not_the_burn() {
    let mut world = world_with(Spell::Breath, Upgrade::Power, 0);
    let id = zombie_at(&mut world, vec2(20.0, 0.0), Kind::Knight);
    let index = world.zombies.iter().position(|z| z.id == id).unwrap();
    world.zombies[index].facing_left = true;
    hold(&mut world, 1, vec2(60.0, 0.0), true);
    let knight = zombie(&world, id);
    assert!(knight.clink > 0, "its shield took the fire");
    assert!(knight.burn > 0, "but it burns");
}

#[test]
fn burning_and_reach_grow_a_breath() {
    let breathe = |upgrade: Upgrade, rank: u8, offset: f32| {
        let mut world = world_with(Spell::Breath, upgrade, rank);
        let id = zombie_at(&mut world, vec2(offset, 0.0), Kind::Walker);
        hold(&mut world, 1, vec2(60.0, 0.0), true);
        (zombie(&world, id).burn, hurt(&world, id))
    };
    let range = Tuning::default().chapter_one().spells.breath.range;
    assert!(breathe(Upgrade::Burning, 1, 20.0).0 > breathe(Upgrade::Power, 0, 20.0).0);
    assert!(!breathe(Upgrade::Power, 0, range + 6.0).1);
    assert!(breathe(Upgrade::Reach, 3, range + 6.0).1);
}

#[test]
fn the_sweeps_and_a_stun_are_drawn() {
    let mut world = world_with(Spell::Spikes, Upgrade::Power, 0);
    world.seats[0].slots[1] = Slot::of(Spell::Breath);
    zombie_at(&mut world, vec2(20.0, 0.0), Kind::Walker);
    cast_at(&mut world, vec2(60.0, 0.0));
    run(&mut world, 6, inputs(Input::NONE));
    let mut held = aimed(&world, vec2(60.0, 0.0), false);
    controls::set(&mut held[0], controls::SLOT_2, true);
    run(&mut world, 20, held);
    let mut list = DrawList::new();
    world.draw(&mut list);
    for tag in ["spike", "crack", "breath", "stunned", "breath_light"] {
        assert!(list.tagged(tag).count() > 0, "no {tag}");
    }
}

#[test]
fn stone_spikes_and_fire_breath_are_on_the_cards() {
    let mut world = world_with(Spell::Firebolt, Upgrade::Power, 0);
    let could = wizards::picks::could_deal(&world, 0);
    for spell in [Spell::Spikes, Spell::Breath] {
        assert!(
            could
                .iter()
                .any(|(choice, _)| *choice == wizards::Choice::Spell { spell }),
            "{spell:?}"
        );
    }
    // Tremor is dealt for a slot that holds spikes.
    world.seats[0].slots[2] = Slot::of(Spell::Spikes);
    let could = wizards::picks::could_deal(&world, 0);
    assert!(could.iter().any(|(choice, _)| *choice
        == wizards::Choice::Upgrade {
            slot: 2,
            upgrade: Upgrade::Tremor
        }));
}
