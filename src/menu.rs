//! The menu Esc opens (the engine's A201), as the owner picked it on
//! 2026-12-24: the spellbook. The menu is the left page of an open book, in the
//! game's own font, and the run so far is the right one.

use engine::prelude::*;

use crate::codex::Reticle;
use crate::waves::Phase;
use crate::{SLOTS, World, chapters, controls};

const PAPER: Color = Color::hex(0xe2d3ac);
const SHADE: Color = Color::hex(0xd3c196);
const FOLD: Color = Color::hex(0xb99f6d);
const LEATHER: Color = Color::hex(0x80553a);
const WRITTEN: Color = Color::hex(0x6d5436);
const DARK: Color = Color::hex(0x2a1a12);
const RED: Color = Color::hex(0x7e2a22);
const RIBBON: Color = Color::hex(0xb0362a);
const MARKED: Color = Color::hex(0xcdb886);

/// The two pages of the book, and the cover seen round them.
pub const LEFT: Rect = Rect::new(16.0, 18.0, 144.0, 128.0);
pub const RIGHT: Rect = Rect::new(160.0, 18.0, 144.0, 128.0);
const COVER: f32 = 2.0;

/// The left and right ends of the run's lines, and from one to the next.
const LINES: (f32, f32) = (173.0, 294.0);
const LINE: f32 = 11.0;
const TOP: f32 = 29.0;

/// The letters of a line of the left page.
const COLS: usize = 15;

/// The book's colors, for the title screen and the controls, and where the
/// rows are on its left page.
pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Pixel,
    back: 0xe2d3ac,
    row: 0xd9c89e,
    chosen: 0xcdb886,
    edge: 0xb0362a,
    ink: 0x2a1a12,
    dim: 0x6d5436,
    warn: 0x7e2a22,
    rows: Some(MenuRows { at: (26.0, 46.0), wide: 123.0, pitch: 14.0, gap: 0.0, foot: 124.0 }),
};

/// The reticles the menu's row turns through, and the seat's own.
pub fn reticles(world: &World, seat: usize) -> MenuValues {
    let own = world.seats.get(seat).map_or(Reticle::Cross, |own| own.reticle);
    MenuValues {
        of: Reticle::ALL.iter().map(|one| one.name().to_string()).collect(),
        at: Reticle::ALL.iter().position(|one| *one == own).unwrap_or(0),
    }
}

/// What the right page says of the run: a name and what it is at, a line each.
pub fn run_lines(world: &World, seat: usize) -> Vec<(String, String)> {
    let waves = &world.waves;
    let line = |name: &str, at: String| (name.to_string(), at);
    let mut lines = match waves.phase {
        Phase::Lead | Phase::Breather => vec![line("NEXT WAVE", (waves.wave + 1).to_string())],
        _ => {
            let left = waves.to_come as usize + world.zombies.len();
            vec![line("WAVE", waves.wave.to_string()), line("LEFT", left.to_string())]
        }
    };
    let Some(own) = world.seats.get(seat) else {
        return lines;
    };
    // The fourth spell is the second act's, once it is chosen.
    let slots = if chapters::in_act_two(world) && own.fourth { SLOTS } else { SLOTS - 1 };
    for (slot, mark) in own.slots.iter().zip(controls::MARKS).take(slots) {
        lines.push(line(mark, slot.spell.name().to_string()));
    }
    if let Some(ultimate) = own.ultimate {
        lines.push(line(controls::ULT_MARK, ultimate.name().to_string()));
    }
    lines
}

/// `text` in lines of `cols` letters at most, cut between words.
fn wrapped(text: &str, cols: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.len() + 1 + word.len() <= cols => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

fn book(d: &mut DrawList) {
    let (left, right) = (LEFT, RIGHT);
    let around = Rect::new(
        left.x - COVER,
        left.y - COVER,
        left.w + right.w + COVER * 2.0,
        left.h + COVER * 2.0,
    );
    d.rect(around, LEATHER);
    d.rect(left, PAPER);
    d.rect(right, PAPER);
    // The pages sink into the fold.
    d.rect(Rect::new(right.x - 7.0, left.y, 14.0, left.h), SHADE);
    d.rect(Rect::new(right.x - 2.0, left.y, 4.0, left.h), FOLD);
}

pub fn draw(world: &World, seat: usize, menu: &MenuView, d: &mut DrawList) {
    book(d);
    // A title of two lines goes up a line, to end over the rows as one does.
    let title = wrapped(&menu.title.to_uppercase(), COLS);
    let from = if title.len() > 1 { TOP - 5.0 } else { TOP };
    for (at, line) in title.iter().take(2).enumerate() {
        d.text(vec2(28.0, from + at as f32 * 9.0), line.as_str(), RED);
    }
    let mut foot = TOP;
    for row in &menu.rows {
        let [x, y, w, h] = row.at;
        foot = y + h;
        let words = y + ((h - 8.0) / 2.0).floor();
        if row.chosen {
            d.rect(Rect::new(x, y, w, h), MARKED);
            d.rect(Rect::new(x - 5.0, words + 2.0, 4.0, 4.0), RIBBON);
        }
        let ink = if row.chosen { DARK } else { WRITTEN };
        d.text(vec2(x + 4.0, words), row.words.to_uppercase(), ink);
        if let Some(value) = &row.value {
            let value = format!("<{}>", value.to_uppercase());
            let at = x + w - 2.0 - value.len() as f32 * 8.0;
            d.text(vec2(at, words), value, ink);
        }
    }
    if let Some((note, _)) = &menu.note {
        for (at, line) in wrapped(&note.to_uppercase(), COLS).iter().take(2).enumerate() {
            d.text(vec2(28.0, foot + 3.0 + at as f32 * 9.0), line.as_str(), RED);
        }
    }

    d.text(vec2(LINES.0, TOP), "YOUR RUN", RED);
    for (at, (name, value)) in run_lines(world, seat).into_iter().enumerate() {
        let y = 46.0 + at as f32 * LINE;
        d.text(vec2(LINES.0, y), name, WRITTEN);
        let x = LINES.1 - value.len() as f32 * 8.0 + 1.0;
        d.text(vec2(x, y), value, DARK);
    }
}
