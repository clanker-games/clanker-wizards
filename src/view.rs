//! The frame each seat sees: the farm at dusk around its own wizard, the
//! figures, the lights, the spells' glow, and the HUD.
//!
//! The frame's order is fixed (AGENTS.md): map, shadows, figures, lights, glow
//! layer, HUD.

use engine::prelude::*;

use crate::spells::BlastKind;
use crate::wizards::{HAND, Wizard};
use crate::{Phase, SEATS, Spell, World};

pub const CANVAS_W: f32 = 320.0;
pub const CANVAS_H: f32 = 180.0;

/// Each seat's wizard sprite, and its robe's color, dark and light.
pub const ROBES: [&str; SEATS] = [
    "wizard_crimson",
    "wizard_azure",
    "wizard_violet",
    "wizard_ochre",
];
pub const ROBE_COLORS: [Color; SEATS] = [
    Color::hex(0xc8524a),
    Color::hex(0x5c9adf),
    Color::hex(0x9a62d0),
    Color::hex(0xe0b040),
];

/// The wizard's frames: standing, four of a walk, casting, down.
pub const STAND: u32 = 0;
pub const WALK: [u32; 4] = [1, 2, 3, 4];
pub const CAST: u32 = 5;
pub const BREATHE: u32 = 6;
pub const WALK_STEPS: u32 = 7;
pub const SHAMBLE_STEPS: u32 = 14;

/// The glow colors of each spell, darkest to brightest.
pub const FIRE: [Color; 4] = [
    Color::hex(0xc0301a),
    Color::hex(0xff7a1e),
    Color::hex(0xffc24a),
    Color::hex(0xfff2b0),
];
pub const FROST: [Color; 4] = [
    Color::hex(0x2a6cd8),
    Color::hex(0x5cc8ff),
    Color::hex(0xbff4ff),
    Color::hex(0xffffff),
];
pub const ARCANE: [Color; 4] = [
    Color::hex(0x4a1aa8),
    Color::hex(0x9a3cff),
    Color::hex(0xe07bff),
    Color::hex(0xffd6ff),
];

pub const TORCH_LIGHT: Color = Color::hex(0xff9a3c);
pub const STAFF_LIGHT: Color = Color::hex(0x9a8cb8);
pub const INK: Color = Color::hex(0x140f1f);
pub const BONE: Color = Color::hex(0xefe6cf);
pub const HEART: Color = Color::hex(0xc8524a);
pub const HEART_GONE: Color = Color::hex(0x3e3d57);
pub const DIM: Color = Color::hex(0x636381);

/// The bar of keys at the bottom.
pub const BAR: HintBar = HintBar::new(Rect::new(0.0, 169.0, 320.0, 11.0));

/// The top-left of the canvas on the map for `seat`: its own wizard in the
/// middle, or the first wizard in play while it has none, kept to the map and
/// to whole pixels so nothing on screen shimmers as the camera moves.
pub fn camera_of(world: &World, seat: usize) -> Vec2 {
    let own = &world.seats[seat.min(SEATS - 1)];
    let follow = if own.in_play() {
        Some(own.wizard.center())
    } else {
        world.in_play().next().map(|(_, seat)| seat.wizard.center())
    };
    let bounds = world.bounds();
    let middle = follow.unwrap_or(bounds.center());
    let x = (middle.x - CANVAS_W / 2.0).clamp(bounds.x, bounds.right() - CANVAS_W);
    let y = (middle.y - CANVAS_H / 2.0).clamp(bounds.y, bounds.bottom() - CANVAS_H);
    vec2(x.round(), y.round())
}

enum Figure {
    Wizard(usize),
    Zombie(usize),
    Torch(usize),
}

fn wizard_frame(wizard: &Wizard) -> u32 {
    if wizard.down {
        BREATHE
    } else if wizard.cast_show > 0 {
        CAST
    } else if wizard.walk == 0 {
        STAND
    } else {
        WALK[((wizard.walk - 1) / WALK_STEPS) as usize % WALK.len()]
    }
}

pub fn draw(world: &World, seat: usize, d: &mut DrawList) {
    let tick = world.tick;
    let flight = world.tuning.spells.frost.flight;
    let torches: Vec<Cell> = world.map.spawns_of("torch").collect();
    d.clear(world.tuning.bg_color);
    d.camera(camera_of(world, seat));
    d.tiles(&world.map).tag("farm", 0);

    // Shadows on the ground: a step darker along each ramp.
    let shadow = Color::BLACK;
    for (index, slot) in world.in_play() {
        let feet = slot.wizard.feet();
        d.ellipse(feet - vec2(0.0, 1.0), 4.0, 2.0, shadow)
            .blend(Blend::Darker)
            .tag("shadow", index as u32);
    }
    for zombie in &world.zombies {
        d.ellipse(zombie.feet() - vec2(0.0, 1.0), 4.0, 2.0, shadow)
            .blend(Blend::Darker)
            .tag("shadow", zombie.id);
    }
    for orb in &world.orbs {
        d.ellipse(orb.ground(flight), 2.0, 1.0, shadow)
            .blend(Blend::Darker)
            .tag("shadow", orb.id);
    }

    // The figures, the farther up the map first.
    let mut figures: Vec<(f32, u32, Figure)> = Vec::new();
    for (index, slot) in world.in_play() {
        figures.push((slot.wizard.feet().y, index as u32, Figure::Wizard(index)));
    }
    for (index, zombie) in world.zombies.iter().enumerate() {
        figures.push((zombie.feet().y, zombie.id + 100, Figure::Zombie(index)));
    }
    for (index, cell) in torches.iter().enumerate() {
        let y = world.map.cell_rect(*cell).bottom();
        figures.push((y, index as u32, Figure::Torch(index)));
    }
    figures.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (_, _, figure) in &figures {
        match *figure {
            Figure::Wizard(index) => {
                let wizard = &world.seats[index].wizard;
                // A guarded wizard blinks.
                if wizard.guard > 0 && !wizard.down && (wizard.guard / 4) % 2 == 1 {
                    continue;
                }
                // One who is down lies on its side.
                let turn = if wizard.down {
                    std::f32::consts::FRAC_PI_2
                } else {
                    0.0
                };
                d.sprite(ROBES[index], wizard.feet())
                    .frame(wizard_frame(wizard))
                    .flip_x(wizard.facing_left)
                    .rotate(turn)
                    .tag("wizard", index as u32);
            }
            Figure::Zombie(index) => {
                let zombie = &world.zombies[index];
                let frame = (zombie.walk / SHAMBLE_STEPS) % 2;
                d.sprite("walker", zombie.feet())
                    .frame(frame)
                    .flip_x(zombie.facing_left)
                    .tag("zombie", zombie.id);
                if zombie.flash > 0 {
                    d.sprite("walker", zombie.feet())
                        .frame(frame)
                        .flip_x(zombie.facing_left)
                        .blend(Blend::Lighter);
                }
            }
            Figure::Torch(index) => {
                let square = world.map.cell_rect(torches[index]);
                let foot = vec2(square.center().x, square.bottom());
                d.sprite("torch", foot)
                    .frame((tick / 9 + index as u32) % 2)
                    .tag("torch", index as u32);
            }
        }
    }

    // The bar of a stand-up over a wizard who is down.
    let revive_steps = world.tuning.wizard.revive_steps.max(1);
    for (index, slot) in world.in_play() {
        let wizard = &slot.wizard;
        if !wizard.down {
            continue;
        }
        let top = wizard.feet() - vec2(6.0, 20.0);
        d.rect(Rect::new(top.x, top.y, 12.0, 3.0), INK)
            .tag("revive", index as u32);
        let filled = 12.0 * wizard.revive as f32 / revive_steps as f32;
        if filled >= 1.0 {
            d.rect(Rect::new(top.x, top.y + 1.0, filled.floor(), 1.0), BONE)
                .tag("revive", index as u32);
        }
    }

    // Dusk, and what lights it.
    d.lights(world.tuning.ambient);
    for (index, cell) in torches.iter().enumerate() {
        let center = world.map.cell_rect(*cell).center() - vec2(0.0, 3.0);
        let flicker = [0.0, 3.0, 1.0, 4.0][((tick / 7 + index as u32 * 3) % 4) as usize];
        d.light(center, 62.0 + flicker, TORCH_LIGHT)
            .bands(5)
            .dither()
            .shadows(&world.map)
            .tag("torch_light", index as u32);
    }
    for (index, slot) in world.in_play() {
        let wizard = &slot.wizard;
        let radius = if wizard.down { 18.0 } else { 34.0 };
        d.light(wizard.hand(), radius, STAFF_LIGHT)
            .bands(5)
            .dither()
            .shadows(&world.map)
            .tag("staff_light", index as u32);
    }
    for bolt in &world.bolts {
        d.light(bolt.pos + HAND, 26.0, FIRE[1]).bands(4).tag("bolt_light", bolt.id);
    }
    for orb in &world.orbs {
        d.light(orb.pos(flight), 20.0, FROST[1]).bands(4).tag("orb_light", orb.id);
    }
    for (index, blast) in world.blasts.iter().enumerate() {
        let left = 1.0 - blast.age as f32 / crate::spells::BLAST_LIFE as f32;
        let color = match blast.kind {
            BlastKind::Fire => FIRE[2],
            BlastKind::Frost => FROST[2],
            BlastKind::Arcane => ARCANE[2],
        };
        d.light(blast.pos, (blast.reach * 2.0 + 10.0) * left.max(0.2), color)
            .bands(4)
            .tag("blast_light", index as u32);
    }

    // The spells' glow, drawn bright over the dusk.
    d.layer();
    for bolt in &world.bolts {
        let at = bolt.pos + HAND;
        let tail = at - bolt.vel.normalized() * 5.0;
        d.line(tail, at, FIRE[1]).tag("bolt", bolt.id);
        d.circle(at, 1.5, FIRE[3]).tag("bolt", bolt.id);
    }
    for orb in &world.orbs {
        let at = orb.pos(flight);
        d.circle(at, 2.5, FROST[1]).tag("orb", orb.id);
        d.circle(at, 1.0, FROST[3]).tag("orb", orb.id);
    }
    for blast in &world.blasts {
        if blast.kind == BlastKind::Arcane && blast.age < 6 {
            let reach = blast.reach * (0.4 + 0.1 * blast.age as f32);
            d.ellipse(blast.pos, reach, reach * 0.6, ARCANE[1].with_alpha(110))
                .tag("nova", 0);
        }
    }
    for burst in &world.bursts {
        burst.draw(d, tick);
    }
    d.end_layer().glow(3, 150).tag("glow", 0);

    d.camera(Vec2::ZERO);
    hud(world, seat, d);
}

/// Text in the middle of the canvas across, its top at `y`.
fn centered(d: &mut DrawList, y: f32, text: String, scale: u32, color: Color) {
    let width = 8.0 * scale as f32 * text.len() as f32;
    let x = ((CANVAS_W - width) / 2.0).floor();
    let band = Rect::new(x - 4.0, y - 3.0, width + 8.0, 8.0 * scale as f32 + 6.0);
    d.rect(band, INK.with_alpha(170)).tag("banner", 2);
    // Ink a pixel down and right, so it reads over the grass.
    d.text_scaled(vec2(x + 1.0, y + 1.0), text.clone(), scale, INK)
        .tag("banner", 1);
    d.text_scaled(vec2(x, y), text, scale, color)
        .tag("banner", 0);
}

fn hud(world: &World, seat: usize, d: &mut DrawList) {
    let waves = &world.waves;
    let own = &world.seats[seat.min(SEATS - 1)];

    // The top line: the wave, and what is left of it or of the wait.
    d.rect(Rect::new(0.0, 0.0, CANVAS_W, 11.0), INK).tag("hud", 1);
    let seconds = |steps: u32| steps.div_ceil(60);
    let line = match waves.phase {
        Phase::Lead => format!("THE FARM  WAVE 1 IN {}", seconds(waves.timer)),
        Phase::Wave => {
            let left = waves.to_come as usize + world.zombies.len();
            format!("WAVE {}  {} LEFT", waves.wave, left)
        }
        Phase::Breather => format!(
            "WAVE {} HELD  NEXT IN {}",
            waves.wave,
            seconds(waves.timer)
        ),
        Phase::Fallen => format!("FALLEN AT WAVE {}", waves.wave),
    };
    d.text(vec2(4.0, 2.0), line, BONE).tag("wave", waves.wave);

    // Own hearts on the right; each teammate's beside them, in its robe.
    let max = world.tuning.wizard.hearts;
    if own.in_play() {
        for heart in 0..max {
            let color = if heart < own.wizard.hearts {
                HEART
            } else {
                HEART_GONE
            };
            let x = CANVAS_W - 4.0 - (max - heart) as f32 * 6.0;
            d.rect(Rect::new(x, 3.0, 4.0, 5.0), color)
                .tag("heart", heart);
        }
    }
    let mut x = CANVAS_W - 8.0 - max as f32 * 6.0;
    for (index, slot) in world.seats.iter().enumerate().rev() {
        if index == seat || !slot.here {
            continue;
        }
        let text = if slot.watching {
            "..".to_string()
        } else if slot.wizard.down {
            "X".to_string()
        } else {
            slot.wizard.hearts.to_string()
        };
        x -= 8.0 * text.len() as f32 + 10.0;
        d.rect(Rect::new(x, 3.0, 5.0, 5.0), ROBE_COLORS[index])
            .tag("teammate", index as u32);
        d.text(vec2(x + 7.0, 2.0), text, ROBE_COLORS[index])
            .tag("teammate", index as u32);
    }

    // The three spells over the bar of keys, each filling as it comes back.
    if own.in_play() {
        let colors = [FIRE[1], FROST[1], ARCANE[1]];
        let waits = [
            world.tuning.spells.firebolt.wait,
            world.tuning.spells.frost.wait,
            world.tuning.spells.nova.wait,
        ];
        for slot in 0..Spell::SLOTS.len() {
            let at = vec2(4.0 + slot as f32 * 16.0, 154.0);
            let square = Rect::new(at.x, at.y, 12.0, 12.0);
            d.rect(square, INK).tag("slot", slot as u32);
            let left = own.wizard.waits[slot] as f32 / waits[slot].max(1) as f32;
            let ready = 10.0 * (1.0 - left);
            let color = if own.wizard.waits[slot] == 0 {
                colors[slot]
            } else {
                DIM
            };
            if ready >= 1.0 {
                let fill = Rect::new(at.x + 1.0, at.y + 11.0 - ready.floor(), 10.0, ready.floor());
                d.rect(fill, color).tag("slot", slot as u32);
            }
            d.rect_outline(square, colors[slot]).tag("slot", slot as u32);
        }
    }

    // A word in the middle when the run changes.
    if own.watching {
        centered(d, 60.0, "YOU JOIN WHEN".to_string(), 1, BONE);
        centered(d, 72.0, "THIS WAVE ENDS".to_string(), 1, BONE);
    } else {
        match waves.phase {
            Phase::Wave if waves.in_phase < 100 => {
                centered(d, 52.0, format!("WAVE {}", waves.wave), 2, BONE);
            }
            Phase::Breather if waves.in_phase < 100 => {
                centered(d, 52.0, "HELD".to_string(), 2, BONE);
            }
            Phase::Fallen => {
                centered(d, 52.0, "THE FARM FELL".to_string(), 2, HEART);
                let again = waves.timer.div_ceil(60);
                centered(d, 76.0, format!("AGAIN IN {again}"), 1, BONE);
            }
            _ => {}
        }
        if own.in_play() && own.wizard.down && waves.phase != Phase::Fallen {
            centered(d, 120.0, "YOU ARE DOWN".to_string(), 1, HEART);
            centered(d, 132.0, "A FRIEND CAN STAND YOU UP".to_string(), 1, BONE);
        }
    }

    let hints = vec![
        Hint::key("WASD", "walk"),
        Hint::key("LMB", "fire"),
        Hint::key("RMB", "frost"),
        Hint::key("Space", "nova"),
    ];
    BAR.draw(&BAR.fit(hints), d);
}

/// Crosshairs where the mouse is, in the seat's robe.
pub fn cursor(seat: usize, pointer: Option<(i32, i32)>, d: &mut DrawList) {
    let Some((x, y)) = pointer else {
        return;
    };
    let at = vec2(x as f32, y as f32);
    let color = ROBE_COLORS[seat.min(SEATS - 1)];
    for (from, to) in [
        (vec2(-4.0, 0.0), vec2(-2.0, 0.0)),
        (vec2(2.0, 0.0), vec2(4.0, 0.0)),
        (vec2(0.0, -4.0), vec2(0.0, -2.0)),
        (vec2(0.0, 2.0), vec2(0.0, 4.0)),
    ] {
        d.line(at + from, at + to, INK).tag("cursor", seat as u32);
        d.line(at + from - vec2(0.0, 1.0), at + to - vec2(0.0, 1.0), color)
            .tag("cursor", seat as u32);
    }
    d.rect(Rect::new(at.x, at.y, 1.0, 1.0), color).tag("cursor", seat as u32);
}
