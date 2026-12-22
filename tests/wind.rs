//! The wind spells (2026-12-21): the gust, which throws all in front of the
//! wizard back and hurts what slams into a wall or another zombie; and the
//! tornado, which catches and carries what it meets and flings it out at its
//! end. And two things mended with them: a burn hurts however often it is lit
//! again, and a run kept before an upgrade was added still loads.

use engine::prelude::*;
use wizards::controls;
use wizards::saving::Kept;
use wizards::spells::Glow;
use wizards::zombies::{self, Thrown};
use wizards::{Event, Kind, SEATS, Shape, Slot, Spell, Tuning, Upgrade, World, Zombie};

const WINDS: [Spell; 2] = [Spell::Gust, Spell::Tornado];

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

fn index_of(world: &World, id: u32) -> usize {
    (world.zombies.iter())
        .position(|zombie| zombie.id == id)
        .expect("still here")
}

fn zombie(world: &World, id: u32) -> &Zombie {
    &world.zombies[index_of(world, id)]
}

fn hurt(world: &World, id: u32) -> u32 {
    world.tuning.zombie.health - zombie(world, id).health
}

/// The first slot pressed for a step with the mouse `offset` from the
/// wizard, then nothing for `after` steps.
fn cast(world: &mut World, offset: Vec2, after: u32) -> Vec<Event> {
    let at = world.seats[0].wizard.center() + offset + wizards::wizards::HAND
        - wizards::view::camera_of(world, 0);
    let mut input = Input::NONE;
    input.pointer = Some((at.x.round() as i32, at.y.round() as i32));
    let aim = input;
    controls::set(&mut input, controls::SLOT_1, true);
    let mut events = run(world, 1, inputs(input));
    events.extend(run(world, after, inputs(aim)));
    events
}

/// How far a walker right of the wizard walks free before a solid cell, so a
/// test can stand one near a wall: the offset of a middle `gap` from it.
fn by_a_wall(world: &World, gap: f32) -> (Vec2, Vec2) {
    let from = world.seats[0].wizard.center();
    for way in [vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, 1.0), vec2(0.0, -1.0)] {
        for out in 1..200 {
            let at = from + way * out as f32;
            if world.map.cell_at(at).is_none_or(|cell| world.map.is_solid(cell)) {
                return (way, way * (out as f32 - gap));
            }
        }
    }
    panic!("no wall");
}

#[test]
fn the_wind_spells_are_a_sweep_and_a_lob_and_take_their_upgrades() {
    assert_eq!(Spell::Gust.shape(), Shape::Sweep);
    assert_eq!(Spell::Tornado.shape(), Shape::Lobbed);
    for spell in Spell::ALL {
        assert_eq!(spell.glow() == Glow::Wind, WINDS.contains(&spell));
        assert_eq!(Upgrade::Slam.fits(spell), WINDS.contains(&spell));
    }
    assert!(Upgrade::Reach.fits(Spell::Gust) && !Upgrade::Twin.fits(Spell::Gust));
    assert!(Upgrade::Twin.fits(Spell::Tornado));
}

#[test]
fn a_gust_throws_back_what_is_in_front_and_nothing_behind() {
    let mut world = world_with(Spell::Gust, Upgrade::Power, 0);
    let front = zombie_at(&mut world, vec2(20.0, 0.0), Kind::Walker);
    let behind = zombie_at(&mut world, vec2(-20.0, 0.0), Kind::Walker);
    let (was, stood) = (zombie(&world, front).body.x, zombie(&world, behind).body.x);
    let events = cast(&mut world, vec2(40.0, 0.0), 14);
    assert!(events.contains(&Event::Cast { by: 0, spell: Spell::Gust }));
    let far = zombie(&world, front).body.x - was;
    assert!(far >= 20, "thrown {far} back");
    assert_eq!(hurt(&world, front), world.tuning.spells.gust.damage, "and hurt a little");
    assert_eq!(zombie(&world, behind).body.x, stood);
    assert_eq!(hurt(&world, behind), 0);
    assert!(!events.iter().any(|event| matches!(event, Event::Slam { .. })));
    assert_eq!(zombie(&world, front).thrown, None, "its flight is over");
}

#[test]
fn thrown_into_another_both_are_hurt_and_stunned() {
    let mut world = world_with(Spell::Gust, Upgrade::Power, 0);
    world.tuning.spells.gust.range = 48.0;
    let near = zombie_at(&mut world, vec2(24.0, 0.0), Kind::Walker);
    let far = zombie_at(&mut world, vec2(54.0, 0.0), Kind::Walker);
    let gust = world.tuning.spells.gust.clone();
    let events = cast(&mut world, vec2(40.0, 0.0), 14);
    assert!(events.contains(&Event::Slam { by: 0 }));
    assert_eq!(hurt(&world, near), gust.damage + gust.slam);
    assert_eq!(hurt(&world, far), gust.slam, "out of the gust, but slammed into");
    assert!(zombie(&world, near).stun > 0 && zombie(&world, far).stun > 0);
}

#[test]
fn what_force_throws_slams_and_without_it_nothing_does() {
    let slammed = |rank: u8| {
        let mut world = world_with(Spell::Nova, Upgrade::Force, rank);
        let near = zombie_at(&mut world, vec2(20.0, 0.0), Kind::Walker);
        let far = zombie_at(&mut world, vec2(36.0, 0.0), Kind::Walker);
        let events = cast(&mut world, vec2(4.0, 0.0), 14);
        let slams = events.contains(&Event::Slam { by: 0 });
        (slams, hurt(&world, near), hurt(&world, far))
    };
    let (slams, plain, _) = slammed(0);
    assert!(!slams);
    let (slams, near, far) = slammed(2);
    let slam = Tuning::default().zombie.slam.force * 2;
    assert!(slams);
    assert_eq!((near, far), (plain + slam, slam));
}

#[test]
fn a_wall_hurts_what_is_thrown_into_it_and_only_if_wind_threw_it() {
    let slammed = |damage: u32| {
        let mut world = world_with(Spell::Gust, Upgrade::Power, 0);
        let (way, offset) = by_a_wall(&world, 9.0);
        let id = zombie_at(&mut world, offset, Kind::Walker);
        let index = index_of(&world, id);
        if damage > 0 {
            zombies::throw(&mut world, index, way * 260.0, damage, 0);
            assert_eq!(world.zombies[index].thrown, Some(Thrown { damage, by: 0 }));
        } else {
            world.zombies[index].knock = way * 260.0;
        }
        let events = run(&mut world, 15, inputs(Input::NONE));
        let slams = events.iter().filter(|event| matches!(event, Event::Slam { .. })).count();
        (hurt(&world, id), slams)
    };
    assert_eq!(slammed(30), (30, 1), "once");
    assert_eq!(slammed(0), (0, 0), "a nova's throw is no slam");
}

#[test]
fn a_boss_is_not_thrown_but_is_slammed_into() {
    let mut world = world_with(Spell::Gust, Upgrade::Power, 0);
    let near = zombie_at(&mut world, vec2(24.0, 0.0), Kind::Walker);
    let boss = zombie_at(&mut world, vec2(50.0, 0.0), Kind::Totem);
    let stood = zombie(&world, boss).body.x;
    cast(&mut world, vec2(40.0, 0.0), 14);
    let slam = world.tuning.spells.gust.slam;
    assert!(hurt(&world, near) >= slam);
    assert!(hurt(&world, boss) >= slam);
    assert_eq!(zombie(&world, boss).body.x, stood);
}

#[test]
fn slam_throws_farther_and_hurts_more() {
    let thrown = |rank: u8| {
        let mut world = world_with(Spell::Gust, Upgrade::Slam, rank);
        let id = zombie_at(&mut world, vec2(24.0, 0.0), Kind::Walker);
        cast(&mut world, vec2(40.0, 0.0), 0);
        let zombie = zombie(&world, id);
        (zombie.knock.x, zombie.thrown.expect("thrown").damage)
    };
    let (push, slam) = thrown(0);
    let (harder, more) = thrown(3);
    assert!(harder > push * 1.8 && more as f32 > slam as f32 * 1.8);
}

#[test]
fn a_tornado_carries_what_it_catches_then_flings_it_out() {
    let mut world = world_with(Spell::Tornado, Upgrade::Power, 0);
    let tuning = world.tuning.spells.tornado.clone();
    let id = zombie_at(&mut world, vec2(40.0, 4.0), Kind::Walker);
    let was = zombie(&world, id).body.x;
    let events = cast(&mut world, vec2(40.0, 0.0), tuning.flight + 1);
    assert!(events.contains(&Event::Burst { by: 0, spell: Spell::Tornado }));
    run(&mut world, tuning.steps / 2, inputs(Input::NONE));
    assert!(zombie(&world, id).caught > 0, "caught");
    let funnel = world.patches[0].clone();
    let away = zombie(&world, id).body.center().distance(funnel.pos);
    assert!(away < funnel.reach, "{away} from its middle");
    assert!(zombie(&world, id).body.x - was > 20, "and carried along");
    let ticks = (hurt(&world, id) - tuning.damage) / tuning.tick;
    assert!(ticks.abs_diff(tuning.steps / 2 / tuning.every) <= 1, "{ticks} ticks");
    // To its last step, then out.
    while !world.patches.is_empty() {
        run(&mut world, 1, inputs(Input::NONE));
    }
    let flung = zombie(&world, id);
    assert_eq!(flung.caught, 0);
    assert!(flung.thrown.is_some() || flung.stun > 0, "flung out");
}

#[test]
fn what_is_in_a_tornado_does_not_bite() {
    let mut world = world_with(Spell::Tornado, Upgrade::Power, 0);
    world.tuning.spells.tornado.drift = 0.0;
    let id = zombie_at(&mut world, vec2(5.0, 0.0), Kind::Walker);
    let flight = world.tuning.spells.tornado.flight;
    // Bitten till it lands; then it has the walker, and there is no bite.
    cast(&mut world, vec2(2.0, 0.0), flight + 1);
    let hearts = world.seats[0].wizard.hearts;
    run(&mut world, 150, inputs(Input::NONE));
    assert!(zombie(&world, id).caught > 0);
    assert_eq!(world.seats[0].wizard.hearts, hearts);
}

#[test]
fn a_wall_stops_a_tornado() {
    let mut world = world_with(Spell::Tornado, Upgrade::Power, 0);
    world.tuning.spells.tornado.drift = 400.0;
    cast(&mut world, vec2(40.0, 0.0), 150);
    let funnel = &world.patches[0];
    assert_eq!(funnel.vel, Vec2::ZERO, "stopped");
    assert!(world.bounds().contains(funnel.pos), "on the map: {:?}", funnel.pos);
}

#[test]
fn the_wind_shows() {
    let mut world = world_with(Spell::Tornado, Upgrade::Power, 0);
    zombie_at(&mut world, vec2(40.0, 0.0), Kind::Brute);
    cast(&mut world, vec2(40.0, 0.0), 60);
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("tornado").count() > 0);
    let mut world = world_with(Spell::Gust, Upgrade::Power, 0);
    cast(&mut world, vec2(40.0, 0.0), 4);
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("gust").count() > 0);
}

#[test]
fn each_of_twin_hurts_less_but_together_more() {
    let tuning = Tuning::default();
    let together = |rank: u8| {
        let mut slot = Slot::of(Spell::Firebolt);
        slot.ranks[Upgrade::Twin.index()] = rank;
        (slot.damage(&tuning, 100), slot.damage(&tuning, 100) * (1 + u32::from(rank)))
    };
    assert!(together(1).0 < together(0).0 && together(2).0 < together(1).0);
    assert!(together(1).1 > together(0).1 && together(2).1 > together(1).1);
}

#[test]
fn a_burn_hurts_however_often_it_is_lit_again() {
    // Lit again every step, a burn hurt nothing till 2026-12-21.
    let mut world = world_with(Spell::Gust, Upgrade::Power, 0);
    let id = zombie_at(&mut world, vec2(24.0, 0.0), Kind::Walker);
    let index = index_of(&world, id);
    let every = world.tuning.zombie.burn_every;
    for _ in 0..every * 4 {
        zombies::burn(&mut world, index, 45, 0);
        run(&mut world, 1, inputs(Input::NONE));
    }
    assert_eq!(hurt(&world, id), 4 * world.tuning.zombie.burn_damage);
}

/// A run kept before Slam, with a rank fewer in each slot, still loads.
#[test]
fn a_run_kept_before_an_upgrade_was_added_loads() {
    let mut world = world_with(Spell::Spikes, Upgrade::Tremor, 2);
    wizards::saving::keep(&mut world);
    let kept = world.kept.clone().expect("kept");
    let ranks = |ranks: &[u8]| {
        let listed: Vec<String> = ranks.iter().map(u8::to_string).collect();
        format!("[{}]", listed.join(","))
    };
    let now = engine::prelude::save_json::<World>(&Save::of(&kept));
    let mut old = now.clone();
    for slot in &kept.seats[0].slots {
        let fewer = &slot.ranks[..slot.ranks.len() - 1];
        old = old.replace(&ranks(&slot.ranks), &ranks(fewer));
    }
    assert_ne!(old, now, "a rank fewer");
    let loaded: Kept = read_save::<World>(&old).expect("a save").read().expect("it reads");
    assert_eq!(loaded, kept);
}
