//! The game under rollback (A128 of the engine), with no window and no
//! network: four clients over the engine's packet link in memory, which is
//! late and loses packets by a seed. Each moves its mouse every frame, so
//! every guess of the others' input is wrong and every frame is stepped again
//! as deep as the link is late, with a wave of a hundred zombies on the map.
//! All must settle on the world `sim` gives for the inputs they held.
//!
//! `cargo test --release --test rollback -- --nocapture` prints what it cost.

// The one place a clock is read: what the steps cost is the question here.
#![allow(clippy::disallowed_types)]

use wizards::controls;
use std::time::{Duration, Instant};

use engine::prelude::*;
use net::{DirectRelay, PacketHub, Rollback, RollbackLink};
use wizards::{SEATS, Slot, Spell, Tuning, World, picks};

/// The window the shipped player plays a rollback match with.
const WINDOW: u32 = 12;

/// What player `seat` holds at frame `frame`: it walks a small square, casts
/// fire most of the time, frost and a nova now and then, and its mouse goes
/// round a circle, a new pixel every frame. The fourth plays with a pad: its
/// right stick leans round the circle instead, and now and then rests.
fn held(seat: u32, frame: u64) -> Input {
    let leg = (frame / 40 + u64::from(seat) * 2) % 4;
    let turn = frame as f32 * 0.11 + seat as f32 * 1.6;
    let around = Vec2::from_angle(turn) * 60.0;
    let pad = seat == 3;
    let lean = Vec2::from_angle(turn) * 127.0;
    let resting = frame % 120 >= 100;
    Input {
        right: leg == 0,
        down: leg == 1,
        left: leg == 2,
        up: leg == 3,
        actions: controls::on(controls::SLOT_1, frame % 50 < 40) | controls::on(controls::SLOT_2, frame % 90 == 30),
        a: frame % 200 == 100,
        pointer: (!pad).then(|| (160 + around.x as i32, 90 + around.y as i32)),
        aim: if pad && !resting { (lean.x as i8, lean.y as i8) } else { (0, 0) },
        ..Input::NONE
    }
}

/// A big wave at once: a hundred zombies, one every other step.
fn crowded() -> Tuning {
    let mut tuning = Tuning {
        start: "wave".into(),
        ..Tuning::default().chapter_one()
    };
    tuning.waves.base = 100;
    tuning.waves.per_wizard = 0.0;
    tuning.waves.every = 2;
    tuning
}

struct Client {
    seat: u32,
    held: fn(u32, u64) -> Input,
    link: RollbackLink<World, DirectRelay<net::MemoryPackets>>,
    settled: Vec<Vec<Input>>,
    /// What its player earned, and the frame it first held on.
    earned: Vec<(u64, &'static str)>,
    again: u64,
    deepest: u64,
    longest: Duration,
    total: Duration,
    ticks: u64,
}

impl Client {
    fn new(hub: &PacketHub, seat: u32, tuning: &Tuning, held: fn(u32, u64) -> Input) -> Client {
        let relay = DirectRelay::new(SEATS as u32, seat, 7, hub.packets(seat));
        Client {
            seat,
            held,
            link: RollbackLink::new(
                Rollback::new(SEATS as u32, seat, 0, WINDOW),
                relay,
                World::new(1, tuning.clone()),
            ),
            settled: Vec::new(),
            earned: Vec::new(),
            again: 0,
            deepest: 0,
            longest: Duration::ZERO,
            total: Duration::ZERO,
            ticks: 0,
        }
    }

    fn done(&self, end: u64) -> bool {
        self.link.frame() >= end && self.settled.len() as u64 >= end
    }

    /// One display frame, as the player's window does it.
    fn tick(&mut self, end: u64) {
        let began = Instant::now();
        let mut events = Vec::new();
        let again = self.link.poll(&mut events, &mut self.settled).unwrap();
        self.again += again;
        self.deepest = self.deepest.max(again);
        if self.link.frame() < end {
            let local = (self.held)(self.seat, self.link.frame());
            self.link.step(local, &mut events, &mut self.settled);
        }
        let took = began.elapsed();
        let earned = self.link.take_earned();
        self.earned.extend(earned.iter().map(|one| (one.frame, one.name)));
        self.longest = self.longest.max(took);
        self.total += took;
        self.ticks += 1;
    }
}

/// The world `sim` gives for a match's settled inputs.
fn sim(settled: &[Vec<Input>], tuning: &Tuning) -> World {
    let mut script = Script::new();
    for inputs in settled {
        script.add(inputs, 1);
    }
    let run = Run::<World>::new(1, tuning.clone(), script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.state().clone()
}

#[test]
fn four_wizards_against_a_crowd_end_on_the_world_sim_gives() {
    let tuning = crowded();
    let end = 600;
    let hub = PacketHub::new(SEATS as u32, 11, (2, 6), 100);
    let mut clients = [0, 1, 2, 3].map(|seat| Client::new(&hub, seat, &tuning, held));
    for _ in 0..end * 4 {
        if clients.iter().all(|client| client.done(end)) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            client.tick(end);
        }
    }
    assert!(
        clients.iter().all(|client| client.done(end)),
        "the match did not end"
    );
    let first = &clients[0].settled;
    assert!(clients.iter().all(|client| client.settled == *first));
    let state = sim(first, &tuning);
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world sim gives",
            client.seat + 1
        );
        assert!(client.again > 600, "{} stepped again", client.again);
        assert!(client.deepest <= u64::from(WINDOW));
        println!(
            "player {}: {:.1} frames again a frame, deepest {}, mean {:.2} ms, longest {:.2} ms",
            client.seat + 1,
            client.again as f64 / client.ticks as f64,
            client.deepest,
            client.total.as_secs_f64() * 1000.0 / client.ticks as f64,
            client.longest.as_secs_f64() * 1000.0,
        );
    }
    // All four played, and the crowd was there.
    assert_eq!(state.in_play().count(), 4);
    assert!(state.waves.downed > 0, "{:?}", state.waves);
    assert!(state.zombies.len() + state.waves.downed as usize >= 50);
}

/// What player `seat` holds at frame `frame` in a breather of picks: its
/// mouse wanders about the middle of one panel, a different panel for each
/// seat, and clicks it now and then; a new spell chosen goes in by the right
/// button. Later it walks and casts as in the crowd.
fn picking(seat: u32, frame: u64) -> Input {
    let panel = picks::PANELS[seat as usize % picks::CHOICES].center();
    let turn = frame as f32 * 0.23 + seat as f32 * 1.1;
    let wander = Vec2::from_angle(turn) * 9.0;
    let beat = (frame + u64::from(seat) * 7) % 45;
    Input {
        right: frame > 300 && (frame / 30).is_multiple_of(2),
        left: frame > 300 && (frame / 30) % 2 == 1,
        actions: controls::on(controls::SLOT_1, beat == 20 || beat == 21) | controls::on(controls::SLOT_2, beat == 35),
        pointer: Some(((panel.x + wander.x) as i32, (panel.y + wander.y) as i32)),
        ..Input::NONE
    }
}

#[test]
fn four_wizards_picking_at_once_end_on_the_world_sim_gives() {
    let mut tuning = Tuning {
        start: "picks".into(),
        ..Tuning::default().chapter_one()
    };
    tuning.picks.spell_weight = 6;
    let end = 480;
    let hub = PacketHub::new(SEATS as u32, 12, (2, 6), 100);
    let mut clients = [0, 1, 2, 3].map(|seat| Client::new(&hub, seat, &tuning, picking));
    for _ in 0..end * 4 {
        if clients.iter().all(|client| client.done(end)) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            client.tick(end);
        }
    }
    assert!(clients.iter().all(|client| client.done(end)));
    let first = &clients[0].settled;
    assert!(clients.iter().all(|client| client.settled == *first));
    let state = sim(first, &tuning);
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world sim gives",
            client.seat + 1
        );
        assert!(client.again > 200, "{} stepped again", client.again);
    }
    // Every seat caught up, seat 1 two picks, and one at least took a spell.
    for seat in &state.seats {
        assert_eq!(seat.picked, state.waves.level, "{:?}", state.waves);
    }
    assert!(
        state
            .seats
            .iter()
            .any(|seat| seat.slots.map(|slot| slot.spell) != Slot::START.map(|slot| slot.spell)),
        "no new spell was put in a slot"
    );
}

#[test]
fn every_spell_at_its_most_ranks_ends_on_the_world_sim_gives() {
    // Four wizards holding all ten spells among them at full ranks, Burst,
    // Rime and Pull among them, in the storm's crowd: bolts that burst, ice
    // and fire and holy ground on the ground, novas that pull then throw,
    // clouds, blinks and wards, every one stepped again as the link is late.
    let tuning = Tuning {
        start: "every_spell".into(),
        ..Tuning::default().chapter_one()
    };
    let end = 600;
    let hub = PacketHub::new(SEATS as u32, 14, (2, 6), 100);
    let mut clients = [0, 1, 2, 3].map(|seat| Client::new(&hub, seat, &tuning, held));
    for _ in 0..end * 4 {
        if clients.iter().all(|client| client.done(end)) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            client.tick(end);
        }
    }
    assert!(clients.iter().all(|client| client.done(end)));
    let first = &clients[0].settled;
    assert!(clients.iter().all(|client| client.settled == *first));
    let state = sim(first, &tuning);
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world sim gives",
            client.seat + 1
        );
        assert!(client.again > 600, "{} stepped again", client.again);
    }
    assert_eq!(state.in_play().count(), 4);
    assert!(state.waves.downed > 0, "{:?}", state.waves);
}

#[test]
fn four_wizards_against_the_lich_end_on_the_world_sim_gives() {
    // The lich's wave from its first step: its hexes in the air, the dead it
    // raises from graves, and four wizards walking and casting through it.
    let tuning = Tuning {
        start: "lich".into(),
        ..Tuning::default().chapter_one()
    };
    let end = 900;
    let hub = PacketHub::new(SEATS as u32, 13, (2, 6), 100);
    let mut clients = [0, 1, 2, 3].map(|seat| Client::new(&hub, seat, &tuning, held));
    for _ in 0..end * 4 {
        if clients.iter().all(|client| client.done(end)) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            client.tick(end);
        }
    }
    assert!(clients.iter().all(|client| client.done(end)));
    let first = &clients[0].settled;
    assert!(clients.iter().all(|client| client.settled == *first));
    let state = sim(first, &tuning);
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world sim gives",
            client.seat + 1
        );
        assert!(client.again > 600, "{} stepped again", client.again);
    }
    // All four played, and the lich cast at them, or went down.
    assert_eq!(state.in_play().count(), 4);
    let cast = wizards::lich::lich(&state).map_or(0, |lich| lich.casts);
    println!(
        "lich casts {cast}, graves {}, waves {:?}",
        state.graves.len(),
        state.waves
    );
    assert!(cast > 0 || state.waves.won > 0, "{:?}", state.waves);
}

/// Four clients playing `start` for `end` frames over a late, lossy link,
/// each ending on the world `sim` gives; that world.
fn four_on(start: &str, end: u64) -> World {
    let tuning = Tuning {
        start: start.into(),
        ..Tuning::default().chapter_one()
    };
    let hub = PacketHub::new(SEATS as u32, 17, (2, 6), 100);
    let mut clients = [0, 1, 2, 3].map(|seat| Client::new(&hub, seat, &tuning, held));
    for _ in 0..end * 4 {
        if clients.iter().all(|client| client.done(end)) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            client.tick(end);
        }
    }
    assert!(clients.iter().all(|client| client.done(end)));
    let first = &clients[0].settled;
    assert!(clients.iter().all(|client| client.settled == *first));
    let state = sim(first, &tuning);
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world sim gives",
            client.seat + 1
        );
    }
    state
}

#[test]
fn four_wizards_against_the_butcher_end_on_the_world_sim_gives() {
    // Its charges and slams, its wave's surges, and four casting at it.
    let state = four_on("butcher", 900);
    assert!(state.waves.surge_in > 0 || state.waves.butcher_down);
    assert!(state.waves.downed > 0, "{:?}", state.waves);
}

#[test]
fn four_wizards_against_the_witch_doctor_end_on_the_world_sim_gives() {
    // Totems, dolls and pins, wading in water, under rollback.
    let state = four_on("witch", 900);
    assert!(state.waves.downed > 0 || state.waves.witch_down, "{:?}", state.waves);
}

#[test]
fn four_wizards_against_the_barrow_king_end_on_the_world_sim_gives() {
    // Its sweeps and stamps, its stones, its wraiths and the dark at bay.
    let state = four_on("king_risen", 900);
    assert!(!state.stones.is_empty());
}

#[test]
fn four_wizards_against_the_three_new_undead_end_on_the_world_sim_gives() {
    // Gas, arrows and wraiths drifting through walls under rollback.
    let state = four_on("new_undead", 900);
    assert!(state.waves.downed > 0, "{:?}", state.waves);
}

#[test]
fn four_wizards_throwing_with_the_wind_end_on_the_world_sim_gives() {
    // Throws, slams into walls and each other, and a tornado under rollback.
    let state = four_on("winds", 900);
    assert!(state.waves.downed > 0, "{:?}", state.waves);
}

/// What player `seat` holds at frame `frame` in a match that players come
/// into and leave: seat 2 leaves in the breather and comes back in wave 2,
/// and seat 3 comes in late, during wave 2; otherwise as in the crowd.
fn coming_and_going(seat: u32, frame: u64) -> Input {
    let away = match seat {
        2 => (300..700).contains(&frame),
        3 => frame < 800,
        _ => false,
    };
    if away { Input::AWAY } else { held(seat, frame) }
}

#[test]
fn players_who_come_late_and_leave_and_come_back_end_on_the_world_sim_gives() {
    // The breather after wave 1: seat 2 leaves in it and comes back to its
    // seat in wave 2, straight onto the map; seat 3, new, comes into wave 2
    // and watches it.
    let tuning = Tuning {
        start: "breather".into(),
        ..Tuning::default().chapter_one()
    };
    let end = 1200;
    let hub = PacketHub::new(SEATS as u32, 14, (2, 6), 100);
    let mut clients = [0, 1, 2, 3].map(|seat| Client::new(&hub, seat, &tuning, coming_and_going));
    for _ in 0..end * 4 {
        if clients.iter().all(|client| client.done(end)) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            client.tick(end);
        }
    }
    assert!(clients.iter().all(|client| client.done(end)));
    let first = &clients[0].settled;
    assert!(clients.iter().all(|client| client.settled == *first));
    let state = sim(first, &tuning);
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world sim gives",
            client.seat + 1
        );
    }
    println!(
        "wave {} {:?}, seats here {:?}",
        state.waves.wave,
        state.waves.phase,
        state
            .seats
            .iter()
            .map(|seat| (seat.here, seat.watching, seat.picked))
            .collect::<Vec<_>>()
    );
    assert_eq!(state.waves.phase, wizards::Phase::Wave);
    assert!(
        state.seats[2].here && !state.seats[2].watching,
        "seat 2 back"
    );
    assert!(
        state.seats[3].here && state.seats[3].watching,
        "seat 3 watching"
    );
}

/// What player `seat` holds at frame `frame` by the way on: seats 0 and 1,
/// two cells short of it, walk right into it, casting and their mouse going
/// round as in the crowd; seats 2 and 3 come in at the farm's starts and
/// play as in the crowd, never near the way.
fn into_the_way(seat: u32, frame: u64) -> Input {
    let input = held(seat, frame);
    if seat < 2 {
        Input {
            right: true,
            left: false,
            up: false,
            down: false,
            ..input
        }
    } else {
        input
    }
}

#[test]
fn four_wizards_going_on_through_the_way_end_on_the_world_sim_gives() {
    // The farm's way open, two wizards walking into it and two more coming
    // in away from it and never walking to it: the team goes on to the town
    // when the wait for stragglers runs out (about frame 311), its map loaded
    // and all four brought to its starts, while every frame is stepped again
    // across the move.
    let tuning = Tuning {
        start: "at_way".into(),
        ..Tuning::default().chapter_one()
    };
    let end = 600;
    let hub = PacketHub::new(SEATS as u32, 15, (2, 6), 100);
    let mut clients = [0, 1, 2, 3].map(|seat| Client::new(&hub, seat, &tuning, into_the_way));
    for _ in 0..end * 4 {
        if clients.iter().all(|client| client.done(end)) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            client.tick(end);
        }
    }
    assert!(clients.iter().all(|client| client.done(end)));
    let first = &clients[0].settled;
    assert!(clients.iter().all(|client| client.settled == *first));
    let state = sim(first, &tuning);
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world sim gives",
            client.seat + 1
        );
        assert!(client.again > 600, "{} stepped again", client.again);
    }
    println!(
        "chapter {}, wave {} {:?}",
        state.chapter, state.waves.wave, state.waves.phase
    );
    assert_eq!(state.chapter, 1, "the team went on to the town");
    assert_eq!(state.in_play().count(), 4);
}

#[test]
fn a_dawn_that_goes_on_into_the_fen_ends_on_the_world_sim_gives() {
    // The lich falls half a second in, the dawn comes, and the team goes on
    // into the fen, its map loaded and the run kept, with four wizards
    // walking and casting through all of it.
    let mut tuning = Tuning {
        start: "dawn".into(),
        ..Tuning::default().chapter_one()
    };
    tuning.zombie.cast.dawn = 180;
    let end = 720;
    let hub = PacketHub::new(SEATS as u32, 16, (2, 6), 100);
    let mut clients = [0, 1, 2, 3].map(|seat| Client::new(&hub, seat, &tuning, held));
    for _ in 0..end * 4 {
        if clients.iter().all(|client| client.done(end)) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            client.tick(end);
        }
    }
    assert!(clients.iter().all(|client| client.done(end)));
    let first = &clients[0].settled;
    assert!(clients.iter().all(|client| client.settled == *first));
    let state = sim(first, &tuning);
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world sim gives",
            client.seat + 1
        );
        assert!(client.again > 600, "{} stepped again", client.again);
    }
    println!(
        "chapter {}, wave {} {:?}, runs won {}",
        state.chapter, state.waves.wave, state.waves.phase, state.waves.won
    );
    assert_eq!(state.chapter, wizards::chapters::FEN, "the team went on to the fen");
    assert!(state.kept.is_some(), "the run is kept");
    assert!(state.waves.won > 0, "{:?}", state.waves);
    let fen = wizards::codex::lich_wave(&tuning) + 1;
    assert_eq!(state.waves.wave, fen, "the fen's first wave");
    assert_eq!(state.waves.phase, wizards::Phase::Wave);
    // The lich fell well inside the frames stepped again, not on the first.
    let mut world = World::new(1, tuning.clone());
    let mut fell = None;
    for frame in 0..120 {
        let mut events = Vec::new();
        let inputs: Vec<Input> = (0..SEATS as u32).map(|seat| held(seat, frame)).collect();
        world.step_players(&inputs, &mut events);
        if events.contains(&wizards::Event::LichDown) {
            fell = Some(frame);
            break;
        }
    }
    let fell = fell.expect("the lich fell");
    assert!(fell >= 20, "the lich fell at frame {fell}");
    assert!(wizards::lich::lich(&state).is_none());
    assert_eq!(state.in_play().count(), 4);
}

/// The frame seat 1 leaves on in `leaving_down`, found by the test before
/// the match: one where it lies down in a wave.
static LEAVE_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);

/// Steps seat 1 is away for in `leaving_down`.
const AWAY_FOR: u64 = 60;

/// What player `seat` holds at frame `frame` in a crowd where seat 1 stands
/// still and is bitten down, leaves while down and comes back down: seat 0
/// plays as in the crowd, seats 2 and 3 never come.
fn leaving_down(seat: u32, frame: u64) -> Input {
    let leave = LEAVE_AT.load(std::sync::atomic::Ordering::Relaxed);
    match seat {
        0 => held(seat, frame),
        1 if (leave..leave.saturating_add(AWAY_FOR)).contains(&frame) => Input::AWAY,
        1 => controls::IDLE,
        _ => Input::AWAY,
    }
}

#[test]
fn one_who_leaves_down_and_comes_back_down_ends_on_the_world_sim_gives() {
    let mut tuning = crowded();
    tuning.waves.base = 40;
    // Find a frame where seat 1 lies down in the wave, and check that leaving
    // there is leaving down, and that it comes back down.
    let steps_to = |world: &mut World, from: u64, to: u64| {
        let mut events = Vec::new();
        for frame in from..to {
            let inputs: Vec<Input> = (0..SEATS as u32).map(|s| leaving_down(s, frame)).collect();
            world.step_players(&inputs, &mut events);
        }
    };
    let mut found = None;
    let mut world = World::new(1, tuning.clone());
    for frame in 0..1200 {
        steps_to(&mut world, frame, frame + 1);
        if world.waves.phase == wizards::Phase::Wave && world.seats[1].wizard.down {
            found = Some(frame + 3);
            break;
        }
    }
    let leave = found.expect("seat 1 goes down in the wave");
    LEAVE_AT.store(leave, std::sync::atomic::Ordering::Relaxed);
    let mut check = World::new(1, tuning.clone());
    steps_to(&mut check, 0, leave + 1);
    assert!(check.seats[1].left_down, "seat 1 left lying down");
    steps_to(&mut check, leave + 1, leave + AWAY_FOR + 1);
    assert_eq!(check.waves.phase, wizards::Phase::Wave);
    assert!(
        check.seats[1].in_play() && check.seats[1].wizard.down,
        "seat 1 back, still down"
    );

    let end = leave + AWAY_FOR + 120;
    let hub = PacketHub::new(SEATS as u32, 15, (2, 6), 100);
    let mut clients = [0, 1, 2, 3].map(|seat| Client::new(&hub, seat, &tuning, leaving_down));
    for _ in 0..end * 4 {
        if clients.iter().all(|client| client.done(end)) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            client.tick(end);
        }
    }
    assert!(clients.iter().all(|client| client.done(end)));
    let first = &clients[0].settled;
    assert!(clients.iter().all(|client| client.settled == *first));
    let state = sim(first, &tuning);
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world sim gives",
            client.seat + 1
        );
    }
    println!(
        "left down at frame {leave}, wave {} {:?}",
        state.waves.wave, state.waves.phase
    );
}

/// What player `seat` holds at frame `frame` while it reads the codex on and
/// off: all that `held` does, the walk's arrows turning the pages and the
/// mouse's clicks landing on tabs and rows while it is open, with a press of
/// start now and then, at a frame of its own.
fn reading(seat: u32, frame: u64) -> Input {
    Input {
        start: (frame + u64::from(seat) * 23) % 70 < 3,
        ..held(seat, frame)
    }
}

#[test]
fn four_wizards_reading_the_codex_end_on_the_world_sim_gives() {
    // Each seat's codex is in the world, opened and shut by its own input,
    // which the others guess wrong: a seat that reads stands and casts
    // nothing, so a wrong guess of one press changes where its wizard is and
    // what is in the air. The crowd bites, which shuts a codex too.
    let tuning = crowded();
    let end = 600;
    let hub = PacketHub::new(SEATS as u32, 15, (2, 6), 100);
    let mut clients = [0, 1, 2, 3].map(|seat| Client::new(&hub, seat, &tuning, reading));
    let mut opened = [false; SEATS];
    for _ in 0..end * 4 {
        if clients.iter().all(|client| client.done(end)) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            client.tick(end);
            for (seat, was) in opened.iter_mut().enumerate() {
                *was |= client.link.state().seats[seat].codex.open;
            }
        }
    }
    assert!(
        clients.iter().all(|client| client.done(end)),
        "the match did not end"
    );
    let first = &clients[0].settled;
    assert!(clients.iter().all(|client| client.settled == *first));
    let state = sim(first, &tuning);
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world sim gives",
            client.seat + 1
        );
        assert!(client.again > 600, "{} stepped again", client.again);
    }
    // Every seat read, turned a page or chose a row, and the match went on.
    assert_eq!(opened, [true; SEATS]);
    assert!(
        state
            .seats
            .iter()
            .any(|seat| seat.codex.page != wizards::Page::Spells || seat.codex.row != 0),
        "no seat turned a page"
    );
    assert_eq!(state.in_play().count(), 4);
    assert!(state.waves.downed > 0, "{:?}", state.waves);
}

/// What player `seat` holds at frame `frame` at a new run's card: each seat
/// moves its mouse over the card and clicks a panel at a frame of its own,
/// seat 0 first for Chapter I and then again for Chapter II, the others for
/// Chapter II, so the card goes on seat 3's click, a frame before which
/// nobody can tell; after it, every seat plays as in the crowd.
fn voting(seat: u32, frame: u64) -> Input {
    let clicks: &[(u64, usize)] = match seat {
        0 => &[(60, 0), (130, 1)],
        1 => &[(90, 1)],
        2 => &[(110, 1)],
        _ => &[(150, 1)],
    };
    if frame > 160 {
        return held(seat, frame);
    }
    let click = clicks.iter().find(|(at, _)| frame == *at || frame == *at + 1);
    let panel = click.map_or(0, |(_, panel)| *panel);
    let at = wizards::chapters::CARD[panel].center();
    let wobble = (frame % 7) as i32;
    Input {
        pointer: Some((at.x as i32 + wobble, at.y as i32)),
        actions: controls::on(controls::SLOT_1, click.is_some_and(|(at, _)| frame == *at)),
        ..Input::NONE
    }
}

#[test]
fn four_voting_on_a_new_run_s_card_into_chapter_two_end_on_the_world_sim_gives() {
    // The card as a new run opens, four voting a frame apart under the late
    // link, the square loaded on the last vote and every frame after it
    // stepped again across the move.
    let tuning = Tuning::default();
    assert!(tuning.chapters.choose > 0);
    let end = 420;
    let hub = PacketHub::new(SEATS as u32, 21, (2, 6), 100);
    let mut clients = [0, 1, 2, 3].map(|seat| Client::new(&hub, seat, &tuning, voting));
    for _ in 0..end * 4 {
        if clients.iter().all(|client| client.done(end)) {
            break;
        }
        hub.tick();
        for client in &mut clients {
            client.tick(end);
        }
    }
    assert!(clients.iter().all(|client| client.done(end)));
    let first = &clients[0].settled;
    assert!(clients.iter().all(|client| client.settled == *first));
    let state = sim(first, &tuning);
    for client in &clients {
        assert_eq!(client.link.rollback().desync(), None);
        assert!(
            *client.link.state() == state,
            "player {} did not end on the world sim gives",
            client.seat + 1
        );
    }
    assert_eq!(state.chapter, wizards::chapters::SQUARE, "the team voted for Chapter II");
    assert!(state.waves.chosen);
    assert_eq!(state.in_play().count(), 4);
}

#[test]
fn four_wizards_against_chapter_two_s_stand_in_bosses_end_on_the_world_sim_gives() {
    // The palace's last wave, the butcher on the runner in the great hall,
    // and the dungeon's, the lich in the warden's hall.
    let state = four_on("palace_boss", 600);
    assert_eq!(state.chapter, wizards::chapters::PALACE);
    assert!(state.waves.downed > 0, "{:?}", state.waves);
    let state = four_on("warden", 600);
    assert_eq!(state.chapter, wizards::chapters::DUNGEON);
}

/// What seat `seat` should earn in a match of `settled` inputs, by `sim`
/// alone: what is false on a frame it plays and then true.
fn earned_by(settled: &[Vec<Input>], tuning: &Tuning, seat: u32) -> Vec<(u64, &'static str)> {
    let mut world = World::new(1, tuning.clone());
    let mut open: Vec<_> = World::ACHIEVEMENTS.iter().map(|one| (one.name, false)).collect();
    let mut earned = Vec::new();
    let mut look = |world: &World, frame: u64| {
        let held: Vec<_> = Earned::of(world, seat).held().collect();
        open.retain_mut(|(name, was_false)| {
            let holds = held.contains(name);
            if holds && *was_false {
                earned.push((frame, *name));
            }
            let keep = !(holds && *was_false);
            *was_false |= !holds;
            keep
        });
    };
    let mut plays = false;
    for (frame, inputs) in settled.iter().enumerate() {
        let here = !inputs[seat as usize].away;
        if here && !plays {
            look(&world, frame as u64);
        }
        plays |= here;
        world.step_players(inputs, &mut Vec::new());
        if here {
            look(&world, frame as u64 + 1);
        }
    }
    earned
}

/// What the players of a match hold in which each does something of its
/// own: seat 0 casts its ultimate, a blizzard, and seat 1, beside it, sets
/// what the ice holds on fire with its fire pot, as seat 2, who comes in late,
/// only walks about.
fn each_its_own(seat: u32, frame: u64) -> Input {
    let turn = frame as f32 * 0.11 + seat as f32 * 1.6;
    let around = Vec2::from_angle(turn) * 60.0;
    let mut input = Input {
        pointer: Some((160 + around.x as i32, 90 + around.y as i32)),
        ..Input::NONE
    };
    match seat {
        0 => controls::set(&mut input, controls::ULT, (60..64).contains(&frame)),
        1 => {
            input.a = frame % 50 < 40;
            controls::set(&mut input, controls::SLOT_2, frame % 50 < 40);
        }
        2 if frame < 200 => return Input::AWAY,
        2 => input.right = (frame / 30).is_multiple_of(2),
        _ => return Input::AWAY,
    }
    input
}

#[test]
fn each_player_of_a_match_earns_their_own_on_the_frame_sim_gives() {
    let mut tuning = Tuning {
        start: "blizzard".into(),
        ..Tuning::default().chapter_one()
    };
    // Every seat holds the fire pot, on its second or its third button.
    tuning.picks.kit = vec![Spell::Firebolt, Spell::Pot, Spell::Lance];
    let end = 600;
    for seed in [21, 22] {
        let hub = PacketHub::new(SEATS as u32, seed, (2, 6), 100);
        let mut clients = [0, 1, 2, 3].map(|seat| Client::new(&hub, seat, &tuning, each_its_own));
        for _ in 0..end * 4 {
            if clients.iter().all(|client| client.done(end)) {
                break;
            }
            hub.tick();
            for client in &mut clients {
                client.tick(end);
            }
        }
        assert!(clients.iter().all(|client| client.done(end)));
        let first = &clients[0].settled;
        for client in &clients {
            assert_eq!(client.link.rollback().desync(), None);
            assert_eq!(client.earned, earned_by(first, &tuning, client.seat), "player {}", client.seat + 1);
        }
        let names = |seat: usize| clients[seat].earned.iter().map(|one| one.1).collect::<Vec<_>>();
        println!("{:?}", clients.each_ref().map(|client| client.earned.clone()));
        assert!(names(0).contains(&"first_ultimate"), "{:?}", names(0));
        assert!(!names(1).contains(&"first_ultimate"), "{:?}", names(1));
        assert!(names(0).contains(&"fire_and_ice") && names(1).contains(&"fire_and_ice"));
        assert!(!names(2).contains(&"fire_and_ice"), "{:?}", names(2));
        assert!(names(3).is_empty(), "{:?}", names(3));
    }
}
