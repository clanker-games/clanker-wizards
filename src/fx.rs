//! How the spells look: their trails, cores, rings and sparks, and the light each
//! throws. Nothing here is state: every frame is worked from the world as it is,
//! so a frame draws the same each time and a rollback redraws it exactly.

use engine::prelude::*;
use engine::trig;

use crate::World;
use crate::spells::{BLAST_LIFE, BlastKind, Glow, Spell};
use crate::view::{ARCANE, FIRE, FROST, STORM};
use crate::wizards::HAND;

/// The glow colors of a burst's emitter, darkest to brightest, or none for one
/// drawn on the ground, such as dust or smoke.
pub fn glow_of(emitter: &Emitter) -> Option<[Color; 4]> {
    if emitter.color == FIRE[2] {
        Some(FIRE)
    } else if emitter.color == FROST[2] {
        Some(FROST)
    } else if emitter.color == ARCANE[2] {
        Some(ARCANE)
    } else {
        None
    }
}

/// The colors of a glow, from ember to core.
pub fn colors_of(spell: Spell) -> [Color; 4] {
    match spell.glow() {
        Glow::Fire => FIRE,
        Glow::Frost => FROST,
        Glow::Storm => STORM,
        Glow::Arcane => ARCANE,
    }
}

/// A number from a step and an id that is the same each time they are, for
/// flicker that a redraw keeps.
pub fn wobble(tick: u32, id: u32) -> u32 {
    let mut x = tick.wrapping_mul(0x9e37_79b1) ^ id.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    x
}

/// The color of a ramp for what is left of a life, 1 new and 0 gone: it starts at
/// the core and cools to the ember.
pub fn cool(colors: &[Color; 4], left: f32) -> Color {
    let index = (left * 4.0).floor().clamp(0.0, 3.0) as usize;
    colors[index]
}

/// Points round an ellipse about `center`, for a ring drawn as a stroke.
pub fn ring(center: Vec2, rx: f32, ry: f32, points: u32) -> Vec<Vec2> {
    (0..points)
        .map(|index| {
            let angle = std::f32::consts::TAU * index as f32 / points as f32;
            let (sin, cos) = trig::sin_cos(angle);
            center + vec2(cos * rx, sin * ry)
        })
        .collect()
}

/// The sparks of a burst that glows: each cools from the core to the ember and
/// shrinks as it dies, added to what is under it.
pub fn sparks(d: &mut DrawList, burst: &Burst, colors: &[Color; 4], tick: u32) {
    let full = f32::from(burst.emitter.color.a.max(1));
    for particle in burst.particles(tick) {
        let left = f32::from(particle.color.a) / full;
        let size = if left > 0.6 {
            particle.size + 1.0
        } else {
            particle.size
        };
        d.rect(Rect::centered(particle.pos, size, size), cool(colors, left))
            .blend(Blend::Add)
            .tag("particle", particle.index);
    }
}

/// Dust and smoke on the ground, fading as they go, lit by the dusk like the
/// ground they rise from.
pub fn ground_bursts(d: &mut DrawList, world: &World) {
    for burst in &world.bursts {
        if glow_of(&burst.emitter).is_none() {
            burst.draw(d, world.tick);
        }
    }
}

/// The light of each spell and of each hand that just cast.
pub fn lights(d: &mut DrawList, world: &World) {
    let tick = world.tick;
    for (index, slot) in world.in_play() {
        let wizard = &slot.wizard;
        if wizard.cast_show > 0 && !wizard.down {
            let color = colors_of(wizard.cast_spell)[1];
            let radius = 16.0 + 3.0 * wizard.cast_show as f32;
            d.light(wizard.hand(), radius, color)
                .bands(4)
                .dither()
                .tag("cast_light", index as u32);
        }
    }
    for bolt in &world.bolts {
        let flicker = (wobble(tick / 3, bolt.id) % 5) as f32;
        d.light(bolt.pos + HAND, 24.0 + flicker, FIRE[1])
            .bands(4)
            .dither()
            .tag("bolt_light", bolt.id);
    }
    for zombie in &world.zombies {
        if zombie.burn > 0 {
            let flicker = (wobble(tick / 4, zombie.id) % 4) as f32;
            d.light(zombie.feet() - vec2(0.0, 5.0), 12.0 + flicker, FIRE[0])
                .bands(3)
                .dither()
                .tag("burn_light", zombie.id);
        }
    }
    for orb in &world.orbs {
        let pulse = [0.0, 2.0, 3.0, 2.0][((orb.age / 4) % 4) as usize];
        d.light(orb.pos(), 18.0 + pulse, FROST[1])
            .bands(4)
            .dither()
            .tag("orb_light", orb.id);
    }
    for (index, blast) in world.blasts.iter().enumerate() {
        let left = 1.0 - blast.age as f32 / BLAST_LIFE as f32;
        let (color, reach) = match blast.kind {
            BlastKind::Fire => (FIRE[1], 30.0),
            BlastKind::Frost => (FROST[1], blast.reach * 2.0 + 10.0),
            BlastKind::Arcane => (ARCANE[1], blast.reach * 2.2 + 10.0),
        };
        d.light(blast.pos, reach * left.max(0.25), color)
            .bands(4)
            .dither()
            .tag("blast_light", index as u32);
    }
}

/// The bright part of each spell, drawn in the glow layer.
pub fn glow(d: &mut DrawList, world: &World) {
    let tick = world.tick;

    // A burning zombie: a few licks of flame that flicker up its body.
    for zombie in &world.zombies {
        if zombie.burn == 0 {
            continue;
        }
        let feet = zombie.feet();
        for lick in 0..3u32 {
            let roll = wobble(tick / 3 + lick * 7, zombie.id);
            let x = (roll % 5) as f32 - 2.0;
            let rise = ((tick / 2 + lick * 3) % 8) as f32;
            let at = feet + vec2(x, -3.0 - rise);
            d.rect(Rect::centered(at, 1.0, 1.0), cool(&FIRE, 1.0 - rise / 8.0))
                .blend(Blend::Add)
                .tag("burning", zombie.id);
        }
    }

    // Where each frost orb will land: a ring that closes as it drops.
    for orb in &world.orbs {
        let t = orb.t();
        let reach = 3.0 + orb.reach * (1.0 - t);
        let alpha = (50.0 + 90.0 * t) as u8;
        d.stroke(
            &ring(orb.to, reach, reach * 0.55, 20),
            1.0,
            FROST[0].with_alpha(alpha),
        )
        .closed()
        .blend(Blend::Add)
        .tag("orb_mark", orb.id);
    }

    // A hand that just cast holds a spark of its spell.
    for (index, slot) in world.in_play() {
        let wizard = &slot.wizard;
        if wizard.cast_show > 0 && !wizard.down {
            let colors = colors_of(wizard.cast_spell);
            let size = if wizard.cast_show > 4 { 3.0 } else { 2.0 };
            d.rect(Rect::centered(wizard.hand(), size, size), colors[2])
                .blend(Blend::Add)
                .tag("cast", index as u32);
        }
    }

    // Firebolts: a flickering head and a tail that cools behind it, with
    // embers that rise off it.
    for bolt in &world.bolts {
        let at = bolt.pos + HAND;
        let way = bolt.vel.normalized();
        let side = vec2(-way.y, way.x);
        for back in (1..=7u32).rev() {
            if back > bolt.age + 1 {
                continue;
            }
            let shake = (wobble(tick + back, bolt.id) % 3) as f32 - 1.0;
            let at = at - way * (back as f32 * 1.5) + side * (shake * 0.25 * back as f32);
            let left = 1.0 - back as f32 / 8.0;
            let size = if back <= 2 { 2.0 } else { 1.0 };
            d.rect(Rect::centered(at, size, size), cool(&FIRE, left))
                .blend(Blend::Add)
                .tag("bolt", bolt.id);
        }
        for ember in 0..2u32 {
            let age = (bolt.age + ember * 5) % 10;
            let drift = (wobble(bolt.age / 10 + ember, bolt.id) % 5) as f32 - 2.0;
            let at = at - way * (age as f32 * 1.5) + vec2(drift, -(age as f32) * 0.6);
            d.rect(
                Rect::centered(at, 1.0, 1.0),
                FIRE[1].with_alpha(255 - 20 * age as u8),
            )
            .blend(Blend::Add)
            .tag("ember", bolt.id);
        }
        let head = 1.5 + (wobble(tick, bolt.id) % 2) as f32 * 0.5;
        d.circle(at, head, FIRE[1])
            .blend(Blend::Add)
            .tag("bolt", bolt.id);
        d.rect(Rect::centered(at, 1.0, 1.0), FIRE[3])
            .tag("bolt", bolt.id);
    }

    // Frost orbs: a cold core, three shards that turn round it, and a trail of
    // motes along the arc it came by.
    for orb in &world.orbs {
        let at = orb.pos();
        for back in 1..=4u32 {
            if orb.age < back * 2 {
                break;
            }
            let then = crate::spells::Orb {
                age: orb.age - back * 2,
                ..orb.clone()
            };
            let alpha = 220 - 45 * back as u8;
            d.rect(
                Rect::centered(then.pos(), 1.0, 1.0),
                FROST[1].with_alpha(alpha),
            )
            .blend(Blend::Add)
            .tag("orb", orb.id);
        }
        d.circle(at, 2.5, FROST[1])
            .blend(Blend::Add)
            .tag("orb", orb.id);
        d.circle(at, 1.0, FROST[3]).tag("orb", orb.id);
        for shard in 0..3u32 {
            let angle = orb.age as f32 * 0.35 + shard as f32 * std::f32::consts::TAU / 3.0;
            let (sin, cos) = trig::sin_cos(angle);
            let color = if sin > 0.0 { FROST[3] } else { FROST[2] };
            d.rect(
                Rect::centered(at + vec2(cos * 4.5, sin * 2.0), 1.0, 1.0),
                color,
            )
            .blend(Blend::Add)
            .tag("shard", orb.id);
        }
    }

    // Blasts: a flash where a bolt struck, a ring of ice where an orb burst, and
    // the nova's rings and runes.
    for (index, blast) in world.blasts.iter().enumerate() {
        let t = blast.age as f32 / BLAST_LIFE as f32;
        let fade = ((1.0 - t) * 255.0) as u8;
        match blast.kind {
            BlastKind::Fire => {
                if blast.age < 5 {
                    let radius = 3.0 - 0.5 * blast.age as f32;
                    d.circle(blast.pos, radius, FIRE[2])
                        .blend(Blend::Add)
                        .tag("flash", index as u32);
                }
            }
            BlastKind::Frost => {
                let reach = blast.reach * (0.35 + 0.65 * t);
                d.stroke(
                    &ring(blast.pos, reach, reach * 0.55, 24),
                    1.0,
                    FROST[1].with_alpha(fade),
                )
                .closed()
                .blend(Blend::Add)
                .tag("ice_ring", index as u32);
                for spike in 0..6u32 {
                    let angle = spike as f32 * std::f32::consts::TAU / 6.0 + 0.3;
                    let (sin, cos) = trig::sin_cos(angle);
                    let out = vec2(cos, sin * 0.55);
                    let from = blast.pos + out * (reach * 0.3);
                    let to = blast.pos + out * (reach * 0.3 + 4.0 * (1.0 - t));
                    d.line(from, to, FROST[2].with_alpha(fade))
                        .blend(Blend::Add)
                        .tag("spike", spike);
                }
            }
            BlastKind::Arcane => {
                // Eased out: fast at first, slowing as it reaches.
                let eased = 1.0 - (1.0 - t) * (1.0 - t);
                let outer = blast.reach * (0.2 + 0.9 * eased);
                d.stroke(
                    &ring(blast.pos, outer, outer * 0.6, 28),
                    2.0,
                    ARCANE[2].with_alpha(fade),
                )
                .closed()
                .blend(Blend::Add)
                .tag("nova_ring", index as u32);
                let inner = outer * 0.6;
                d.stroke(
                    &ring(blast.pos, inner, inner * 0.6, 20),
                    1.0,
                    ARCANE[1].with_alpha(fade),
                )
                .closed()
                .blend(Blend::Add)
                .tag("nova_ring", index as u32);
                for rune in 0..8u32 {
                    let angle = rune as f32 * std::f32::consts::TAU / 8.0 + blast.age as f32 * 0.12;
                    let (sin, cos) = trig::sin_cos(angle);
                    let at = blast.pos + vec2(cos * outer * 0.8, sin * outer * 0.48);
                    d.rect(Rect::centered(at, 2.0, 2.0), ARCANE[3].with_alpha(fade))
                        .blend(Blend::Add)
                        .tag("rune", rune);
                }
            }
        }
    }

    // Motes of frost on the heads of the slowed.
    for zombie in &world.zombies {
        if zombie.slow == 0 {
            continue;
        }
        for mote in 0..2u32 {
            let rise = ((tick / 6 + zombie.id + mote * 2) % 4) as f32;
            let at = zombie.feet() + vec2(if mote == 0 { -3.0 } else { 3.0 }, -11.0 - rise);
            d.rect(Rect::centered(at, 1.0, 1.0), FROST[2])
                .blend(Blend::Add)
                .tag("frosted", zombie.id);
        }
    }

    for burst in &world.bursts {
        if let Some(colors) = glow_of(&burst.emitter) {
            sparks(d, burst, &colors, tick);
        }
    }
}

/// The nova's shockwave: the ground and figures under its ring bulge outward.
/// Each nova is its own small layer, so it costs only the ground near its ring.
pub fn shockwaves(d: &mut DrawList, world: &World) {
    for (index, blast) in world.blasts.iter().enumerate() {
        if blast.kind != BlastKind::Arcane || blast.age >= 10 {
            continue;
        }
        let t = blast.age as f32 / 10.0;
        let eased = 1.0 - (1.0 - t) * (1.0 - t);
        let radius = blast.reach * (0.2 + 0.9 * eased);
        d.layer();
        d.stroke(
            &ring(blast.pos, radius, radius * 0.6, 28),
            1.0,
            ARCANE[0].with_alpha(40),
        )
        .closed()
        .blend(Blend::Add);
        d.end_layer()
            .displace(Displace::Ring {
                center: blast.pos,
                radius,
                width: 7.0,
                amplitude: 3.0 * (1.0 - t),
            })
            .tag("shockwave", index as u32);
    }
}
