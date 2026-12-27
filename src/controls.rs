//! The game's own actions and the gamepad's aim (the engine's A180).
//!
//! The seven buttons of the controller walk (`left`, `right`, `up`, `down`),
//! cast the third slot (`a`, Space or Z, a pad's A) and open the codex
//! (`start`, a pad's Start). Everything else a wizard does is an action of
//! the game's, which the player may bind to another key on the engine's
//! `Controls` page: the first two slots on the mouse's buttons or a pad's
//! triggers, the fourth slot on E, the ultimate on Q, the codex on Enter or a
//! pad's Y, and the reticle, which has no key and is chosen from the menu. The
//! dash stays Shift (A94), which a pad holds with X (A156).
//!
//! A gamepad aims with its right stick (`Game::AIM`). While it leans, the
//! wizard aims along it, as far from its hand as the stick leans; let go, the
//! aim stays where it was beside the wizard. With a card up, the codex open
//! or between waves, when the slots' squares may be swapped, the stick moves
//! a cursor over the screen instead, and the first slot's button, a pad's
//! right trigger, clicks. Either way the stick's point is
//! written into the seat's `pointer` before anything reads it, so every
//! system that reads the mouse reads the stick as well.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::view::{CANVAS_H, CANVAS_W};
use crate::{SEATS, World};

/// The game's actions, in the order a replay lists them by: a new one goes
/// at the end, so a route or a replay kept before means what it meant.
pub const ACTIONS: &[Action] = &[
    Action::new("ult", "Ultimate")
        .key(Bind::Q)
        .key(Bind::MouseMiddle)
        .pad(Bind::PadRB),
    Action::new("slot_4", "Fourth spell")
        .key(Bind::E)
        .key(Bind::Digit1)
        .pad(Bind::PadLB),
    Action::new("slot_1", "First spell")
        .key(Bind::MouseLeft)
        .pad(Bind::PadRT),
    Action::new("slot_2", "Second spell")
        .key(Bind::MouseRight)
        .pad(Bind::PadLT),
    Action::new("codex", "Codex")
        .key(Bind::Enter)
        .key(Bind::Tab)
        .pad(Bind::PadNorth),
    Action::new("reticle", "Reticle").menu(),
    Action::new("ready", "Ready up")
        .key(Bind::R)
        .pad(Bind::PadEast),
];

/// The ultimate: Q or the middle mouse button, a pad's right shoulder.
pub const ULT: Act = Act::of(ACTIONS, "ult");
/// The first slot: the left mouse button, a pad's right trigger. It is also
/// the click on a card's panel and a page of the codex.
pub const SLOT_1: Act = Act::of(ACTIONS, "slot_1");
/// The second slot: the right mouse button, a pad's left trigger.
pub const SLOT_2: Act = Act::of(ACTIONS, "slot_2");
/// The fourth slot of the second act: E or the digit 1, a pad's left
/// shoulder.
pub const SLOT_4: Act = Act::of(ACTIONS, "slot_4");
/// The codex: Enter or Tab, a pad's Y. The menu Esc opens has it too, as a
/// page read while the game is paused (`World::PAGES`).
pub const CODEX: Act = Act::of(ACTIONS, "codex");
/// The next of the three reticles: from the menu Esc opens.
pub const RETICLE: Act = Act::of(ACTIONS, "reticle");

/// Ready up between waves (playtest, 2026-12-20): R, a pad's B. Once every
/// wizard in play has, the next wave comes at once.
pub const READY: Act = Act::of(ACTIONS, "ready");

/// A player who is at their seat and does nothing: a key held that the game
/// never reads. `Input::NONE` is a seat no one may be sitting in, which does
/// not come into play (`wizards::arrive_and_leave`), so a test or a bot with
/// a wizard standing idle holds this for it.
pub const IDLE: Input = Input {
    digit_9: true,
    ..Input::NONE
};

/// Each slot's button as a mark, which the window names for the device in
/// hand: `LMB` or `RT`, and so on.
pub const MARKS: [&str; crate::SLOTS] = ["{slot_1}", "{slot_2}", buttons::A, "{slot_4}"];

/// The ultimate's button as a mark.
pub const ULT_MARK: &str = "{ult}";

/// The ready button as a mark.
pub const READY_MARK: &str = "{ready}";

/// The codex's button as a mark.
pub const CODEX_MARK: &str = "{codex}";

/// The glyphs `text` shows, its marks named: the same at the keyboard and on
/// a pad, each mark being as wide as the longer of its two names.
pub fn shown_len(text: &str) -> usize {
    buttons::Names::begin(ACTIONS, buttons::Device::Keyboard).shown_len(text)
}

/// Whether `input` holds the click on a card or a page: the left mouse
/// button, or the first slot's button wherever it is bound.
pub fn clicks(input: &Input) -> bool {
    input.mouse_left || input.held(SLOT_1)
}

/// How the gamepad's right stick aims: `[wizard.stick]`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StickTuning {
    /// How far from the hand the aim is, in pixels, at the least lean that
    /// counts and at the whole throw: a lobbed spell lands there.
    pub near: f32,
    pub far: f32,
    /// How fast the stick moves the cursor over a card, the codex or the
    /// slots' squares between waves, in pixels a second at the whole throw.
    pub cursor: f32,
}

/// Each seat's stick, before anything else reads the input: the mouse moved
/// or clicked puts the seat back on the mouse, and the stick leaning puts it
/// on the stick. A seat on the stick has its `pointer` written where the
/// stick points, so the step reads it as it reads the mouse.
pub fn read_sticks(world: &mut World, held: &mut [Input; SEATS]) {
    let tuning = world.tuning.wizard.stick.clone();
    for (seat, input) in held.iter_mut().enumerate() {
        let prev = world.prev[seat];
        if input.away || !world.seats[seat].here {
            world.seats[seat].stick = None;
            continue;
        }
        let pressed = input.newly_pressed(&prev);
        let moved = input.pointer.is_some() && input.pointer != prev.pointer && !prev.away;
        if moved || pressed.mouse_left || pressed.mouse_right || pressed.mouse_middle {
            world.seats[seat].stick = None;
        }
        // Where the hand is on the seat's screen, the stick's point being
        // kept as a way from it.
        let camera = crate::view::camera_of(world, seat);
        let hand = world.seats[seat].wizard.hand() - camera;
        // Over a card, a page or the slots' squares between waves, a cursor.
        let cursor = crate::picks::card_up(world, seat)
            || crate::codex::open(world, seat)
            || crate::picks::may_swap(world, seat);
        let lean = input.aim_dir().map(|(x, y)| vec2(x, y));
        let stick = &mut world.seats[seat].stick;
        if let Some(lean) = lean {
            let length = lean.length().min(1.0);
            let way = lean.normalized();
            let from = stick.unwrap_or(Vec2::ZERO);
            *stick = Some(if cursor {
                from + way * (tuning.cursor * length * DT)
            } else {
                way * (tuning.near + (tuning.far - tuning.near) * length)
            });
        }
        let Some(offset) = *stick else {
            continue;
        };
        // Kept to the canvas, as a mouse's pointer is.
        let at = hand + offset;
        let at = vec2(at.x.clamp(0.0, CANVAS_W - 1.0), at.y.clamp(0.0, CANVAS_H - 1.0));
        *stick = Some(at - hand);
        input.pointer = Some((at.x.round() as i32, at.y.round() as i32));
    }
}

/// Each seat's first two slots, on the mouse or not, by its last press of
/// each: the game is not told what a player binds, but a click that casts
/// holds the mouse's button too.
pub fn read_mouse(world: &mut World, held: &[Input; SEATS]) {
    for (seat, input) in held.iter().enumerate() {
        let prev = world.prev[seat];
        if input.away || !world.seats[seat].here {
            continue;
        }
        let clicks = [(SLOT_1, input.mouse_left), (SLOT_2, input.mouse_right)];
        for (slot, (act, clicked)) in clicks.into_iter().enumerate() {
            if input.held(act) && !prev.held(act) {
                world.seats[seat].by_mouse[slot] = clicked;
            }
        }
    }
}

/// Where seat `seat`'s stick points on its screen, while the stick aimed
/// last: its reticle is drawn there.
pub fn stick_pointer(world: &World, seat: usize) -> Option<(i32, i32)> {
    let slot = world.seats.get(seat)?;
    let offset = slot.stick?;
    let at = slot.wizard.hand() - crate::view::camera_of(world, seat) + offset;
    let at = vec2(at.x.clamp(0.0, CANVAS_W - 1.0), at.y.clamp(0.0, CANVAS_H - 1.0));
    Some((at.x.round() as i32, at.y.round() as i32))
}

/// Every seat that chose the reticle from the menu has the next of the three.
pub fn next_reticle(world: &mut World, held: &[Input; SEATS]) {
    for (seat, input) in held.iter().enumerate() {
        let prev = world.prev[seat];
        if prev.away || !world.seats[seat].here {
            continue;
        }
        if input.newly_pressed(&prev).held(RETICLE) {
            let slot = &mut world.seats[seat];
            slot.reticle = slot.reticle.next();
        }
    }
}

/// Has `input` hold action `act`, or not: for bots and tests.
pub fn set(input: &mut Input, act: Act, held: bool) {
    if held {
        input.actions |= act.bit();
    } else {
        input.actions &= !act.bit();
    }
}

/// The bit of action `act` if `held`, for an `Input`'s `actions`.
pub const fn on(act: Act, held: bool) -> u32 {
    if held { act.bit() } else { 0 }
}
