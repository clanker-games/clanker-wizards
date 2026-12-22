//! The kinds of zombie: the runner outpaces the walker and goes down to one
//! firebolt, the brute takes many and throws a wizard back, the spitter stands
//! off and lobs bile at where a wizard stood, the bone knight's armor takes the
//! most of a hit on its front, and each wave mixes them as `[zombie.*]` say.

use wizards::controls;
use engine::prelude::*;
use wizards::{Event, Kind, Phase, SEATS, Tuning, World, Zombie, waves, zombies};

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

/// A world with seat 0 in, whose first wave waits for as long as a test needs.
fn quiet() -> World {
    let mut tuning = Tuning::default().chapter_one();
    tuning.waves.first = 100_000;
    let mut world = World::new(1, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));
    world
}

/// A zombie of `kind` with its middle `offset` from seat 0's wizard.
fn put(world: &mut World, kind: Kind, offset: Vec2) -> usize {
    let center = world.seats[0].wizard.center() + offset;
    let cell = world.map.cell_at(center).expect("on the map");
    let id = world.ids.next_id();
    let health = waves::health_of(&world.tuning, 1, kind);
    world
        .zombies
        .push(Zombie::of(kind, &world.map, cell, id, health, 0));
    world.zombies.len() - 1
}

#[test]
fn a_runner_closes_on_a_wizard_sooner_than_a_walker() {
    let reach = |kind| {
        let mut world = quiet();
        put(&mut world, kind, vec2(-64.0, 0.0));
        let mut steps = 0;
        while world.seats[0].wizard.hearts == world.tuning.wizard.hearts && steps < 600 {
            run(&mut world, 1, inputs(1, Input::NONE));
            steps += 1;
        }
        steps
    };
    let (walker, runner) = (reach(Kind::Walker), reach(Kind::Runner));
    assert!(
        runner < 600 && walker < 600,
        "walker {walker} runner {runner}"
    );
    assert!(runner * 3 < walker * 2, "walker {walker} runner {runner}");
}

#[test]
fn a_runner_goes_down_to_one_firebolt_and_a_brute_takes_many() {
    let tuning = Tuning::default().chapter_one();
    let bolt = tuning.spells.firebolt.damage;
    assert!(waves::health_of(&tuning, 1, Kind::Runner) <= bolt);
    assert!(waves::health_of(&tuning, 1, Kind::Walker) > bolt);
    assert!(waves::health_of(&tuning, 1, Kind::Brute) >= bolt * 10);
}

#[test]
fn a_brute_s_bite_throws_the_wizard_back() {
    let mut world = quiet();
    let before = world.seats[0].wizard.center();
    put(&mut world, Kind::Brute, vec2(10.0, 0.0));
    let mut hurt = false;
    for _ in 0..240 {
        let events = run(&mut world, 1, inputs(1, Input::NONE));
        if events
            .iter()
            .any(|e| matches!(e, Event::Hurt { on: 0, .. }))
        {
            hurt = true;
            break;
        }
    }
    assert!(hurt, "the brute never bit");
    run(&mut world, 30, inputs(1, Input::NONE));
    let after = world.seats[0].wizard.center();
    assert!(after.x < before.x - 8.0, "from {before:?} to {after:?}");
}

#[test]
fn a_walker_s_bite_throws_nobody() {
    let mut world = quiet();
    let before = world.seats[0].wizard.center();
    put(&mut world, Kind::Walker, vec2(8.0, 0.0));
    run(&mut world, 120, inputs(1, Input::NONE));
    assert!(world.seats[0].wizard.hearts < world.tuning.wizard.hearts);
    assert_eq!(world.seats[0].wizard.center(), before);
}

/// The kinds that come in over `wave`, the zombies held off the map's most so
/// they all come.
fn kinds_of_wave(seed: u64, wave: u32) -> Vec<Kind> {
    let mut tuning = Tuning::default().chapter_one();
    tuning.waves.first = 1;
    tuning.waves.every = 1;
    tuning.waves.base = 200;
    tuning.waves.growth = 0;
    // The farm holds every wave: no way on to open between them.
    tuning.chapters.farm = 0;
    let mut world = World::new(seed, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));
    world.waves.wave = wave - 1;
    world.waves.phase = Phase::Breather;
    world.waves.timer = 1;
    world.seats[0].card = None;
    world.seats[0].picked = world.waves.level;
    let mut kinds = Vec::new();
    for _ in 0..400 {
        // Keep the wizard out of reach: the zombies are only counted.
        world.seats[0].wizard.guard = 1_000;
        run(&mut world, 1, inputs(1, Input::NONE));
        for zombie in &world.zombies {
            if kinds.len() <= zombie.id as usize {
                kinds.resize(zombie.id as usize + 1, None);
            }
            kinds[zombie.id as usize] = Some(zombie.kind);
        }
    }
    kinds.into_iter().flatten().collect()
}

#[test]
fn the_first_waves_are_walkers_and_later_ones_mix_by_the_tuning() {
    let early = kinds_of_wave(1, 2);
    assert!(early.len() >= 150, "{}", early.len());
    assert!(early.iter().all(|kind| *kind == Kind::Walker));

    let tuning = Tuning::default().chapter_one();
    let wave = 9;
    let late = kinds_of_wave(1, wave);
    let share = |kind| late.iter().filter(|k| **k == kind).count() as f32 / late.len() as f32;
    let runner = tuning.zombie.runner.share_in(wave);
    let brute = tuning.zombie.brute.share_in(wave);
    assert!(
        (share(Kind::Runner) - runner).abs() < 0.08,
        "runners {}",
        share(Kind::Runner)
    );
    assert!(
        (share(Kind::Brute) - brute).abs() < 0.05,
        "brutes {}",
        share(Kind::Brute)
    );
    assert!(share(Kind::Brute) > 0.0);
}

#[test]
fn one_seed_brings_one_mix() {
    assert_eq!(kinds_of_wave(7, 9), kinds_of_wave(7, 9));
}

#[test]
fn bigger_teams_meet_zombies_sooner_apart() {
    let tuning = Tuning::default().chapter_one().waves;
    let one = waves::gap_of(&tuning, 1, 1);
    let four = waves::gap_of(&tuning, 1, 4);
    // One alone meets `lone` of a wave, as much slower.
    assert_eq!(one, (tuning.every as f32 / tuning.lone).round() as u32);
    assert!(four < one);
    // A wave comes in over about the same time for one wizard or four.
    let time = |wizards| waves::size_of(&tuning, 6, wizards) * waves::gap_of(&tuning, 6, wizards);
    let (alone, team) = (time(1) as f32, time(4) as f32);
    assert!((alone - team).abs() / alone < 0.2, "{alone} {team}");
    assert!(waves::gap_of(&tuning, 40, 4) >= tuning.every_least);
}

#[test]
fn the_horde_keep_and_new_undead_starts_have_every_kind_between_them() {
    let kinds: Vec<Kind> = ["horde", "keep", "new_undead"]
        .into_iter()
        .flat_map(|start| {
            let tuning = Tuning {
                start: start.into(),
                ..Tuning::default().chapter_one()
            };
            World::new(1, tuning).zombies
        })
        .map(|zombie| zombie.kind)
        .collect();
    // The second act's, the bog dead and grave knights, are in its own, and
    // the ghoul in Chapter III's.
    let act_one = (Kind::ALL.into_iter())
        .filter(|kind| !matches!(kind, Kind::Bog | Kind::Grave | Kind::Ghoul));
    for kind in act_one {
        assert!(kinds.contains(&kind), "{kind:?}");
    }
}

#[test]
fn the_keep_s_kinds_come_in_by_the_tuning() {
    let tuning = Tuning::default().chapter_one();
    let wave = 13;
    let late = kinds_of_wave(2, wave);
    let share = |kind| late.iter().filter(|k| **k == kind).count() as f32 / late.len() as f32;
    for kind in [Kind::Spitter, Kind::Knight] {
        let tuned = tuning.zombie.of(kind).unwrap().share_in(wave);
        assert!(share(kind) > 0.0, "{kind:?}");
        assert!(
            (share(kind) - tuned).abs() < 0.05,
            "{kind:?} {}",
            share(kind)
        );
    }
    // Before the keep's wave, none.
    let farm = kinds_of_wave(2, 8);
    assert!(
        farm.iter()
            .all(|kind| !matches!(kind, Kind::Spitter | Kind::Knight))
    );
}

/// Runs until a spitter has bile in the air, or `most` steps.
fn until_spat(world: &mut World, held: [Input; SEATS], most: u32) -> bool {
    for _ in 0..most {
        run(world, 1, held);
        if !world.biles.is_empty() {
            return true;
        }
    }
    false
}

#[test]
fn a_spitter_stands_off_and_its_bile_lands_where_the_wizard_stood() {
    let mut world = quiet();
    let range = world.tuning.zombie.spit.range;
    put(&mut world, Kind::Spitter, vec2(-(range + 24.0), 0.0));
    assert!(
        until_spat(&mut world, inputs(1, Input::NONE), 600),
        "no spit"
    );
    let wizard = world.seats[0].wizard.center();
    let bile = world.biles[0].clone();
    assert!(bile.to.distance(wizard) < 1.0, "{:?} {wizard:?}", bile.to);
    // It spat from range, and stands there.
    let away = world.zombies[0].body.center().distance(wizard);
    assert!(
        away <= range + 2.0 && away > range - 16.0,
        "spat from {away}"
    );
    let events = run(&mut world, bile.flight, inputs(1, Input::NONE));
    assert!(events.iter().any(|e| matches!(e, Event::Splat)));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Hurt { on: 0, .. })),
        "a wizard who stood still was missed"
    );
    run(&mut world, 120, inputs(1, Input::NONE));
    let after = world.zombies[0].body.center().distance(wizard);
    assert!(after > range - 16.0, "the spitter walked in to {after}");
}

#[test]
fn a_wizard_who_walks_out_of_the_ring_is_missed() {
    let mut world = quiet();
    let range = world.tuning.zombie.spit.range;
    put(&mut world, Kind::Spitter, vec2(-(range - 10.0), 0.0));
    assert!(
        until_spat(&mut world, inputs(1, Input::NONE), 600),
        "no spit"
    );
    let flight = world.biles[0].flight;
    let walk = Input {
        down: true,
        ..Input::NONE
    };
    let events = run(&mut world, flight, inputs(1, walk));
    assert!(events.iter().any(|e| matches!(e, Event::Splat)));
    assert!(
        !events.iter().any(|e| matches!(e, Event::Hurt { .. })),
        "the bile followed the wizard"
    );
}

#[test]
fn a_wizard_has_one_lob_coming_at_a_time() {
    let mut world = quiet();
    for offset in [vec2(-60.0, 0.0), vec2(60.0, 0.0), vec2(0.0, -56.0)] {
        put(&mut world, Kind::Spitter, offset);
    }
    let mut most = 0;
    let mut lobs = 0;
    for _ in 0..400 {
        let events = run(&mut world, 1, inputs(1, Input::NONE));
        most = most.max(world.biles.len());
        lobs += events.iter().filter(|e| matches!(e, Event::Spat)).count();
        world.seats[0].wizard.hearts = world.tuning.wizard.hearts;
    }
    assert_eq!(most, 1);
    // The three take turns: more lobs than one spitter alone would throw.
    let wait = world.tuning.zombie.spit.wait;
    assert!(lobs as u32 > 400 / wait + 1, "{lobs}");
}

#[test]
fn bile_lands_after_its_spitter_is_gone() {
    let mut world = quiet();
    put(&mut world, Kind::Spitter, vec2(-60.0, 0.0));
    assert!(
        until_spat(&mut world, inputs(1, Input::NONE), 600),
        "no spit"
    );
    world.zombies[0].health = 0;
    let flight = world.biles[0].flight;
    let events = run(&mut world, flight, inputs(1, Input::NONE));
    assert!(world.zombies.is_empty());
    assert!(events.iter().any(|e| matches!(e, Event::Splat)));
}

/// A bone knight `offset` from seat 0's wizard, walking where `facing` points.
fn knight(world: &mut World, offset: Vec2, facing: Vec2) -> usize {
    let index = put(world, Kind::Knight, offset);
    world.zombies[index].vel = facing * 10.0;
    world.zombies[index].health = 1_000;
    index
}

#[test]
fn a_knight_s_armor_takes_the_most_of_a_hit_on_its_front() {
    let mut world = quiet();
    let armor = world.tuning.zombie.armor.clone();
    let damage = 20;
    let index = knight(&mut world, vec2(40.0, 0.0), vec2(-1.0, 0.0));
    let center = world.zombies[index].body.center();
    let mut taken = |from: Vec2| {
        let before = world.zombies[index].health;
        zombies::hit(&mut world, index, damage, 0, center + from);
        before - world.zombies[index].health
    };
    let front = taken(vec2(-20.0, 0.0));
    let slant = taken(vec2(-20.0, 8.0));
    let side = taken(vec2(0.0, 20.0));
    let back = taken(vec2(20.0, 0.0));
    let armored = (damage as f32 * armor.share).round() as u32;
    assert_eq!((front, slant), (armored, armored));
    assert_eq!((side, back), (damage, damage));
    // Under the armor: a burn and what burns or shines on the ground.
    let before = world.zombies[index].health;
    zombies::hurt(&mut world, index, damage, 0);
    assert_eq!(before - world.zombies[index].health, damage);
}

#[test]
fn a_firebolt_at_a_knight_s_front_clinks_and_one_from_behind_does_not() {
    let fire = |facing: Vec2| {
        let mut world = quiet();
        world.seats[0].wizard.guard = 10_000;
        let index = knight(&mut world, vec2(36.0, 0.0), facing);
        world.zombies[index].slow = 10_000;
        world.zombies[index].slow_share = 0.0;
        let wizard = world.seats[0].wizard.center();
        let ground = wizard + vec2(36.0, 0.0) + wizards::wizards::HAND;
        let at = ground - wizards::view::camera_of(&world, 0);
        let mut held = inputs(1, Input::NONE);
        held[0].pointer = Some((at.x as i32, at.y as i32));
        controls::set(&mut held[0], controls::SLOT_1, true);
        let mut events = run(&mut world, 1, held);
        controls::set(&mut held[0], controls::SLOT_1, false);
        events.extend(run(&mut world, 60, held));
        let clinked = events.iter().any(|e| matches!(e, Event::Clink { by: 0 }));
        (clinked, 1_000 - world.zombies[index].health)
    };
    let (front_clink, front) = fire(vec2(-1.0, 0.0));
    let (back_clink, back) = fire(vec2(1.0, 0.0));
    assert!(front_clink && !back_clink);
    assert!(front > 0 && front * 3 < back, "front {front} back {back}");
}

#[test]
fn every_kind_comes_in_through_every_gate() {
    let world = quiet();
    let gates: Vec<Cell> = world.map.spawns_of("gate").collect();
    assert!(!gates.is_empty());
    for kind in Kind::ALL {
        for gate in &gates {
            // A zombie comes in nudged up to two pixels either way.
            for nudge in -2..=2 {
                let mut world = quiet();
                let id = world.ids.next_id();
                let health = 1_000_000;
                world
                    .zombies
                    .push(Zombie::of(kind, &world.map, *gate, id, health, nudge));
                let start = world.zombies[0].body.center();
                run(&mut world, 360, inputs(1, Input::NONE));
                let moved = world.zombies[0].body.center().distance(start);
                // A bone archer stops where it sees the wizard in its range.
                let least = if kind == Kind::Archer { 16.0 } else { 32.0 };
                assert!(
                    moved > least,
                    "{kind:?} at {gate:?} nudged {nudge} moved {moved}"
                );
            }
        }
    }
}

#[test]
fn a_zombie_thrown_out_through_a_gate_stays_on_the_map() {
    let world = quiet();
    let bounds = world.bounds();
    let gates: Vec<Cell> = world.map.spawns_of("gate").collect();
    for gate in gates {
        let mut world = quiet();
        let id = world.ids.next_id();
        let mut zombie = Zombie::of(Kind::Brute, &world.map, gate, id, 1_000_000, 0);
        let out = (zombie.body.center() - bounds.center()).normalized();
        zombie.knock = out * 400.0;
        world.zombies.push(zombie);
        run(&mut world, 60, inputs(1, Input::NONE));
        let body = &world.zombies[0].body;
        let inside = bounds.contains_rect(Rect::new(
            body.x as f32,
            body.y as f32,
            body.w as f32,
            body.h as f32,
        ));
        assert!(inside, "at {gate:?} the zombie is at {:?}", body.center());
    }
}

/// A zombie of `kind` with its middle `offset` from seat 0's wizard, to the
/// pixel, not the middle of a cell as [`put`] does.
fn put_exact(world: &mut World, kind: Kind, offset: Vec2) -> usize {
    let index = put(world, kind, Vec2::ZERO);
    let at = world.seats[0].wizard.center() + offset;
    let body = &mut world.zombies[index].body;
    body.x = (at.x - body.w as f32 / 2.0).round() as i32;
    body.y = (at.y - body.h as f32 / 2.0).round() as i32;
    body.rem = Vec2::ZERO;
    index
}

fn lunges_at(events: &[Event], seat: u32) -> usize {
    events
        .iter()
        .filter(|e| matches!(e, Event::Lunge { on, .. } if *on == seat))
        .count()
}

fn bitten(events: &[Event]) -> bool {
    events.iter().any(|e| matches!(e, Event::Hurt { on: 0, .. }))
}

#[test]
fn a_walker_near_a_wizard_crouches_still_then_leaps_and_bites() {
    let mut world = quiet();
    let lunge = world.tuning.zombie.lunge.clone();
    let index = put_exact(&mut world, Kind::Walker, vec2(-18.0, 0.0));
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(lunges_at(&events, 0), 1, "{events:?}");
    let crouched = world.zombies[index].body.center();
    assert_eq!(
        world.zombies[index].lunging(&lunge),
        Some(zombies::Lunge::Windup)
    );
    // It stands while it crouches.
    run(&mut world, lunge.windup - 1, inputs(1, Input::NONE));
    assert_eq!(world.zombies[index].body.center(), crouched);
    assert!(!world.zombies[index].facing_left, "it faces the wizard");
    // Then it leaps, far faster than it walks, and bites the wizard who stood.
    let mut events = Vec::new();
    for _ in 0..lunge.leap + 1 {
        events.extend(run(&mut world, 1, inputs(1, Input::NONE)));
    }
    assert!(bitten(&events), "the leap never bit");
    let went = world.zombies[index].body.center().x - crouched.x;
    assert!(went >= 8.0, "it leapt only {went}");
    assert_eq!(
        world.zombies[index].lunging(&lunge),
        Some(zombies::Lunge::Rest),
        "a leap that bites ends there"
    );
}

#[test]
fn a_dash_across_the_leap_s_line_gets_away() {
    let lunge = Tuning::default().chapter_one().zombie.lunge;
    let from = vec2(-18.0, 0.0);
    // Stand through the crouch, then dash down as it springs.
    let bites = |dash: bool| {
        let mut world = quiet();
        put_exact(&mut world, Kind::Walker, from);
        run(&mut world, lunge.windup - 1, inputs(1, Input::NONE));
        let press = Input {
            shift: dash,
            down: dash,
            ..Input::NONE
        };
        let mut events = run(&mut world, 1, inputs(1, press));
        events.extend(run(&mut world, lunge.leap + lunge.rest, inputs(1, Input::NONE)));
        bitten(&events)
    };
    assert!(bites(false), "standing, the leap bites");
    assert!(!bites(true), "dashing aside, it misses");
}

#[test]
fn a_walker_resting_after_its_leap_bites_nothing() {
    let mut world = quiet();
    let lunge = world.tuning.zombie.lunge.clone();
    let index = put_exact(&mut world, Kind::Walker, vec2(-18.0, 0.0));
    run(&mut world, 1, inputs(1, Input::NONE));
    // It springs at a wizard guarded from the bite, so it leaps on and rests
    // beside them, unbitten.
    world.seats[0].wizard.guard = lunge.windup + lunge.leap + 2;
    run(&mut world, lunge.windup + lunge.leap, inputs(1, Input::NONE));
    assert_eq!(
        world.zombies[index].lunging(&lunge),
        Some(zombies::Lunge::Rest)
    );
    let near = world.zombies[index]
        .body
        .center()
        .distance(world.seats[0].wizard.center());
    assert!(near < Kind::Walker.bite_reach(), "it rests at {near}");
    let events = run(&mut world, lunge.rest - 1, inputs(1, Input::NONE));
    assert!(!bitten(&events), "it bit while it rested");
    let events = run(&mut world, 3, inputs(1, Input::NONE));
    assert!(bitten(&events), "after its rest it bites again");
}

#[test]
fn no_more_than_the_most_lunge_at_one_wizard_at_once() {
    let mut world = quiet();
    let lunge = world.tuning.zombie.lunge.clone();
    for x in [-20.0, 20.0] {
        for y in [-12.0, 0.0, 12.0] {
            put_exact(&mut world, Kind::Walker, vec2(x, y));
        }
    }
    let mut most = 0;
    for _ in 0..lunge.windup + lunge.leap {
        run(&mut world, 1, inputs(1, Input::NONE));
        let now = world
            .zombies
            .iter()
            .filter(|z| {
                matches!(
                    z.lunging(&lunge),
                    Some(zombies::Lunge::Windup | zombies::Lunge::Leap)
                )
            })
            .count();
        most = most.max(now);
    }
    assert_eq!(most, lunge.most as usize);
}

#[test]
fn only_walkers_lunge() {
    for kind in [Kind::Runner, Kind::Brute, Kind::Spitter, Kind::Knight] {
        let mut world = quiet();
        put_exact(&mut world, kind, vec2(-18.0, 0.0));
        let events = run(&mut world, 60, inputs(1, Input::NONE));
        assert_eq!(lunges_at(&events, 0), 0, "{kind:?} lunged");
    }
}

#[test]
fn a_stun_ends_a_lunge_and_a_far_wizard_starts_none() {
    let mut world = quiet();
    let lunge = world.tuning.zombie.lunge.clone();
    let index = put_exact(&mut world, Kind::Walker, vec2(-18.0, 0.0));
    run(&mut world, 4, inputs(1, Input::NONE));
    zombies::stun(&mut world, index, 30, 0.5);
    run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(world.zombies[index].lunging(&lunge), None);
    assert!(world.zombies[index].lunge_wait > 0, "and it waits for the next");

    let mut world = quiet();
    put_exact(&mut world, Kind::Walker, vec2(-(lunge.reach + 12.0), 0.0));
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(lunges_at(&events, 0), 0, "it lunged from beyond its reach");
}

#[test]
fn a_lunge_is_heard_only_by_the_one_it_comes_for() {
    let event = Event::Lunge { on: 1, zombie: 7 };
    assert_eq!(World::sound_seat(&event, 1), Some("lunge"));
    assert_eq!(World::sound_seat(&event, 0), None);
}

#[test]
fn a_walker_does_not_lunge_through_a_wall_or_a_fence() {
    let mut world = quiet();
    let (w, _) = world.map.cell_size();
    let w = w as i32;
    // A solid cell with open ground either side of it, near the middle.
    let (cols, rows) = (world.map.width(), world.map.height());
    let solid = (0..rows)
        .flat_map(|row| (2..cols - 2).map(move |col| Cell::new(col, row)))
        .find(|cell| {
            let side = |dx: i32| Cell::new(cell.col.wrapping_add_signed(dx), cell.row);
            world.map.is_solid(*cell)
                && !world.map.is_solid(side(-1))
                && !world.map.is_solid(side(1))
                && !world.map.is_solid(side(2))
                && !world.map.is_solid(side(-2))
        })
        .expect("a wall with ground either side");
    let right = world.map.cell_rect(Cell::new(solid.col + 1, solid.row)).center();
    let wizard = &mut world.seats[0].wizard;
    wizard.body.x = right.x as i32 - wizard.body.w / 2 + 2;
    wizard.body.y = right.y as i32 - wizard.body.h / 2;
    let offset = vec2(-(w as f32) - 6.0, 0.0);
    put_exact(&mut world, Kind::Walker, offset);
    assert!(offset.length() < world.tuning.zombie.lunge.reach);
    let events = run(&mut world, 1, inputs(1, Input::NONE));
    assert_eq!(lunges_at(&events, 0), 0, "it lunged through {solid:?}");
}
