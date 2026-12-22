//! How the spells look: their trails, cores, rings and sparks, and the light each
//! throws. Nothing here is state: every frame is worked from the world as it is,
//! so a frame draws the same each time and a rollback redraws it exactly.

use engine::prelude::*;
use engine::trig;

use crate::spells::{
    BLAST_LIFE, Blast, BlastKind, Bolt, CLOUD_HIGH, Glow, Orb, Patch, STORM_HIGH, Spell, Spikes,
    quake_front,
};
use crate::view::{ARCANE, EARTH, FIRE, FROST, INK, STORM, WIND};
use crate::wizards::HAND;
use crate::{Kind, World, zombies};

/// The most burning zombies, and the most blasts (the newest), that throw a
/// light; the rest only glow.
pub const MOST_BURN_LIGHTS: usize = 24;
pub const MOST_BLAST_LIGHTS: usize = 40;

/// The lich's hexes: a violet halo round a sickly pale core, so they read as
/// the dead's and not a wizard's arcane.
pub const HEX: [Color; 3] = [
    Color::hex(0x7a2aa8),
    Color::hex(0xc070e8),
    Color::hex(0xe0f0a0),
];

/// An arrow: its bone shaft, its iron head, and the streak behind it.
pub const ARROW_SHAFT: Color = Color::hex(0xefe6cf);
pub const ARROW_HEAD: Color = Color::hex(0x3e3d57);
pub const ARROW_STREAK: Color = Color::hex(0x403a30);

/// A bloater's gas: dark, its glow.
pub const GAS: [Color; 2] = [Color::hex(0x4d6a1e), Color::hex(0x9ec23a)];

/// The dust of the butcher's slam.
pub const SLAM_DUST: Color = Color::hex(0xb8a27a);

/// The butcher's warnings on the ground: the lane its charge will run and
/// the ring its slam will reach, a dull red that brightens as it comes.
pub const BUTCHER_WARN: Color = Color::hex(0xe0402a);

/// The most hexes that light the dark: the rest only glow.
pub const MOST_HEX_LIGHTS: usize = 16;

/// Bile: dark, its glow, and its pale core. Its own sickly green, apart from
/// the spells' colors.
pub const BILE: [Color; 3] = [
    Color::hex(0x4d6a1e),
    Color::hex(0x9ec23a),
    Color::hex(0xe2f08a),
];

/// A thunderhead's puffs: dark slate, and a lighter top.
pub const CLOUD: [Color; 2] = [Color::hex(0x2a2f45), Color::hex(0x474e6b)];

/// The glint off a knight's armor.
pub const BONE_GLINT: Color = Color::hex(0xefe6cf);

/// The glow colors of a burst's emitter, darkest to brightest, or none for one
/// drawn on the ground, such as dust or smoke.
pub fn glow_of(emitter: &Emitter) -> Option<[Color; 4]> {
    if emitter.color == FIRE[2] {
        Some(FIRE)
    } else if emitter.color == FROST[2] {
        Some(FROST)
    } else if emitter.color == ARCANE[2] {
        Some(ARCANE)
    } else if emitter.color == STORM[2] {
        Some(STORM)
    } else if emitter.color == EARTH[2] {
        Some(EARTH)
    } else if emitter.color == WIND[2] {
        Some(WIND)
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
        Glow::Earth => EARTH,
        Glow::Wind => WIND,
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

/// What each of the dead that just went down leaves for a moment: a heap that
/// sinks into the ground as its dust settles. It is worked from the dust, so
/// the world keeps nothing for it; dust whose zombie still stands, a rider's as
/// it comes in, leaves none.
pub fn heaps(d: &mut DrawList, world: &World) {
    for burst in &world.bursts {
        if burst.emitter != zombies::DUST || world.zombies.iter().any(|z| z.id == burst.seed) {
            continue;
        }
        let age = world.tick.saturating_sub(burst.start);
        let frame = (age * 3 / zombies::DUST.life.max(1)).min(2);
        d.sprite("heap", vec2(burst.pos.x.round(), burst.pos.y.round()))
            .frame(frame)
            .flip_x(burst.seed.is_multiple_of(2))
            .tag("heap", burst.seed);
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
        if wizard.ward.is_some() {
            d.light(wizard.center(), 18.0, FROST[0])
                .bands(3)
                .dither()
                .tag("ward_light", index as u32);
        }
        if wizard.cast_show > 0 && !wizard.down {
            let color = colors_of(wizard.cast_spell)[1];
            let radius = 16.0 + 3.0 * wizard.cast_show as f32;
            d.light(wizard.hand(), radius, color)
                .bands(4)
                .dither()
                .tag("cast_light", index as u32);
        }
    }
    // Burning wheat lights the field round it, one light to a block of two
    // cells by two, so a whole field afire costs a quarter of its cells.
    for (index, fire) in world.fires.iter().enumerate() {
        if fire.col % 2 != 0 || fire.row % 2 != 0 {
            continue;
        }
        let left = fire.left(&world.tuning.fields).min(0.3) / 0.3;
        let flicker = (wobble(tick / 4, fire.col * 97 + fire.row) % 5) as f32;
        d.light(fire_middle(world, fire) + vec2(4.0, 4.0), (20.0 + flicker) * left.max(0.3), FIRE[1])
            .bands(4)
            .dither()
            .tag("field_light", index as u32);
    }
    // A breath lights the ground it burns, flickering.
    for (seat, _) in world.in_play() {
        let Some(breath) = breath_of(world, seat) else {
            continue;
        };
        let flicker = (wobble(tick / 3, seat as u32) % 6) as f32;
        let at = breath.hand + breath.way * (breath.range * 0.5);
        d.light(at, breath.range * 0.9 + flicker, FIRE[1])
            .bands(4)
            .dither()
            .shadows(&world.map)
            .tag("breath_light", seat as u32);
    }
    // Spikes: a light that runs out with the front, and dies as they stand.
    for spikes in &world.spikes {
        let front = spikes.front_at(spikes.age);
        let left = 1.0 - spikes.age as f32 / spikes.life.max(1) as f32;
        let rising = spikes.age <= spikes.rise;
        let radius = if rising { 22.0 } else { 14.0 * left };
        if radius >= 2.0 {
            d.light(spikes.at(front, 0.0), radius, EARTH[1])
                .bands(3)
                .dither()
                .tag("spikes_light", spikes.id);
        }
    }
    for bolt in &world.bolts {
        let flicker = (wobble(tick / 3, bolt.id) % 5) as f32;
        let (radius, color) = match bolt.spell {
            Spell::Spark => (18.0 + flicker * 1.5, STORM[1]),
            Spell::Lance => (20.0, FROST[1]),
            _ => (24.0 + flicker, FIRE[1]),
        };
        d.light(bolt.pos + HAND, radius, color)
            .bands(4)
            .dither()
            .tag("bolt_light", bolt.id);
    }
    for patch in &world.patches {
        let left = patch.left().min(0.25) * 4.0;
        let (radius, color) = match patch.spell {
            Spell::Holy => {
                let pulse = [0.0, 2.0, 4.0, 2.0][((patch.age / 6) % 4) as usize];
                (patch.reach * 1.6 + pulse, ARCANE[0])
            }
            Spell::Thunder => {
                // Dim under the cloud, bright for a moment as it strikes.
                let since = tick.saturating_sub(patch.struck_at);
                let flash = if patch.struck_at > 0 && since < 6 {
                    18.0 - 3.0 * since as f32
                } else {
                    0.0
                };
                (patch.reach * 1.2 + flash, STORM[1])
            }
            Spell::Frost => (patch.reach * 1.3, FROST[0]),
            Spell::Blizzard => (patch.reach * 1.1, FROST[0]),
            Spell::Tempest => {
                let since = tick.saturating_sub(patch.struck_at);
                let flash = if patch.struck_at > 0 && since < 5 {
                    24.0 - 4.0 * since as f32
                } else {
                    0.0
                };
                (patch.reach * 1.3 + flash, STORM[1])
            }
            Spell::Quake => {
                let left = 1.0 - patch.age as f32 / patch.life.max(1) as f32;
                (quake_front(patch) + 12.0 * left, EARTH[1])
            }
            Spell::Chains => (patch.reach * 1.3, EARTH[1]),
            Spell::Tornado => (patch.reach * 1.4, WIND[0]),
            // A pull draws its light in as it goes, to the throw's edge.
            Spell::Nova | Spell::Rift => {
                let t = patch.age as f32 / patch.life.max(1) as f32;
                (
                    patch.pull_reach + (patch.reach - patch.pull_reach) * t,
                    ARCANE[1],
                )
            }
            _ => {
                let flicker = (wobble(tick / 4, patch.id) % 6) as f32;
                (patch.reach * 2.0 + flicker, FIRE[1])
            }
        };
        d.light(patch.pos, radius * left.max(0.3), color)
            .bands(3)
            .dither()
            .tag("patch_light", patch.id);
    }
    // A crowd alight, or a storm of hits, would be hundreds of lights that
    // add little each: a few light the dusk and the rest only glow.
    let burning = world.zombies.iter().filter(|zombie| zombie.burn > 0);
    for zombie in burning.take(MOST_BURN_LIGHTS) {
        let flicker = (wobble(tick / 4, zombie.id) % 4) as f32;
        d.light(zombie.feet() - vec2(0.0, 5.0), 12.0 + flicker, FIRE[0])
            .bands(3)
            .dither()
            .tag("burn_light", zombie.id);
    }
    for bile in &world.biles {
        d.light(bile.pos(), 10.0, BILE[1])
            .bands(3)
            .dither()
            .tag("bile_light", bile.id);
    }
    for hex in world.hexes.iter().take(MOST_HEX_LIGHTS) {
        d.light(hex.pos, 14.0, HEX[1])
            .bands(3)
            .dither()
            .tag("hex_light", hex.id);
    }
    // The Mad Regent's crown and its gold catch a warm light; the Jailer
    // carries a lantern at its belt.
    if let Some(regent) = crate::regent::regent(world) {
        let crown = regent.feet() - vec2(0.0, regent.kind.height() as f32 - 2.0);
        d.light(crown, 34.0, crate::view::REGENT)
            .bands(4)
            .dither()
            .shadows(&world.map)
            .tag("regent_light", regent.id);
    }
    // Each Hollow Rider's visor burns a cold green: a light at its helm, so
    // one coming out of the dark is seen.
    for rider in world.zombies.iter().filter(|zombie| zombie.kind == crate::Kind::Rider) {
        let helm = rider.feet() - vec2(0.0, rider.kind.height() as f32 - 4.0);
        d.light(helm, 26.0, RIDER_EYES)
            .bands(3)
            .dither()
            .shadows(&world.map)
            .tag("rider_light", rider.id);
    }
    for gold in world.golds.iter().filter(|gold| gold.landed()) {
        d.light(gold.to, 18.0, crate::view::REGENT)
            .bands(3)
            .dither()
            .tag("gold_light", gold.id);
    }
    if let Some(jailer) = crate::jailer::jailer(world) {
        let lantern = jailer.feet() - vec2(0.0, 9.0);
        d.light(lantern, 40.0, crate::view::TORCH_LIGHT)
            .bands(4)
            .dither()
            .shadows(&world.map)
            .tag("jailer_light", jailer.id);
    }
    // The lich's staff burns violet, brighter as it is about to cast.
    if let Some(lich) = crate::lich::lich(world) {
        let tip = crate::lich::staff_tip(lich);
        let soon = 1.0 - lich.spit.min(30) as f32 / 30.0;
        d.light(tip, 30.0 + 14.0 * soon, HEX[1])
            .bands(4)
            .dither()
            .shadows(&world.map)
            .tag("lich_light", lich.id);
    }
    for orb in &world.orbs {
        let pulse = [0.0, 2.0, 3.0, 2.0][((orb.age / 4) % 4) as usize];
        if orb.spell == Spell::Meteor {
            d.light(meteor_at(orb), 34.0 + pulse * 2.0, FIRE[1])
                .bands(4)
                .dither()
                .tag("orb_light", orb.id);
            continue;
        }
        d.light(orb.pos(), 18.0 + pulse, colors_of(orb.spell)[1])
            .bands(4)
            .dither()
            .tag("orb_light", orb.id);
    }
    let skip = world.blasts.len().saturating_sub(MOST_BLAST_LIGHTS);
    for (index, blast) in world.blasts.iter().enumerate().skip(skip) {
        let left = 1.0 - blast.age as f32 / BLAST_LIFE as f32;
        let (color, reach) = match blast.kind {
            BlastKind::Fire => (FIRE[1], 30.0),
            BlastKind::Frost => (FROST[1], blast.reach * 2.0 + 10.0),
            BlastKind::Arcane => (ARCANE[1], blast.reach * 2.2 + 10.0),
            BlastKind::Storm => (STORM[1], 22.0),
            BlastKind::Pot => (FIRE[1], blast.reach * 2.2 + 12.0),
            BlastKind::Blink => (ARCANE[1], 18.0),
            BlastKind::Wind => (WIND[0], blast.reach + 10.0),
            BlastKind::Slam => continue,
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

    for (index, slot) in world.in_play() {
        if let Some(ward) = &slot.wizard.ward {
            ward_bubble(d, slot.wizard.center(), ward.steps, tick, index as u32);
        }
    }

    for patch in &world.patches {
        match patch.spell {
            Spell::Holy => holy_ground(d, patch),
            Spell::Thunder => thunderhead(d, patch, tick),
            Spell::Frost => ice_patch(d, patch, tick),
            Spell::Nova => pull_ring(d, patch),
            Spell::Blizzard => snow(d, patch, tick),
            Spell::Tempest => tempest(d, patch, tick),
            Spell::Rift => rift(d, patch, tick),
            Spell::Quake => quake(d, patch),
            Spell::Chains => chains_circle(d, patch, tick),
            Spell::Tornado => tornado(d, patch, tick),
            _ => fire_patch(d, patch, tick),
        }
    }

    for (index, fire) in world.fires.iter().enumerate() {
        field_fire(d, world, fire, index as u32, tick);
    }

    // A zombie held in chains: two taut links from the ground either side
    // of its feet up to its middle, that glint in turn.
    for zombie in &world.zombies {
        if zombie.held == 0 {
            continue;
        }
        let feet = zombie.feet();
        let middle = zombie.body.center();
        for (side, x) in [(0u32, -5.0f32), (1, 5.0)] {
            let from = feet + vec2(x, 1.0);
            let glint = (tick / 6 + side).is_multiple_of(2);
            d.line(from, middle, if glint { EARTH[3] } else { EARTH[2] })
                .blend(Blend::Add)
                .tag("chained", zombie.id);
        }
    }

    // A hasted wizard: storm streaks off its heels.
    for (index, slot) in world.in_play() {
        let wizard = &slot.wizard;
        if wizard.haste == 0 || wizard.down {
            continue;
        }
        let feet = wizard.feet();
        for streak in 0..3u32 {
            let roll = wobble(tick / 2 + streak * 5, index as u32 + 40);
            let x = (roll % 9) as f32 - 4.0;
            let up = ((tick + streak * 3) % 9) as f32;
            d.rect(
                Rect::new(feet.x + x, feet.y - 2.0 - up, 1.0, 2.0),
                cool(&STORM, 1.0 - up / 9.0),
            )
            .blend(Blend::Add)
            .tag("hasted", index as u32);
        }
    }

    // A burning zombie: a few licks of flame that flicker up its body.
    for zombie in &world.zombies {
        if zombie.burn == 0 {
            continue;
        }
        let feet = zombie.feet();
        let w = zombie.kind.width();
        let licks = if zombie.kind == Kind::Brute { 5 } else { 3 };
        for lick in 0..licks {
            let roll = wobble(tick / 3 + lick * 7, zombie.id);
            let x = (roll % (w as u32 - 1)) as f32 - (w as f32 / 2.0 - 1.0);
            let rise = ((tick / 2 + lick * 3) % 8) as f32;
            let at = feet + vec2(x, -3.0 - rise);
            d.rect(Rect::centered(at, 1.0, 1.0), cool(&FIRE, 1.0 - rise / 8.0))
                .blend(Blend::Add)
                .tag("burning", zombie.id);
        }
    }

    // A walker crouched to lunge: its eyes flare in the dark too.
    let lunge = &world.tuning.zombie.lunge;
    for zombie in &world.zombies {
        if zombie.lunging(lunge) != Some(crate::zombies::Lunge::Windup) {
            continue;
        }
        for eye in crate::view::lunge_eyes(zombie) {
            let middle = eye + vec2(0.5, 0.5);
            d.circle(middle, 2.0, crate::view::LUNGE_BLOOM.with_alpha(190))
                .blend(Blend::Add)
                .tag("lunge_glow", zombie.id);
            d.rect(Rect::new(eye.x, eye.y, 1.0, 1.0), crate::view::LUNGE_EYES)
                .blend(Blend::Add)
                .tag("lunge_glow", zombie.id);
        }
    }

    // A ghoul on an edge: its eyes show in the dark of the cliff's face, so
    // its climb is seen in time to knock it off.
    for zombie in &world.zombies {
        if zombie.kind != crate::Kind::Ghoul || zombie.hop.is_none() {
            continue;
        }
        let feet = zombie.feet();
        for eye in [feet + vec2(-2.0, -6.0), feet + vec2(1.0, -6.0)] {
            d.circle(eye + vec2(0.5, 0.5), 1.5, crate::view::LUNGE_BLOOM.with_alpha(150))
                .blend(Blend::Add)
                .tag("climb_glow", zombie.id);
            d.rect(Rect::new(eye.x, eye.y, 1.0, 1.0), crate::view::LUNGE_EYES)
                .blend(Blend::Add)
                .tag("climb_glow", zombie.id);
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
            colors_of(orb.spell)[0].with_alpha(alpha),
        )
        .closed()
        .blend(Blend::Add)
        .tag("orb_mark", orb.id);
    }

    butcher_marks(world, d);
    rider_marks(world, d);
    undead_marks(world, d);
    act_two_marks(world, d);
    chapter_two_marks(world, d);

    // Where bile will land: a sickly ring that closes as it drops, so a
    // wizard can step out of it.
    for bile in &world.biles {
        let t = bile.t();
        let reach = world.tuning.zombie.spit.splash * (1.0 - 0.5 * t);
        let alpha = (70.0 + 130.0 * t) as u8;
        d.stroke(
            &ring(bile.to, reach, reach * 0.55, 18),
            1.0,
            BILE[1].with_alpha(alpha),
        )
        .closed()
        .blend(Blend::Add)
        .tag("bile_mark", bile.id);
    }

    // Arrows in the air: a shaft of bone with a dark head, and a faint streak
    // behind it.
    for arrow in &world.arrows {
        let way = arrow.vel.normalized();
        let tail = arrow.pos - way * 5.0;
        d.line(arrow.pos - way * 12.0, tail, ARROW_STREAK)
            .blend(Blend::Add)
            .tag("arrow", arrow.id);
        d.line(tail, arrow.pos, ARROW_SHAFT).tag("arrow", arrow.id);
        d.rect(Rect::centered(arrow.pos, 1.0, 1.0), ARROW_HEAD)
            .tag("arrow", arrow.id);
    }

    // Bile in the air: a pale glob and the drops it sheds.
    for bile in &world.biles {
        for back in 1..=3u32 {
            if bile.age < back * 3 {
                break;
            }
            let then = zombies::Bile {
                age: bile.age - back * 3,
                ..bile.clone()
            };
            d.rect(Rect::centered(then.pos(), 1.0, 1.0), BILE[1])
                .tag("bile", bile.id);
        }
        d.circle(bile.pos(), 2.5, BILE[0]).tag("bile", bile.id);
        d.circle(bile.pos(), 1.8, BILE[1]).tag("bile", bile.id);
        d.rect(
            Rect::centered(bile.pos() - vec2(0.5, 0.5), 1.0, 1.0),
            BILE[2],
        )
        .tag("bile", bile.id);
    }

    // Hexes: a pale core in a violet halo, with a short tail behind.
    for hex in &world.hexes {
        let back = hex.vel.normalized();
        for step in 1..=3u32 {
            let at = hex.pos - back * (2.0 * step as f32);
            d.rect(Rect::centered(at, 1.0, 1.0), HEX[0])
                .blend(Blend::Add)
                .tag("hex", hex.id);
        }
        let pulse = if (tick / 4).wrapping_add(hex.id).is_multiple_of(2) {
            2.5
        } else {
            2.0
        };
        d.circle(hex.pos, pulse + 1.0, HEX[0]).tag("hex", hex.id);
    }
    // The lich's staff tip, and a gathering spark there before it casts.
    if let Some(lich) = crate::lich::lich(world) {
        let tip = crate::lich::staff_tip(lich);
        let size = if lich.spit < 20 { 3.0 } else { 2.0 };
        d.circle(tip, size, HEX[0]).tag("lich_staff", lich.id);
        d.rect(Rect::centered(tip, 1.0, 1.0), HEX[2])
            .tag("lich_staff", lich.id);
    }

    // A knight's armor that took a hit: a glint off its front.
    for zombie in &world.zombies {
        if zombie.clink == 0 {
            continue;
        }
        let front = zombie.body.center() + zombie.facing() * 4.0 - vec2(0.0, 6.0);
        let size = if zombie.clink > zombies::FLASH / 2 {
            2.0
        } else {
            1.0
        };
        d.rect(Rect::centered(front, size * 2.0 + 1.0, 1.0), BONE_GLINT)
            .blend(Blend::Add)
            .tag("clink", zombie.id);
        d.rect(Rect::centered(front, 1.0, size * 2.0 + 1.0), BONE_GLINT)
            .blend(Blend::Add)
            .tag("clink", zombie.id);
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

    for bolt in &world.bolts {
        match bolt.spell {
            Spell::Spark => spark(d, bolt, tick),
            Spell::Lance => lance(d, bolt),
            _ => firebolt(d, bolt, tick),
        }
    }

    // Frost orbs: a cold core, three shards that turn round it, and a trail of
    // motes along the arc it came by.
    for orb in &world.orbs {
        if orb.spell == Spell::Pot {
            pot(d, orb, tick);
            continue;
        }
        if orb.spell == Spell::Thunder {
            storm_orb(d, orb, tick);
            continue;
        }
        if orb.spell == Spell::Meteor {
            meteor(d, orb, tick);
            continue;
        }
        if orb.spell == Spell::Chains {
            chain_orb(d, orb);
            continue;
        }
        if orb.spell == Spell::Tornado {
            whirl(d, orb, tick);
            continue;
        }
        let at = orb.pos();
        for back in 1..=4u32 {
            if orb.age < back * 2 {
                break;
            }
            let then = Orb {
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
            BlastKind::Storm => {
                if blast.age < 8 {
                    let fade = 255 - 30 * blast.age as u8;
                    let way = blast.to - blast.pos;
                    let side = vec2(-way.y, way.x).normalized();
                    let mut last = blast.pos;
                    for bend in 1..=4u32 {
                        let t = bend as f32 / 4.0;
                        let jag = if bend == 4 {
                            0.0
                        } else {
                            (wobble(bend + blast.age / 2, index as u32) % 7) as f32 - 3.0
                        };
                        let next = blast.pos + way * t + side * jag;
                        d.line(last, next, STORM[2].with_alpha(fade))
                            .blend(Blend::Add)
                            .tag("zap", index as u32);
                        last = next;
                    }
                }
            }
            BlastKind::Blink => {
                // Motes along the way it leapt, the far end fading first.
                let way = blast.to - blast.pos;
                let motes = (way.length() / 5.0) as u32;
                for mote in 0..=motes {
                    let t = mote as f32 / motes.max(1) as f32;
                    let gone = blast.age as f32 / BLAST_LIFE as f32;
                    if t < gone {
                        continue;
                    }
                    let rise = ((blast.age + mote) % 3) as f32;
                    let at = blast.pos + way * t - vec2(0.0, rise);
                    let color = if mote % 2 == 0 { ARCANE[2] } else { ARCANE[1] };
                    d.rect(Rect::centered(at, 1.0, 1.0), color.with_alpha(fade))
                        .blend(Blend::Add)
                        .tag("blink_trail", index as u32);
                }
                if blast.age < 6 {
                    d.circle(blast.pos, 4.0 - 0.6 * blast.age as f32, ARCANE[1])
                        .blend(Blend::Add)
                        .tag("blink_trail", index as u32);
                }
            }
            BlastKind::Pot => {
                if blast.age < 5 {
                    d.circle(blast.pos, 4.0 - 0.5 * blast.age as f32, FIRE[2])
                        .blend(Blend::Add)
                        .tag("flash", index as u32);
                }
                let reach = blast.reach * (0.35 + 0.65 * t);
                d.stroke(
                    &ring(blast.pos, reach, reach * 0.55, 24),
                    1.0,
                    FIRE[1].with_alpha(fade),
                )
                .closed()
                .blend(Blend::Add)
                .tag("pot_ring", index as u32);
            }
            BlastKind::Wind if blast.to != blast.pos => gust(d, blast, index as u32),
            BlastKind::Wind => {
                let eased = 1.0 - (1.0 - t) * (1.0 - t);
                let reach = blast.reach * (0.3 + 0.7 * eased);
                d.stroke(
                    &ring(blast.pos, reach, reach * 0.55, 18),
                    1.0,
                    WIND[1].with_alpha(fade / 2),
                )
                .closed()
                .blend(Blend::Add)
                .tag("wind_ring", index as u32);
                // A star where it struck, for the first moments: dim enough
                // that a crowd slammed at once is not one white blot.
                if blast.age < 5 {
                    let long = 4.0 - 0.5 * blast.age as f32;
                    for (x, y) in [(0.7, 0.7), (0.7, -0.7)] {
                        let arm = vec2(x, y) * long;
                        d.line(blast.pos - arm, blast.pos + arm, WIND[2].with_alpha(fade / 3 * 2))
                            .blend(Blend::Add)
                            .tag("wind_ring", index as u32);
                    }
                }
            }
            BlastKind::Slam => {
                let eased = 1.0 - (1.0 - t) * (1.0 - t);
                let reach = blast.reach * (0.3 + 0.7 * eased);
                d.stroke(
                    &ring(blast.pos, reach, reach * 0.55, 28),
                    2.0,
                    SLAM_DUST.with_alpha(fade),
                )
                .closed()
                .tag("slam_ring", index as u32);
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

    for spikes in &world.spikes {
        crack(d, spikes);
    }

    for (seat, _) in world.in_play() {
        if let Some(breath) = breath_of(world, seat) {
            flames_of_breath(d, world, &breath, seat as u32, tick);
        }
    }

    // Over the head of one that is stunned, three motes that turn round it.
    for zombie in &world.zombies {
        if zombie.frozen > 0 {
            ice_on(d, zombie, tick);
            continue;
        }
        if zombie.stun == 0 {
            continue;
        }
        let head = zombie.feet() - vec2(0.0, zombie.kind.height() as f32 + 2.0);
        for mote in 0..3u32 {
            let angle = tick as f32 * 0.2 + mote as f32 * std::f32::consts::TAU / 3.0;
            let (sin, cos) = trig::sin_cos(angle);
            let color = if sin > 0.0 { EARTH[3] } else { EARTH[1] };
            d.rect(Rect::centered(head + vec2(cos * 3.5, sin * 1.5), 1.0, 1.0), color)
                .blend(Blend::Add)
                .tag("stunned", zombie.id);
        }
    }

    // Motes of frost on the heads of the slowed.
    for zombie in &world.zombies {
        if zombie.slow == 0 {
            continue;
        }
        for mote in 0..2u32 {
            let rise = ((tick / 6 + zombie.id + mote * 2) % 4) as f32;
            let head = zombie.kind.height() as f32 - 1.0;
            let at = zombie.feet() + vec2(if mote == 0 { -3.0 } else { 3.0 }, -head - rise);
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

/// Each hex's core, drawn over the bloom with a dark rim, so a hex reads
/// even over burning ground and a crowd's sparks, where a halo alone is
/// lost. Its halo and tail stay in the glow below.
pub fn hex_cores(d: &mut DrawList, world: &World) {
    let tick = world.tick;
    for hex in &world.hexes {
        let pulse = if (tick / 4).wrapping_add(hex.id).is_multiple_of(2) {
            2.5
        } else {
            2.0
        };
        d.circle(hex.pos, pulse + 1.0, INK).tag("hex_core", hex.id);
        d.circle(hex.pos, pulse, HEX[1]).tag("hex_core", hex.id);
        d.rect(Rect::centered(hex.pos, 1.0, 1.0), HEX[2])
            .tag("hex_core", hex.id);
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

/// A wizard's breath of fire as it is drawn: where from, which way, how far
/// and how wide, and the steps it has breathed so far.
pub struct BreathShown {
    pub center: Vec2,
    pub hand: Vec2,
    pub way: Vec2,
    pub range: f32,
    pub spread: f32,
    pub breathed: u32,
}

/// Seat `seat`'s breath of fire, if its wizard is breathing one.
pub fn breath_of(world: &World, seat: usize) -> Option<BreathShown> {
    let seated = &world.seats[seat];
    if !seated.in_play() || seated.wizard.down {
        return None;
    }
    let wizard = &seated.wizard;
    let index = (0..crate::SLOTS)
        .find(|&index| wizard.breath[index] > 0 && seated.slots[index].spell == Spell::Breath)?;
    let tuning = &world.tuning.spells.breath;
    Some(BreathShown {
        center: wizard.center(),
        hand: wizard.hand(),
        way: wizard.aim(),
        range: seated.slots[index].reach(&world.tuning, tuning.range),
        spread: tuning.spread,
        breathed: wizard.breath[index],
    })
}

/// Steps a puff of a breath lasts, from the hand to the far end.
pub const PUFF_LIFE: u32 = 14;

/// A breath of fire: puffs born at the hand each step, a few at a time, that
/// fly out across the cone, swell, rise and cool from the core to the ember.
/// A puff that would pass a wall is not drawn, so the fire stops at it.
fn flames_of_breath(d: &mut DrawList, world: &World, breath: &BreathShown, seat: u32, tick: u32) {
    let side = vec2(-breath.way.y, breath.way.x);
    let lead = breath
        .breathed
        .saturating_sub(world.tuning.spells.breath.every);
    for born in 0..PUFF_LIFE.min(lead + 1) {
        let t = born as f32 / PUFF_LIFE as f32;
        let eased = 1.0 - (1.0 - t) * (1.0 - t);
        for puff in 0..4u32 {
            let roll = wobble(tick.wrapping_sub(born), seat * 4 + puff);
            let turn = ((roll % 1001) as f32 / 500.0 - 1.0) * breath.spread * 0.9;
            let dir = crate::spells::turned(breath.way, turn);
            let far = 0.85 + ((roll >> 10) % 16) as f32 / 100.0;
            let out = breath.range * eased * far;
            if !crate::spells::clear(world, breath.center, breath.center + dir * out) {
                continue;
            }
            let lick = ((wobble(tick, roll) % 3) as f32 - 1.0) * t * 1.5;
            let at = breath.hand + dir * out + side * lick - vec2(0.0, 4.0 * t * t);
            let left = 1.0 - t;
            // Hot and small at the hand; wider, redder and fainter as it goes.
            let alpha = (40.0 + 170.0 * left * left) as u8;
            let color = cool(&FIRE, left * 0.95).with_alpha(alpha);
            if t < 0.25 {
                d.rect(Rect::centered(at, 1.0, 1.0), color)
                    .blend(Blend::Add)
                    .tag("breath", seat);
            } else {
                d.circle(at, 0.5 + 2.0 * t, color)
                    .blend(Blend::Add)
                    .tag("breath", seat);
            }
        }
    }
}

/// Where a line of spikes split the ground: a jagged seam glowing amber along
/// its middle as far as the front, dimming as they stand, and a bright point
/// at the front while it runs.
fn crack(d: &mut DrawList, spikes: &Spikes) {
    let front = spikes.front_at(spikes.age);
    let left = 1.0 - spikes.age as f32 / spikes.life.max(1) as f32;
    let alpha = (40.0 + 140.0 * left) as u8;
    let ground = vec2(0.0, SPIKE_GROUND);
    let mut last = spikes.at(0.0, 0.0) + ground;
    for step in 1..=(front / 4.0) as u32 {
        let jag = (wobble(step, spikes.id) % 3) as f32 - 1.0;
        let next = spikes.at(step as f32 * 4.0, jag) + ground;
        d.line(last, next, EARTH[1].with_alpha(alpha))
            .blend(Blend::Add)
            .tag("crack", spikes.id);
        last = next;
    }
    if spikes.age <= spikes.rise {
        d.circle(spikes.at(front, 0.0) + ground, 2.0, EARTH[2])
            .blend(Blend::Add)
            .tag("crack", spikes.id);
    }
}

/// How far under a line's middle, which runs at the height of the bodies it
/// strikes, the ground its spikes stand on is.
pub const SPIKE_GROUND: f32 = 2.0;

/// The frame of the spike `along` a line, or none while it is still under
/// the ground: it breaks out over two frames as the front passes it, stands,
/// and crumbles at the end of the line's life.
pub fn spike_frame(spikes: &Spikes, along: f32) -> Option<u32> {
    let share = (along / spikes.length.max(1.0)).min(1.0);
    let up = (share * spikes.rise as f32).ceil() as u32;
    let since = spikes.age.checked_sub(up)?;
    Some(if spikes.age + 10 >= spikes.life {
        3
    } else if since < 2 {
        0
    } else if since < 4 {
        1
    } else {
        2
    })
}

/// A firebolt: a flickering head and a tail that cools behind it, with embers
/// that rise off it.
fn firebolt(d: &mut DrawList, bolt: &Bolt, tick: u32) {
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

/// A chain spark: a white-hot head and a short tail that zigzags.
fn spark(d: &mut DrawList, bolt: &Bolt, tick: u32) {
    let at = bolt.pos + HAND;
    let way = bolt.vel.normalized();
    let side = vec2(-way.y, way.x);
    let mut last = at;
    for back in 1..=4u32 {
        if back > bolt.age + 1 {
            break;
        }
        let jag = (wobble(tick + back, bolt.id) % 5) as f32 - 2.0;
        let next = at - way * (back as f32 * 2.5) + side * jag;
        let color = if back <= 2 { STORM[2] } else { STORM[1] };
        d.line(last, next, color)
            .blend(Blend::Add)
            .tag("spark", bolt.id);
        last = next;
    }
    d.circle(at, 1.5, STORM[1])
        .blend(Blend::Add)
        .tag("spark", bolt.id);
    d.rect(Rect::centered(at, 1.0, 1.0), STORM[3])
        .tag("spark", bolt.id);
}

/// An ice lance: a long shard of ice, bright at its point, with frost that
/// falls behind it.
fn lance(d: &mut DrawList, bolt: &Bolt) {
    let at = bolt.pos + HAND;
    let way = bolt.vel.normalized();
    let tail = at - way * 7.0;
    d.line(tail, at, FROST[1])
        .blend(Blend::Add)
        .tag("lance", bolt.id);
    d.line(at - way * 3.0, at, FROST[3]).tag("lance", bolt.id);
    for mote in 0..3u32 {
        let age = (bolt.age + mote * 3) % 9;
        let at = tail - way * (age as f32 * 1.2) + vec2(0.0, age as f32 * 0.4);
        d.rect(
            Rect::centered(at, 1.0, 1.0),
            FROST[2].with_alpha(230 - 25 * age as u8),
        )
        .blend(Blend::Add)
        .tag("lance_frost", bolt.id);
    }
}

/// A fire pot in the air: a dark pot with a flame at its mouth.
fn pot(d: &mut DrawList, orb: &Orb, tick: u32) {
    let at = orb.pos();
    d.circle(at, 2.0, FIRE[0]).tag("pot", orb.id);
    let flick = (wobble(tick / 2, orb.id) % 3) as f32;
    d.rect(
        Rect::centered(at - vec2(0.0, 2.0 + flick * 0.5), 1.0, 2.0),
        FIRE[2],
    )
    .blend(Blend::Add)
    .tag("pot_flame", orb.id);
    for back in 1..=3u32 {
        if orb.age < back * 3 {
            break;
        }
        let then = Orb {
            age: orb.age - back * 3,
            ..orb.clone()
        };
        d.rect(
            Rect::centered(then.pos(), 1.0, 1.0),
            FIRE[1].with_alpha(220 - 50 * back as u8),
        )
        .blend(Blend::Add)
        .tag("pot_ember", orb.id);
    }
}

/// A ward about a wizard: a ring of ice at its middle, six shards that turn
/// round it, flickering as it runs out.
fn ward_bubble(d: &mut DrawList, center: Vec2, steps: u32, tick: u32, seat: u32) {
    if steps < 90 && (tick / 4).is_multiple_of(2) {
        return;
    }
    d.stroke(&ring(center, 8.0, 9.0, 20), 1.0, FROST[1].with_alpha(150))
        .closed()
        .blend(Blend::Add)
        .tag("ward", seat);
    for shard in 0..6u32 {
        let angle = tick as f32 * 0.05 + shard as f32 * std::f32::consts::TAU / 6.0;
        let (sin, cos) = trig::sin_cos(angle);
        let at = center + vec2(cos * 8.0, sin * 9.0);
        let color = if sin > 0.0 { FROST[3] } else { FROST[2] };
        d.rect(Rect::centered(at, 1.0, 1.0), color)
            .blend(Blend::Add)
            .tag("ward", seat);
    }
}

/// A thunderhead in flight: a small dark puff with a spark that jumps in it.
fn storm_orb(d: &mut DrawList, orb: &Orb, tick: u32) {
    let at = orb.pos();
    d.circle(at, 3.0, CLOUD[0]).tag("storm_orb", orb.id);
    d.circle(at - vec2(1.0, 1.0), 2.0, CLOUD[1])
        .tag("storm_orb", orb.id);
    let jump = wobble(tick / 3, orb.id) % 4;
    let (sin, cos) = trig::sin_cos(jump as f32 * 1.7);
    d.rect(
        Rect::centered(at + vec2(cos * 1.5, sin), 1.0, 1.0),
        STORM[2],
    )
    .blend(Blend::Add)
    .tag("storm_orb", orb.id);
}

/// A thunderhead's cloud: dark puffs that hang over the ground it strikes,
/// a faint ring where it can reach, and its belly lit as it strikes.
fn thunderhead(d: &mut DrawList, cloud: &Patch, tick: u32) {
    let left = cloud.left().min(0.15) / 0.15;
    let ground = cloud.pos;
    let top = ground - vec2(0.0, CLOUD_HIGH);
    let since = tick.saturating_sub(cloud.struck_at);
    let lit = cloud.struck_at > 0 && since < 6;
    let alpha = (60.0 * left) as u8;
    d.stroke(
        &ring(ground, cloud.reach, cloud.reach * 0.55, 28),
        1.0,
        STORM[0].with_alpha(alpha),
    )
    .closed()
    .tag("storm_ring", cloud.id);
    // Puffs drift a little each way as the cloud churns.
    let puffs = [
        (-7.0, 1.0, 4.5),
        (0.0, -1.5, 6.0),
        (7.0, 1.0, 4.5),
        (-3.0, 2.5, 4.0),
        (4.0, 2.5, 4.0),
    ];
    for (index, (x, y, r)) in puffs.into_iter().enumerate() {
        let drift = ((wobble(tick / 20 + index as u32, cloud.id) % 3) as f32 - 1.0) * 0.5;
        let r = r * left.max(0.3);
        let at = top + vec2(x + drift, y);
        d.circle(at, r, CLOUD[0]).tag("cloud", cloud.id);
        d.circle(at - vec2(0.5, 1.0), r - 1.0, CLOUD[1])
            .tag("cloud", cloud.id);
    }
    let belly = if lit { STORM[2] } else { STORM[0] };
    d.rect(
        Rect::centered(top + vec2(0.0, 5.0), 12.0 * left.max(0.3), 1.0),
        belly.with_alpha(if lit { 230 } else { 120 }),
    )
    .blend(Blend::Add)
    .tag("cloud_belly", cloud.id);
}

/// Fire on the ground where a pot burst: flames scattered over it that rise
/// and die, fewer as it burns out.
fn fire_patch(d: &mut DrawList, patch: &Patch, tick: u32) {
    let left = patch.left();
    let strength = left.min(0.25) * 4.0;
    d.ellipse(
        patch.pos,
        patch.reach,
        patch.reach * 0.55,
        FIRE[0].with_alpha((70.0 * strength) as u8),
    )
    .blend(Blend::Add)
    .tag("fire_patch", patch.id);
    let flames = ((10.0 + patch.reach) * left.max(0.35)) as u32;
    for flame in 0..flames {
        let roll = wobble(flame, patch.id);
        let angle = (roll % 360) as f32 * std::f32::consts::TAU / 360.0;
        let out = ((roll >> 9) % 100) as f32 / 100.0;
        let (sin, cos) = trig::sin_cos(angle);
        let base = patch.pos + vec2(cos, sin * 0.55) * (patch.reach * out.sqrt() * 0.9);
        let phase = (tick / 3 + flame * 5) % 8;
        let tall = 2.0 + (phase % 4) as f32;
        d.rect(Rect::new(base.x - 1.0, base.y - 2.0, 2.0, 2.0), FIRE[0])
            .blend(Blend::Add)
            .tag("flame", patch.id);
        d.rect(
            Rect::new(base.x - 0.5, base.y - 2.0 - tall, 1.0, tall),
            cool(&FIRE, 1.0 - phase as f32 / 10.0),
        )
        .blend(Blend::Add)
        .tag("flame", patch.id);
    }
}

/// Chains in the air: an iron weight that turns as it flies, its links
/// trailing behind.
fn chain_orb(d: &mut DrawList, orb: &Orb) {
    let at = orb.pos();
    for back in 1..=5u32 {
        if orb.age < back * 2 {
            break;
        }
        let then = Orb {
            age: orb.age - back * 2,
            ..orb.clone()
        };
        let color = if back % 2 == 0 { EARTH[2] } else { EARTH[1] };
        d.rect(Rect::centered(then.pos(), 1.0, 1.0), color)
            .tag("orb", orb.id);
    }
    d.circle(at, 2.0, EARTH[1]).tag("orb", orb.id);
    d.circle(at, 1.0, EARTH[3]).blend(Blend::Add).tag("orb", orb.id);
}

/// The brown of the straw and leaves the wind carries.
const LITTER: [Color; 2] = [Color::hex(0x7a5a3a), Color::hex(0xb89a62)];

/// A gust: bowed fronts of air that run out over its cone one behind another,
/// streaks between them, and litter blown along.
fn gust(d: &mut DrawList, blast: &Blast, index: u32) {
    let way = blast.to - blast.pos;
    let range = way.length().max(1.0);
    let wide: f32 = (blast.reach / range).clamp(0.05, 0.99);
    let half = trig::atan2(wide, (1.0 - wide * wide).sqrt());
    let mid = trig::atan2(way.y, way.x);
    let t = (blast.age + 1) as f32 / BLAST_LIFE as f32;
    let at = |turn: f32, out: f32| {
        let (sin, cos) = trig::sin_cos(mid + half * turn);
        blast.pos + vec2(cos, sin) * out + HAND * 0.5
    };
    for front in 0..3u32 {
        let out = t * 1.35 - front as f32 * 0.17;
        if !(0.08..=1.0).contains(&out) {
            continue;
        }
        let fade = ((1.0 - out) * 230.0) as u8 + 20;
        let arc: Vec<Vec2> = (0..=10)
            .map(|step| {
                let turn = step as f32 / 5.0 - 1.0;
                at(turn, range * out * (1.0 - 0.12 * turn * turn))
            })
            .collect();
        let color = if front == 0 { WIND[2] } else { WIND[1] };
        d.stroke(&arc, 1.0, color.with_alpha(fade))
            .blend(Blend::Add)
            .tag("gust", index);
    }
    for streak in 0..9u32 {
        let roll = wobble(streak, index + 11);
        let turn = (roll % 200) as f32 / 100.0 - 1.0;
        let out = t * (0.8 + ((roll >> 9) % 50) as f32 / 100.0);
        if out > 1.0 {
            continue;
        }
        let from = (range * out - 7.0).max(4.0);
        d.line(at(turn, from), at(turn, range * out), WIND[1].with_alpha(150))
            .blend(Blend::Add)
            .tag("gust", index);
        if streak % 3 == 0 {
            let leaf = at(turn * 0.8, range * out * 0.9);
            d.rect(Rect::centered(leaf, 2.0, 1.0), LITTER[streak as usize / 3 % 2])
                .tag("gust", index);
        }
    }
}

/// A tornado in the air, not yet down: a small knot of wind that turns.
fn whirl(d: &mut DrawList, orb: &Orb, tick: u32) {
    let at = orb.pos();
    for ring_of in 0..3u32 {
        let sway = trig::sin_cos(tick as f32 * 0.5 + ring_of as f32).0;
        let wide = 1.5 + ring_of as f32;
        let middle = at + vec2(sway, 2.0 - 2.0 * ring_of as f32);
        d.stroke(&ring(middle, wide, wide * 0.4, 10), 1.0, WIND[1])
            .closed()
            .blend(Blend::Add)
            .tag("orb", orb.id);
    }
    d.rect(Rect::centered(at, 1.0, 1.0), WIND[3]).tag("orb", orb.id);
}

/// How high a tornado's funnel stands.
const FUNNEL: f32 = 30.0;

/// A tornado: a funnel of turning hoops, narrow at the foot and wide at the
/// top, that sways as it goes, with litter flung round it and dust where it
/// touches the ground out to where it catches.
fn tornado(d: &mut DrawList, funnel: &Patch, tick: u32) {
    let grown = (funnel.age as f32 / 14.0).min(1.0);
    let left = ((funnel.life - funnel.age.min(funnel.life)) as f32 / 14.0).min(1.0);
    let strength = grown * left;
    let ground = funnel.pos;
    d.ellipse(
        ground,
        funnel.reach,
        funnel.reach * 0.55,
        WIND[0].with_alpha((46.0 * strength) as u8),
    )
    .blend(Blend::Add)
    .tag("tornado", funnel.id);
    // Three arcs of dust that chase each other round its reach.
    for arc in 0..3u32 {
        let start = tick as f32 * 0.16 + arc as f32 * std::f32::consts::TAU / 3.0;
        let line: Vec<Vec2> = (0..7)
            .map(|step| {
                let (sin, cos) = trig::sin_cos(start + step as f32 * 0.17);
                ground + vec2(cos, sin * 0.55) * funnel.reach
            })
            .collect();
        d.stroke(&line, 1.0, WIND[1].with_alpha((170.0 * strength) as u8))
            .blend(Blend::Add)
            .tag("tornado", funnel.id);
    }
    let hoops = 11u32;
    for hoop in 0..hoops {
        let up = hoop as f32 / (hoops - 1) as f32;
        let sway = trig::sin_cos(tick as f32 * 0.09 + up * 2.6).0 * (1.0 + 3.0 * up);
        let middle = ground + vec2(sway, -FUNNEL * up * grown);
        let wide = (2.0 + 11.0 * up * up + 2.0 * up) * strength.max(0.2);
        d.ellipse(middle, wide, wide * 0.38, WIND[0].with_alpha((70.0 * strength) as u8))
            .blend(Blend::Add)
            .tag("tornado", funnel.id);
        // The lit part of each hoop runs round it, faster at the foot.
        let start = tick as f32 * (0.55 - 0.25 * up) + hoop as f32 * 1.3;
        let lit: Vec<Vec2> = (0..6)
            .map(|step| {
                let (sin, cos) = trig::sin_cos(start + step as f32 * 0.42);
                middle + vec2(cos * wide, sin * wide * 0.38)
            })
            .collect();
        let color = if hoop % 3 == 0 { WIND[2] } else { WIND[1] };
        d.stroke(&lit, 1.0, color.with_alpha((190.0 * strength) as u8))
            .blend(Blend::Add)
            .tag("tornado", funnel.id);
    }
    for leaf in 0..8u32 {
        let roll = wobble(leaf, funnel.id);
        let up = (roll % 100) as f32 / 100.0;
        let turn = tick as f32 * (0.14 + 0.08 * (1.0 - up)) + leaf as f32 * 0.8;
        let (sin, cos) = trig::sin_cos(turn);
        let out = (6.0 + 9.0 * up) * strength;
        let at = ground + vec2(cos * out, sin * out * 0.45 - FUNNEL * up * grown);
        d.rect(Rect::centered(at, 2.0, 1.0), LITTER[(leaf % 2) as usize])
            .tag("tornado", funnel.id);
    }
}

/// The circle of chains where they landed: a ring of runes on the ground
/// and links that stand up round it, sinking as it ends.
fn chains_circle(d: &mut DrawList, patch: &Patch, tick: u32) {
    let left = patch.left();
    let strength = left.min(0.2) / 0.2;
    d.ellipse(
        patch.pos,
        patch.reach,
        patch.reach * 0.55,
        EARTH[0].with_alpha((60.0 * strength) as u8),
    )
    .blend(Blend::Add)
    .tag("chains_circle", patch.id);
    d.stroke(
        &ring(patch.pos, patch.reach, patch.reach * 0.55, 24),
        1.0,
        EARTH[2].with_alpha((150.0 * strength) as u8),
    )
    .closed()
    .blend(Blend::Add)
    .tag("chains_circle", patch.id);
    // The posts round the ring, each a short run of links.
    let posts = 8u32;
    let rise = (patch.age.min(8) as f32 / 8.0) * strength;
    for post in 0..posts {
        let angle = post as f32 * std::f32::consts::TAU / posts as f32;
        let (sin, cos) = trig::sin_cos(angle);
        let base = patch.pos + vec2(cos * patch.reach, sin * patch.reach * 0.55);
        let tall = (4.0 * rise).round();
        for link in 0..tall as u32 {
            let glint = (tick / 5 + post + link).is_multiple_of(4);
            let color = if glint { EARTH[3] } else { EARTH[1] };
            d.rect(Rect::new(base.x, base.y - 1.0 - link as f32, 1.0, 1.0), color)
                .tag("chains_circle", patch.id);
        }
    }
}

/// The middle of the cell a fire burns in.
pub fn fire_middle(world: &World, fire: &crate::fields::Fire) -> Vec2 {
    world.map.cell_rect(fire.cell()).center()
}

/// Wheat on fire: an ember glow over the cell and flames that rise and die,
/// fewer as it burns out.
fn field_fire(d: &mut DrawList, world: &World, fire: &crate::fields::Fire, index: u32, tick: u32) {
    let left = fire.left(&world.tuning.fields);
    let middle = fire_middle(world, fire);
    let seed = fire.col * 131 + fire.row * 17;
    d.rect(
        Rect::centered(middle, 8.0, 8.0),
        FIRE[0].with_alpha((60.0 * left.min(0.5) * 2.0) as u8),
    )
    .blend(Blend::Add)
    .tag("field_fire", index);
    let flames = 1 + (4.0 * left.max(0.2)) as u32;
    for flame in 0..flames {
        let roll = wobble(flame, seed);
        let base = middle + vec2((roll % 7) as f32 - 3.0, ((roll >> 5) % 7) as f32 - 2.0);
        let phase = (tick / 3 + flame * 5 + seed) % 8;
        let tall = 2.0 + (phase % 4) as f32 + 2.0 * left;
        d.rect(Rect::new(base.x - 0.5, base.y - tall, 1.0, tall), cool(&FIRE, 1.0 - phase as f32 / 10.0))
            .blend(Blend::Add)
            .tag("field_flame", index);
    }
}

/// Rime's ice where a frost orb landed: a pale sheet on the ground with
/// shards that glint in turn, thinning as it melts.
fn ice_patch(d: &mut DrawList, patch: &Patch, tick: u32) {
    let left = patch.left();
    let strength = left.min(0.3) / 0.3;
    d.ellipse(
        patch.pos,
        patch.reach,
        patch.reach * 0.55,
        FROST[0].with_alpha((80.0 * strength) as u8),
    )
    .blend(Blend::Add)
    .tag("ice_patch", patch.id);
    d.stroke(
        &ring(patch.pos, patch.reach, patch.reach * 0.55, 24),
        1.0,
        FROST[2].with_alpha((120.0 * strength) as u8),
    )
    .closed()
    .blend(Blend::Add)
    .tag("ice_patch", patch.id);
    let shards = ((6.0 + patch.reach) * left.max(0.4)) as u32;
    for shard in 0..shards {
        let roll = wobble(shard, patch.id);
        let angle = (roll % 360) as f32 * std::f32::consts::TAU / 360.0;
        let out = ((roll >> 9) % 100) as f32 / 100.0;
        let (sin, cos) = trig::sin_cos(angle);
        let at = patch.pos + vec2(cos, sin * 0.55) * (patch.reach * out.sqrt() * 0.85);
        let glint = (tick / 5 + shard * 3).is_multiple_of(12);
        let color = if glint { FROST[3] } else { FROST[1] };
        d.rect(
            Rect::new(at.x - 1.0, at.y, 2.0, 1.0),
            color.with_alpha((200.0 * strength) as u8),
        )
        .blend(Blend::Add)
        .tag("ice_shard", patch.id);
    }
}

/// A nova's Pull: a ring that closes from its reach to the throw's edge,
/// with runes riding it in.
fn pull_ring(d: &mut DrawList, patch: &Patch) {
    let t = patch.age as f32 / patch.life.max(1) as f32;
    let radius = patch.pull_reach + (patch.reach - patch.pull_reach) * t;
    let alpha = (120.0 + 120.0 * t) as u8;
    d.stroke(
        &ring(patch.pos, radius, radius * 0.55, 32),
        1.0,
        ARCANE[2].with_alpha(alpha),
    )
    .closed()
    .blend(Blend::Add)
    .tag("pull_ring", patch.id);
    for rune in 0..8u32 {
        let angle = rune as f32 * std::f32::consts::TAU / 8.0 - t * 1.5;
        let (sin, cos) = trig::sin_cos(angle);
        let at = patch.pos + vec2(cos * radius, sin * radius * 0.55);
        d.rect(Rect::centered(at, 2.0, 2.0), ARCANE[3].with_alpha(alpha))
            .blend(Blend::Add)
            .tag("pull_rune", rune);
    }
}

/// Holy ground: a ring of light on the ground with runes that turn round it,
/// brighter each time it strikes.
fn holy_ground(d: &mut DrawList, patch: &Patch) {
    let left = patch.left().min(0.2) * 5.0;
    let since = (patch.age + patch.every - 1) % patch.every;
    let flash = if since < 6 {
        1.0 - since as f32 / 6.0
    } else {
        0.0
    };
    let alpha = ((110.0 + 120.0 * flash) * left) as u8;
    d.stroke(
        &ring(patch.pos, patch.reach, patch.reach * 0.55, 32),
        1.0,
        ARCANE[2].with_alpha(alpha),
    )
    .closed()
    .blend(Blend::Add)
    .tag("holy_ring", patch.id);
    let inner = patch.reach * 0.7;
    d.stroke(
        &ring(patch.pos, inner, inner * 0.55, 24),
        1.0,
        ARCANE[0].with_alpha(alpha / 2),
    )
    .closed()
    .blend(Blend::Add)
    .tag("holy_ring", patch.id);
    for rune in 0..6u32 {
        let angle = rune as f32 * std::f32::consts::TAU / 6.0 + patch.age as f32 * 0.03;
        let (sin, cos) = trig::sin_cos(angle);
        let at = patch.pos + vec2(cos * patch.reach, sin * patch.reach * 0.55);
        d.rect(Rect::centered(at, 2.0, 2.0), ARCANE[3].with_alpha(alpha))
            .blend(Blend::Add)
            .tag("holy_rune", rune);
    }
}

/// How high over the ground a meteor starts its fall, and how far to the
/// left of where it lands, so it comes in at a slant.
pub const METEOR_HIGH: f32 = 150.0;
pub const METEOR_SLANT: f32 = 0.4;

/// Where a meteor is in the air as drawn: falling at a slant onto where it
/// lands, faster as it comes.
pub fn meteor_at(orb: &Orb) -> Vec2 {
    let t = orb.t();
    let up = (1.0 - t * t) * METEOR_HIGH;
    orb.to - vec2(up * METEOR_SLANT, up)
}

/// A meteor: a glowing rock with a long tail of fire behind it, and its
/// shadow on the ground under where it will land, growing as it comes.
fn meteor(d: &mut DrawList, orb: &Orb, tick: u32) {
    let at = meteor_at(orb);
    let back = vec2(METEOR_SLANT, 1.0).normalized();
    for step in 1..=14u32 {
        let left = 1.0 - step as f32 / 15.0;
        let jitter = (wobble(tick / 2 + step, orb.id) % 3) as f32 - 1.0;
        let along = at + back * (step as f32 * 3.0) + vec2(jitter, 0.0);
        let size = (4.0 * left).max(1.0);
        d.rect(Rect::centered(along, size, size), cool(&FIRE, left))
            .blend(Blend::Add)
            .tag("meteor", orb.id);
    }
    d.circle(at, 5.0, FIRE[1])
        .blend(Blend::Add)
        .tag("meteor", orb.id);
    d.circle(at, 3.5, Color::hex(0x5a3a2a)).tag("meteor", orb.id);
    d.circle(at - vec2(1.0, 1.0), 1.5, FIRE[3])
        .blend(Blend::Add)
        .tag("meteor", orb.id);
    let t = orb.t();
    d.stroke(
        &ring(orb.to, orb.reach * t, orb.reach * 0.55 * t, 24),
        1.0,
        FIRE[2].with_alpha((80.0 + 150.0 * t) as u8),
    )
    .closed()
    .blend(Blend::Add)
    .tag("meteor_mark", orb.id);
}

/// A blizzard's snow: flakes that blow round where it was cast and fall,
/// fewer as it ends, inside a pale ring.
fn snow(d: &mut DrawList, patch: &Patch, tick: u32) {
    let left = patch.left();
    let flakes = (40.0 * left.min(0.5) * 2.0) as u32;
    for flake in 0..flakes {
        let seed = wobble(flake, patch.id);
        let angle = (seed % 628) as f32 / 100.0 + tick as f32 * 0.03;
        let far = patch.reach * ((seed >> 10) % 100) as f32 / 100.0;
        let (sin, cos) = trig::sin_cos(angle);
        let fall = ((tick + seed) % 24) as f32;
        let at = patch.pos + vec2(cos * far, sin * far * 0.55 - 12.0 + fall);
        let color = if (seed >> 3).is_multiple_of(3) { FROST[3] } else { FROST[2] };
        d.rect(Rect::centered(at, 1.0, 1.0), color.with_alpha(220))
            .blend(Blend::Add)
            .tag("snow", patch.id);
    }
    d.stroke(
        &ring(patch.pos, patch.reach, patch.reach * 0.55, 32),
        1.0,
        FROST[0].with_alpha((90.0 * left.min(0.3) / 0.3) as u8),
    )
    .closed()
    .blend(Blend::Add)
    .tag("snow_ring", patch.id);
}

/// A tempest: a wide, dark cloud over the ground it strikes, churning, its
/// belly lit as it strikes.
fn tempest(d: &mut DrawList, storm: &Patch, tick: u32) {
    let left = storm.left().min(0.15) / 0.15;
    let top = storm.pos - vec2(0.0, STORM_HIGH);
    let since = tick.saturating_sub(storm.struck_at);
    let lit = storm.struck_at > 0 && since < 5;
    d.stroke(
        &ring(storm.pos, storm.reach, storm.reach * 0.55, 32),
        1.0,
        STORM[0].with_alpha((70.0 * left) as u8),
    )
    .closed()
    .tag("tempest_ring", storm.id);
    for puff in 0..11u32 {
        let seed = wobble(puff, storm.id);
        let x = (puff as f32 - 5.0) * 5.0;
        let y = ((seed % 5) as f32 - 2.0) * 1.5;
        let drift = ((wobble(tick / 16 + puff, storm.id) % 3) as f32 - 1.0) * 0.7;
        let r = (4.0 + (seed >> 4) as f32 % 4.0) * left.max(0.3);
        let at = top + vec2(x + drift, y);
        d.circle(at, r, CLOUD[0]).tag("cloud", storm.id);
        d.circle(at - vec2(0.5, 1.0), (r - 1.0).max(0.5), CLOUD[1])
            .tag("cloud", storm.id);
    }
    let belly = if lit { STORM[2] } else { STORM[0] };
    d.rect(
        Rect::centered(top + vec2(0.0, 6.0), 44.0 * left.max(0.3), 1.0),
        belly.with_alpha(if lit { 240 } else { 110 }),
    )
    .blend(Blend::Add)
    .tag("cloud_belly", storm.id);
}

/// A rift: a tear of violet light that swirls and draws motes in from its
/// edge, brighter as it is about to blow.
fn rift(d: &mut DrawList, patch: &Patch, tick: u32) {
    let t = patch.age as f32 / patch.life.max(1) as f32;
    let size = 4.0 + 5.0 * t;
    for mote in 0..18u32 {
        let seed = wobble(mote, patch.id);
        let start = (seed % 628) as f32 / 100.0;
        let phase = ((tick + seed) % 30) as f32 / 30.0;
        let far = patch.pull_reach * (1.0 - phase);
        let (sin, cos) = trig::sin_cos(start + phase * 2.5);
        let at = patch.pos + vec2(cos * far, sin * far * 0.55);
        d.rect(Rect::centered(at, 1.0, 1.0), cool(&ARCANE, phase))
            .blend(Blend::Add)
            .tag("rift", patch.id);
    }
    d.stroke(
        &ring(patch.pos, patch.pull_reach, patch.pull_reach * 0.55, 32),
        1.0,
        ARCANE[0].with_alpha((40.0 + 60.0 * t) as u8),
    )
    .closed()
    .blend(Blend::Add)
    .tag("rift_ring", patch.id);
    d.circle(patch.pos, size + 2.0, ARCANE[0])
        .blend(Blend::Add)
        .tag("rift", patch.id);
    d.circle(patch.pos, size, INK).tag("rift", patch.id);
    d.stroke(&ring(patch.pos, size, size, 16), 1.0, ARCANE[2])
        .closed()
        .blend(Blend::Add)
        .tag("rift", patch.id);
    d.rect(Rect::centered(patch.pos, 1.0, 1.0), ARCANE[3])
        .tag("rift", patch.id);
}

/// A quake: its ring of broken ground running out, an amber seam with the
/// light of the earth under it, fading as the ground settles.
fn quake(d: &mut DrawList, patch: &Patch) {
    let front = quake_front(patch);
    let left = 1.0 - patch.age as f32 / patch.life.max(1) as f32;
    if front < 1.0 {
        return;
    }
    let rising = patch.age <= patch.every;
    let color = if rising { EARTH[2] } else { EARTH[1] };
    let points = ring(patch.pos, front, front * 0.55, 40);
    let jagged: Vec<Vec2> = points
        .iter()
        .enumerate()
        .map(|(index, at)| {
            let jag = (wobble(index as u32, patch.id) % 3) as f32 - 1.0;
            *at + vec2(0.0, jag)
        })
        .collect();
    d.stroke(&jagged, 1.0, color.with_alpha((60.0 + 180.0 * left) as u8))
        .closed()
        .blend(Blend::Add)
        .tag("quake", patch.id);
}

/// The spikes a quake throws up round its ring: where each stands, its frame
/// and which way it leans, once the ring has passed under it.
pub fn quake_spikes(patch: &Patch) -> Vec<(Vec2, u32, bool)> {
    let front = quake_front(patch);
    let mut spikes = Vec::new();
    for index in 0..QUAKE_SPIKES {
        let seed = wobble(index, patch.id);
        let angle = (index as f32 + (seed % 50) as f32 / 100.0) * std::f32::consts::TAU
            / QUAKE_SPIKES as f32;
        let far = patch.reach * (0.4 + ((seed >> 8) % 55) as f32 / 100.0);
        if far > front {
            continue;
        }
        let up = (far / patch.reach.max(1.0) * patch.every as f32).ceil() as u32;
        let since = patch.age.saturating_sub(up);
        let frame = if patch.age + 10 >= patch.life {
            3
        } else if since < 2 {
            0
        } else if since < 4 {
            1
        } else {
            2
        };
        let (sin, cos) = trig::sin_cos(angle);
        let at = patch.pos + vec2(cos * far, sin * far * 0.55 + SPIKE_GROUND);
        spikes.push((at, frame, (seed >> 3).is_multiple_of(2)));
    }
    spikes
}

/// The spikes round a quake's ring.
const QUAKE_SPIKES: u32 = 16;

/// A zombie frozen by a blizzard: a pale sheen of ice over it, and a glint
/// that runs down it.
fn ice_on(d: &mut DrawList, zombie: &zombies::Zombie, tick: u32) {
    let feet = zombie.feet();
    let (w, h) = (zombie.kind.width() as f32, zombie.kind.height() as f32);
    let body = Rect::new(feet.x - w / 2.0, feet.y - h, w, h);
    d.rect(body, FROST[0].with_alpha(45))
        .blend(Blend::Add)
        .tag("frozen", zombie.id);
    // Rime on its head and shoulders, and ice at its feet.
    d.rect(Rect::new(body.x + 1.0, body.y, w - 2.0, 1.0), FROST[2].with_alpha(160))
        .blend(Blend::Add)
        .tag("frozen", zombie.id);
    d.rect(Rect::new(body.x - 1.0, feet.y - 1.0, w + 2.0, 1.0), FROST[1].with_alpha(150))
        .blend(Blend::Add)
        .tag("frozen", zombie.id);
    let glint = ((tick / 3 + zombie.id) % (h as u32 + 12)) as f32;
    if glint < h {
        d.rect(Rect::new(body.x + 1.0, body.y + glint, 1.0, 1.0), FROST[3])
            .blend(Blend::Add)
            .tag("frozen", zombie.id);
    }
}

/// The butcher's warnings: with its head down, the lane its charge will run,
/// to a wall or its length, two lines that close in and brighten as it is
/// about to set off; with its fists up, the ring its slam will reach.
fn butcher_marks(world: &World, d: &mut DrawList) {
    let tuning = &world.tuning.zombie.charge;
    let Some(butcher) = crate::butcher::butcher(world) else {
        return;
    };
    if butcher.charging(tuning) == Some(crate::butcher::Charge::Windup) {
        let t = butcher.charge as f32 / tuning.windup.max(1) as f32;
        let from = butcher.body.center();
        let way = butcher.charge_way;
        let most = tuning.speed * tuning.steps as f32 * DT;
        let mut length = 0.0;
        while length < most {
            let ahead = from + way * (length + 4.0);
            if world.map.cell_at(ahead).is_none_or(|cell| world.map.is_solid(cell)) {
                break;
            }
            length += 4.0;
        }
        let side = vec2(-way.y, way.x) * (crate::butcher::RUN_INTO * (1.4 - 0.4 * t));
        let alpha = (60.0 + 170.0 * t) as u8;
        let color = BUTCHER_WARN.with_alpha(alpha);
        let to = from + way * length;
        for edge in [side, side * -1.0] {
            d.line(from + edge, to + edge, color)
                .blend(Blend::Add)
                .tag("charge_lane", butcher.id);
        }
        // Chevrons down the lane, running out from it as it is about to go.
        let chevrons = (length / 16.0) as u32;
        for chevron in 0..chevrons {
            let at = from + way * (chevron as f32 * 16.0 + 10.0 + 6.0 * t);
            let back = at - way * 3.0;
            d.line(back + side * 0.5, at, color)
                .blend(Blend::Add)
                .tag("charge_lane", butcher.id);
            d.line(back - side * 0.5, at, color)
                .blend(Blend::Add)
                .tag("charge_lane", butcher.id);
        }
    }
    if butcher.slam > 0 {
        let t = butcher.slam as f32 / tuning.slam_windup.max(1) as f32;
        let reach = tuning.slam_reach;
        let alpha = (70.0 + 160.0 * t) as u8;
        d.stroke(
            &ring(butcher.feet(), reach, reach * 0.55, 28),
            1.0,
            BUTCHER_WARN.with_alpha(alpha),
        )
        .closed()
        .blend(Blend::Add)
        .tag("slam_mark", butcher.id);
        let inner = reach * t;
        d.stroke(
            &ring(butcher.feet(), inner, inner * 0.55, 20),
            1.0,
            BUTCHER_WARN.with_alpha(alpha / 2),
        )
        .closed()
        .blend(Blend::Add)
        .tag("slam_mark", butcher.id);
    }
}

/// Each Hollow Rider's warning: wheeling round, its lance lowered, the way it
/// will set off, two lines and chevrons that brighten as it comes to face its
/// wizard; galloping, a trail of dust behind it.
fn rider_marks(world: &World, d: &mut DrawList) {
    let tuning = &world.tuning.zombie.riding;
    for rider in &world.zombies {
        let Some(pass) = rider.pass() else {
            continue;
        };
        let from = rider.body.center();
        let way = rider.charge_way;
        match pass {
            crate::rider::Pass::Wheel => {
                let t = (rider.charge as f32 / tuning.wheel.max(1) as f32).min(1.0);
                let most = 72.0;
                let mut length = 0.0;
                while length < most {
                    let ahead = from + way * (length + 4.0);
                    if world.map.cell_at(ahead).is_none_or(|cell| world.map.is_solid(cell)) {
                        break;
                    }
                    length += 4.0;
                }
                let side = vec2(-way.y, way.x) * (crate::rider::RIDE_INTO * (1.2 - 0.4 * t));
                let alpha = (50.0 + 170.0 * t) as u8;
                let color = BUTCHER_WARN.with_alpha(alpha);
                let to = from + way * length;
                for edge in [side, side * -1.0] {
                    d.line(from + edge, to + edge, color)
                        .blend(Blend::Add)
                        .tag("ride_lane", rider.id);
                }
                for chevron in 0..(length / 14.0) as u32 {
                    let at = from + way * (chevron as f32 * 14.0 + 10.0 + 4.0 * t);
                    let back = at - way * 3.0;
                    for edge in [side * 0.5, side * -0.5] {
                        d.line(back + edge, at, color)
                            .blend(Blend::Add)
                            .tag("ride_lane", rider.id);
                    }
                }
            }
            crate::rider::Pass::Gallop => {
                let feet = rider.feet();
                for back in 1..4 {
                    let at = feet - way * (5.0 * back as f32);
                    let size = 1.0 + ((rider.charge + back) % 2) as f32;
                    d.rect(Rect::new(at.x.round(), at.y.round() - 1.0, size, 1.0), DUST.with_alpha(160 - 40 * back as u8))
                        .tag("ride_dust", rider.id);
                }
            }
        }
    }
}

/// The cold green of a Hollow Rider's visor and its light.
pub const RIDER_EYES: Color = Color::hex(0x9ef07a);

/// The dust a galloping rider's hooves throw up.
const DUST: Color = Color::hex(0x9294a8);

/// On the ground: each cloud of a bloater's gas, a ring at its reach and
/// puffs that roll inside it, thinning as it goes; and each bone archer
/// drawing, the line its arrow will fly, brightening as it is about to loose.
fn undead_marks(world: &World, d: &mut DrawList) {
    let gas = &world.tuning.zombie.gas;
    for cloud in &world.gases {
        let left = 1.0 - cloud.age as f32 / gas.life.max(1) as f32;
        let alpha = (40.0 + 110.0 * left) as u8;
        d.stroke(
            &ring(cloud.pos, gas.reach, gas.reach * 0.55, 24),
            1.0,
            GAS[1].with_alpha(alpha),
        )
        .closed()
        .blend(Blend::Add)
        .tag("gas", cloud.id);
        for puff in 0..7u32 {
            let angle = puff as f32 * 0.9 + cloud.age as f32 * 0.02 * if puff % 2 == 0 { 1.0 } else { -1.0 };
            let (sin, cos) = trig::sin_cos(angle);
            let out = gas.reach * (0.3 + 0.1 * (puff % 4) as f32);
            let at = cloud.pos + vec2(cos * out, sin * out * 0.55);
            let size = 3.0 + (puff % 3) as f32;
            d.circle(at, size, GAS[0].with_alpha(alpha / 2))
                .blend(Blend::Add)
                .tag("gas", cloud.id);
        }
    }
    let bow = &world.tuning.zombie.bow;
    for zombie in &world.zombies {
        if zombie.kind != crate::Kind::Archer || zombie.draw == 0 {
            continue;
        }
        let Some(target) = world
            .up()
            .find(|(seat, _)| *seat as u32 == zombie.draw_on)
            .map(|(_, wizard)| wizard.center())
        else {
            continue;
        };
        let t = zombie.draw as f32 / bow.draw.max(1) as f32;
        let from = crate::undead::bow_of(zombie);
        let alpha = (30.0 + 150.0 * t) as u8;
        d.line(from, target, BUTCHER_WARN.with_alpha(alpha))
            .blend(Blend::Add)
            .tag("aim", zombie.id);
    }
}

/// The witch doctor's and the barrow king's marks on the ground: each
/// totem's ring, where the undead heal; a doll's shadow and the ring where it
/// will land, closing; the rings of a drum; the arc of the king's raised
/// sword and the ring of its raised foot, brightening; each standing stone's
/// light, and the cracks of one broken; and a doll's straw round a pinned
/// wizard's feet.
fn act_two_marks(world: &World, d: &mut DrawList) {
    let craft = &world.tuning.zombie.witchcraft;
    for zombie in &world.zombies {
        match zombie.kind {
            crate::Kind::Totem => {
                let pulse = 0.5 + 0.5 * trig::sin_cos(world.tick as f32 * 0.08).0;
                let alpha = (40.0 + 50.0 * pulse) as u8;
                let at = zombie.feet();
                d.stroke(
                    &ring(at, craft.totem_reach, craft.totem_reach * 0.55, 28),
                    1.0,
                    TOTEM_GLOW.with_alpha(alpha),
                )
                .closed()
                .blend(Blend::Add)
                .tag("totem_ring", zombie.id);
            }
            crate::Kind::Witch if zombie.drum > 0 => {
                let t = zombie.drum as f32 / craft.drum.max(1) as f32;
                for beat in 0..3 {
                    let out = (t * 3.0 + beat as f32 / 3.0).fract();
                    let reach = craft.ring_reach * out;
                    d.stroke(&ring(zombie.feet(), reach, reach * 0.55, 24), 1.0, TOTEM_GLOW.with_alpha((200.0 * (1.0 - out)) as u8))
                        .closed()
                        .blend(Blend::Add)
                        .tag("drum", zombie.id);
                }
            }
            crate::Kind::King => king_marks(world, zombie, d),
            _ => {}
        }
    }
    for doll in &world.dolls {
        let t = doll.t();
        let reach = craft.doll_reach * (1.6 - 0.6 * t);
        let alpha = (60.0 + 170.0 * t) as u8;
        d.stroke(&ring(doll.to, reach, reach * 0.55, 20), 1.0, BUTCHER_WARN.with_alpha(alpha))
            .closed()
            .blend(Blend::Add)
            .tag("doll_ring", doll.id);
        d.sprite("doll", doll.pos()).tag("doll", doll.id);
    }
    for (index, stone) in world.stones.iter().enumerate() {
        let index = index as u32;
        if stone.broken {
            d.line(stone.pos + vec2(-3.0, -6.0), stone.pos + vec2(1.0, 2.0), ARROW_HEAD)
                .tag("stone", index);
            continue;
        }
        let hold = world.tuning.zombie.kingship.stone_hold.max(1);
        let filled = stone.held as f32 / hold as f32;
        let risen = crate::king::king(world)
            .is_some_and(|king| crate::king::reign(king) != crate::king::Reign::Throne);
        if risen {
            let reach = world.tuning.zombie.kingship.stone_reach;
            d.stroke(&ring(stone.pos + vec2(0.0, 4.0), reach, reach * 0.55, 24), 1.0, STONE_RUNE.with_alpha(90))
                .closed()
                .blend(Blend::Add)
                .tag("stone", index);
            if filled > 0.0 {
                let fill = reach * filled;
                d.stroke(&ring(stone.pos + vec2(0.0, 4.0), fill, fill * 0.55, 24), 1.0, STONE_RUNE)
                    .closed()
                    .blend(Blend::Add)
                    .tag("stone", index);
            }
        }
    }
    for (seat, wizard) in world.up() {
        if wizard.pinned == 0 {
            continue;
        }
        let at = wizard.feet();
        d.stroke(&ring(at, 6.0, 3.0, 12), 1.0, PIN_STRAW)
            .closed()
            .tag("pinned", seat as u32);
    }
}

/// The king's raised sword: the arc of its reach toward its way, brighter
/// as it is about to fall; and its raised foot's ring.
fn king_marks(world: &World, king: &crate::Zombie, d: &mut DrawList) {
    let tuning = &world.tuning.zombie.kingship;
    let center = king.body.center();
    if king.sweep > 0 {
        let t = king.sweep as f32 / tuning.sweep_windup.max(1) as f32;
        let alpha = (40.0 + 180.0 * t) as u8;
        let way = king.sweep_way;
        let base = trig::atan2(way.y, way.x);
        let half = tuning.sweep_arc.to_radians();
        let mut points = vec![center];
        for step in 0..=12 {
            let angle = base - half + 2.0 * half * step as f32 / 12.0;
            let (sin, cos) = trig::sin_cos(angle);
            points.push(center + vec2(cos, sin) * tuning.sweep_reach);
        }
        d.stroke(&points, 1.0, BUTCHER_WARN.with_alpha(alpha))
            .closed()
            .blend(Blend::Add)
            .tag("sweep", king.id);
    }
    if king.stamp > 0 {
        let t = king.stamp as f32 / tuning.stamp_windup.max(1) as f32;
        let reach = tuning.stamp_reach;
        d.stroke(&ring(king.feet(), reach, reach * 0.55, 28), 1.0, BUTCHER_WARN.with_alpha((60.0 + 160.0 * t) as u8))
            .closed()
            .blend(Blend::Add)
            .tag("stamp", king.id);
    }
}

/// A totem's ring, a stone's rune light, and the straw round a pinned wizard.
pub const TOTEM_GLOW: Color = Color::hex(0x9ec23a);
pub const STONE_RUNE: Color = Color::hex(0x9ab8ff);
pub const PIN_STRAW: Color = Color::hex(0xc8a860);

/// Chapter II's bosses' marks (2026-12-19): each decree's band across the
/// floor, brightening as its march nears, then the front of spears that
/// marches down it; each purse in the air and its coins on the floor with
/// the ring they draw the dead from; the Mad Regent's raised sceptre's ring;
/// the line the Jailer's chain will fly as it swings, and the chain out to
/// its hook in the air.
fn chapter_two_marks(world: &World, d: &mut DrawList) {
    let regency = &world.tuning.zombie.regency;
    let half = regency.band / 2.0;
    for decree in &world.decrees {
        let top = decree.y - half;
        match decree.front(regency) {
            None => {
                let t = decree.age as f32 / regency.decree_windup.max(1) as f32;
                let alpha = (40.0 + 150.0 * t) as u8;
                let color = BUTCHER_WARN.with_alpha(alpha);
                let fill = Rect::new(decree.x0, top, decree.x1 - decree.x0, regency.band);
                d.rect(fill, BUTCHER_WARN.with_alpha((12.0 + 36.0 * t) as u8))
                    .blend(Blend::Add)
                    .tag("decree", decree.id);
                for y in [top, top + regency.band] {
                    d.line(vec2(decree.x0, y), vec2(decree.x1, y), color)
                        .blend(Blend::Add)
                        .tag("decree", decree.id);
                }
                // Chevrons down the band the way the march will come.
                let way = if decree.from_left { 1.0 } else { -1.0 };
                let mut x = if decree.from_left { decree.x0 + 6.0 } else { decree.x1 - 6.0 };
                while (decree.x0..=decree.x1).contains(&x) {
                    let tip = vec2(x + way * 3.0 * t, decree.y);
                    d.line(tip - vec2(way * 4.0, 4.0), tip, color)
                        .blend(Blend::Add)
                        .tag("decree", decree.id);
                    d.line(tip - vec2(way * 4.0, -4.0), tip, color)
                        .blend(Blend::Add)
                        .tag("decree", decree.id);
                    x += way * 18.0;
                }
            }
            Some(front) => {
                // The front: a rank of spears across the band, their heads
                // bright, the band behind it lit where it has passed.
                let way = if decree.from_left { -1.0 } else { 1.0 };
                let wake = Rect::new(front.min(front + way * 28.0), top, 28.0, regency.band);
                d.rect(wake, BUTCHER_WARN.with_alpha(70))
                    .blend(Blend::Add)
                    .tag("march", decree.id);
                d.rect(Rect::new(front - 1.5, top, 3.0, regency.band), BUTCHER_WARN.with_alpha(200))
                    .blend(Blend::Add)
                    .tag("march", decree.id);
                let mut y = top + 3.0;
                while y < top + regency.band {
                    let foot = vec2(front - way * 3.0, y + 3.0);
                    d.line(foot, foot - vec2(-way * 4.0, 7.0), crate::view::BONE)
                        .tag("march", decree.id);
                    d.rect(Rect::centered(foot - vec2(-way * 4.0, 7.0), 2.0, 2.0), crate::view::REGENT)
                        .blend(Blend::Add)
                        .tag("march", decree.id);
                    y += 5.0;
                }
            }
        }
    }
    for gold in &world.golds {
        if !gold.landed() {
            let at = gold.pos();
            d.rect(Rect::centered(at, 3.0, 3.0), crate::view::REGENT)
                .tag("gold", gold.id);
            continue;
        }
        let pulse = 0.5 + 0.5 * trig::sin_cos(world.tick as f32 * 0.12).0;
        let alpha = (60.0 + 90.0 * pulse) as u8;
        let reach = regency.gold_pull;
        d.stroke(&ring(gold.to, reach, reach * 0.55, 32), 1.0, crate::view::REGENT.with_alpha(alpha))
            .closed()
            .blend(Blend::Add)
            .tag("gold_ring", gold.id);
        // The heap, and coins rolled from it.
        d.rect(Rect::centered(gold.to, 5.0, 2.0), Color::hex(0xa07a28))
            .tag("gold", gold.id);
        d.rect(Rect::centered(gold.to - vec2(0.0, 1.0), 3.0, 1.0), crate::view::REGENT)
            .tag("gold", gold.id);
        for coin in 0..7u32 {
            let angle = (gold.id * 7 + coin * 53) as f32 * 0.37;
            let (sin, cos) = trig::sin_cos(angle);
            let far = 4.0 + (coin % 3) as f32 * 3.0;
            let at = gold.to + vec2(cos * far, sin * far * 0.6);
            d.rect(Rect::centered(at, 2.0, 1.0), crate::view::REGENT)
                .tag("gold", gold.id);
        }
    }
    if let Some(regent) = crate::regent::regent(world)
        && regent.slam > 0
    {
        let t = regent.slam as f32 / regency.swing_windup.max(1) as f32;
        let reach = regency.swing_reach;
        let alpha = (70.0 + 160.0 * t) as u8;
        d.stroke(&ring(regent.feet(), reach, reach * 0.55, 28), 1.0, BUTCHER_WARN.with_alpha(alpha))
            .closed()
            .blend(Blend::Add)
            .tag("sceptre_mark", regent.id);
    }
    let jail = &world.tuning.zombie.jail;
    if let Some(jailer) = crate::jailer::jailer(world) {
        let hand = jailer.body.center();
        if jailer.chain > 0 {
            let t = jailer.chain as f32 / jail.chain_windup.max(1) as f32;
            let alpha = (60.0 + 170.0 * t) as u8;
            let color = BUTCHER_WARN.with_alpha(alpha);
            let mut length = 0.0;
            while length < jail.chain_reach {
                let ahead = hand + jailer.chain_way * (length + 4.0);
                if world.map.cell_at(ahead).is_none_or(|cell| {
                    world.map.is_solid(cell)
                        && !crate::spells::LOW.contains(&world.map.kind(cell).unwrap_or(""))
                }) {
                    break;
                }
                length += 4.0;
            }
            // Dashes along the line, closing up as it is about to throw.
            let gap = 8.0 - 4.0 * t;
            let mut along = 6.0;
            while along + 3.0 < length {
                let a = hand + jailer.chain_way * along;
                d.line(a, a + jailer.chain_way * 3.0, color)
                    .blend(Blend::Add)
                    .tag("chain_line", jailer.id);
                along += gap;
            }
            // The hook whirling over its head.
            let (sin, cos) = trig::sin_cos(world.tick as f32 * 0.6);
            let whirl = hand - vec2(0.0, 10.0) + vec2(cos * 5.0, sin * 2.0);
            d.rect(Rect::centered(whirl, 2.0, 2.0), crate::view::BONE)
                .tag("hook", jailer.id);
        }
        for hook in &world.hooks {
            d.line(hand, hook.pos, Color::hex(0xa8a8c8))
                .tag("chain", hook.id);
            d.line(hand + vec2(0.0, 1.0), hook.pos + vec2(0.0, 1.0), Color::hex(0x4a4a66))
                .tag("chain", hook.id);
            d.rect(Rect::centered(hook.pos, 4.0, 4.0), crate::view::BONE)
                .tag("hook", hook.id);
            d.rect(Rect::centered(hook.pos + hook.way * 2.0, 2.0, 2.0), BUTCHER_WARN)
                .blend(Blend::Add)
                .tag("hook", hook.id);
        }
    }
}
