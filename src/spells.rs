//! The spells, and the slots a seat holds them in. A spell is a shape, a glow
//! and its numbers in `tuning.toml`; a slot's button casts whatever spell is
//! in it. The three a wizard starts with are one of each shape: the firebolt
//! flies where the mouse points, the frost orb is thrown onto it, and the nova
//! bursts around the wizard.
//!
//! What is cast carries the numbers it was cast with, so two wizards' bolts
//! may differ and a change made while one flies does not reach it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::wizards::{CAST_SHOW, HAND};
use crate::{Event, SEATS, SpellsTuning, World, zombies};

/// The most bolts and orbs in the air; a cast past it casts nothing.
pub const MOST_BOLTS: usize = 48;
pub const MOST_ORBS: usize = 16;

/// How near a bolt passes a zombie's middle to strike it.
pub const BOLT_REACH: f32 = 5.0;

/// How high an orb's arc goes at its middle, for show.
pub const ORB_ARC: f32 = 18.0;

/// Steps a blast's light shows.
pub const BLAST_LIFE: u32 = 14;

/// How a spell is cast: fired from the wizard toward the pointer, lobbed to
/// land where the pointer was, or a blast around the wizard that is not aimed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    Fired,
    Lobbed,
    Blast,
}

/// The color a spell burns with, and what its upgrades go by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Glow {
    Fire,
    Frost,
    Storm,
    Arcane,
}

/// A spell. Which button casts it is the slot it is in, not the spell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spell {
    Firebolt,
    Frost,
    Nova,
}

impl Spell {
    pub const ALL: [Spell; 3] = [Spell::Firebolt, Spell::Frost, Spell::Nova];

    pub fn shape(self) -> Shape {
        match self {
            Spell::Firebolt => Shape::Fired,
            Spell::Frost => Shape::Lobbed,
            Spell::Nova => Shape::Blast,
        }
    }

    pub fn glow(self) -> Glow {
        match self {
            Spell::Firebolt => Glow::Fire,
            Spell::Frost => Glow::Frost,
            Spell::Nova => Glow::Arcane,
        }
    }

    /// Its word in the bar of keys.
    pub fn word(self) -> &'static str {
        match self {
            Spell::Firebolt => "fire",
            Spell::Frost => "frost",
            Spell::Nova => "nova",
        }
    }

    /// The sparks off the hand that casts it.
    pub fn cast_sparks(self) -> Emitter {
        match self {
            Spell::Firebolt => Emitter {
                count: 6,
                life: 10,
                color: Color::hex(0xffc24a),
                ..HAND_SPARKS
            },
            Spell::Frost => Emitter {
                count: 6,
                life: 12,
                color: Color::hex(0xbff4ff),
                ..HAND_SPARKS
            },
            Spell::Nova => Emitter {
                count: 10,
                life: 12,
                color: Color::hex(0xe07bff),
                ..HAND_SPARKS
            },
        }
    }
}

impl SpellsTuning {
    /// Steps between two casts of `spell`.
    pub fn wait_of(&self, spell: Spell) -> u32 {
        match spell {
            Spell::Firebolt => self.firebolt.wait,
            Spell::Frost => self.frost.wait,
            Spell::Nova => self.nova.wait,
        }
    }
}

/// The slots of a seat: the left button, the right button and Space.
pub const SLOTS: usize = 3;

/// The name of each slot's button in the bar of keys.
pub const BUTTONS: [&str; SLOTS] = ["LMB", "RMB", "Space"];

/// One slot of a seat: the spell its button casts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slot {
    pub spell: Spell,
}

impl Slot {
    /// What a wizard starts a run with, one spell of each shape.
    pub const START: [Slot; SLOTS] = [
        Slot {
            spell: Spell::Firebolt,
        },
        Slot { spell: Spell::Frost },
        Slot { spell: Spell::Nova },
    ];
}

/// Whether `input` holds the button of slot `slot`.
pub fn holds(slot: usize, input: &Input) -> bool {
    match slot {
        0 => input.mouse_left,
        1 => input.mouse_right,
        _ => input.a,
    }
}

/// A firebolt in the air, flying at the height of the hand that threw it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bolt {
    pub id: u32,
    pub by: u32,
    /// Where it is over the ground: it strikes what stands there, and is drawn
    /// a hand's height above it.
    pub pos: Vec2,
    pub vel: Vec2,
    pub age: u32,
    /// What it was cast with: the hurt it does, and the steps it flies.
    pub damage: u32,
    pub life: u32,
}

/// A frost orb thrown from a wizard's hand to land on `to`; `from` is the
/// ground under the hand.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Orb {
    pub id: u32,
    pub by: u32,
    pub from: Vec2,
    pub to: Vec2,
    pub age: u32,
    /// What it was cast with: the steps it flies, the hurt it does where it
    /// lands, how far that reaches, and the steps it slows for.
    pub flight: u32,
    pub damage: u32,
    pub reach: f32,
    pub slow_steps: u32,
}

impl Orb {
    /// How far along its flight it is, 0 to 1.
    pub fn t(&self) -> f32 {
        (self.age as f32 / self.flight.max(1) as f32).min(1.0)
    }

    /// Where it is over the ground: its shadow.
    pub fn ground(&self) -> Vec2 {
        self.from + (self.to - self.from) * self.t()
    }

    /// Where it is in the air, as drawn: it leaves the hand, arcs, and lands.
    pub fn pos(&self) -> Vec2 {
        let t = self.t();
        self.ground() + HAND * (1.0 - t) - vec2(0.0, 4.0 * ORB_ARC * t * (1.0 - t))
    }
}

/// Which spell a blast is of, for its color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BlastKind {
    Fire,
    Frost,
    Arcane,
}

/// A flash of light where a spell burst.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blast {
    pub kind: BlastKind,
    pub pos: Vec2,
    pub reach: f32,
    pub age: u32,
}

/// The sparks of each spell.
pub const FIRE_SPARKS: Emitter = Emitter {
    count: 10,
    life: 18,
    speed: 50.0,
    angle: 0.0,
    spread: std::f32::consts::TAU,
    gravity: -30.0,
    size: 1.0,
    color: Color::hex(0xffc24a),
    fade: true,
};
pub const FROST_SPARKS: Emitter = Emitter {
    count: 24,
    life: 22,
    speed: 70.0,
    angle: 0.0,
    spread: std::f32::consts::TAU,
    gravity: 20.0,
    size: 1.0,
    color: Color::hex(0xbff4ff),
    fade: true,
};
pub const NOVA_SPARKS: Emitter = Emitter {
    count: 40,
    life: 20,
    speed: 140.0,
    angle: 0.0,
    spread: std::f32::consts::TAU,
    gravity: 0.0,
    size: 1.0,
    color: Color::hex(0xe07bff),
    fade: true,
};

/// The sparks off a hand that casts, before a spell colors them.
const HAND_SPARKS: Emitter = Emitter {
    count: 6,
    life: 10,
    speed: 30.0,
    angle: 0.0,
    spread: std::f32::consts::TAU,
    gravity: -40.0,
    size: 1.0,
    color: Color::hex(0xffffff),
    fade: true,
};

/// Smoke that rises where a firebolt struck. It is drawn on the ground, under the
/// lights, so the dusk darkens it.
pub const SMOKE: Emitter = Emitter {
    count: 7,
    life: 42,
    speed: 12.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 1.4,
    gravity: -14.0,
    size: 2.0,
    color: Color::hex(0x636381),
    fade: true,
};

/// Every wizard that is up casts the spell of each slot whose button it holds
/// and whose wait is over, in the order of the seats.
pub fn cast(world: &mut World, held: &[Input; SEATS], events: &mut Vec<Event>) {
    for (seat, input) in held.iter().enumerate() {
        let slot = &world.seats[seat];
        if !slot.in_play() || slot.wizard.down {
            continue;
        }
        for index in 0..SLOTS {
            if !holds(index, input) || world.seats[seat].wizard.waits[index] > 0 {
                continue;
            }
            let spell = world.seats[seat].slots[index].spell;
            if cast_one(world, seat, spell) {
                let tick = world.tick;
                let hand = world.seats[seat].wizard.hand();
                let seed = (seat * 3 + index) as u32;
                world
                    .bursts
                    .push(Burst::new(spell.cast_sparks(), hand, tick, seed));
                let wait = world.tuning.spells.wait_of(spell);
                let wizard = &mut world.seats[seat].wizard;
                wizard.cast_spell = spell;
                wizard.waits[index] = wait;
                wizard.cast_show = CAST_SHOW;
                events.push(Event::Cast {
                    by: seat as u32,
                    spell,
                });
            }
        }
    }
}

/// Casts `spell` for `seat`, or nothing when the air is full. What it puts in
/// the air is given its numbers here, from the tuning as it is now.
fn cast_one(world: &mut World, seat: usize, spell: Spell) -> bool {
    let wizard = world.seats[seat].wizard.clone();
    let by = seat as u32;
    match spell {
        Spell::Firebolt => {
            if world.bolts.len() >= MOST_BOLTS {
                return false;
            }
            let tuning = world.tuning.spells.firebolt.clone();
            let aim = wizard.aim();
            world.bolts.push(Bolt {
                id: world.ids.next_id(),
                by,
                pos: wizard.center() + aim * 3.0,
                vel: aim * tuning.speed,
                age: 0,
                damage: tuning.damage,
                life: tuning.life,
            });
        }
        Spell::Frost => {
            if world.orbs.len() >= MOST_ORBS {
                return false;
            }
            // Thrown at the feet under the mouse, no farther than its range.
            let from = wizard.center();
            let at = wizard.aim_ground();
            let toward = at - from;
            let tuning = world.tuning.spells.frost.clone();
            let to = if toward.length() > tuning.range {
                from + toward.normalized() * tuning.range
            } else {
                at
            };
            world.orbs.push(Orb {
                id: world.ids.next_id(),
                by,
                from,
                to,
                age: 0,
                flight: tuning.flight,
                damage: tuning.damage,
                reach: tuning.reach,
                slow_steps: tuning.slow_steps,
            });
        }
        Spell::Nova => {
            let tuning = world.tuning.spells.nova.clone();
            let center = wizard.center();
            let tick = world.tick;
            world.bursts.push(Burst::new(NOVA_SPARKS, center, tick, by));
            world.blasts.push(Blast {
                kind: BlastKind::Arcane,
                pos: center,
                reach: tuning.reach,
                age: 0,
            });
            for index in 0..world.zombies.len() {
                let away = world.zombies[index].body.center() - center;
                let distance = away.length();
                if distance > tuning.reach {
                    continue;
                }
                let way = if distance > 0.0 {
                    away * (1.0 / distance)
                } else {
                    vec2(1.0, 0.0)
                };
                world.zombies[index].knock = way * tuning.push;
                zombies::hurt(world, index, tuning.damage, by);
            }
        }
    }
    true
}

/// Bolts fly and strike, orbs land and burst, and blasts fade.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let mut bolts = std::mem::take(&mut world.bolts);
    bolts.retain_mut(|bolt| {
        bolt.pos += bolt.vel * DT;
        bolt.age += 1;
        let struck = (0..world.zombies.len()).find(|&index| {
            let zombie = &world.zombies[index];
            zombie.health > 0 && zombie.body.center().distance(bolt.pos) < BOLT_REACH
        });
        let wall = match world.map.cell_at(bolt.pos) {
            Some(cell) => world.map.is_solid(cell),
            None => true,
        };
        if struck.is_some() || wall {
            let tick = world.tick;
            let at = bolt.pos + HAND;
            world
                .bursts
                .push(Burst::new(FIRE_SPARKS, at, tick, bolt.id));
            world.bursts.push(Burst::new(SMOKE, at, tick, bolt.id));
            world.blasts.push(Blast {
                kind: BlastKind::Fire,
                pos: at,
                reach: 6.0,
                age: 0,
            });
        }
        if let Some(index) = struck {
            zombies::hurt(world, index, bolt.damage, bolt.by);
            return false;
        }
        !wall && bolt.age < bolt.life
    });
    world.bolts = bolts;

    let mut orbs = std::mem::take(&mut world.orbs);
    orbs.retain_mut(|orb| {
        orb.age += 1;
        if orb.age < orb.flight {
            return true;
        }
        let at = orb.to;
        let tick = world.tick;
        world
            .bursts
            .push(Burst::new(FROST_SPARKS, at, tick, orb.id));
        world.blasts.push(Blast {
            kind: BlastKind::Frost,
            pos: at,
            reach: orb.reach,
            age: 0,
        });
        for index in 0..world.zombies.len() {
            if world.zombies[index].body.center().distance(at) <= orb.reach {
                world.zombies[index].slow = orb.slow_steps;
                zombies::hurt(world, index, orb.damage, orb.by);
            }
        }
        events.push(Event::FrostBurst { by: orb.by });
        false
    });
    world.orbs = orbs;

    world.blasts.retain_mut(|blast| {
        blast.age += 1;
        blast.age < BLAST_LIFE
    });
}
