//! Bots that play the farm from wave 1 until it falls, for balance: how many
//! waves one, two and four wizards hold, with the picks and without.
//!
//! A bot aims at the nearest zombie and casts what is ready, steps away from
//! the zombies near it and back toward its team, stands a downed friend up when
//! no zombie is close, and takes a panel of its card at random, a new spell
//! going in the slot with the fewest ranks. It plays worse than a person in
//! some ways (it walks into fences) and better in others (it never misses a
//! cast), so its numbers are for comparing tunings, not for what a player
//! will reach.
//!
//! `cargo test --release --test balance -- --ignored --nocapture` prints a
//! table; the one test that runs by default plays a short game and checks
//! that a bot holds the first wave.

use engine::prelude::*;
use wizards::picks::{PANELS, SLOT_BOXES};
use wizards::view::camera_of;
use wizards::{Event, Phase, SEATS, Tuning, World};

/// Steps a run may last before it is called: an hour of play.
const MOST_STEPS: u32 = 60 * 60 * 60;

/// A bot's memory between steps.
#[derive(Clone, Default)]
struct Bot {
    /// Where its wizard stood some steps ago, and when, to see it stuck.
    last_at: Vec2,
    last_tick: u32,
    /// Steps left of walking sideways to get round what stopped it.
    sidestep: u32,
    side: f32,
    /// A number of its own, for its choices.
    luck: u32,
}

impl Bot {
    fn roll(&mut self, below: u32) -> u32 {
        // A small generator of its own: the bots' choices are no part of the
        // world, and the world's `Rng` must not be drawn from by a player.
        self.luck = self.luck.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.luck >> 16) % below.max(1)
    }
}

/// What the bot of `seat` holds this step.
fn think(world: &World, seat: usize, bot: &mut Bot, picking: bool) -> Input {
    let here = &world.seats[seat];
    if !here.in_play() {
        return Input::NONE;
    }
    let prev = world.prev[seat];
    let mut input = Input::NONE;

    // A card: point at a panel and press, one press every other step.
    if let Some(card) = here.card.as_ref().filter(|_| picking) {
        let pressing = !(prev.mouse_left || prev.a);
        if card.chosen_spell().is_some() {
            let slot = (0..here.slots.len())
                .min_by_key(|&slot| {
                    let ranks: u32 = here.slots[slot].ranks.iter().map(|&r| u32::from(r)).sum();
                    (ranks, slot)
                })
                .unwrap_or(0);
            let at = SLOT_BOXES[slot].center();
            input.pointer = Some((at.x as i32, at.y as i32));
            input.mouse_left = pressing;
        } else {
            let panel = bot.roll(card.choices.len() as u32) as usize;
            let at = PANELS[panel].center();
            input.pointer = Some((at.x as i32, at.y as i32));
            input.mouse_left = pressing;
        }
        return input;
    }

    let wizard = &here.wizard;
    if wizard.down {
        return input;
    }
    let me = wizard.center();

    // The zombie nearest, and the push of every zombie close.
    let mut nearest: Option<(f32, Vec2)> = None;
    let mut away = Vec2::ZERO;
    for zombie in &world.zombies {
        let at = vec2(zombie.body.x as f32 + 3.0, zombie.body.y as f32 + 2.0);
        let off = me - at;
        let far = off.length();
        if nearest.is_none_or(|(best, _)| far < best) {
            nearest = Some((far, at));
        }
        if far < 60.0 && far > 0.01 {
            away += off / far * (60.0 - far) / 60.0;
        }
    }

    // A friend who is down, and the middle of the team.
    let mut friends = Vec2::ZERO;
    let mut count = 0.0;
    let mut downed: Option<Vec2> = None;
    for (other, seat_of) in world.in_play() {
        if other == seat {
            continue;
        }
        let at = seat_of.wizard.center();
        if seat_of.wizard.down {
            downed = Some(at);
        } else {
            friends += at;
            count += 1.0;
        }
    }

    let danger = nearest.map(|(far, _)| far).unwrap_or(f32::MAX);
    let mut want = Vec2::ZERO;
    if let Some(friend) = downed.filter(|_| danger > 28.0) {
        want = friend - me;
    } else if away.length() > 0.05 {
        want = away;
    } else if count > 0.0 {
        let middle = friends / count;
        if me.distance(middle) > 40.0 {
            want = middle - me;
        }
    } else {
        let middle = world.bounds().center();
        if me.distance(middle) > 90.0 {
            want = middle - me;
        }
    }

    // Stuck on a fence: walk sideways a while.
    if world.tick >= bot.last_tick + 20 {
        if want.length() > 0.05 && me.distance(bot.last_at) < 3.0 && bot.sidestep == 0 {
            bot.sidestep = 40;
            bot.side = if bot.roll(2) == 0 { 1.0 } else { -1.0 };
        }
        bot.last_at = me;
        bot.last_tick = world.tick;
    }
    if bot.sidestep > 0 {
        bot.sidestep -= 1;
        want = vec2(-want.y, want.x) * bot.side + want * 0.3;
    }
    if want.length() > 0.05 {
        let dir = want.normalized();
        input.left = dir.x < -0.38;
        input.right = dir.x > 0.38;
        input.up = dir.y < -0.38;
        input.down = dir.y > 0.38;
    }

    // Aim at the nearest and cast what is ready.
    if let Some((far, at)) = nearest {
        let camera = camera_of(world, seat);
        let on = at - camera;
        input.pointer = Some((on.x.round() as i32, on.y.round() as i32));
        input.mouse_left = far < 150.0;
        input.mouse_right = far < 120.0;
        input.a = far < 40.0;
    }
    input
}

/// One run's numbers.
struct Run {
    held: u32,
    steps: u32,
    downed: u32,
    revives: u32,
    picks: u32,
    spells: Vec<String>,
}

/// Plays the farm with `seats` bots from wave 1 to the first fall.
fn play(seed: u64, seats: usize, tuning: Tuning, picking: bool) -> Run {
    let mut world = World::new(seed, tuning);
    let mut bots: Vec<Bot> = (0..SEATS)
        .map(|seat| Bot {
            luck: (seed as u32).wrapping_mul(977) ^ (seat as u32 * 7919 + 1),
            ..Bot::default()
        })
        .collect();
    let mut events = Vec::new();
    let mut picks = 0;
    let mut steps = 0;
    while steps < MOST_STEPS {
        let inputs: Vec<Input> = (0..SEATS)
            .map(|seat| {
                if seat < seats {
                    think(&world, seat, &mut bots[seat], picking)
                } else {
                    Input::AWAY
                }
            })
            .collect();
        world.step_players(&inputs, &mut events);
        picks += events
            .iter()
            .filter(|e| matches!(e, Event::Picked { .. }))
            .count() as u32;
        events.clear();
        steps += 1;
        if world.waves.phase == Phase::Fallen {
            break;
        }
    }
    let spells = (0..seats)
        .map(|seat| {
            let slots = &world.seats[seat].slots;
            slots
                .iter()
                .map(|slot| slot.spell.name())
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect();
    Run {
        held: world.waves.held,
        steps,
        downed: world.waves.wizards_downed,
        revives: world.waves.revives,
        picks,
        spells,
    }
}

#[test]
#[ignore]
fn where_a_wave_sticks() {
    let number = |name: &str, or: u32| {
        std::env::var(name)
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(or)
    };
    let (seed, seats, minutes) = (number("SEED", 3), number("SEATS", 1), number("MINUTES", 60));
    let mut world = World::new(u64::from(seed), Tuning::default());
    let mut bots: Vec<Bot> = (0..SEATS)
        .map(|seat| Bot {
            luck: seed.wrapping_mul(977) ^ (seat as u32 * 7919 + 1),
            ..Bot::default()
        })
        .collect();
    let mut events = Vec::new();
    for _ in 0..60 * 60 * minutes {
        let inputs: Vec<Input> = (0..SEATS)
            .map(|seat| {
                if seat < seats as usize {
                    think(&world, seat, &mut bots[seat], true)
                } else {
                    Input::AWAY
                }
            })
            .collect();
        world.step_players(&inputs, &mut events);
        events.clear();
        if world.waves.phase == Phase::Fallen {
            break;
        }
    }
    let waves = &world.waves;
    println!(
        "minute {:.1} held {} wave {} {:?} to come {}",
        world.tick as f32 / 3600.0,
        waves.held,
        waves.wave,
        waves.phase,
        waves.to_come
    );
    for (seat, here) in world.in_play() {
        println!(
            "seat {seat} at {:?} down {}",
            here.wizard.center(),
            here.wizard.down
        );
    }
    for zombie in &world.zombies {
        println!(
            "{:?} at {:?} health {} vel {:?}",
            zombie.kind,
            zombie.body.center(),
            zombie.health,
            zombie.vel
        );
    }
}

#[test]
fn a_bot_holds_the_first_wave() {
    let run = play(1, 1, Tuning::default(), true);
    assert!(run.held >= 1, "held {}", run.held);
}

fn table(name: &str, tuning: impl Fn() -> Tuning, picking: bool) {
    println!("{name}");
    println!("  wizards  seed  held  minutes  downed  revives  picks");
    for seats in [1, 2, 4] {
        let mut helds = Vec::new();
        for seed in 1..=5 {
            let run = play(seed, seats, tuning(), picking);
            println!(
                "  {seats:7}  {seed:4}  {:4}  {:7.1}  {:6}  {:7}  {:5}  {}",
                run.held,
                run.steps as f32 / 3600.0,
                run.downed,
                run.revives,
                run.picks,
                run.spells.join(" "),
            );
            helds.push(run.held);
        }
        helds.sort();
        println!(
            "  {seats} wizards: middle {} waves held",
            helds[helds.len() / 2]
        );
    }
}

#[test]
#[ignore]
fn waves_held_by_bots() {
    table("as tuned", Tuning::default, true);
    table(
        "no picks: every card left, the breather its own ten seconds",
        || {
            let mut tuning = Tuning::default();
            tuning.picks.hold = 0;
            tuning
        },
        false,
    );
}
