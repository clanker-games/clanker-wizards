//! The four spells M2 adds: the chain spark jumps from zombie to zombie, the
//! ice lance goes through a row and slows it, the fire pot leaves fire on the
//! ground, and holy ground is a ring that hurts what stands in it. The fire
//! and the ring are patches, held to a most.

use wizards::controls;
use engine::prelude::*;
use wizards::spells::MOST_PATCHES;
use wizards::{Event, Kind, SEATS, Slot, Spell, Tuning, Upgrade, World, Zombie};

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
/// `rank` of `upgrade`, and its zombies hard to down.
fn world_with(spell: Spell, upgrade: Upgrade, rank: u8) -> World {
    let mut tuning = as_before();
    tuning.waves.first = 100_000;
    tuning.zombie.health = 1000;
    let mut world = World::new(5, tuning);
    let mut slot = Slot::of(spell);
    slot.ranks[upgrade.index()] = rank;
    world.seats[0].slots[0] = slot;
    run(&mut world, 1, inputs(Input::NONE));
    world
}

/// A zombie with its middle `offset` from seat 0's wizard; its id.
fn zombie_near(world: &mut World, offset: Vec2) -> u32 {
    let center = world.seats[0].wizard.center() + offset;
    let cell = world.map.cell_at(center).expect("on the map");
    assert!(!world.map.is_solid(cell), "{offset:?} is in a fence");
    let id = world.ids.next_id();
    let health = world.tuning.zombie.health;
    world
        .zombies
        .push(Zombie::at(&world.map, cell, id, health, 0));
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

/// Seat 0 presses the left button once, aimed at the ground `toward` from its
/// wizard.
fn cast_at(world: &mut World, toward: Vec2) -> Vec<Event> {
    let ground = world.seats[0].wizard.center() + toward + wizards::wizards::HAND;
    let at = ground - wizards::view::camera_of(world, 0);
    let mut held = inputs(Input::NONE);
    held[0].pointer = Some((at.x as i32, at.y as i32));
    controls::set(&mut held[0], controls::SLOT_1, true);
    let mut events = run(world, 1, held);
    controls::set(&mut held[0], controls::SLOT_1, false);
    events.extend(run(world, 1, held));
    events
}

#[test]
fn a_chain_spark_jumps_from_the_one_it_strikes_to_the_next() {
    let struck = |arc: u8| {
        let mut world = world_with(Spell::Spark, Upgrade::Arc, arc);
        let ids = [
            zombie_near(&mut world, vec2(30.0, 0.0)),
            zombie_near(&mut world, vec2(30.0, 24.0)),
            zombie_near(&mut world, vec2(54.0, 24.0)),
            zombie_near(&mut world, vec2(54.0, 0.0)),
        ];
        let events = cast_at(&mut world, vec2(30.0, 0.0));
        assert!(events.contains(&Event::Cast {
            by: 0,
            spell: Spell::Spark
        }));
        run(&mut world, 40, inputs(Input::NONE));
        ids.iter().filter(|id| hurt(&world, **id)).count()
    };
    // It strikes the first, and jumps twice of its own; Arc adds a jump.
    assert_eq!(struck(0), 3);
    assert_eq!(struck(1), 4);
}

#[test]
fn an_ice_lance_goes_through_a_row_and_slows_each() {
    let mut world = world_with(Spell::Lance, Upgrade::Power, 0);
    let ids: Vec<u32> = [20.0, 34.0, 48.0, 62.0, 76.0]
        .iter()
        .map(|x| zombie_near(&mut world, vec2(*x, 0.0)))
        .collect();
    cast_at(&mut world, vec2(90.0, 0.0));
    run(&mut world, 20, inputs(Input::NONE));
    // Three pierces: four struck, and the fifth not.
    let struck: Vec<bool> = ids.iter().map(|id| hurt(&world, *id)).collect();
    assert_eq!(struck, [true, true, true, true, false]);
    for id in &ids[..4] {
        assert!(zombie(&world, *id).slow > 0, "zombie {id} is slowed");
        assert!(zombie(&world, *id).slow_share < 1.0);
    }
}

#[test]
fn a_fire_pot_leaves_fire_that_burns_what_stands_in_it_then_goes_out() {
    let mut world = world_with(Spell::Pot, Upgrade::Power, 0);
    let id = zombie_near(&mut world, vec2(50.0, 0.0));
    zombie_near(&mut world, vec2(-40.0, 0.0));
    let events = cast_at(&mut world, vec2(50.0, 0.0));
    assert_eq!(world.orbs.len(), 1);
    let flight = world.tuning.spells.pot.flight;
    let events = [events, run(&mut world, flight, inputs(Input::NONE))].concat();
    assert!(events.contains(&Event::Burst {
        by: 0,
        spell: Spell::Pot
    }));
    assert_eq!(world.patches.len(), 1);
    assert!(zombie(&world, id).burn > 0, "the burst sets it burning");
    let after_burst = zombie(&world, id).health;
    // Held in the fire: each tick of the patch and of the burn hurts.
    let at = world.patches[0].pos;
    for _ in 0..60 {
        let index = world.zombies.iter().position(|z| z.id == id).unwrap();
        let body = &mut world.zombies[index].body;
        let off = body.center() - vec2(body.x as f32, body.y as f32);
        body.x = (at.x - off.x) as i32;
        body.y = (at.y - off.y) as i32;
        run(&mut world, 1, inputs(Input::NONE));
    }
    let pot = &world.tuning.spells.pot;
    let ticks = 60 / pot.patch_every;
    assert!(
        after_burst - zombie(&world, id).health >= ticks * pot.patch_damage,
        "{after_burst} to {}",
        zombie(&world, id).health
    );
    let life = world.tuning.spells.pot.patch_steps;
    run(&mut world, life, inputs(Input::NONE));
    assert!(world.patches.is_empty(), "the fire goes out");
}

#[test]
fn holy_ground_hurts_what_stands_in_it_and_pushes_it_out() {
    let mut world = world_with(Spell::Holy, Upgrade::Force, 0);
    let id = zombie_near(&mut world, vec2(14.0, 0.0));
    let far = zombie_near(&mut world, vec2(-80.0, 0.0));
    cast_at(&mut world, vec2(30.0, 0.0));
    assert_eq!(world.patches.len(), 1);
    let ring = world.patches[0].clone();
    assert_eq!(ring.pos, world.seats[0].wizard.center());
    assert!(hurt(&world, id), "it strikes at once");
    assert!(zombie(&world, id).knock.x > 0.0, "and throws it outward");
    assert!(!hurt(&world, far), "but only in the ring");
    // It stays where it was cast, and strikes again.
    let mut held = inputs(Input::NONE);
    held[0].pointer = Some((160, 90));
    held[0].right = true;
    let before = zombie(&world, id).health;
    run(&mut world, ring.every * 3, held);
    assert_eq!(world.patches[0].pos, ring.pos);
    assert!(zombie(&world, id).health < before, "it strikes again");
    let life = ring.life;
    run(&mut world, life, inputs(Input::NONE));
    assert!(world.patches.is_empty(), "the ring fades");
}

#[test]
fn force_throws_harder_from_holy_ground() {
    let thrown = |rank: u8| {
        let mut world = world_with(Spell::Holy, Upgrade::Force, rank);
        let id = zombie_near(&mut world, vec2(14.0, 0.0));
        cast_at(&mut world, vec2(30.0, 0.0));
        zombie(&world, id).knock.length()
    };
    assert!(thrown(3) > thrown(0) * 1.5);
}

#[test]
fn patches_are_held_to_their_most() {
    let mut world = world_with(Spell::Pot, Upgrade::Twin, 2);
    world.tuning.spells.pot.wait = 1;
    world.tuning.spells.pot.patch_steps = 100_000;
    let ground = world.seats[0].wizard.center() + vec2(40.0, 0.0) + wizards::wizards::HAND;
    let at = ground - wizards::view::camera_of(&world, 0);
    let mut held = inputs(Input::NONE);
    held[0].pointer = Some((at.x as i32, at.y as i32));
    controls::set(&mut held[0], controls::SLOT_1, true);
    run(&mut world, 200, held);
    assert_eq!(world.patches.len(), MOST_PATCHES);
}

#[test]
fn every_spell_has_a_name_words_a_wait_and_a_sound() {
    let sounds = include_str!("../assets/sounds.toml");
    let tuning = as_before();
    for spell in Spell::ALL {
        assert!(spell.name().len() <= 12, "{spell:?}");
        for line in spell.says() {
            assert!(line.len() <= 12, "{spell:?}: {line}");
        }
        assert!(tuning.spells.wait_of(spell) > 0);
        let cast = Event::Cast { by: 0, spell };
        let sound = World::sound_seat(&cast, 0).expect("a sound");
        assert!(sounds.contains(&format!("[{sound}]")), "{sound}");
    }
    let burst = Event::Burst {
        by: 0,
        spell: Spell::Pot,
    };
    let sound = World::sound_seat(&burst, 0).expect("a sound");
    assert!(sounds.contains(&format!("[{sound}]")), "{sound}");
}

#[test]
fn every_upgrade_now_has_a_spell_it_fits() {
    for upgrade in Upgrade::ALL {
        assert!(
            Spell::ALL.iter().any(|spell| upgrade.fits(*spell)),
            "{upgrade:?}"
        );
    }
}

#[test]
fn each_new_spell_is_drawn_in_its_glow() {
    for (spell, tag, steps) in [
        (Spell::Spark, "spark", 2),
        (Spell::Lance, "lance", 2),
        (Spell::Pot, "pot", 4),
        (Spell::Pot, "flame", 50),
        (Spell::Holy, "holy_ring", 4),
        (Spell::Thunder, "storm_orb", 4),
        (Spell::Thunder, "cloud", 60),
        (Spell::Blink, "blink_trail", 2),
        (Spell::Ward, "ward", 2),
    ] {
        let mut world = world_with(spell, Upgrade::Power, 0);
        cast_at(&mut world, vec2(60.0, 0.0));
        run(&mut world, steps, inputs(Input::NONE));
        let mut list = DrawList::new();
        world.draw(&mut list);
        assert!(list.tagged(tag).count() > 0, "{spell:?}: no {tag}");
    }
}

/// A world for the thunderhead: zombies that stand still, and a cloud thrown
/// at the ground 60 to the right.
fn thunder_world(arc: u8) -> World {
    let mut world = world_with(Spell::Thunder, Upgrade::Arc, arc);
    world.tuning.zombie.speed = 0.0;
    world
}

fn health(world: &World, id: u32) -> u32 {
    zombie(world, id).health
}

#[test]
fn a_thunderhead_strikes_the_zombie_nearest_its_middle() {
    let mut world = thunder_world(0);
    let near = zombie_near(&mut world, vec2(62.0, 0.0));
    let far = zombie_near(&mut world, vec2(72.0, 6.0));
    let out = zombie_near(&mut world, vec2(110.0, 0.0));
    let thunder = world.tuning.spells.thunder.clone();
    let full = world.tuning.zombie.health;
    let mut events = cast_at(&mut world, vec2(60.0, 0.0));
    events.extend(run(&mut world, thunder.flight + 2, inputs(Input::NONE)));
    // The landing hurts both under the cloud a little.
    assert_eq!(health(&world, near), full - thunder.damage);
    assert_eq!(health(&world, far), full - thunder.damage);
    events.extend(run(&mut world, thunder.strike_every, inputs(Input::NONE)));
    assert_eq!(
        health(&world, near),
        full - thunder.damage - thunder.strike_damage
    );
    assert_eq!(health(&world, far), full - thunder.damage);
    assert_eq!(health(&world, out), full);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Strike { by: 0 }))
    );
}

#[test]
fn arc_gives_a_thunderhead_one_more_strike_each_time() {
    let mut world = thunder_world(1);
    let near = zombie_near(&mut world, vec2(62.0, 0.0));
    let far = zombie_near(&mut world, vec2(72.0, 6.0));
    let thunder = world.tuning.spells.thunder.clone();
    cast_at(&mut world, vec2(60.0, 0.0));
    run(
        &mut world,
        thunder.flight + 2 + thunder.strike_every,
        inputs(Input::NONE),
    );
    let full = world.tuning.zombie.health;
    assert!(full - health(&world, near) >= thunder.damage + thunder.strike_damage);
    assert!(full - health(&world, far) >= thunder.damage + thunder.strike_damage);
}

#[test]
fn a_thunderhead_strikes_through_a_knights_shield_and_then_clears() {
    let mut world = thunder_world(0);
    let id = zombie_near(&mut world, vec2(60.0, 0.0));
    let index = world
        .zombies
        .iter()
        .position(|zombie| zombie.id == id)
        .unwrap();
    world.zombies[index].kind = wizards::Kind::Knight;
    let thunder = world.tuning.spells.thunder.clone();
    cast_at(&mut world, vec2(60.0, 0.0));
    run(&mut world, thunder.flight + 2, inputs(Input::NONE));
    let before = health(&world, id);
    run(&mut world, thunder.strike_every, inputs(Input::NONE));
    assert_eq!(before - health(&world, id), thunder.strike_damage);
    assert_eq!(world.patches.len(), 1);
    run(&mut world, thunder.cloud_steps, inputs(Input::NONE));
    assert!(world.patches.is_empty());
}

#[test]
fn blink_leaps_toward_the_pointer_and_bursts_where_it_lands() {
    let mut world = world_with(Spell::Blink, Upgrade::Power, 0);
    world.tuning.zombie.speed = 0.0;
    let blink = world.tuning.spells.blink.clone();
    let from = world.seats[0].wizard.center();
    let landing = zombie_near(&mut world, vec2(blink.range + 4.0, 0.0));
    let behind = zombie_near(&mut world, vec2(-20.0, 0.0));
    // The pointer well past the range: it goes as far as the range.
    cast_at(&mut world, vec2(200.0, 0.0));
    let to = world.seats[0].wizard.center();
    assert!(
        (to.x - from.x - blink.range).abs() <= 2.0,
        "{from:?} to {to:?}"
    );
    assert!((to.y - from.y).abs() <= 1.0);
    // Guarded as a dash guards, with no flicker of a hurt.
    assert!(world.seats[0].wizard.dodge > 0);
    assert_eq!(world.seats[0].wizard.guard, 0);
    assert!(hurt(&world, landing));
    assert!(!hurt(&world, behind));
}

#[test]
fn blink_goes_no_farther_than_the_pointer() {
    let mut world = world_with(Spell::Blink, Upgrade::Power, 0);
    let from = world.seats[0].wizard.center();
    cast_at(&mut world, vec2(0.0, 24.0));
    let to = world.seats[0].wizard.center();
    assert!((to.y - from.y - 24.0).abs() <= 2.0, "{from:?} to {to:?}");
}

/// Walls on the farm's cells over `cells` from seat 0's wizard's own, the
/// map's kind `kind`.
fn build(world: &mut World, cells: &[(i32, i32)], kind: &str) {
    let here = world.map.cell_at(world.seats[0].wizard.center()).expect("on the map");
    for (col, row) in cells {
        let cell = Cell::new((here.col as i32 + col) as u32, (here.row as i32 + row) as u32);
        world.map.set(cell, kind);
    }
}

#[test]
fn blink_passes_through_an_inner_wall_to_open_ground_beyond() {
    let mut world = world_with(Spell::Blink, Upgrade::Power, 0);
    let blink = world.tuning.spells.blink.clone();
    // A wall three cells ahead, five tall: the ground beyond is still the
    // farm's, round its ends.
    let wall: Vec<(i32, i32)> = (-2..=2).map(|row| (3, row)).collect();
    build(&mut world, &wall, "wall");
    let from = world.seats[0].wizard.center();
    cast_at(&mut world, vec2(200.0, 0.0));
    let to = world.seats[0].wizard.center();
    assert!(
        (to.x - from.x - blink.range).abs() <= 2.0,
        "through the wall: {from:?} to {to:?}"
    );
    assert!(!world.map.blocks(world.seats[0].wizard.body.rect()));
}

#[test]
fn blink_never_lands_where_it_could_not_walk_to() {
    let mut world = world_with(Spell::Blink, Upgrade::Power, 0);
    // A ring of wall round a room of three by three cells, its middle seven
    // cells ahead: the blink's end is in the room, which no one walks to.
    let mut ring = Vec::new();
    for col in 5..=9 {
        for row in -2..=2 {
            if col == 5 || col == 9 || row == -2 || row == 2 {
                ring.push((col, row));
            }
        }
    }
    build(&mut world, &ring, "wall");
    let here = world.map.cell_at(world.seats[0].wizard.center()).expect("on the map");
    let from = world.seats[0].wizard.center();
    cast_at(&mut world, vec2(56.0, 0.0));
    let body = world.seats[0].wizard.body;
    let at = world.map.cell_at(body.center()).expect("on the map");
    assert!(at.col < here.col + 5, "into the room: {from:?} to {at:?}");
    assert!(at.col > here.col, "it still went as far as it could");
    assert!(!world.map.blocks(body.rect()));
}

/// Seat 0 holds `input`; seats 1 and 2 are in play and hold nothing.
fn three(input: Input) -> [Input; SEATS] {
    std::array::from_fn(|seat| match seat {
        0 => input,
        1 | 2 => controls::IDLE,
        _ => Input::AWAY,
    })
}

#[test]
fn a_ward_shields_the_wizard_and_teammates_near_but_not_the_fallen() {
    let mut world = world_with(Spell::Ward, Upgrade::Power, 0);
    run(&mut world, 1, three(Input::NONE));
    assert!(world.seats[1].in_play() && world.seats[2].in_play());
    let beside = world.seats[0].wizard.body;
    world.seats[1].wizard.body = beside;
    world.seats[2].wizard.body = beside;
    world.seats[2].wizard.hearts = 0;
    world.seats[2].wizard.down = true;
    let ground = world.seats[0].wizard.center() + wizards::wizards::HAND;
    let at = ground - wizards::view::camera_of(&world, 0);
    let mut press = Input::NONE;
    press.pointer = Some((at.x as i32, at.y as i32));
    controls::set(&mut press, controls::SLOT_1, true);
    run(&mut world, 1, three(press));
    assert!(world.seats[0].wizard.ward.is_some());
    assert!(world.seats[1].wizard.ward.is_some());
    assert!(world.seats[2].wizard.ward.is_none());
    let steps = world.tuning.spells.ward.steps;
    run(&mut world, steps, three(Input::NONE));
    assert!(world.seats[0].wizard.ward.is_none());
}

#[test]
fn a_ward_takes_the_bite_and_shatters_cold_on_what_bit() {
    let mut world = world_with(Spell::Ward, Upgrade::Power, 0);
    world.tuning.zombie.speed = 0.0;
    let biter = zombie_near(&mut world, vec2(8.0, 0.0));
    cast_at(&mut world, vec2(0.0, 0.0));
    assert!(world.seats[0].wizard.ward.is_some());
    let hearts = world.seats[0].wizard.hearts;
    let mut events = Vec::new();
    wizards::zombies::wound(&mut world, 0, vec2(50.0, 0.0), &mut events);
    let wizard = &world.seats[0].wizard;
    assert_eq!(wizard.hearts, hearts);
    assert!(wizard.ward.is_none());
    assert_eq!(wizard.knock, Vec2::ZERO);
    assert!(wizard.guard > 0);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Warded { on: 0, by: 0 }))
    );
    assert!(hurt(&world, biter));
    assert!(zombie(&world, biter).slow > 0);
    // The next bite hurts.
    wizards::zombies::wound(&mut world, 0, Vec2::ZERO, &mut events);
    assert_eq!(world.seats[0].wizard.hearts, hearts - 1);
}

#[test]
fn the_bar_names_every_button_that_casts_whatever_its_spell() {
    let mut longest = Spell::ALL;
    longest.sort_by_key(|spell| std::cmp::Reverse(spell.word().len()));
    let mut world = world_with(Spell::Firebolt, Upgrade::Power, 0);
    for (slot, spell) in longest.iter().take(3).enumerate() {
        world.seats[0].slots[slot] = Slot::of(*spell);
    }
    let mut hints = vec![Hint::key("WASD", "walk")];
    for (button, slot) in wizards::spells::BUTTONS.iter().zip(&world.seats[0].slots[..world.seats[0].open()]) {
        hints.push(Hint::key(button, slot.spell.word()));
    }
    let bar = wizards::view::BAR;
    let line = bar.line(&bar.fit(hints), Device::Keyboard);
    for button in &wizards::spells::BUTTONS[..world.seats[0].open()] {
        let named = buttons::Names::begin(controls::ACTIONS, Device::Keyboard);
        assert!(line.contains(named.named(button).trim()), "{line}");
    }
}

#[test]
fn rime_s_ice_is_held_apart_so_it_never_takes_holy_ground_s_room() {
    let mut world = world_with(Spell::Frost, Upgrade::Rime, 2);
    world.tuning.spells.frost.wait = 1;
    world.tuning.spells.frost.rime_steps = 100_000;
    world.seats[0].slots[0].ranks[Upgrade::Twin.index()] = 2;
    let ground = world.seats[0].wizard.center() + vec2(40.0, 0.0) + wizards::wizards::HAND;
    let at = ground - wizards::view::camera_of(&world, 0);
    let mut held = inputs(Input::NONE);
    held[0].pointer = Some((at.x as i32, at.y as i32));
    controls::set(&mut held[0], controls::SLOT_1, true);
    run(&mut world, 200, held);
    let ice = |world: &World| {
        world
            .patches
            .iter()
            .filter(|patch| patch.spell == Spell::Frost)
            .count()
    };
    assert_eq!(ice(&world), wizards::spells::MOST_ICE);
    // The ice at its most, with the other patches one short of theirs,
    // holy ground still has its room.
    let room = wizards::spells::MOST_PATCHES - 1;
    let fire = world.patches[0].clone();
    for n in 0..room {
        let mut pot = fire.clone();
        pot.spell = Spell::Pot;
        pot.id = 9000 + n as u32;
        world.patches.push(pot);
    }
    world.seats[0].slots[1] = Slot::of(Spell::Holy);
    let mut held = inputs(Input::NONE);
    controls::set(&mut held[0], controls::SLOT_2, true);
    let events = run(&mut world, 1, held);
    assert!(
        events.contains(&Event::Cast {
            by: 0,
            spell: Spell::Holy
        }),
        "{events:?}"
    );
    assert_eq!(
        world.patches.len(),
        wizards::spells::MOST_ICE + wizards::spells::MOST_PATCHES
    );
}

/// Seat 0's wizard in the town with its middle at `feet`, casting slot 0
/// once toward `way`: each of its bolts' steps in the air.
fn bolts_in_town(slot: Slot, feet: Vec2, way: Vec2) -> Vec<u32> {
    bolts_in("town", slot, feet, way)
}

/// The same at the start `start`.
fn bolts_in(start: &str, slot: Slot, feet: Vec2, way: Vec2) -> Vec<u32> {
    let tuning = Tuning {
        start: start.into(),
        ..as_before()
    };
    let mut world = World::new(1, tuning);
    world.seats[0].slots[0] = slot;
    let body = &mut world.seats[0].wizard.body;
    body.x = (feet.x - body.w as f32 / 2.0).round() as i32;
    body.y = (feet.y - body.h as f32 / 2.0).round() as i32;
    let mut flown: std::collections::BTreeMap<u32, u32> = Default::default();
    for step in 0..90 {
        let camera = wizards::view::camera_of(&world, 0);
        let ground = world.seats[0].wizard.center() + way * 60.0;
        let at = ground + wizards::wizards::HAND - camera;
        let mut held = inputs(Input::NONE);
        held[0].pointer = Some((at.x.round() as i32, at.y.round() as i32));
        controls::set(&mut held[0], controls::SLOT_1, step == 0);
        run(&mut world, 1, held);
        for bolt in world.bolts.iter().filter(|bolt| bolt.by == 0) {
            flown.insert(bolt.id, bolt.age);
        }
    }
    flown.into_values().collect()
}

#[test]
fn a_fan_fired_down_a_lane_goes_down_it_and_a_wall_ahead_still_stops_it() {
    let life = as_before().spells.firebolt.life;
    let mut twin = Slot::of(Spell::Firebolt);
    twin.ranks[Upgrade::Twin.index()] = 2;
    // The lane along the town's south wall is two cells wide, y 248 to 264:
    // from its middle the fan's outer bolts meet its sides, and slide.
    let down_lane = bolts_in_town(twin, vec2(24.0, 256.0), vec2(1.0, 0.0));
    assert_eq!(down_lane.len(), 3, "{down_lane:?}");
    assert!(
        down_lane.iter().all(|&age| age == life - 1),
        "{down_lane:?}"
    );
    // Up the lane by the west wall, too, from beside the wall.
    let by_wall = bolts_in_town(twin, vec2(12.0, 200.0), vec2(0.0, -1.0));
    assert!(by_wall.iter().all(|&age| age == life - 1), "{by_wall:?}");
    // Fired at the south wall a little off square, they burst on it.
    let at_wall = bolts_in_town(twin, vec2(240.0, 256.0), vec2(0.4, 1.0).normalized());
    assert!(at_wall.iter().all(|&age| age < 10), "{at_wall:?}");
}

#[test]
fn a_bolt_meets_a_wall_where_it_is_drawn_at_the_hand() {
    let life = as_before().spells.firebolt.life;
    let east = vec2(1.0, 0.0);
    let hand = wizards::wizards::HAND.y;
    let fired = |feet: Vec2, way: Vec2| bolts_in("keep_in", Slot::of(Spell::Firebolt), feet, way);
    // The keep's west inner wall, x 48 to 64, ends in a face at y 104 to 112
    // and starts again at y 128, with the gap from the front gate between.
    // A bolt drawn across the face bursts on it, where at its ground in the
    // gap it flew through the face's art (the owner's playtest, 2026-12-19).
    let across_face = fired(vec2(30.0, 108.0 - hand), east);
    assert_eq!(across_face.len(), 1, "{across_face:?}");
    assert!(across_face[0] < 10, "it flew through the face: {across_face:?}");
    // One drawn over the gap just above the wall's top edge flies on, where
    // at its ground in the wall it burst in the air above it.
    let over_top = fired(vec2(30.0, 124.0 - hand), east);
    assert_eq!(over_top, vec![life - 1], "it burst over the wall's top");
    // A wizard against the face's foot, its hand over the face's art, fires
    // along it both ways, and the bolts fly on; fired into it, it bursts.
    let below = vec2(56.0, 116.0);
    assert!(below.y + hand < 112.0);
    assert_eq!(fired(below, east), vec![life - 1], "fired along the face");
    assert!(fired(below, -east)[0] > 12, "fired along the face, west");
    // It bursts the step it leaves the hand, before a step sees it fly.
    assert!(fired(below, vec2(0.0, -1.0)).iter().all(|&age| age < 3), "fired into the face");
}

#[test]
fn a_bolt_goes_over_the_farm_s_well() {
    // The well is cells 24 and 25 of rows 13 and 14, x 192 to 208 and y 104
    // to 120: fired east across it from the cell beside it, the bolt flies on
    // over it, the track and the pen's fences.
    let feet = vec2(188.0, 108.0);
    let east = bolts_in("farm", Slot::of(Spell::Firebolt), feet, vec2(1.0, 0.0));
    assert_eq!(east.len(), 1, "{east:?}");
    assert!(east[0] > 20, "it burst at the well: {east:?}");
}

#[test]
fn a_bolt_goes_over_a_fence_and_a_stone_wall_still_stops_it() {
    let life = as_before().spells.firebolt.life;
    // Beside the barn's north-east corner, in the row of the pen's north
    // fence, x 376 to 448: fired east along it, the bolt flies over the
    // fence's posts and rails, and bursts on the farm's east wall at x 472
    // (the owner's playtest, frame 11700 of a run).
    let feet = vec2(363.0, 45.0);
    let east = bolts_in("farm", Slot::of(Spell::Firebolt), feet, vec2(1.0, 0.0));
    assert_eq!(east.len(), 1, "{east:?}");
    assert!(east[0] > 30 && east[0] < life - 1, "{east:?}");
    // The fence still stops a wizard walking into it.
    let mut world = World::new(1, as_before());
    let body = &mut world.seats[0].wizard.body;
    body.x = (feet.x - body.w as f32 / 2.0).round() as i32;
    body.y = (feet.y - body.h as f32 / 2.0).round() as i32;
    run(&mut world, 60, inputs(Input { right: true, ..Input::NONE }));
    let body = &world.seats[0].wizard.body;
    assert_eq!(body.x + body.w, 376, "{body:?}");
}

#[test]
fn chains_hold_every_zombie_in_their_circle_but_a_boss() {
    let mut world = world_with(Spell::Chains, Upgrade::Power, 0);
    let chains = world.tuning.spells.chains.clone();
    let landing = vec2(50.0, 0.0);
    let inside = zombie_near(&mut world, landing);
    let outside = zombie_near(&mut world, vec2(-40.0, 0.0));
    let events = cast_at(&mut world, landing);
    assert!(events.contains(&Event::Cast { by: 0, spell: Spell::Chains }));
    run(&mut world, chains.flight + 2, inputs(Input::NONE));
    assert!(hurt(&world, inside));
    assert!(zombie(&world, inside).held > 0);
    assert_eq!(zombie(&world, outside).held, 0);
    // Held, it stands where it is, while the one outside walks on.
    let (at, free) = (
        zombie(&world, inside).body.center(),
        zombie(&world, outside).body.center(),
    );
    run(&mut world, 60, inputs(Input::NONE));
    assert_eq!(zombie(&world, inside).body.center(), at);
    assert_ne!(zombie(&world, outside).body.center(), free);
    // The circle sinks after its hold, and the held walk again.
    run(&mut world, chains.hold, inputs(Input::NONE));
    assert_eq!(zombie(&world, inside).held, 0);
    assert!(!world.patches.iter().any(|patch| patch.spell == Spell::Chains));
    // No boss is held.
    let id = world.ids.next_id();
    let cell = world.map.cell_at(world.seats[0].wizard.center()).unwrap();
    world.zombies.push(Zombie::of(Kind::Butcher, &world.map, cell, id, 10_000, 0));
    let index = world.zombies.len() - 1;
    wizards::zombies::hold(&mut world, index, 100);
    assert_eq!(world.zombies[index].held, 0);
}

#[test]
fn tremor_holds_longer_and_a_held_walker_does_not_lunge() {
    let held = |rank: u8| {
        let mut world = world_with(Spell::Chains, Upgrade::Tremor, rank);
        let landing = vec2(50.0, 0.0);
        let id = zombie_near(&mut world, landing);
        cast_at(&mut world, landing);
        let mut steps = 0;
        for _ in 0..2_000 {
            run(&mut world, 1, inputs(Input::NONE));
            if zombie(&world, id).held > 0 {
                steps += 1;
                // Held, a lunge it began ends, and none begins.
                if steps > 1 {
                    assert_eq!(zombie(&world, id).lunge, 0, "a held walker lunges not");
                }
            }
        }
        steps
    };
    assert!(held(2) > held(0), "{} against {}", held(2), held(0));
}

#[test]
fn haste_quickens_the_wizard_and_a_friend_near_but_not_one_far() {
    let mut world = world_with(Spell::Haste, Upgrade::Power, 0);
    let haste = world.tuning.spells.haste.clone();
    let mut two = inputs(Input::NONE);
    two[1] = controls::IDLE;
    run(&mut world, 1, two);
    let near = world.seats[0].wizard.body;
    world.seats[1].wizard.body = near;
    world.seats[1].wizard.body.x += 16;
    let ground = world.seats[0].wizard.center() + wizards::wizards::HAND
        - wizards::view::camera_of(&world, 0);
    let mut press = two;
    press[0].pointer = Some((ground.x as i32, ground.y as i32));
    controls::set(&mut press[0], controls::SLOT_1, true);
    let events = run(&mut world, 1, press);
    assert!(events.contains(&Event::Cast { by: 0, spell: Spell::Haste }));
    assert!(world.seats[0].wizard.haste > 0);
    assert!(world.seats[1].wizard.haste > 0);
    // It walks faster: the same steps right carry a hasted wizard farther.
    let walked = |world: &mut World, seat: usize| {
        let from = world.seats[seat].wizard.center();
        let mut right = two;
        right[seat].right = true;
        run(world, 30, right);
        world.seats[seat].wizard.center().x - from.x
    };
    let fast = walked(&mut world, 1);
    run(&mut world, haste.steps, two);
    assert_eq!(world.seats[1].wizard.haste, 0);
    let slow = walked(&mut world, 1);
    assert!(fast > slow * 1.2, "{fast} against {slow}");
    // Its waits run faster: a firebolt's wait is out sooner.
    world.seats[0].slots[1] = Slot::of(Spell::Firebolt);
    world.seats[0].wizard.waits[1] = 60;
    world.seats[0].wizard.haste = 100;
    run(&mut world, 30, two);
    assert!(world.seats[0].wizard.waits[1] <= 16, "{}", world.seats[0].wizard.waits[1]);
    // One far off is not quickened.
    world.seats[0].wizard.waits[0] = 0;
    world.seats[1].wizard.haste = 0;
    world.seats[1].wizard.body = world.seats[0].wizard.body;
    world.seats[1].wizard.body.x += 80;
    run(&mut world, 1, press);
    assert_eq!(world.seats[1].wizard.haste, 0);
}
