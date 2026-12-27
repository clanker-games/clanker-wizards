//! The seats and their wizards: who is here, walking, aiming, falling down and
//! being stood up.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::codex::Codex;
use crate::picks::{BOONS, Boon, Card, Took};
use crate::spells::{SLOTS, Slot};
use crate::{Event, Phase, SEATS, Spell, World, view, zombies};

/// A wizard's body: the feet, which the walls stop.
pub const WIZARD_W: i32 = 6;
pub const WIZARD_H: i32 = 4;

/// Where a spell leaves the wizard, up from the feet: the staff's top.
pub const HAND: Vec2 = vec2(0.0, -9.0);

/// Steps a cast shows the cast pose.
pub const CAST_SHOW: u32 = 10;

/// The hearts a wizard stands up with, and the steps after it when it cannot
/// be bitten.
pub const STAND_UP_HEARTS: u32 = 2;
pub const STAND_UP_GUARD: u32 = 90;

/// The dash, on Shift: `[wizard.dash]`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DashTuning {
    /// How far it goes, over how many steps.
    pub pixels: f32,
    pub steps: u32,
    /// Steps from the end of one dash before the next may start.
    pub wait: u32,
    /// Steps from its start when the wizard cannot be hurt: it dodges.
    #[serde(default)]
    pub guard: u32,
    /// The farthest, in pixels, a dash that runs into the edge of high
    /// ground carries the wizard over it to the ground below (2026-12-21).
    /// 0, as in a tuning from before it: a dash stops at an edge.
    #[serde(default)]
    pub drop: f32,
}

/// One seat of the match.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Seat {
    /// Someone plays it now: its input is not away, and has held something
    /// since it last was.
    pub here: bool,
    /// Someone has played it this match, so coming back puts them straight in.
    pub played: bool,
    /// It came in during a wave and waits for the wave to end.
    pub watching: bool,
    /// The spell on each of its buttons. They are the seat's, not the
    /// wizard's: they stay while the seat is away, whoever comes back to it,
    /// and go back to the start only when the run does.
    pub slots: [Slot; SLOTS],
    /// The ranks of each boon it holds, by [`Boon::index`].
    pub boons: [u8; BOONS],
    /// The picks it has made this run. It owes the team's level less these.
    pub picked: u32,
    /// The card it was dealt and has not taken a panel of yet. It stays the
    /// seat's through a wave, to come back at the next breather the same.
    pub card: Option<Card>,
    /// Each slot's button, held when the card went: not read until let go.
    pub latched: [bool; SLOTS],
    /// The last pick it made this run, for its teammates' HUD.
    pub took: Option<Took>,
    /// The zombies it struck down this run, for the screens at its end.
    #[serde(default)]
    pub downed: u32,
    /// The friends it stood up this run, for the same screens.
    #[serde(default)]
    pub stood_up: u32,
    /// It has played this run from wave 1, never away, and its wizard has not
    /// once gone down, for an achievement.
    #[serde(default)]
    pub never_down: bool,
    /// Its player has stood a friend up this run, and has on their last heart,
    /// for two more. Unlike `stood_up` they go with the player, so that one
    /// who takes the seat after them has their own to do.
    #[serde(default)]
    pub helped: bool,
    #[serde(default)]
    pub helped_on_last_heart: bool,
    /// Its player left in a wave while its wizard was down: coming back in
    /// that same wave, the wizard is still down where it lay.
    #[serde(default)]
    pub left_down: bool,
    /// Its codex: open on its picture or not, and the page it is on.
    #[serde(default)]
    pub codex: Codex,
    /// The mark it aims with, chosen in the codex: a preference of the seat,
    /// kept when the run starts over.
    #[serde(default)]
    pub reticle: crate::codex::Reticle,
    /// Where a gamepad's right stick points, as a way from the wizard's hand
    /// on the screen, while the stick aimed last; None while the mouse did.
    #[serde(default)]
    pub stick: Option<Vec2>,
    /// The ultimate it chose this run, if it has: one of
    /// [`Spell::ULTIMATES`], cast by its action, Q or the middle mouse
    /// button. The seat's, as its slots are.
    #[serde(default)]
    pub ultimate: Option<Spell>,
    /// The mastery of its ultimate it took when the butcher fell, kept for
    /// the run as the ultimate is.
    #[serde(default)]
    pub mastery: Option<crate::picks::Mastery>,
    /// Its fourth slot holds a spell: gained in the second act, on E.
    #[serde(default)]
    pub fourth: bool,
    /// The spells it gave up for others this run, which no card deals it
    /// again till the run starts over.
    #[serde(default)]
    pub given_up: Vec<Spell>,
    /// The slot whose square it clicked between waves, to swap with the next
    /// one it clicks.
    #[serde(default)]
    pub swap_from: Option<u8>,
    /// Whether the last press of its first slot was the left mouse button,
    /// and of its second the right: the HUD then draws the button, and
    /// otherwise names what the slot is bound to.
    #[serde(default = "by_mouse")]
    pub by_mouse: [bool; 2],
    pub wizard: Wizard,
}

/// Before a press, the first two slots are taken to be on the mouse.
fn by_mouse() -> [bool; 2] {
    [true; 2]
}

impl Default for Seat {
    fn default() -> Seat {
        Seat {
            here: false,
            played: false,
            watching: false,
            slots: Slot::START,
            boons: [0; BOONS],
            picked: 0,
            card: None,
            latched: [false; SLOTS],
            took: None,
            downed: 0,
            stood_up: 0,
            never_down: false,
            helped: false,
            helped_on_last_heart: false,
            left_down: false,
            codex: Codex::default(),
            reticle: crate::codex::Reticle::Cross,
            stick: None,
            ultimate: None,
            mastery: None,
            fourth: false,
            given_up: Vec::new(),
            swap_from: None,
            by_mouse: by_mouse(),
            wizard: Wizard::new(Vec2::ZERO, 0),
        }
    }
}

impl Seat {
    /// Its wizard is on the map.
    pub fn in_play(&self) -> bool {
        self.here && !self.watching
    }

    /// The slots it casts from: three, and the fourth once it holds a spell.
    pub fn open(&self) -> usize {
        if self.fourth { SLOTS } else { SLOTS - 1 }
    }

    /// The spells in its open slots.
    pub fn held(&self) -> Vec<crate::Spell> {
        self.slots[..self.open()].iter().map(|slot| slot.spell).collect()
    }

    /// Whether it has mastered `mastery`: the one it took, or both ways of
    /// its ultimate once the witch doctor has fallen.
    pub fn masters(&self, mastery: crate::picks::Mastery, witch_down: bool) -> bool {
        self.mastery == Some(mastery)
            || (witch_down && self.mastery.is_some() && self.ultimate == Some(mastery.ultimate()))
    }

    /// The hearts its wizard has when full: the tuning's, and its boons'.
    pub fn hearts_most(&self, tuning: &crate::Tuning, chapter: u32) -> u32 {
        let each = tuning.upgrades.heart.each;
        let more = (each * f32::from(self.boons[Boon::Heart.index()])).round() as u32;
        // From the chapter after the keep, the crypt, every wizard has
        // `[wizard] later_hearts` more (playtest, 2026-12-16: the lich was
        // hard).
        // In Chapter II the dungeon is the crypt (`chapters::role`).
        let later = if crate::chapters::role(chapter) >= tuning.wizard.later_from {
            tuning.wizard.later_hearts
        } else {
            0
        };
        tuning.wizard.hearts + more + later
    }

    /// What its walk is grown by: one, and a share for each rank of Swift
    /// feet.
    pub fn walk_share(&self, tuning: &crate::Tuning) -> f32 {
        let rank = f32::from(self.boons[Boon::SwiftFeet.index()]);
        1.0 + tuning.upgrades.swift_feet.each * rank
    }

    /// The steps its wizard stands beside a friend who is down to stand them
    /// up: the tuning's, less Steady hands' share, and one at least.
    pub fn revive_steps(&self, tuning: &crate::Tuning) -> u32 {
        let rank = f32::from(self.boons[Boon::SteadyHands.index()]);
        let share = (1.0 - tuning.upgrades.steady_hands.each * rank).max(0.0);
        ((tuning.wizard.revive_steps as f32 * share).round() as u32).max(1)
    }
}

/// A wizard.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wizard {
    pub body: Body,
    /// What a brute's bite threw it with, fading.
    #[serde(default)]
    pub knock: Vec2,
    /// Where on the map the mouse points.
    pub aim_at: Vec2,
    pub facing_left: bool,
    pub hearts: u32,
    /// Steps left when it cannot be bitten.
    pub guard: u32,
    pub down: bool,
    /// Steps a teammate has stood beside it while it is down.
    pub revive: u32,
    /// Steps until each slot may cast again.
    pub waits: [u32; SLOTS],
    /// Steps it has walked, 0 standing.
    pub walk: u32,
    /// Steps left of the cast pose.
    pub cast_show: u32,
    /// The spell it cast last, for the color of its hand.
    pub cast_spell: Spell,
    /// A ward on it, if a ward was cast on it and has hits and steps left.
    #[serde(default)]
    pub ward: Option<Ward>,
    /// Steps its player's view shakes yet, from a hurt.
    #[serde(default)]
    pub shake: u32,
    /// Steps each slot has breathed fire this breath, 0 for one that is not
    /// breathing: the breath ends at `[spells.breath] steps`.
    #[serde(default)]
    pub breath: [u32; SLOTS],
    /// Steps until its seat's ultimate may be cast again: 0, ready. A new
    /// wizard, as each chapter brings in, has it ready.
    #[serde(default)]
    pub ultimate_wait: u32,
    /// Steps left of a dash, the way it goes, and the steps until the next
    /// may start.
    #[serde(default)]
    pub dash: u32,
    #[serde(default)]
    pub dash_way: Vec2,
    #[serde(default)]
    pub dash_wait: u32,
    /// Its way down over the edge of high ground, while a dash carries it
    /// (`heights`): it lands on the ground below, guarded till it does.
    #[serde(default)]
    pub hop: Option<crate::heights::Hop>,
    /// Steps left when a dash keeps it from being hurt, apart from `guard`
    /// so that it does not blink.
    #[serde(default)]
    pub dodge: u32,
    /// Steps left quickened by a haste: it walks faster and its spells'
    /// waits run faster.
    #[serde(default)]
    pub haste: u32,
    /// Steps left pinned by a hex doll: it neither walks nor dashes.
    #[serde(default)]
    pub pinned: u32,
}

/// A ward on a wizard: what it was cast with, and what is left of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Ward {
    pub by: u32,
    /// Bites it takes yet, and steps it lasts yet.
    pub hits: u32,
    pub steps: u32,
    /// What its shatter does to the zombies within `reach`.
    pub damage: u32,
    pub reach: f32,
    pub slow_steps: u32,
    pub slow: f32,
}

impl Wizard {
    /// A wizard standing with its feet at `feet`.
    pub fn new(feet: Vec2, hearts: u32) -> Wizard {
        let x = feet.x as i32 - WIZARD_W / 2;
        let y = feet.y as i32 - WIZARD_H;
        Wizard {
            body: Body::new(x, y, WIZARD_W, WIZARD_H),
            knock: Vec2::ZERO,
            aim_at: feet + vec2(24.0, HAND.y),
            facing_left: false,
            hearts,
            guard: 0,
            down: false,
            revive: 0,
            waits: [0; SLOTS],
            walk: 0,
            cast_show: 0,
            cast_spell: Spell::Firebolt,
            ward: None,
            shake: 0,
            breath: [0; SLOTS],
            ultimate_wait: 0,
            dash: 0,
            dash_way: Vec2::ZERO,
            dash_wait: 0,
            hop: None,
            dodge: 0,
            haste: 0,
            pinned: 0,
        }
    }

    /// The bottom middle, where the sprite stands, in whole pixels.
    pub fn feet(&self) -> Vec2 {
        vec2(
            (self.body.x + self.body.w / 2) as f32,
            (self.body.y + self.body.h) as f32,
        )
    }

    /// Where it really is, with the fraction of a pixel not moved yet.
    pub fn center(&self) -> Vec2 {
        self.body.center()
    }

    /// Nothing may hurt it now: a guard after a hurt or a stand-up, or a dash.
    pub fn guarded(&self) -> bool {
        self.guard > 0 || self.dodge > 0
    }

    /// Where its spells leave from, as drawn.
    pub fn hand(&self) -> Vec2 {
        self.center() + HAND
    }

    /// The ground under the mouse: the mouse is on a figure's body, as high
    /// above its feet as the wizard's hand is above its own.
    pub fn aim_ground(&self) -> Vec2 {
        self.aim_at - HAND
    }

    /// The way it aims over the ground, a unit vector: at the mouse, or the
    /// way it faces when the mouse is on it.
    pub fn aim(&self) -> Vec2 {
        let toward = self.aim_ground() - self.center();
        if toward.length() < 0.5 {
            vec2(if self.facing_left { -1.0 } else { 1.0 }, 0.0)
        } else {
            toward.normalized()
        }
    }
}

/// Seat `seat`'s wizard comes into play at its start with full hearts.
pub fn bring_in(world: &mut World, seat: usize) {
    let cell = world.start_of(seat);
    let square = world.map.cell_rect(cell);
    let feet = vec2(square.center().x, square.bottom());
    let hearts = world.seats[seat].hearts_most(&world.tuning, world.chapter);
    let slot = &mut world.seats[seat];
    slot.here = true;
    slot.played = true;
    slot.watching = false;
    slot.left_down = false;
    slot.wizard = Wizard::new(feet, hearts);
}

/// Seats that come and go. One that goes away takes its wizard with it. One
/// that comes during a wave watches unless it played before; the rest come
/// straight in, and the watchers come in when the wave ends.
///
/// A seat comes in with its player's first input, a mouse, a stick or a key,
/// and not with one that holds nothing: a run played alone steps the seats no
/// one sits in with `Input::NONE`, not with `Input::AWAY` (2026-12-21). Once in,
/// it stays in whatever it holds, till it is away.
pub fn arrive_and_leave(world: &mut World, held: &[Input; SEATS], events: &mut Vec<Event>) {
    let in_wave = world.waves.phase == Phase::Wave;
    // Whether a wizard in play went or came: a lone wizard's lie-down is
    // then another's, and starts over.
    let mut team_changed = false;
    for (seat, input) in held.iter().enumerate() {
        let id = seat as u32;
        let slot = &world.seats[seat];
        if input.away {
            if slot.here {
                team_changed |= slot.in_play();
                let slot = &mut world.seats[seat];
                slot.left_down = in_wave && slot.in_play() && slot.wizard.down;
                slot.here = false;
                slot.watching = false;
                slot.never_down = false;
                slot.helped = false;
                slot.helped_on_last_heart = false;
                // Whoever takes the seat next opens the codex themselves.
                slot.codex = Codex::default();
                events.push(Event::Left { seat: id });
            }
            continue;
        }
        if !slot.here && *input == Input::NONE {
            continue;
        }
        if !slot.here {
            if in_wave && !slot.played {
                let slot = &mut world.seats[seat];
                slot.here = true;
                slot.watching = true;
                events.push(Event::Watching { seat: id });
            } else if in_wave && slot.left_down {
                // Back in the wave it left lying down: still down, where it lay.
                let slot = &mut world.seats[seat];
                slot.here = true;
                slot.watching = false;
                slot.left_down = false;
                slot.wizard.revive = 0;
                team_changed = true;
                events.push(Event::Joined {
                    seat: id,
                    heard: true,
                });
            } else {
                bring_in(world, seat);
                team_changed = true;
                let heard = world.tick > 1;
                events.push(Event::Joined { seat: id, heard });
            }
        } else if slot.watching && !in_wave {
            bring_in(world, seat);
            team_changed = true;
            events.push(Event::Joined {
                seat: id,
                heard: false,
            });
        }
    }
    if team_changed {
        world.waves.lone_down = 0;
    }
}

/// Every wizard in play walks, dashes and aims.
pub fn step(world: &mut World, held: &[Input; SEATS], events: &mut Vec<Event>) {
    let tuning = world.tuning.wizard.clone();
    let bounds = world.bounds();
    // The way on is shut till the chapter's waves are held: no wizard walks
    // into it.
    let shut: Vec<Rect> = if crate::chapters::way_open(world) {
        Vec::new()
    } else {
        crate::chapters::way_cells(world)
            .into_iter()
            .map(|cell| world.map.cell_rect(cell))
            .collect()
    };
    for (seat, &input) in held.iter().enumerate() {
        if !world.seats[seat].in_play() {
            continue;
        }
        // The pointer was read off the frame drawn before this step.
        let camera = view::camera_of(world, seat);
        let prev = world.prev[seat];
        let walk_share = world.seats[seat].walk_share(&world.tuning);
        // One who reads the codex stands where it is, and its aim stays: the
        // mouse is on the page.
        let reading = crate::codex::open(world, seat);
        let haste = world.tuning.spells.haste.clone();
        let wizard = &mut world.seats[seat].wizard;
        // Hasted, a wait runs a step more every `every` steps.
        let quick = wizard.haste > 0 && haste.every > 0 && wizard.haste.is_multiple_of(haste.every);
        let tick = if quick { 2 } else { 1 };
        for wait in &mut wizard.waits {
            *wait = wait.saturating_sub(tick);
        }
        wizard.haste = wizard.haste.saturating_sub(1);
        let walk_share = if wizard.haste > 0 {
            walk_share * (1.0 + haste.speed)
        } else {
            walk_share
        };
        wizard.ultimate_wait = wizard.ultimate_wait.saturating_sub(1);
        wizard.dash_wait = wizard.dash_wait.saturating_sub(1);
        wizard.guard = wizard.guard.saturating_sub(1);
        wizard.dodge = wizard.dodge.saturating_sub(1);
        wizard.pinned = wizard.pinned.saturating_sub(1);
        // After the camera was read for the pointer: the view drawn before
        // this step shook as much as the camera above did.
        wizard.shake = wizard.shake.saturating_sub(1);
        if let Some(ward) = wizard.ward.as_mut() {
            ward.steps = ward.steps.saturating_sub(1);
            if ward.steps == 0 || wizard.down {
                wizard.ward = None;
            }
        }
        wizard.cast_show = wizard.cast_show.saturating_sub(1);
        if let Some((x, y)) = input.pointer.filter(|_| !reading) {
            wizard.aim_at = camera + vec2(x as f32, y as f32);
        }
        let before = wizard.body;
        // Over an edge it goes straight to where it lands, whatever else:
        // nothing throws it on the way, and nothing hurts it.
        if let Some(mut hop) = wizard.hop {
            let landed = hop.advance(&mut wizard.body);
            wizard.knock = Vec2::ZERO;
            wizard.dodge = wizard.dodge.max(1);
            wizard.walk = wizard.walk.saturating_add(1);
            wizard.hop = (!landed).then_some(hop);
            if landed {
                wizard.dash = 0;
                wizard.dash_wait = tuning.dash.wait;
            }
            continue;
        }
        if wizard.knock != Vec2::ZERO {
            world.map.move_body(&mut wizard.body, wizard.knock * DT);
            keep_inside(&mut wizard.body, bounds);
            wizard.knock *= zombies::KNOCK_KEEP;
            if wizard.knock.length() < 1.0 {
                wizard.knock = Vec2::ZERO;
            }
        }
        if wizard.down {
            wizard.walk = 0;
            wizard.dash = 0;
            wizard.dodge = 0;
            wizard.pinned = 0;
            continue;
        }
        // Pinned by a doll, it stands where it is and may still cast.
        if wizard.pinned > 0 {
            wizard.walk = 0;
            wizard.body.rem = Vec2::ZERO;
            let toward = wizard.aim_at.x - wizard.center().x;
            if toward.abs() >= 1.0 {
                wizard.facing_left = toward < 0.0;
            }
            continue;
        }

        // A press of Shift dashes, when the last dash's wait is over: toward
        // where the keys walk, or standing, where it aims.
        let pressed = input.shift && (!prev.shift || prev.away);
        if pressed && !reading && wizard.dash == 0 && wizard.dash_wait == 0 {
            let walking = vec2(input.axis_x(), input.axis_y());
            wizard.dash_way = if walking == Vec2::ZERO {
                wizard.aim()
            } else {
                walking.normalized()
            };
            wizard.dash = tuning.dash.steps.max(1);
            wizard.dodge = wizard.dodge.max(tuning.dash.guard);
            events.push(Event::Dashed { by: seat as u32 });
        }
        if wizard.dash > 0 {
            let each = tuning.dash.pixels / tuning.dash.steps.max(1) as f32;
            let moved = world.map.move_body(&mut wizard.body, wizard.dash_way * each);
            keep_inside(&mut wizard.body, bounds);
            if shut.iter().any(|cell| cell.overlaps(wizard.body.rect())) {
                wizard.body = before;
            }
            // Stopped by the edge of the high ground it stands on, it goes
            // on over it and down, never up.
            if moved.hit()
                && let Some(to) = crate::heights::drop_from(
                    &world.map,
                    &wizard.body,
                    wizard.dash_way,
                    tuning.dash.drop,
                    bounds,
                )
            {
                let land = Rect::new(to.x, to.y, wizard.body.w as f32, wizard.body.h as f32);
                if !shut.iter().any(|cell| cell.overlaps(land)) {
                    wizard.hop = Some(crate::heights::Hop::down(&wizard.body, to, each));
                    wizard.dodge = wizard.dodge.max(1);
                    wizard.walk = wizard.walk.saturating_add(1);
                    continue;
                }
            }
            wizard.dash -= 1;
            wizard.walk = wizard.walk.saturating_add(1);
            if wizard.dash == 0 {
                wizard.dash_wait = tuning.dash.wait;
                // Walking after starts on whole pixels, its axes in step.
                wizard.body.rem = Vec2::ZERO;
            }
            continue;
        }

        // On a diagonal both axes move at one speed, so the pixel steps of x
        // and y line up only if their fractions do: line them up as it starts.
        let (x, y) = if reading {
            // With no fraction of a pixel kept, a diagonal held as the codex
            // shuts starts with its axes in step, as one newly pressed does.
            wizard.body.rem = Vec2::ZERO;
            (0.0, 0.0)
        } else {
            (input.axis_x(), input.axis_y())
        };
        let diagonal = x != 0.0 && y != 0.0;
        let was_diagonal = prev.axis_x() != 0.0 && prev.axis_y() != 0.0 && !prev.away;
        let water = zombies::wade_share(&world.map, wizard.feet(), &world.tuning.chapters);
        let speed = walk_share
            * water
            * if diagonal {
                tuning.diagonal
            } else {
                tuning.speed
            };
        if diagonal && !was_diagonal {
            wizard.body.rem.y = wizard.body.rem.x * x * y;
        }
        world
            .map
            .move_body(&mut wizard.body, vec2(x, y) * speed * DT);
        keep_inside(&mut wizard.body, bounds);
        if shut.iter().any(|cell| cell.overlaps(wizard.body.rect())) {
            wizard.body = before;
        }
        wizard.walk = if x == 0.0 && y == 0.0 {
            0
        } else {
            wizard.walk.saturating_add(1)
        };
        let toward = wizard.aim_at.x - wizard.center().x;
        if toward.abs() >= 1.0 {
            wizard.facing_left = toward < 0.0;
        } else if x != 0.0 {
            wizard.facing_left = x < 0.0;
        }
    }
}

/// Holds a body inside `bounds`, the map. Off the map nothing is solid, so the
/// gates in the hedge, open for the zombies to come in, would let a wizard walk
/// out: at the edge it stops as at a wall, and the fraction of that axis is
/// dropped.
pub fn keep_inside(body: &mut Body, bounds: Rect) {
    let (left, top) = (bounds.x as i32, bounds.y as i32);
    let right = bounds.right() as i32 - body.w;
    let bottom = bounds.bottom() as i32 - body.h;
    if !(left..=right).contains(&body.x) {
        body.x = body.x.clamp(left, right);
        body.rem.x = 0.0;
    }
    if !(top..=bottom).contains(&body.y) {
        body.y = body.y.clamp(top, bottom);
        body.rem.y = 0.0;
    }
}

/// The steps a wizard down at `at` takes to stand up with the teammates who
/// are up beside it now: the fewest of theirs, so one with Steady hands
/// stands it up sooner. None when nobody up is near.
pub fn stand_up_steps(world: &World, at: Vec2) -> Option<u32> {
    let reach = world.tuning.wizard.revive_reach;
    world
        .up()
        .filter(|(_, wizard)| wizard.center().distance(at) <= reach)
        .map(|(seat, _)| world.seats[seat].revive_steps(&world.tuning))
        .min()
}

/// A wizard that is down stands up once a teammate who is up has stood beside
/// it long enough ([`stand_up_steps`]). Stepping away starts it over.
pub fn revive(world: &mut World, events: &mut Vec<Event>) {
    let tuning = world.tuning.wizard.clone();
    let needs: Vec<Option<u32>> = (0..SEATS)
        .map(|seat| {
            let slot = &world.seats[seat];
            if slot.in_play() && slot.wizard.down {
                stand_up_steps(world, slot.wizard.center())
            } else {
                None
            }
        })
        .collect();
    // Who was up before anyone stood up this step: a friend stood up beside
    // another in the same step did not help it.
    let was_up: Vec<usize> = world.up().map(|(seat, _)| seat).collect();
    for (seat, need) in needs.into_iter().enumerate() {
        let slot = &mut world.seats[seat];
        if !slot.in_play() || !slot.wizard.down {
            continue;
        }
        let wizard = &mut slot.wizard;
        let Some(steps) = need else {
            wizard.revive = 0;
            continue;
        };
        wizard.revive += 1;
        if wizard.revive >= steps {
            wizard.down = false;
            wizard.revive = 0;
            wizard.hearts = STAND_UP_HEARTS.min(tuning.hearts.max(1));
            wizard.guard = STAND_UP_GUARD;
            let at = wizard.center();
            world.waves.revives += 1;
            events.push(Event::Revived { on: seat as u32 });
            // Each friend up beside it has a stand-up to its name.
            let helpers: Vec<usize> = world
                .up()
                .filter(|(helper, friend)| {
                    was_up.contains(helper) && friend.center().distance(at) <= tuning.revive_reach
                })
                .map(|(helper, _)| helper)
                .collect();
            for helper in helpers {
                let helper = &mut world.seats[helper];
                helper.stood_up += 1;
                helper.helped = true;
                helper.helped_on_last_heart |= helper.wizard.hearts == 1;
            }
        }
    }
}
