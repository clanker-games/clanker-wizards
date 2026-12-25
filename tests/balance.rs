//! Bots that play the farm from wave 1 until it falls, for balance: how many
//! waves one, two, three and four wizards hold, with the picks and without.
//!
//! A bot aims at the nearest zombie, a spitter first and past a bone
//! knight's shield, and the lich or a boss of Chapter II's before any once
//! it is in reach (`LICH_AIM=0`: never the lich first, the bot of before
//! 2026-12-21), and casts what is ready, steps out of a ring where bile
//! will land and off the line of a hex flying at it, steps away from the
//! zombies near it and back toward its team, stands a downed friend up when
//! no zombie is close, and takes a panel of its card at random, a new spell
//! going in the slot with the fewest ranks. It plays worse than a person in
//! some ways (it walks into fences) and better in others (it never misses a
//! cast), so its numbers are for comparing tunings, not for what a player
//! will reach. `DODGE=0` has the bots stand in a hex's way and never dash
//! out of a walker's lunge, and `PICK=damage`
//! has them choose as a player out to hit harder would, not at random.
//!
//! `cargo test --release --test balance -- --ignored --nocapture` prints a
//! table; the one test that runs by default plays a short game and checks
//! that a bot holds the first wave.

use wizards::controls;
use engine::prelude::*;
use wizards::picks::{PANELS, Upgrade};
use wizards::spells::Shape;
use wizards::view::{CANVAS_H, CANVAS_W, camera_of};
use wizards::{Event, Phase, SEATS, Slot, Spell, Tuning, World};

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

/// The panel a bot takes. `PICK=damage` has it take what a player out to
/// hit harder would, best first: Power, then a spell's own upgrade or Quick
/// hands, then Twin, then the rest of the upgrades or a heart, then the
/// other boons, and a new spell last. `PICK=spells` is the same but takes a
/// new spell first, whenever one is dealt, to see what the later spells are
/// worth against the upgrades. By default it takes one at random.
///
/// `FAVOR=swiftfeet` (a panel's name, lower case, no spaces: power,
/// quickhands, aheartmore, steadyhands and so on) has it take that panel
/// whenever it is dealt and choose as above otherwise, to see what one pick
/// is worth against the others.
fn choose(card: &wizards::picks::Card, bot: &mut Bot) -> usize {
    use wizards::picks::{Boon, Choice};
    if let Ok(favor) = std::env::var("FAVOR") {
        let key = |name: &str| name.replace(' ', "").to_lowercase();
        let favor = key(&favor);
        let known = (Upgrade::ALL.iter().map(|upgrade| upgrade.name()))
            .chain(Boon::ALL.iter().map(|boon| boon.name()))
            .chain(Spell::ALL.iter().map(|spell| spell.name()))
            .any(|name| key(name) == favor);
        assert!(known, "FAVOR={favor} names no panel");
        let named = |choice: &Choice| key(choice.name()) == favor;
        if let Some(panel) = card.choices.iter().position(named) {
            return panel;
        }
    }
    let pick = std::env::var("PICK").unwrap_or_default();
    if pick != "damage" && pick != "spells" {
        return bot.roll(card.choices.len() as u32) as usize;
    }
    let spells_first = pick == "spells";
    let worth = |choice: &Choice| match *choice {
        Choice::Spell { .. } if spells_first => 9,
        Choice::Upgrade { upgrade, .. } => match upgrade {
            Upgrade::Power => 5,
            Upgrade::QuickHands => 4,
            upgrade if upgrade.own() => 4,
            Upgrade::Twin => 3,
            _ => 2,
        },
        Choice::Boon { boon: Boon::Heart } => 2,
        Choice::Boon { .. } => 1,
        Choice::Spell { .. } | Choice::Ultimate { .. } | Choice::Mastery { .. } => 0,
    };
    (0..card.choices.len())
        .max_by_key(|&panel| (worth(&card.choices[panel]), std::cmp::Reverse(panel)))
        .unwrap_or(0)
}

/// A point on the screen as a player's pointer is: a canvas pixel, never
/// off the canvas, as the window keeps the mouse.
fn on_canvas(at: Vec2) -> (i32, i32) {
    (
        (at.x.round() as i32).clamp(0, CANVAS_W as i32 - 1),
        (at.y.round() as i32).clamp(0, CANVAS_H as i32 - 1),
    )
}

/// What the bot of `seat` holds this step.
fn think(world: &World, seat: usize, bot: &mut Bot, picking: bool) -> Input {
    let here = &world.seats[seat];
    if !here.in_play() {
        // There, so the seat comes into play.
        return controls::IDLE;
    }
    let prev = world.prev[seat];
    let mut input = Input::NONE;

    // A card: point at a panel and press, one press every other step.
    if let Some(card) = here.card.as_ref().filter(|_| picking) {
        let pressing = !(prev.held(controls::SLOT_1) || prev.a);
        if let Some(spell) = card.chosen_spell() {
            // As a player would: in place of the spell of its shape, so a
            // fired spell stays on the button that fires; else the slot with
            // the fewest ranks.
            let ranks =
                |slot: usize| -> u32 { here.slots[slot].ranks.iter().map(|&r| u32::from(r)).sum() };
            let slot = (0..here.open())
                .min_by_key(|&slot| {
                    let other = here.slots[slot].spell.shape() != spell.shape();
                    (other, ranks(slot), slot)
                })
                .unwrap_or(0);
            let at = wizards::picks::slot_boxes(here.open())[slot].center();
            input.pointer = Some((at.x as i32, at.y as i32));
            controls::set(&mut input, controls::SLOT_1, pressing);
        } else {
            let panel = choose(card, bot);
            let at = PANELS[panel].center();
            input.pointer = Some((at.x as i32, at.y as i32));
            controls::set(&mut input, controls::SLOT_1, pressing);
        }
        return input;
    }

    let wizard = &here.wizard;
    if wizard.down {
        return input;
    }
    let me = wizard.center();

    // The zombie nearest, the one to aim at, and the push of every zombie
    // close. A bone knight that faces it counts as farther to aim at, as a
    // player soon learns to shoot round its shield.
    let mut nearest: Option<(f32, Vec2)> = None;
    let mut target: Option<(f32, f32, Vec2)> = None;
    let mut away = Vec2::ZERO;
    // High ground (Chapter III): what stands a level up it cannot hurt, and
    // what stands on another level cannot bite it, so it aims past the one
    // and does not shy from the other. The nearest it cannot reach it may
    // go up to.
    let up = wizards::heights::up_of(world, seat);
    let mut out_of_reach: Option<(f32, Vec2)> = None;
    for zombie in &world.zombies {
        let at = vec2(zombie.body.x as f32 + 3.0, zombie.body.y as f32 + 2.0);
        let off = me - at;
        let far = off.length();
        let level = wizards::heights::under(&world.map, zombie.feet());
        if !wizards::heights::reaches(up, level) {
            if out_of_reach.is_none_or(|(best, _)| far < best) {
                out_of_reach = Some((far, zombie.feet()));
            }
            continue;
        }
        let biting = wizards::heights::level_with(&world.map, zombie.feet(), wizard.feet());
        if nearest.is_none_or(|(best, _)| far < best) {
            nearest = Some((far, at));
        }
        let shielded = zombie.kind == wizards::Kind::Knight
            && wizards::zombies::armored(zombie, me, &world.tuning.zombie.armor);
        // A spitter standing off counts as nearer: left alone, it spits all
        // wave.
        let score = if shielded {
            far + 60.0
        } else if matches!(zombie.kind, wizards::Kind::Regent | wizards::Kind::Jailer) {
            // Chapter II's bosses, which end their waves: struck at first
            // in reach, as a team that reads the bar would.
            far - 40.0
        } else if zombie.kind == wizards::Kind::Lich {
            // The lich, whose wave comes in surges till it falls: struck at
            // first in reach too.
            far - lich_first()
        } else if zombie.kind == wizards::Kind::Spitter {
            far - 50.0
        } else {
            far
        };
        if target.is_none_or(|(best, _, _)| score < best) {
            target = Some((score, far, at));
        }
        if far < 60.0 && far > 0.01 && biting {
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

    // Bile coming down where it stands: step out of the ring, as a person
    // who sees it would.
    let splash = world.tuning.zombie.spit.splash;
    let bile = world
        .biles
        .iter()
        .find(|bile| bile.to.distance(me) < splash + 8.0)
        .map(|bile| bile.to);

    // A doll coming down where it stands: step out of where it lands.
    let doll_reach = world.tuning.zombie.witchcraft.doll_reach;
    let doll = (world.dolls.iter())
        .find(|doll| doll.to.distance(me) < doll_reach + 8.0)
        .map(|doll| doll.to);
    // The king risen with stones unbroken: the lowest seat up goes to the
    // nearest, as a team that reads the banner would send one.
    let king_risen = wizards::king::king(world)
        .is_some_and(|king| wizards::king::reign(king) != wizards::king::Reign::Throne);
    let lowest = world.up().next().map(|(up, _)| up) == Some(seat);
    let stone = (world.stones.iter())
        .filter(|stone| !stone.broken)
        .map(|stone| stone.pos)
        .min_by(|a, b| a.distance(me).total_cmp(&b.distance(me)))
        .filter(|_| king_risen && lowest);
    // Gas where it stands, or the butcher's fists raised over it: step away.
    let gas = world.tuning.zombie.gas.reach;
    let gassed = (world.gases.iter())
        .find(|cloud| cloud.pos.distance(me) < gas + 6.0)
        .map(|cloud| cloud.pos);
    let slam = world.tuning.zombie.charge.slam_reach;
    let slamming = wizards::butcher::butcher(world)
        .filter(|butcher| butcher.slam > 0 && butcher.body.center().distance(me) < slam + 8.0)
        .map(|butcher| butcher.body.center());
    // The Mad Regent's sceptre raised over it: step away, as from the fists.
    let swing = world.tuning.zombie.regency.swing_reach;
    let slamming = slamming.or_else(|| {
        wizards::regent::regent(world)
            .filter(|regent| regent.slam > 0 && regent.body.center().distance(me) < swing + 8.0)
            .map(|regent| regent.body.center())
    });
    // A decree's band it stands in: step out of it, up or down, the nearer
    // way, as a player who reads the marks would.
    let band = band_dodge(world, me);

    let danger = nearest.map(|(far, _)| far).unwrap_or(f32::MAX);
    let mut want = Vec2::ZERO;
    let way = wizards::chapters::way_cells(world);
    if world.waves.phase == Phase::Way && !way.is_empty() {
        // The way on is open: everyone to it, round what stands between.
        let open = world.map.open_kinds();
        let field = world.map.distance_field(&way, &open, Neighbors::Eight);
        let goal = match world.map.cell_at(me).and_then(|cell| field.step_from(cell)) {
            Some(next) => world.map.cell_rect(next).center(),
            None => way
                .iter()
                .map(|cell| world.map.cell_rect(*cell).center())
                .min_by(|a, b| a.distance(me).total_cmp(&b.distance(me)))
                .unwrap_or(me),
        };
        want = goal + vec2(0.0, 2.0) - me;
    } else if let Some(side) = hex_dodge(world, me).filter(|_| dodging()) {
        want = side;
    } else if let Some(at) = slamming.or(gassed).or(doll).filter(|_| dodging()) {
        want = me - at;
    } else if let Some(out) = band.filter(|_| dodging()) {
        want = out;
    } else if let Some(at) = stone {
        if at.distance(me) > 6.0 {
            want = at + vec2(0.0, 4.0) - me;
        }
    } else if let Some(at) = bile {
        want = out_of_ring(world, me, at);
    } else if let Some(friend) = downed.filter(|_| danger > 28.0) {
        want = friend - me;
    } else if let Some((place, near)) = wizards::objectives::place(world, me) {
        // The wave's task: to its place by the dead's own ways round, and
        // once there stay in its ring, backing off from what comes only as
        // far as the ring goes, as a player who reads the bar would.
        let feet = world.seats[seat].wizard.feet();
        let there = me.distance(place) <= near * 0.7
            && wizards::heights::level_with(&world.map, feet, place + vec2(0.0, 1.0));
        if there {
            want = away;
            let out = me - place;
            if out.length() > near * 0.45 && want.dot(out) > 0.0 {
                let way = out.normalized();
                want -= way * want.dot(way);
            }
        } else {
            let goal: Vec<Cell> = world.map.cell_at(place).into_iter().collect();
            let ways = wizards::heights::ways(
                &world.map,
                &goal,
                wizards::heights::Goes::Round,
                &[],
                &world.tuning.chapters,
            );
            let next = world.map.cell_at(feet).and_then(|cell| ways.step_from(cell));
            // By its feet, which are what stand in a cell.
            let to = match next {
                Some(next) if feet.distance(place) > 14.0 => world.map.cell_rect(next).center(),
                _ => place + vec2(0.0, 2.0),
            };
            want = (to - feet).normalized() + away * 0.6;
        }
    } else if away.length() > 0.05 {
        want = away;
    } else if let Some(goal) = out_of_reach
        .filter(|_| target.is_none_or(|(_, far, _)| far > 110.0))
        .and_then(|(_, at)| world.map.cell_at(at - vec2(0.0, 1.0)))
    {
        // Nothing in reach but what stands a level up: up the nearest way
        // after it, as a player who sees the arrows go nowhere would.
        let open = world.map.open_kinds();
        let field = world.map.distance_field(&[goal], &open, Neighbors::Eight);
        if let Some(next) = world.map.cell_at(me).and_then(|cell| field.step_from(cell)) {
            want = world.map.cell_rect(next).center() + vec2(0.0, 2.0) - me;
        }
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

    // Nor walk back into a ring that is still to land.
    for bile in &world.biles {
        let into = bile.to - me;
        if into.length() < splash + 24.0 && want.dot(into) > 0.0 && into.length() > 0.5 {
            let way = into.normalized();
            want -= way * want.dot(way);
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

    // A walker crouched at it about to spring: dash square to its line, to
    // the side the crowd pushes, as a player who sees the eyes flare would.
    let dash_ready = wizard.dash_wait == 0 && wizard.dash == 0 && !prev.shift;
    let dodge = lunge_dodge(world, seat, me, away)
        .or_else(|| charge_dodge(world, seat, me, away))
        .or_else(|| ride_dodge(world, seat, me, away))
        .or_else(|| chain_dodge(world, seat, me, away));
    if let Some(side) = dodge.filter(|_| dodging() && dash_ready) {
        input.shift = true;
        input.left = side.x < -0.38;
        input.right = side.x > 0.38;
        input.up = side.y < -0.38;
        input.down = side.y > 0.38;
    }

    // Aim and cast what is ready.
    if let Some((_, far, at)) = target {
        let camera = camera_of(world, seat);
        let on = at - camera;
        input.pointer = Some(on_canvas(on));
        // By the spell, whichever button it is on: a bolt from afar, a lob in
        // its range, a blast once they are close (2026-12-21; by the button
        // before, so a nova on the second was cast at nothing).
        let mut press: [bool; 4] = std::array::from_fn(|slot| {
            (slot < 3 || here.fourth)
                && match here.slots[slot].spell.shape() {
                    Shape::Fired => far < 150.0,
                    Shape::Lobbed => far < 120.0,
                    Shape::Blast | Shape::Sweep => danger < 40.0,
                }
        });
        let spells = &world.tuning.spells;
        for (slot, held) in press.iter_mut().enumerate().take(here.open()) {
            match here.slots[slot].spell {
                // A ward is for when they come close; a blink only to get
                // out of a crowd, done below.
                Spell::Ward => *held = danger < 50.0,
                Spell::Blink => *held = false,
                // A nova once what is close is well inside its throw.
                Spell::Nova => *held = danger < spells.nova.reach * 0.75,
                // Spikes when what it aims at is in the line's reach; fire
                // breath while one is in the fire's, aimed at the nearest.
                Spell::Spikes => *held = far < spells.spikes.length * 0.9,
                Spell::Breath | Spell::Gust => {
                    *held = danger
                        < match here.slots[slot].spell {
                            Spell::Gust => spells.gust.range * 0.8,
                            _ => spells.breath.range,
                        };
                    if let Some((_, at)) = nearest.filter(|_| *held) {
                        input.pointer = Some(on_canvas(at - camera));
                    }
                }
                _ => {}
            }
        }
        // Hemmed in: blink away from the push of the crowd.
        let blink = (0..here.open())
            .find(|&slot| here.slots[slot].spell == Spell::Blink && wizard.waits[slot] == 0);
        if let Some(slot) = blink.filter(|_| danger < 20.0 && away.length() > 0.05) {
            let to = me + away.normalized() * 64.0 + wizards::wizards::HAND - camera;
            input.pointer = Some(on_canvas(to));
            press = [false; 4];
            press[slot] = true;
        }
        controls::set(&mut input, controls::SLOT_1, press[0]);
        controls::set(&mut input, controls::SLOT_2, press[1]);
        input.a = press[2];
        controls::set(&mut input, controls::SLOT_4, press[3]);
        // The ultimate, once ready, when a crowd is close or one is on it:
        // a press, so it lets go of the button the step after.
        let close = world
            .zombies
            .iter()
            .filter(|zombie| zombie.body.center().distance(me) < 70.0)
            .count();
        let ready = here.ultimate.is_some() && wizard.ultimate_wait == 0;
        controls::set(&mut input, controls::ULT, ready && !prev.held(controls::ULT) && (close >= 6 || danger < 20.0));
    }
    input
}

/// Of the eight ways, the one that leaves the ring at `at` soonest and is
/// open ground two steps of the ring's reach on: a person backed against a
/// wall steps along it.
/// Whether bots step round hexes and dash out of lunges: `DODGE=0` has them
/// stand in the way of both, to see what the dodging is worth.
/// How much nearer the lich counts to aim at than it stands (`LICH_AIM`).
fn lich_first() -> f32 {
    std::env::var("LICH_AIM").ok().and_then(|aim| aim.parse().ok()).unwrap_or(40.0)
}

fn dodging() -> bool {
    std::env::var("DODGE").map_or(true, |dodge| dodge != "0")
}

/// The way square to the line of a walker about to spring at seat `seat`,
/// the side `away` leans to, if one is a few steps from its leap.
fn lunge_dodge(world: &World, seat: usize, me: Vec2, away: Vec2) -> Option<Vec2> {
    let lunge = &world.tuning.zombie.lunge;
    let walker = world.zombies.iter().find(|zombie| {
        zombie.lunge_on == seat as u32
            && zombie.lunging(lunge) == Some(wizards::zombies::Lunge::Windup)
            && zombie.lunge + 3 >= lunge.windup
    })?;
    let line = (me - walker.body.center()).normalized();
    let square = line.perpendicular();
    Some(if square.dot(away) < 0.0 { -square } else { square })
}

/// The way square to the butcher's lane, the side `away` leans to, if it
/// has its head down at seat `seat` and is a few steps from setting off.
fn charge_dodge(world: &World, seat: usize, me: Vec2, away: Vec2) -> Option<Vec2> {
    let tuning = &world.tuning.zombie.charge;
    let butcher = wizards::butcher::butcher(world)?;
    let soon = butcher.charge_on == seat as u32
        && butcher.charging(tuning) == Some(wizards::butcher::Charge::Windup)
        && butcher.charge + 5 >= tuning.windup;
    if !soon {
        return None;
    }
    let line = (me - butcher.body.center()).normalized();
    let square = line.perpendicular();
    Some(if square.dot(away) < 0.0 { -square } else { square })
}

/// The way square to a Hollow Rider's gallop, the side `away` leans to, if
/// one galloping at seat `seat` is close and has not passed it.
fn ride_dodge(world: &World, seat: usize, me: Vec2, away: Vec2) -> Option<Vec2> {
    let rider = world.zombies.iter().find(|zombie| {
        zombie.charge_on == seat as u32
            && zombie.pass() == Some(wizards::rider::Pass::Gallop)
            && !zombie.charge_done
            && zombie.body.center().distance(me) < 24.0
    })?;
    let square = rider.charge_way.perpendicular();
    Some(if square.dot(away) < 0.0 { -square } else { square })
}

/// The way out of a decree's band that `me` stands in, the nearer edge.
fn band_dodge(world: &World, me: Vec2) -> Option<Vec2> {
    let half = world.tuning.zombie.regency.band / 2.0 + 4.0;
    let decree = (world.decrees.iter())
        .find(|decree| (me.y - decree.y).abs() <= half && me.x >= decree.x0 && me.x <= decree.x1)?;
    Some(vec2(0.0, if me.y < decree.y { -1.0 } else { 1.0 }))
}

/// The Jailer's hook thrown at it and close: dash square to its flight, to
/// the side the crowd pushes, as a player who sees it leave the hand would.
fn chain_dodge(world: &World, seat: usize, me: Vec2, away: Vec2) -> Option<Vec2> {
    let hook = (world.hooks.iter()).find(|hook| hook.on == seat as u32 && hook.pos.distance(me) < 50.0)?;
    let square = hook.way.perpendicular();
    Some(if square.dot(away) < 0.0 { -square } else { square })
}

/// The way off the line of the hex or arrow that will pass nearest within a
/// second, if one will pass close: square to its flight, to the side it is
/// not on.
fn hex_dodge(world: &World, me: Vec2) -> Option<Vec2> {
    let mut worst: Option<(f32, Vec2)> = None;
    let hexes = world.hexes.iter().map(|hex| (hex.pos, hex.vel));
    let arrows = world.arrows.iter().map(|arrow| (arrow.pos, arrow.vel));
    for (pos, vel) in hexes.chain(arrows) {
        let hex = wizards::lich::Hex {
            id: 0,
            pos,
            vel,
            age: 0,
            up: 0,
        };
        let speed = hex.vel.length();
        if speed < 1.0 {
            continue;
        }
        let dir = hex.vel / speed;
        let ahead = (me - hex.pos).dot(dir);
        // Behind it, or more than a second off.
        if ahead < 0.0 || ahead > speed {
            continue;
        }
        let side = (me - hex.pos) - dir * ahead;
        let miss = side.length();
        if miss > wizards::lich::HEX_REACH + 5.0 {
            continue;
        }
        let soon = ahead / speed;
        if worst.is_none_or(|(when, _)| soon < when) {
            let away = if miss > 0.5 {
                side / miss
            } else {
                dir.perpendicular()
            };
            worst = Some((soon, away));
        }
    }
    worst.map(|(_, away)| away)
}

fn out_of_ring(world: &World, me: Vec2, at: Vec2) -> Vec2 {
    let reach = world.tuning.zombie.spit.splash * 2.0;
    let bounds = world.bounds();
    let open = |to: Vec2| {
        bounds.contains(to)
            && world
                .map
                .cell_at(to)
                .is_some_and(|cell| !world.map.is_solid(cell))
    };
    let mut best = (f32::MIN, vec2(0.0, 1.0));
    for way in 0..8 {
        let dir = Vec2::from_angle(way as f32 * std::f32::consts::FRAC_PI_4);
        let to = me + dir * reach;
        if !open(to) || !open(me + dir * (reach / 2.0)) {
            continue;
        }
        let score = to.distance(at);
        if score > best.0 {
            best = (score, dir);
        }
    }
    best.1
}

/// One run's numbers.
struct Run {
    held: u32,
    steps: u32,
    downed: u32,
    revives: u32,
    picks: u32,
    /// Hearts lost to bites, to bile, and to the lich's hexes.
    bitten: u32,
    by_bile: u32,
    by_hex: u32,
    spells: Vec<String>,
    /// Whether the lich went down: the run won; and the steps from when it
    /// rose to when it went down or the team fell.
    won: bool,
    lich: u32,
    /// With the lich up: hearts lost to bites and bile, and to hexes, the
    /// dead it raised and those its surges brought, and the share of its
    /// health left when the team fell.
    at_lich: AtLich,
}

#[derive(Default)]
struct AtLich {
    bitten: u32,
    by_hex: u32,
    raised: u32,
    surged: u32,
    left: f32,
    /// Wizards downed and stood up with it up, and the steps from its rise
    /// to the first one down.
    downs: u32,
    stood: u32,
    first_down: u32,
}

/// `KIT=chainspark,firepot,holyground` (each a spell's name, lower case,
/// without spaces) gives every bot those three spells for slots 1 to 3 once
/// it is in, to see what a set of spells is worth kept and ranked up (with
/// `PICK=damage`, which takes a new spell last; other choosers swap them).
fn hand_out_kit(world: &mut World, seats: usize) {
    let Ok(kit) = std::env::var("KIT") else {
        return;
    };
    let named = |name: &str| {
        Spell::ALL
            .into_iter()
            .find(|spell| spell.name().to_lowercase().replace(' ', "") == name)
            .unwrap_or_else(|| panic!("no spell {name:?} in KIT"))
    };
    let kit: Vec<Spell> = kit.split(',').map(named).collect();
    assert_eq!(kit.len(), 3, "KIT names three spells");
    for seat in 0..seats {
        for (slot, &spell) in kit.iter().enumerate() {
            world.seats[seat].slots[slot] = Slot::of(spell);
        }
    }
}

/// Plays a run with `seats` bots from wave 1 to the first fall, or to the
/// dawn when the lich goes down.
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
    let (mut bitten, mut by_bile, mut by_hex) = (0, 0, 0);
    let (mut rose, mut lich) = (None, 0);
    let mut at_lich = AtLich::default();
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
        // Wizards a hex is about to strike, to tell its hearts from bites.
        let hexed: Vec<u32> = world
            .in_play()
            .filter(|(_, seat_of)| {
                let at = seat_of.wizard.center();
                world.hexes.iter().any(|hex| hex.pos.distance(at) < 12.0)
            })
            .map(|(seat, _)| seat as u32)
            .collect();
        world.step_players(&inputs, &mut events);
        if steps == 0 {
            hand_out_kit(&mut world, seats);
        }
        picks += events
            .iter()
            .filter(|e| matches!(e, Event::Picked { .. }))
            .count() as u32;
        // A heart lost to bile comes right after its splat.
        let mut splashing = false;
        for event in &events {
            match event {
                Event::Splat => splashing = true,
                Event::Hurt { on, .. } => {
                    let hex = !splashing && hexed.contains(on);
                    if splashing {
                        by_bile += 1;
                    } else if hex {
                        by_hex += 1;
                    } else {
                        bitten += 1;
                    }
                    if rose.is_some() && hex {
                        at_lich.by_hex += 1;
                    } else if rose.is_some() {
                        at_lich.bitten += 1;
                    }
                }
                Event::Raised { dead } => at_lich.raised += dead,
                Event::Surge { zombies } if rose.is_some() => at_lich.surged += zombies,
                Event::Downed { .. } => {
                    if let Some(rose) = rose {
                        if at_lich.downs == 0 {
                            at_lich.first_down = steps - rose;
                        }
                        at_lich.downs += 1;
                    }
                }
                Event::Revived { .. } if rose.is_some() => at_lich.stood += 1,
                _ => splashing = false,
            }
        }
        if events.contains(&Event::LichRose) {
            rose = Some(steps);
        }
        events.clear();
        steps += 1;
        if matches!(world.waves.phase, Phase::Fallen | Phase::Dawn) {
            lich = rose.map_or(0, |rose| steps - rose);
            if let Some(up) = wizards::lich::lich(&world) {
                at_lich.left = up.health as f32 / wizards::lich::health_for(&world).max(1) as f32;
            }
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
        bitten,
        by_bile,
        by_hex,
        spells,
        won: world.waves.won > 0,
        lich,
        at_lich,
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
    let mut world = World::new(u64::from(seed), Tuning::default().chapter_one());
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
    let run = play(1, 1, Tuning::default().chapter_one(), true);
    assert!(run.held >= 1, "held {}", run.held);
}

fn table(name: &str, tuning: impl Fn() -> Tuning, picking: bool) {
    println!("{name}");
    println!("  wizards  seed  held  minutes  downed  revives  picks  bites  bile  hex");
    // `WIZARDS=2,3` plays only those rows.
    let rows: Vec<usize> = std::env::var("WIZARDS").map_or(vec![1, 2, 3, 4], |rows| {
        rows.split(',')
            .map(|row| row.parse().expect("WIZARDS is numbers"))
            .collect()
    });
    // `SEEDS=6` plays seeds 6 to 10 in place of 1 to 5, for a second look
    // at a difference that may be luck.
    let first: u64 =
        std::env::var("SEEDS").map_or(1, |seed| seed.parse().expect("SEEDS is a number"));
    for seats in rows {
        let mut helds = Vec::new();
        for seed in first..first + 5 {
            let run = play(seed, seats, tuning(), picking);
            println!(
                "  {seats:7}  {seed:4}  {:>8}  {:7.1}  {:6}  {:7}  {:5}  {:5}  {:4}  {:3}  {}",
                match (run.won, run.lich) {
                    (true, lich) => format!("{}W{}s", run.held, lich / 60),
                    (false, 0) => run.held.to_string(),
                    (false, lich) => format!("{}L{}s", run.held, lich / 60),
                },
                run.steps as f32 / 3600.0,
                run.downed,
                run.revives,
                run.picks,
                run.bitten,
                run.by_bile,
                run.by_hex,
                run.spells.join(" "),
            );
            if run.lich > 0 {
                let at = &run.at_lich;
                println!(
                    "  lich: wizards {seats} won {} secs {} left {:.2} bites {} hexes {} raised {} surged {} downs {} stood {} first {}",
                    u32::from(run.won),
                    run.lich / 60,
                    at.left,
                    at.bitten,
                    at.by_hex,
                    at.raised,
                    at.surged,
                    at.downs,
                    at.stood,
                    at.first_down / 60
                );
            }
            helds.push(run.held);
        }
        helds.sort();
        println!(
            "  {seats} wizards: middle {} waves held",
            helds[helds.len() / 2]
        );
    }
}

/// The tuning with each kind named in `OFF` (such as `OFF=spitter,knight`)
/// never coming in, to see what a kind does to the waves held, and
/// `[waves] per_wizard` set by `PER_WIZARD` (such as `PER_WIZARD=0.4`), to see
/// what a wave's growth with the team does, `[zombie.lich] health` by
/// `LICH_HEALTH`, and the lich's casting by `CAST_WAIT` (`[zombie.cast]
/// wait`), `RAISE` (`raise`, the most dead raised at once) and
/// `LICH_WAVE` (`wave_share`, the share of a whole wave that comes with it),
/// a lone wizard's stand-ups a chapter by `LONE` (`[wizard] lone_stands`),
/// what their throw-back reaches and pushes by `LONE_REACH` and
/// `LONE_PUSH`, the share of a wave that comes for one alone by `LONE_SHARE`
/// (`[waves] lone`),
/// and the thunderhead's strikes by `THUNDER_STRIKE` (`strike_damage`) and
/// `THUNDER_EVERY` (`strike_every`), the share of the lich's fight each size
/// of team meets by `LICH_TEAM` (`[zombie.cast] team`, four numbers), and a
/// boss's surges by `SURGE` and `SURGE_MOST` (`[waves.surge] share` and
/// `most`).
fn tuned() -> Tuning {
    let mut tuning = Tuning::default().chapter_one();
    if let Ok(per) = std::env::var("PER_WIZARD") {
        tuning.waves.per_wizard = per.parse().expect("PER_WIZARD is a number");
    }
    if let Ok(health) = std::env::var("LICH_HEALTH") {
        tuning.zombie.lich.health = health.parse().expect("LICH_HEALTH is a number");
    }
    if let Ok(wait) = std::env::var("CAST_WAIT") {
        tuning.zombie.cast.wait = wait.parse().expect("CAST_WAIT is a number");
    }
    if let Ok(share) = std::env::var("LICH_WAVE") {
        tuning.zombie.cast.wave_share = share.parse().expect("LICH_WAVE is a number");
    }
    if let Ok(strike) = std::env::var("THUNDER_STRIKE") {
        tuning.spells.thunder.strike_damage = strike.parse().expect("THUNDER_STRIKE is a number");
    }
    if let Ok(steps) = std::env::var("THUNDER_EVERY") {
        tuning.spells.thunder.strike_every = steps.parse().expect("THUNDER_EVERY is a number");
    }
    if let Ok(stands) = std::env::var("LONE") {
        tuning.wizard.lone_stands = stands.parse().expect("LONE is a number");
    }
    if let Ok(reach) = std::env::var("LONE_REACH") {
        tuning.wizard.lone_reach = reach.parse().expect("LONE_REACH is a number");
    }
    if let Ok(push) = std::env::var("LONE_PUSH") {
        tuning.wizard.lone_push = push.parse().expect("LONE_PUSH is a number");
    }
    if let Ok(share) = std::env::var("LONE_SHARE") {
        tuning.waves.lone = share.parse().expect("LONE_SHARE is a number");
    }
    if let Ok(team) = std::env::var("LICH_TEAM") {
        let team: Vec<f32> = team.split(',').map(|share| share.parse().expect("LICH_TEAM is four numbers")).collect();
        tuning.zombie.cast.team = team.try_into().expect("LICH_TEAM is four numbers");
    }
    if let Ok(share) = std::env::var("SURGE") {
        tuning.waves.surge.share = share.parse().expect("SURGE is a number");
    }
    if let Ok(most) = std::env::var("SURGE_MOST") {
        tuning.waves.surge.most = most.parse().expect("SURGE_MOST is a number");
    }
    if let Ok(raise) = std::env::var("RAISE") {
        tuning.zombie.cast.raise = raise.parse().expect("RAISE is a number");
    }
    let off = std::env::var("OFF").unwrap_or_default();
    for name in off.split(',').filter(|name| !name.is_empty()) {
        let kind = match name {
            "runner" => &mut tuning.zombie.runner,
            "brute" => &mut tuning.zombie.brute,
            "spitter" => &mut tuning.zombie.spitter,
            "knight" => &mut tuning.zombie.knight,
            _ => panic!("no kind {name:?} to leave out"),
        };
        kind.from = u32::MAX;
    }
    tuning
}

#[test]
#[ignore]
fn waves_held_by_bots() {
    table("as tuned", tuned, true);
    table(
        "no picks: every card left, the breather its own ten seconds",
        || {
            let mut tuning = Tuning::default().chapter_one();
            tuning.picks.hold = 0;
            tuning
        },
        false,
    );
}

/// One run of [`what_each_spell_is_worth`]: `seats` bots, each with three
/// spells drawn from all of them, a fired one or a sweep first so a kit can
/// hurt, ranked up at random and never swapped. A line of it: the seats, how
/// far it got in waves (the held ones and the share of the last one downed),
/// and what each bot held at the end, as `spell+upgrade*rank+...`.
fn drawn_run(seed: u64, seats: usize) -> String {
    let mut world = World::new(seed, tuned());
    let mut bots: Vec<Bot> = (0..SEATS)
        .map(|seat| Bot {
            luck: (seed as u32).wrapping_mul(977) ^ (seat as u32 * 7919 + 1),
            ..Bot::default()
        })
        .collect();
    let mut events = Vec::new();
    let mut steps = 0;
    loop {
        let inputs: Vec<Input> = (0..SEATS)
            .map(|seat| match seat < seats {
                true => think(&world, seat, &mut bots[seat], true),
                false => Input::AWAY,
            })
            .collect();
        world.step_players(&inputs, &mut events);
        events.clear();
        if steps == 0 {
            for (seat, bot) in bots.iter_mut().enumerate().take(seats) {
                let mut pool = Spell::ALL.to_vec();
                let first: Vec<Spell> = pool
                    .iter()
                    .copied()
                    .filter(|spell| matches!(spell.shape(), Shape::Fired | Shape::Sweep))
                    .collect();
                let mut kit = vec![first[bot.roll(first.len() as u32) as usize]];
                pool.retain(|spell| *spell != kit[0]);
                for _ in 0..2 {
                    kit.push(pool.remove(bot.roll(pool.len() as u32) as usize));
                }
                for (slot, spell) in kit.into_iter().enumerate() {
                    world.seats[seat].slots[slot] = Slot::of(spell);
                }
            }
        }
        steps += 1;
        if steps >= MOST_STEPS || matches!(world.waves.phase, Phase::Fallen | Phase::Dawn) {
            break;
        }
    }
    let waves = &world.waves;
    let left = waves.to_come + world.zombies.len() as u32;
    let share = 1.0 - (left as f32 / waves.size.max(1) as f32).min(1.0);
    let far = waves.held as f32 + if waves.phase == Phase::Fallen { share } else { 0.0 };
    let mut line = format!("{seats} {far:.2}");
    for here in &world.seats[..seats] {
        let held: Vec<String> = (0..here.open())
            .map(|slot| {
                let slot = &here.slots[slot];
                let mut said = format!("{:?}", slot.spell);
                for upgrade in Upgrade::ALL {
                    if slot.rank(upgrade) > 0 {
                        said += &format!("+{upgrade:?}*{}", slot.rank(upgrade));
                    }
                }
                said
            })
            .collect();
        let ultimate = here.ultimate.map_or("-".into(), |spell| format!("{spell:?}"));
        line += &format!(" {}/{ultimate}/{}", held.join(","), here.downed);
    }
    line
}

/// What every spell, upgrade and ultimate is worth against the rest, all at
/// once: `RUNS` runs (200 by default) from seed `SEEDS` for each of
/// `WIZARDS` (2 by default), on `THREADS` threads (6), each bot with a kit
/// drawn at random, a line each in `OUT` (`out/worth.txt`).
/// `python scripts/worth.py` fits the waves each part adds to a run.
#[test]
#[ignore]
fn what_each_spell_is_worth() {
    let number = |name: &str, or: u64| std::env::var(name).map_or(or, |n| n.parse().unwrap());
    let (runs, first) = (number("RUNS", 200), number("SEEDS", 1000));
    let rows = std::env::var("WIZARDS").unwrap_or("2".into());
    let jobs: Vec<(usize, u64)> = (rows.split(','))
        .flat_map(|row| {
            let seats = row.parse().expect("WIZARDS is numbers");
            (first..first + runs).map(move |seed| (seats, seed))
        })
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let lines = std::sync::Mutex::new(vec![String::new(); jobs.len()]);
    std::thread::scope(|scope| {
        for _ in 0..number("THREADS", 6) {
            scope.spawn(|| {
                loop {
                    let job = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(&(seats, seed)) = jobs.get(job) else {
                        break;
                    };
                    let line = drawn_run(seed, seats);
                    lines.lock().unwrap()[job] = line;
                }
            });
        }
    });
    let out = std::env::var("OUT").unwrap_or("out/worth.txt".into());
    if let Some(folder) = std::path::Path::new(&out).parent() {
        std::fs::create_dir_all(folder).unwrap();
    }
    std::fs::write(&out, lines.into_inner().unwrap().join("\n") + "\n").unwrap();
    println!("{} runs in {out}", jobs.len());
}

/// A film of a run of four bots with picks, seed `SEED` (1 by default), or
/// `SEATS` bots: snapshots in the folder `FILM` at the start of each chapter,
/// then every two seconds from when the lich rises (or from the crypt, with
/// `CRYPT=1`) to the dawn or the fall, and with `EVERY=30` every thirty
/// seconds of the whole run too, each to be
/// drawn with `cargo sim run --from FILE --frames 1 --shot every:1`.
#[test]
#[ignore]
fn film_of_a_four_wizard_run() {
    let Ok(folder) = std::env::var("FILM") else {
        println!("set FILM to a folder for the snapshots");
        return;
    };
    let seed = std::env::var("SEED").map_or(1, |seed| seed.parse().unwrap());
    let seats: usize = std::env::var("SEATS").map_or(SEATS, |seats| seats.parse().unwrap());
    // `CRYPT=1` films every two seconds in the crypt, not only the lich.
    let crypt = std::env::var("CRYPT").is_ok_and(|crypt| crypt == "1");
    // `EVERY=30` also films every thirty seconds from the run's start, for a
    // look at a whole run on one sheet.
    let every: u32 = std::env::var("EVERY").map_or(0, |every| every.parse::<u32>().unwrap() * 60);
    std::fs::create_dir_all(&folder).unwrap();
    let mut world = World::new(seed, Tuning::default().chapter_one());
    let mut bots: Vec<Bot> = (0..SEATS)
        .map(|seat| Bot {
            luck: (seed as u32).wrapping_mul(977) ^ (seat as u32 * 7919 + 1),
            ..Bot::default()
        })
        .collect();
    let mut events = Vec::new();
    let mut since_rose = None;
    for step in 0..MOST_STEPS {
        let inputs: Vec<Input> = (0..SEATS)
            .map(|seat| {
                if seat < seats {
                    think(&world, seat, &mut bots[seat], true)
                } else {
                    Input::AWAY
                }
            })
            .collect();
        world.step_players(&inputs, &mut events);
        if crypt && world.chapter == 3 && since_rose.is_none() {
            since_rose = Some(0);
        }
        let went_on = events.iter().any(|e| matches!(e, Event::WentOn { .. }));
        if events.contains(&Event::LichRose) && !crypt {
            since_rose = Some(0);
        }
        events.clear();
        let filmed = match since_rose.as_mut() {
            Some(since) => {
                *since += 1;
                *since % 120 == 1
            }
            None => went_on,
        };
        let take = filmed || (every > 0 && step % every == every - 1);
        if take {
            let path = format!("{folder}/state_{step:06}.json");
            std::fs::write(&path, snapshot_json(&world, step as u64)).unwrap();
        }
        if matches!(world.waves.phase, Phase::Fallen) && since_rose.is_some() {
            break;
        }
        if world.waves.phase == Phase::Dawn && world.waves.in_phase == 300 {
            let path = format!("{folder}/state_{step:06}.json");
            std::fs::write(&path, snapshot_json(&world, step as u64)).unwrap();
            break;
        }
    }
    println!("wave {} won {}", world.waves.wave, world.waves.won);
}

/// A run that has stopped going anywhere: a wave with nobody falling, no
/// zombie going down and none coming in, or a phase other than a wave that
/// lasts longer than its own rules let it.
fn stuck(world: &World, quiet: u32) -> Option<String> {
    let waves = &world.waves;
    let long = 60 * 90;
    match waves.phase {
        Phase::Wave if quiet > long => Some(format!(
            "wave {} quiet for {} s: {} zombies on the map, {} to come",
            waves.wave,
            quiet / 60,
            world.zombies.len(),
            waves.to_come
        )),
        Phase::Wave => None,
        phase if waves.in_phase > long => Some(format!(
            "{phase:?} for {} s in wave {}",
            waves.in_phase / 60,
            waves.wave
        )),
        _ => None,
    }
}

/// Bots play whole runs, many seeds and every team size, to the dawn or the
/// fall, and any run that stops going anywhere is told with where its
/// zombies stand, and a snapshot in `STUCK` if set. `RUNS` seeds a size (8).
/// The knobs of `tuned` and `KIT` apply, so `LONE=1` soaks a lone wizard's
/// stand-up.
#[test]
#[ignore]
fn no_run_sticks() {
    let runs: u64 = std::env::var("RUNS").map_or(8, |runs| runs.parse().unwrap());
    let folder = std::env::var("STUCK").ok();
    let mut found = 0;
    for seats in 1..=SEATS {
        for seed in 100..100 + runs {
            let mut world = World::new(seed, tuned());
            let mut kit_handed = false;
            let mut bots: Vec<Bot> = (0..SEATS)
                .map(|seat| Bot {
                    luck: (seed as u32).wrapping_mul(977) ^ (seat as u32 * 7919 + 1),
                    ..Bot::default()
                })
                .collect();
            let mut events = Vec::new();
            let mut quiet = 0;
            let mut end = String::new();
            for step in 0..MOST_STEPS {
                let inputs: Vec<Input> = (0..SEATS)
                    .map(|seat| {
                        if seat < seats {
                            think(&world, seat, &mut bots[seat], true)
                        } else {
                            Input::AWAY
                        }
                    })
                    .collect();
                world.step_players(&inputs, &mut events);
                if !kit_handed {
                    hand_out_kit(&mut world, seats);
                    kit_handed = true;
                }
                let moving = events.iter().any(|event| {
                    matches!(
                        event,
                        Event::ZombieDown { .. } | Event::Hurt { .. } | Event::Raised { .. }
                    )
                }) || world.waves.came > 0 && world.waves.to_come > 0;
                quiet = if moving { 0 } else { quiet + 1 };
                events.clear();
                if let Some(why) = stuck(&world, quiet) {
                    found += 1;
                    println!("STUCK {seats} wizards seed {seed} step {step}: {why}");
                    for zombie in &world.zombies {
                        println!("  {:?} at {:?}", zombie.kind, zombie.body.center());
                    }
                    if let Some(folder) = &folder {
                        std::fs::create_dir_all(folder).unwrap();
                        let path = format!("{folder}/stuck_{seats}_{seed}.json");
                        std::fs::write(&path, snapshot_json(&world, step as u64)).unwrap();
                    }
                    break;
                }
                if matches!(world.waves.phase, Phase::Fallen | Phase::Dawn) {
                    end = format!("{:?} in wave {}", world.waves.phase, world.waves.wave);
                    break;
                }
            }
            println!("{seats} wizards seed {seed}: {end}");
        }
    }
    assert_eq!(found, 0, "{found} runs stuck");
}

/// The inputs of a whole run of four bots with picks, seed 1, from the farm
/// to the first frame of the dawn.
fn whole_run() -> Script {
    let mut world = World::new(1, Tuning::default().chapter_one());
    let mut bots: Vec<Bot> = (0..SEATS)
        .map(|seat| Bot {
            luck: 977 ^ (seat as u32 * 7919 + 1),
            ..Bot::default()
        })
        .collect();
    let mut script = Script::new();
    let mut events = Vec::new();
    for _ in 0..MOST_STEPS {
        let inputs: Vec<Input> = (0..SEATS)
            .map(|seat| think(&world, seat, &mut bots[seat], true))
            .collect();
        script.add(&inputs, 1);
        world.step_players(&inputs, &mut events);
        events.clear();
        if world.waves.won >= 1 {
            break;
        }
    }
    script
}

/// A whole run, farm to dawn, as the engine's `sim search` routes are
/// checked (its guide, Search): four bots' inputs played again with every
/// step checked, reaching the dawn. A change that stops the run, or breaks
/// a rule anywhere in it, fails here. A change meant to make the run harder
/// can lose seed 1's bots the run: then look at `waves_held_by_bots` before
/// changing the seed.
#[test]
fn a_whole_run_of_four_bots_reaches_the_dawn_with_every_step_checked() {
    let script = whole_run();
    script
        .check_input::<World>()
        .expect("every input is one a player could give");
    let run = engine::prelude::Run::<World>::new(1, Tuning::default().chapter_one(), script);
    let frame = goal_frame(&run, "the_dawn").expect("every step passes its check");
    assert!(frame.is_some(), "four bots did not reach the dawn");
}

/// Four bots with picks from the farm on through the second act, seed 1 (or
/// `SEED`), printing where the run ends: the true dawn, or the wave it fell
/// in. `cargo test --release --test balance through_the_second_act --
/// --ignored --nocapture`.
#[test]
#[ignore]
fn through_the_second_act() {
    let seed = std::env::var("SEED").ok().and_then(|seed| seed.parse().ok()).unwrap_or(1);
    let seats = std::env::var("SEATS").ok().and_then(|seats| seats.parse().ok()).unwrap_or(4);
    let mut world = World::new(seed, Tuning::default().chapter_one());
    let mut bots: Vec<Bot> = (0..SEATS)
        .map(|seat| Bot {
            luck: 977 ^ (seat as u32 * 7919 + seed as u32),
            ..Bot::default()
        })
        .collect();
    let mut events = Vec::new();
    let mut chapter = 0;
    let most = std::env::var("MINUTES").ok().and_then(|m| m.parse::<u32>().ok()).map_or(MOST_STEPS * 3, |m| m * 3600);
    for step in 0..most {
        let inputs: Vec<Input> = (0..SEATS)
            .map(|seat| {
                if seat < seats {
                    think(&world, seat, &mut bots[seat], true)
                } else {
                    Input::AWAY
                }
            })
            .collect();
        world.step_players(&inputs, &mut events);
        if std::env::var("WATCH").is_ok() && world.waves.phase == Phase::Way && step % 120 == 0 {
            let wizard = &world.seats[0].wizard;
            println!(
                "  way: seat 0 at {:?} input {:?} pinned {} reading {}",
                wizard.center(),
                inputs[0],
                wizard.pinned,
                world.seats[0].codex.open
            );
        }
        if std::env::var("WATCH").is_ok() && world.chapter >= wizards::chapters::BARROW && step % 300 == 0 {
            let mut kinds = std::collections::BTreeMap::new();
            for zombie in &world.zombies {
                *kinds.entry(format!("{:?}", zombie.kind)).or_insert(0) += 1;
            }
            let up: Vec<String> = world
                .up()
                .map(|(seat, wizard)| format!("{seat}:{}@{:.0},{:.0}", wizard.hearts, wizard.center().x, wizard.center().y))
                .collect();
            let king = wizards::king::king(&world).map(|king| {
                let broken = world.stones.iter().filter(|stone| stone.broken).count();
                format!("king {}/{} {:?} stones {broken}/{}", king.health, king.full, wizards::king::reign(king), world.stones.len())
            });
            println!("  {:?} {} to come {} {king:?} up {up:?}", world.waves.phase, world.waves.to_come, world.zombies.len());
        }
        events.clear();
        if world.chapter != chapter {
            chapter = world.chapter;
            println!("  {:>5.1} min  into {}  wave {}", step as f32 / 3600.0, wizards::chapters::chapter(&world).name, world.waves.wave);
        }
        if world.waves.phase == Phase::Fallen {
            println!("fell in wave {} at {:.1} min", world.waves.wave, step as f32 / 3600.0);
            return;
        }
        if world.waves.ended >= 1 {
            println!("the true dawn, wave {}, at {:.1} min", world.waves.wave, step as f32 / 3600.0);
            return;
        }
    }
    println!(
        "still going at wave {} {:?}, {} to come",
        world.waves.wave, world.waves.phase, world.waves.to_come
    );
    for zombie in &world.zombies {
        let cell = world.map.cell_at(zombie.body.center());
        println!("  {:?} at {:?} {cell:?}", zombie.kind, zombie.body.center());
    }
    for (seat, wizard) in world.up() {
        println!("  seat {seat} at {:?}", wizard.center());
    }
}

/// Chapter II's tuning: a new run on the square, as the card sends it, with
/// the knobs of `tuned`.
fn chapter_two() -> Tuning {
    Tuning {
        start: "chapter_two".into(),
        ..tuned()
    }
}

/// How a run of `seats` bots through Chapter II, seed `seed`, ended: the
/// furthest chapter, the wave, whether the dungeon's dawn came, and why it
/// stuck if it did. With `shots`, a picture of seat 0's screen in that
/// folder as the team comes into each chapter and every `every` steps.
fn through_chapter_two(seed: u64, seats: usize, shots: Option<&str>, every: u32) -> (u32, u32, bool, Option<String>) {
    let mut world = World::new(seed, chapter_two());
    let mut bots: Vec<Bot> = (0..SEATS)
        .map(|seat| Bot {
            luck: (seed as u32).wrapping_mul(977) ^ (seat as u32 * 7919 + 1),
            ..Bot::default()
        })
        .collect();
    let mut events = Vec::new();
    let mut quiet = 0;
    let mut furthest = world.chapter;
    for step in 0..MOST_STEPS {
        let inputs: Vec<Input> = (0..SEATS)
            .map(|seat| if seat < seats { think(&world, seat, &mut bots[seat], true) } else { Input::AWAY })
            .collect();
        world.step_players(&inputs, &mut events);
        if step == 0 {
            hand_out_kit(&mut world, seats);
        }
        let moving = events.iter().any(|event| {
            matches!(event, Event::ZombieDown { .. } | Event::Hurt { .. } | Event::Raised { .. })
        }) || world.waves.came > 0 && world.waves.to_come > 0;
        quiet = if moving { 0 } else { quiet + 1 };
        let went_on = events.iter().any(|event| matches!(event, Event::WentOn { .. }));
        events.clear();
        furthest = furthest.max(world.chapter);
        if let Some(folder) = shots {
            let lead = world.waves.phase == Phase::Wave && world.waves.in_phase == 240;
            if went_on || lead && world.waves.wave == world.waves.chapter_from + 1 || every > 0 && step % every == every - 1 {
                picture(&world, folder, &format!("bots-{seats}-seed-{seed}-step-{step:06}"));
            }
        }
        if let Some(why) = stuck(&world, quiet) {
            return (furthest, world.waves.wave, false, Some(why));
        }
        if world.waves.phase == Phase::Fallen {
            return (furthest, world.waves.wave, false, None);
        }
        if world.waves.phase == Phase::Dawn {
            if let Some(folder) = shots {
                picture(&world, folder, &format!("bots-{seats}-seed-{seed}-dawn"));
            }
            return (furthest, world.waves.wave, true, None);
        }
    }
    (furthest, world.waves.wave, false, Some("out of time".into()))
}

/// Seat 0's picture of `world` as a PNG in `folder`.
fn picture(world: &World, folder: &str, name: &str) {
    use engine::{Overlay, assets::Assets, rasterize_at};
    std::fs::create_dir_all(folder).unwrap();
    let assets = Assets::of::<World>().unwrap();
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    let frame = rasterize_at(&list, assets, World::CANVAS_SIZE, Overlay::Off);
    frame.write_png(format!("{folder}/{name}.png"), 2).unwrap();
}

/// Bots of one to four, `RUNS` seeds from `SEEDS` (8 from 100), through
/// Chapter II from the square, printing where each run ended and failing on
/// one that sticks; `SHOTS=dir` writes a picture as the team comes into each
/// chapter, `EVERY=30` every thirty seconds too, and `WIZARDS=2,3` plays
/// only those. `cargo test --release --test balance chapter_two_by_bots --
/// --ignored --nocapture`.
#[test]
#[ignore]
fn chapter_two_by_bots() {
    let runs: u64 = std::env::var("RUNS").map_or(8, |runs| runs.parse().unwrap());
    let from: u64 = std::env::var("SEEDS").map_or(100, |seeds| seeds.parse().unwrap());
    let shots = std::env::var("SHOTS").ok();
    let every: u32 = std::env::var("EVERY").map_or(0, |every| every.parse::<u32>().unwrap() * 60);
    let rows: Vec<usize> = std::env::var("WIZARDS").map_or((1..=SEATS).collect(), |rows| {
        rows.split(',').map(|row| row.parse().unwrap()).collect()
    });
    let mut stuck_runs = 0;
    for seats in rows {
        let (mut reached, mut dawns, mut waves) = ([0u32; 3], 0, 0);
        for seed in from..from + runs {
            let (furthest, wave, dawn, stuck) = through_chapter_two(seed, seats, shots.as_deref(), every);
            reached[(furthest - wizards::chapters::SQUARE) as usize] += 1;
            dawns += u32::from(dawn);
            waves += wave;
            if let Some(why) = stuck {
                stuck_runs += 1;
                println!("STUCK {seats} wizards seed {seed}: {why}");
            }
        }
        println!(
            "{seats} wizards: ended in the square {}, the palace {}, the dungeon {}; dawns {dawns} of {runs}; wave {:.1} on average",
            reached[0],
            reached[1],
            reached[2],
            waves as f32 / runs as f32
        );
    }
    assert_eq!(stuck_runs, 0, "{stuck_runs} runs stuck");
}

/// The inputs of a whole Chapter II of four bots with picks, seed 1, from
/// the square to the dungeon's dawn.
fn whole_chapter_two() -> Script {
    let mut world = World::new(1, Tuning { start: "chapter_two".into(), ..Tuning::default().chapter_one() });
    let mut bots: Vec<Bot> = (0..SEATS)
        .map(|seat| Bot {
            luck: 977 ^ (seat as u32 * 7919 + 1),
            ..Bot::default()
        })
        .collect();
    let mut script = Script::new();
    let mut events = Vec::new();
    for _ in 0..MOST_STEPS {
        let inputs: Vec<Input> = (0..SEATS)
            .map(|seat| think(&world, seat, &mut bots[seat], true))
            .collect();
        script.add(&inputs, 1);
        world.step_players(&inputs, &mut events);
        events.clear();
        if world.waves.won >= 1 || world.waves.phase == Phase::Fallen {
            break;
        }
    }
    script
}

/// A whole Chapter II, square to dawn, four bots' inputs played again with
/// every step checked, as the farm's whole run is.
#[test]
fn a_whole_chapter_two_of_four_bots_reaches_the_dawn_with_every_step_checked() {
    let script = whole_chapter_two();
    script
        .check_input::<World>()
        .expect("every input is one a player could give");
    let tuning = Tuning { start: "chapter_two".into(), ..Tuning::default().chapter_one() };
    let run = engine::prelude::Run::<World>::new(1, tuning, script);
    let frame = goal_frame(&run, "the_dawn").expect("every step passes its check");
    assert!(frame.is_some(), "four bots did not reach Chapter II's dawn");
}

/// How a run of `seats` bots through Chapter III's crossing, seed `seed`,
/// ended: the wave, whether the lich's dawn came, how many steps a wizard
/// stood on high ground, and why it stuck if it did. With `shots`, a picture
/// of seat 0's screen as the first wave comes, as the lich rises, and every
/// `every` steps.
fn through_chapter_three(seed: u64, seats: usize, shots: Option<&str>, every: u32) -> (u32, bool, u32, Option<String>) {
    let mut world = World::new(seed, Tuning { start: "chapter_three".into(), ..tuned() });
    let mut bots: Vec<Bot> = (0..SEATS)
        .map(|seat| Bot {
            luck: (seed as u32).wrapping_mul(977) ^ (seat as u32 * 7919 + 1),
            ..Bot::default()
        })
        .collect();
    let mut events = Vec::new();
    let (mut quiet, mut high) = (0, 0);
    for step in 0..MOST_STEPS {
        let inputs: Vec<Input> = (0..SEATS)
            .map(|seat| if seat < seats { think(&world, seat, &mut bots[seat], true) } else { Input::AWAY })
            .collect();
        world.step_players(&inputs, &mut events);
        if step == 0 {
            hand_out_kit(&mut world, seats);
        }
        if let Err(problem) = world.check_invariants() {
            return (world.waves.wave, false, high, Some(problem));
        }
        let moving = events.iter().any(|event| {
            matches!(event, Event::ZombieDown { .. } | Event::Hurt { .. } | Event::Raised { .. })
        }) || world.waves.came > 0 && world.waves.to_come > 0;
        quiet = if moving { 0 } else { quiet + 1 };
        let risen = events
            .iter()
            .any(|event| matches!(event, Event::LichRose | Event::TaskSet { .. } | Event::TaskDone { .. }));
        events.clear();
        high += u32::from(world.up().any(|(seat, _)| wizards::heights::up_of(&world, seat) > 0));
        if let Some(folder) = shots {
            let first = world.waves.phase == Phase::Wave && world.waves.in_phase == 240 && world.waves.wave == 1;
            if first || risen || every > 0 && step % every == every - 1 {
                picture(&world, folder, &format!("chapter-three-bots-{seats}-seed-{seed}-step-{step:06}"));
            }
        }
        // `WATCH=30`: a line every thirty seconds of where the run is.
        let watch: u32 = std::env::var("WATCH").map_or(0, |watch| watch.parse::<u32>().unwrap() * 60);
        if watch > 0 && step % watch == 0 {
            let at: Vec<String> = (world.up())
                .map(|(seat, wizard)| {
                    let cell = world.map.cell_at(wizard.feet()).unwrap();
                    format!("{seat}@{},{} h{}", cell.col, cell.row, wizard.hearts)
                })
                .collect();
            println!(
                "{:5}s wave {} {:?} task {:?} {:.2} gates {:?} dead {} to come {} | {}",
                step / 60,
                world.waves.wave,
                world.waves.phase,
                world.objective.as_ref().map(|objective| objective.task),
                wizards::objectives::share_done(&world),
                world.objective.as_ref().map(|objective| objective.gates.clone()),
                world.zombies.len(),
                world.waves.to_come,
                at.join(" ")
            );
        }
        if let Some(why) = stuck(&world, quiet) {
            return (world.waves.wave, false, high, Some(why));
        }
        if world.waves.phase == Phase::Fallen {
            return (world.waves.wave, false, high, None);
        }
        if world.waves.phase == Phase::Dawn {
            if let Some(folder) = shots {
                picture(&world, folder, &format!("chapter-three-bots-{seats}-seed-{seed}-dawn"));
            }
            return (world.waves.wave, true, high, None);
        }
    }
    (world.waves.wave, false, high, Some("out of time".into()))
}

/// Bots of one to four, `RUNS` seeds from `SEEDS` (8 from 100), through
/// Chapter III's crossing and its tasks to the cart's dawn, printing how far each got and
/// how long a wizard held high ground, and failing on one that sticks;
/// `SHOTS`, `EVERY` and `WIZARDS` as for Chapter II, and `WATCH=30` a line
/// every thirty seconds of where a run is. `cargo test --release
/// --test balance chapter_three_by_bots -- --ignored --nocapture`.
#[test]
#[ignore]
fn chapter_three_by_bots() {
    let runs: u64 = std::env::var("RUNS").map_or(8, |runs| runs.parse().unwrap());
    let from: u64 = std::env::var("SEEDS").map_or(100, |seeds| seeds.parse().unwrap());
    let shots = std::env::var("SHOTS").ok();
    let every: u32 = std::env::var("EVERY").map_or(0, |every| every.parse::<u32>().unwrap() * 60);
    let rows: Vec<usize> = std::env::var("WIZARDS").map_or((1..=SEATS).collect(), |rows| {
        rows.split(',').map(|row| row.parse().unwrap()).collect()
    });
    let mut stuck_runs = 0;
    for seats in rows {
        let (mut dawns, mut waves, mut high) = (0, 0, 0);
        for seed in from..from + runs {
            let (wave, dawn, up, stuck) = through_chapter_three(seed, seats, shots.as_deref(), every);
            dawns += u32::from(dawn);
            waves += wave;
            high += up;
            if let Some(why) = stuck {
                stuck_runs += 1;
                println!("STUCK {seats} wizards seed {seed}: {why}");
            }
        }
        println!(
            "{seats} wizards: dawns {dawns} of {runs}; wave {:.1} on average; a wizard on high ground {:.0} s a run",
            waves as f32 / runs as f32,
            high as f32 / runs as f32 / 60.0
        );
    }
    assert_eq!(stuck_runs, 0, "{stuck_runs} runs stuck");
}

/// What one run of bots earned (`achievements.rs`): the second each was first
/// earned by any of them, and the most zombies any had burning in chains.
fn earned_in_a_run(start: &str, seed: u64, seats: usize) -> (Vec<(&'static str, u32)>, usize) {
    let mut world = World::new(seed, Tuning { start: start.into(), ..tuned() });
    let mut bots: Vec<Bot> = (0..SEATS)
        .map(|seat| Bot {
            luck: (seed as u32).wrapping_mul(977) ^ (seat as u32 * 7919 + 1),
            ..Bot::default()
        })
        .collect();
    let mut events = Vec::new();
    let (mut earned, mut chained) = (Vec::<(&'static str, u32)>::new(), 0);
    for step in 0..MOST_STEPS * 2 {
        let inputs: Vec<Input> = (0..SEATS)
            .map(|seat| if seat < seats { think(&world, seat, &mut bots[seat], true) } else { Input::AWAY })
            .collect();
        world.step_players(&inputs, &mut events);
        events.clear();
        if step == 0 {
            hand_out_kit(&mut world, seats);
        }
        for seat in 0..seats {
            chained = chained.max(wizards::achievements::burning_in_chains(&world, seat));
            for name in Earned::of(&world, seat as u32).held() {
                if !earned.iter().any(|(had, _)| *had == name) {
                    earned.push((name, step / 60));
                }
            }
        }
        let over = world.waves.phase == Phase::Dawn && world.chapter != wizards::chapters::CRYPT;
        if over || world.waves.phase == Phase::Fallen {
            break;
        }
    }
    (earned, chained)
}

/// How many runs of bots earn each achievement, and how soon: `RUNS` seeds
/// from `SEEDS` (12 from 100) of each chapter for each of `WIZARDS` (1, 2 and
/// 4), on `THREADS` threads (6). A bot tries for none of them, so one that no
/// run earns may still be easy for a player who does. `cargo test --release
/// --test balance achievements_by_bots -- --ignored --nocapture`.
#[test]
#[ignore]
fn achievements_by_bots() {
    let number = |name: &str, or: u64| std::env::var(name).map_or(or, |n| n.parse().unwrap());
    let (runs, first) = (number("RUNS", 12), number("SEEDS", 100));
    let rows = std::env::var("WIZARDS").unwrap_or("1,2,4".into());
    let rows: Vec<usize> = rows.split(',').map(|row| row.parse().expect("WIZARDS is numbers")).collect();
    let jobs: Vec<(&str, usize, u64)> = (["farm", "chapter_two", "chapter_three"].into_iter())
        .flat_map(|start| rows.iter().map(move |&seats| (start, seats)))
        .flat_map(|(start, seats)| (first..first + runs).map(move |seed| (start, seats, seed)))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..number("THREADS", 6) {
            scope.spawn(|| {
                while let Some(&(start, seats, seed)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    let (earned, chained) = earned_in_a_run(start, seed, seats);
                    done.lock().unwrap().push((start, seats, earned, chained));
                }
            });
        }
    });
    let done = done.into_inner().unwrap();
    for start in ["farm", "chapter_two", "chapter_three"] {
        for &seats in &rows {
            let these: Vec<_> = done.iter().filter(|run| run.0 == start && run.1 == seats).collect();
            let mut chained: Vec<usize> = these.iter().map(|run| run.3).collect();
            chained.sort_unstable();
            println!("{start}, {seats} wizards, {runs} runs; most burning in chains, each run: {chained:?}");
            for one in World::ACHIEVEMENTS {
                let mut at: Vec<u32> = (these.iter())
                    .flat_map(|run| run.2.iter().filter(|(name, _)| *name == one.name).map(|(_, at)| *at))
                    .collect();
                at.sort_unstable();
                if !at.is_empty() {
                    println!("  {:16} {:2} runs, the middle one at {} s", one.name, at.len(), at[at.len() / 2]);
                }
            }
        }
    }
}
