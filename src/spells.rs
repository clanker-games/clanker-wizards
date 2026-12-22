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

use crate::picks::{self, Mastery, UPGRADES, Upgrade};
use crate::wizards::{CAST_SHOW, HAND};
use crate::{Event, SEATS, SpellsTuning, World, zombies};

/// The most bolts and orbs in the air; a cast past it casts nothing.
pub const MOST_BOLTS: usize = 48;
pub const MOST_ORBS: usize = 16;


/// How high an orb's arc goes at its middle, for show.
pub const ORB_ARC: f32 = 18.0;

/// Steps a blast's light shows.
pub const BLAST_LIFE: u32 = 14;

/// How a spell is cast: fired from the wizard toward the pointer, lobbed to
/// land where the pointer was, a blast around the wizard that is not aimed,
/// or a sweep over the ground in front of the wizard, toward the pointer,
/// with nothing that flies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shape {
    Fired,
    Lobbed,
    Blast,
    Sweep,
}

impl Shape {
    pub const ALL: [Shape; 4] = [Shape::Fired, Shape::Lobbed, Shape::Blast, Shape::Sweep];
}

/// The color a spell burns with, and what its upgrades go by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Glow {
    Fire,
    Frost,
    Storm,
    Arcane,
    Earth,
    Wind,
}

impl Glow {
    pub const ALL: [Glow; 6] = [
        Glow::Fire,
        Glow::Frost,
        Glow::Storm,
        Glow::Arcane,
        Glow::Earth,
        Glow::Wind,
    ];
}

/// A spell. Which button casts it is the slot it is in, not the spell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spell {
    Firebolt,
    Frost,
    Nova,
    /// Fired, storm: jumps from zombie to zombie.
    Spark,
    /// Fired, frost: goes through a row of them and slows them.
    Lance,
    /// Lobbed, fire: bursts and leaves a patch that burns.
    Pot,
    /// A blast, arcane: a ring on the ground that hurts the undead in it.
    Holy,
    /// Lobbed, storm: a cloud where it lands that strikes what is under it.
    Thunder,
    /// A blast, arcane: the wizard leaps toward the pointer and bursts where
    /// it lands.
    Blink,
    /// A blast, frost: a shield on the wizard and the teammates near that
    /// takes the next bite and shatters, chilling what bit.
    Ward,
    /// A sweep, earth: spikes of stone break out of the ground in a line
    /// toward the pointer, hurting and stunning what they come up under.
    Spikes,
    /// A sweep, fire: held, a cone of flame from the wizard's hand that
    /// burns all in it, until its breath runs out or it is let go.
    Breath,
    /// Lobbed, earth: chains rise in a circle where it lands and hold every
    /// zombie in it where it stands (2026-12-16).
    Chains,
    /// A blast, storm: the wizard and the teammates near walk and cast
    /// faster for a while (2026-12-16).
    Haste,
    /// A sweep, wind: a gust that throws back all in front of the wizard, and
    /// what it throws into a wall or another zombie is hurt (2026-12-21).
    Gust,
    /// Lobbed, wind: a tornado where it lands that wanders on, catches and
    /// carries what it meets, and flings it all out (2026-12-21).
    Tornado,
    /// The ultimates, one of each glow but wind, which no slot holds: a seat's fourth
    /// spell on a long wait, cast by its action, Q or the middle mouse button.
    ///
    /// Lobbed, fire: a rock falls from the sky where the pointer is.
    Meteor,
    /// A blast, frost: all round the wizard frozen, and a snowstorm left.
    Blizzard,
    /// Lobbed, storm: a storm where the pointer is that strikes at random.
    Tempest,
    /// Lobbed, arcane: a tear that drags all near in, then blows them out.
    Rift,
    /// A blast, earth: a ring of broken ground that runs out from the wizard,
    /// hurting and stunning what it passes under.
    Quake,
}

impl Spell {
    pub const ALL: [Spell; 16] = [
        Spell::Firebolt,
        Spell::Frost,
        Spell::Nova,
        Spell::Spark,
        Spell::Lance,
        Spell::Pot,
        Spell::Holy,
        Spell::Thunder,
        Spell::Blink,
        Spell::Ward,
        Spell::Spikes,
        Spell::Breath,
        Spell::Chains,
        Spell::Haste,
        Spell::Gust,
        Spell::Tornado,
    ];

    /// The ultimates, dealt on their own card and held apart from the slots.
    pub const ULTIMATES: [Spell; 5] = [
        Spell::Meteor,
        Spell::Blizzard,
        Spell::Tempest,
        Spell::Rift,
        Spell::Quake,
    ];

    /// Whether it is an ultimate.
    pub fn ultimate(self) -> bool {
        Spell::ULTIMATES.contains(&self)
    }

    pub fn shape(self) -> Shape {
        match self {
            Spell::Firebolt | Spell::Spark | Spell::Lance => Shape::Fired,
            Spell::Frost | Spell::Pot | Spell::Thunder | Spell::Chains => Shape::Lobbed,
            Spell::Tornado | Spell::Meteor | Spell::Tempest | Spell::Rift => Shape::Lobbed,
            Spell::Nova | Spell::Holy | Spell::Blink | Spell::Ward | Spell::Haste => Shape::Blast,
            Spell::Blizzard | Spell::Quake => Shape::Blast,
            Spell::Spikes | Spell::Breath | Spell::Gust => Shape::Sweep,
        }
    }

    pub fn glow(self) -> Glow {
        match self {
            Spell::Firebolt | Spell::Pot | Spell::Breath | Spell::Meteor => Glow::Fire,
            Spell::Frost | Spell::Lance | Spell::Ward | Spell::Blizzard => Glow::Frost,
            Spell::Spark | Spell::Thunder | Spell::Tempest | Spell::Haste => Glow::Storm,
            Spell::Nova | Spell::Holy | Spell::Blink | Spell::Rift => Glow::Arcane,
            Spell::Spikes | Spell::Quake | Spell::Chains => Glow::Earth,
            Spell::Gust | Spell::Tornado => Glow::Wind,
        }
    }

    /// Whether it does damage, which Power adds to.
    pub fn hurts(self) -> bool {
        self != Spell::Haste
    }

    /// Its name on a panel, twelve letters at most.
    pub fn name(self) -> &'static str {
        match self {
            Spell::Firebolt => "FIREBOLT",
            Spell::Frost => "FROST ORB",
            Spell::Nova => "ARCANE NOVA",
            Spell::Spark => "CHAIN SPARK",
            Spell::Lance => "ICE LANCE",
            Spell::Pot => "FIRE POT",
            Spell::Holy => "HOLY GROUND",
            Spell::Thunder => "THUNDERHEAD",
            Spell::Blink => "BLINK",
            Spell::Ward => "WARD",
            Spell::Spikes => "STONE SPIKES",
            Spell::Breath => "FIRE BREATH",
            Spell::Chains => "CHAINS",
            Spell::Haste => "HASTE",
            Spell::Gust => "GUST",
            Spell::Tornado => "TORNADO",
            Spell::Meteor => "METEOR",
            Spell::Blizzard => "BLIZZARD",
            Spell::Tempest => "TEMPEST",
            Spell::Rift => "RIFT",
            Spell::Quake => "QUAKE",
        }
    }

    /// What it does, in two lines of twelve letters at most, for its panel.
    pub fn says(self) -> [&'static str; 2] {
        match self {
            Spell::Firebolt => ["A FAST BOLT", "AT THE MOUSE"],
            Spell::Frost => ["SLOWS ALL IN", "ITS BURST"],
            Spell::Nova => ["THROWS BACK", "ALL AROUND"],
            Spell::Spark => ["JUMPS FROM", "ONE TO NEXT"],
            Spell::Lance => ["GOES THROUGH", "AND SLOWS"],
            Spell::Pot => ["LEAVES A", "FIRE BEHIND"],
            Spell::Holy => ["A RING THAT", "HURTS INSIDE"],
            Spell::Thunder => ["A CLOUD THAT", "ZAPS BELOW"],
            Spell::Blink => ["LEAP AND", "BURST THERE"],
            Spell::Ward => ["SHIELDS YOU", "AND FRIENDS"],
            Spell::Spikes => ["SPIKES THAT", "STUN A LINE"],
            Spell::Breath => ["HOLD FOR A", "CONE OF FIRE"],
            Spell::Chains => ["HOLDS ALL IN", "ITS CIRCLE"],
            Spell::Haste => ["YOU AND NEAR", "GO FASTER"],
            Spell::Gust => ["SLAMS THEM", "INTO WALLS"],
            Spell::Tornado => ["CATCHES AND", "CARRIES ALL"],
            Spell::Meteor => ["A ROCK OF", "FIRE FALLS"],
            Spell::Blizzard => ["FREEZES ALL", "AROUND YOU"],
            Spell::Tempest => ["A STORM THAT", "STRIKES ALL"],
            Spell::Rift => ["DRAGS ALL IN", "BLOWS OUT"],
            Spell::Quake => ["STUNS ALL", "AROUND YOU"],
        }
    }

    /// Its word in the bar of keys.
    pub fn word(self) -> &'static str {
        match self {
            Spell::Firebolt => "fire",
            Spell::Frost => "frost",
            Spell::Nova => "nova",
            Spell::Spark => "spark",
            Spell::Lance => "lance",
            Spell::Pot => "pot",
            Spell::Holy => "holy",
            Spell::Thunder => "storm",
            Spell::Blink => "blink",
            Spell::Ward => "ward",
            Spell::Spikes => "spikes",
            Spell::Breath => "breath",
            Spell::Chains => "chains",
            Spell::Haste => "haste",
            Spell::Gust => "gust",
            Spell::Tornado => "tornado",
            Spell::Meteor => "meteor",
            Spell::Blizzard => "blizzard",
            Spell::Tempest => "tempest",
            Spell::Rift => "rift",
            Spell::Quake => "quake",
        }
    }

    /// The sparks off the hand that casts it, in its glow.
    pub fn cast_sparks(self) -> Emitter {
        let (count, life) = match self.shape() {
            Shape::Fired => (6, 10),
            Shape::Lobbed => (6, 12),
            Shape::Blast => (10, 12),
            Shape::Sweep => (4, 8),
        };
        Emitter {
            count,
            life,
            color: crate::fx::colors_of(self)[2],
            ..HAND_SPARKS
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
            Spell::Spark => self.spark.wait,
            Spell::Lance => self.lance.wait,
            Spell::Pot => self.pot.wait,
            Spell::Holy => self.holy.wait,
            Spell::Thunder => self.thunder.wait,
            Spell::Blink => self.blink.wait,
            Spell::Ward => self.ward.wait,
            Spell::Spikes => self.spikes.wait,
            Spell::Breath => self.breath.wait,
            Spell::Chains => self.chains.wait,
            Spell::Haste => self.haste.wait,
            Spell::Gust => self.gust.wait,
            Spell::Tornado => self.tornado.wait,
            Spell::Meteor => self.meteor.wait,
            Spell::Blizzard => self.blizzard.wait,
            Spell::Tempest => self.tempest.wait,
            Spell::Rift => self.rift.wait,
            Spell::Quake => self.quake.wait,
        }
    }
}

/// The slots of a seat: the left button, the right button and Space, and in
/// the second act a fourth on E, each a pad's button as well and each the
/// player's to bind again (`controls.rs`).
pub const SLOTS: usize = 4;

/// The mark of each slot's button in the bar of keys, which the window names
/// for the device in hand.
pub const BUTTONS: [&str; SLOTS] = crate::controls::MARKS;

/// One slot of a seat: the spell its button casts, and the ranks of each
/// upgrade it holds, by [`picks::Upgrade::index`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slot {
    pub spell: Spell,
    /// A run kept before an upgrade was added has fewer: the rest are none.
    #[serde(deserialize_with = "ranks_of")]
    pub ranks: [u8; UPGRADES],
}

/// Ranks as they were kept, by however many upgrades there were then: a new
/// upgrade goes at the end of `Upgrade::ALL`, so the ones there keep their
/// places.
fn ranks_of<'de, D: serde::Deserializer<'de>>(from: D) -> Result<[u8; UPGRADES], D::Error> {
    let kept = Vec::<u8>::deserialize(from)?;
    let mut ranks = [0; UPGRADES];
    for (rank, kept) in ranks.iter_mut().zip(kept) {
        *rank = kept;
    }
    Ok(ranks)
}

impl Slot {
    /// A slot of `spell` with no ranks.
    pub const fn of(spell: Spell) -> Slot {
        Slot {
            spell,
            ranks: [0; UPGRADES],
        }
    }

    /// What a wizard starts a run with, one spell of each shape; the fourth
    /// slot is shut till the second act, and what it holds then is never
    /// read.
    pub const START: [Slot; SLOTS] = [
        Slot::of(Spell::Firebolt),
        Slot::of(Spell::Frost),
        Slot::of(Spell::Nova),
        Slot::of(Spell::Firebolt),
    ];
}

/// Whether `input` holds the button of slot `slot`.
pub fn holds(slot: usize, input: &Input) -> bool {
    match slot {
        0 => input.held(crate::controls::SLOT_1),
        1 => input.held(crate::controls::SLOT_2),
        2 => input.a,
        _ => input.held(crate::controls::SLOT_4),
    }
}

/// A fired spell in the air, flying at the height of the hand that threw it:
/// a firebolt, a chain spark or an ice lance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bolt {
    pub id: u32,
    pub by: u32,
    pub spell: Spell,
    /// Where it is over the ground: it strikes what stands there, and is drawn
    /// a hand's height above it.
    pub pos: Vec2,
    pub vel: Vec2,
    pub age: u32,
    /// What it was cast with: the hurt it does, and the steps it flies.
    pub damage: u32,
    pub life: u32,
    /// Zombies it may still go through, and the ones it has struck.
    pub pierce: u32,
    pub struck: Vec<u32>,
    /// Steps what it hurts burns for.
    pub burn: u32,
    /// Times it may still jump to another zombie, and how far.
    pub jumps: u32,
    pub jump_reach: f32,
    /// Steps what it hurts is slowed for, and the share of its speed it keeps.
    pub slow_steps: u32,
    pub slow: f32,
    /// Burst's: the hurt it does round what it strikes, and how far.
    #[serde(default)]
    pub splash: u32,
    #[serde(default)]
    pub splash_reach: f32,
    /// Whether it meets walls at its ground, not where it is drawn: one cast
    /// from a hand over a wall's art. Set as it leaves the hand.
    #[serde(default)]
    pub low: bool,
    /// The highest level it reaches: the one it was cast from (`heights`).
    #[serde(default)]
    pub up: u8,
}

/// A lobbed spell, a frost orb or a fire pot, thrown from a wizard's hand to land on `to`; `from` is the
/// ground under the hand.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Orb {
    pub id: u32,
    pub by: u32,
    pub spell: Spell,
    pub from: Vec2,
    pub to: Vec2,
    pub age: u32,
    /// What it was cast with: the steps it flies, the hurt it does where it
    /// lands, how far that reaches, and the steps it slows for.
    pub flight: u32,
    pub damage: u32,
    pub reach: f32,
    pub slow_steps: u32,
    /// The speed it slows to, as a share of a zombie's own.
    pub slow: f32,
    /// Steps what it hurts burns for.
    pub burn: u32,
    /// What it leaves where it lands, put there when it does.
    pub leaves: Option<Patch>,
    /// The highest level it reaches: the one it was thrown from.
    #[serde(default)]
    pub up: u8,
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
    /// Where a chain spark jumped: a bolt of light from `pos` to `to`.
    Storm,
    /// Where a fire pot burst.
    Pot,
    /// The way a wizard blinked, from `pos` to `to`.
    Blink,
    /// Where the butcher slammed the ground: a ring of dust, no light.
    Slam,
    /// A gust, blown from `pos` to `to` and `reach` to each side at its end;
    /// or, with no `to`, where a thrown zombie slammed.
    Wind,
}

/// A flash of light where a spell burst.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blast {
    pub kind: BlastKind,
    pub pos: Vec2,
    pub reach: f32,
    pub age: u32,
    /// Where a spark's jump went to; `pos` for any other blast.
    pub to: Vec2,
}

impl Blast {
    pub fn at(kind: BlastKind, pos: Vec2, reach: f32) -> Blast {
        Blast {
            kind,
            pos,
            reach,
            age: 0,
            to: pos,
        }
    }
}

/// The most patches on the ground; a cast past it leaves none.
pub const MOST_PATCHES: usize = 12;

/// The most patches of Rime's ice, kept apart from the rest so a team's ice
/// never leaves a holy ground or a fire pot without room. A frost orb past it
/// leaves none.
pub const MOST_ICE: usize = 8;

/// Whether the ground has room for one more patch of `spell`: ice is held to
/// [`MOST_ICE`] and every other patch to [`MOST_PATCHES`] among themselves.
pub fn room_for(world: &World, spell: Spell) -> bool {
    let ice = |patch: &&Patch| patch.spell == Spell::Frost;
    if spell == Spell::Frost {
        world.patches.iter().filter(ice).count() < MOST_ICE
    } else {
        world.patches.iter().filter(|patch| !ice(patch)).count() < MOST_PATCHES
    }
}

/// Ground that hurts for a while: the fire a pot leaves, or a holy ring. Every
/// `every` steps from the first it hurts each zombie in reach, sets it
/// burning, and throws it outward.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Patch {
    pub id: u32,
    pub by: u32,
    pub spell: Spell,
    pub pos: Vec2,
    pub reach: f32,
    pub age: u32,
    pub life: u32,
    pub damage: u32,
    pub every: u32,
    pub burn: u32,
    /// The speed it throws a zombie outward at, in pixels a second.
    pub push: f32,
    /// A thunderhead's: the zombies each strike reaches, the nearest first,
    /// and the step it last struck, for show.
    #[serde(default)]
    pub strikes: u32,
    #[serde(default)]
    pub struck_at: u32,
    /// Rime's ice: the steps it slows what stands on it for, and the share of
    /// its speed that keeps.
    #[serde(default)]
    pub slow_steps: u32,
    #[serde(default)]
    pub slow: f32,
    /// A nova's Pull: the draw toward its middle, in pixels a second, and how
    /// far out it reaches. At the end of its life it throws, as a nova does.
    #[serde(default)]
    pub pull: f32,
    #[serde(default)]
    pub pull_reach: f32,
    /// A rift's: the hurt it does each `every` steps while it drags in.
    #[serde(default)]
    pub tick: u32,
    /// A quake's: the steps it stuns for, the share of them a brute or a
    /// knight is stunned, and the zombies its ring has passed under.
    #[serde(default)]
    pub stun: u32,
    #[serde(default)]
    pub big: f32,
    #[serde(default)]
    pub struck: Vec<u32>,
    /// A tornado's: how it wanders on, in pixels a second. It spins what it
    /// catches at `pull`, hurts it by `tick`, and at its end flings it out at
    /// `push`, to be hurt by `damage` where it slams.
    #[serde(default)]
    pub vel: Vec2,
    /// Force's: the hurt of a slam for what it throws, 0 for none.
    #[serde(default)]
    pub slam: u32,
    /// The highest level it reaches: no higher than where it was cast from,
    /// nor than the ground it lies on (`heights::up_on`).
    #[serde(default)]
    pub up: u8,
}

impl Patch {
    /// A patch of `spell` by seat `by` reaching `reach`, at the origin, that
    /// does nothing yet: a cast fills in the rest.
    pub fn new(spell: Spell, by: u32, reach: f32) -> Patch {
        Patch {
            id: 0,
            by,
            spell,
            pos: Vec2::ZERO,
            reach,
            age: 0,
            life: 1,
            damage: 0,
            every: 1,
            burn: 0,
            push: 0.0,
            strikes: 0,
            struck_at: 0,
            slow_steps: 0,
            slow: 1.0,
            pull: 0.0,
            pull_reach: 0.0,
            tick: 0,
            stun: 0,
            big: 1.0,
            struck: Vec::new(),
            vel: Vec2::ZERO,
            slam: 0,
            up: 0,
        }
    }

    /// What is left of its life, 1 new and 0 gone.
    pub fn left(&self) -> f32 {
        1.0 - self.age as f32 / self.life.max(1) as f32
    }
}

/// The most lines of stone spikes standing at once; a cast past it casts
/// nothing.
pub const MOST_SPIKES: usize = 16;

/// The pixels between two of a line's spikes along it, and how far ahead of a
/// wall its last stops.
pub const SPIKE_STEP: f32 = 5.0;

/// Stone spikes: a line of them breaking out of the ground from `from` the
/// way `way`, `length` long and `width` each side of its middle. Their front
/// runs out to the end in `rise` steps, and every zombie it has passed under
/// is hurt and stunned once. They stand till `life`, for show, and crumble.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spikes {
    pub id: u32,
    pub by: u32,
    pub from: Vec2,
    pub way: Vec2,
    pub length: f32,
    pub width: f32,
    pub age: u32,
    pub rise: u32,
    pub life: u32,
    /// What it was cast with: the hurt it does, the steps it stuns, and the
    /// share of them a brute or a knight is stunned for.
    pub damage: u32,
    pub stun: u32,
    pub big: f32,
    /// The zombies it has struck.
    pub struck: Vec<u32>,
    /// The highest level it reaches: the one it was cast from.
    #[serde(default)]
    pub up: u8,
}

impl Spikes {
    /// How far out its front is after `age` steps.
    pub fn front_at(&self, age: u32) -> f32 {
        self.length * (age as f32 / self.rise.max(1) as f32).min(1.0)
    }

    /// Each spike of the line: how far along it is, and how far across, the
    /// same every time for the same line. Two rows, staggered, each spike a
    /// little off its row.
    pub fn each(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        let count = (self.length / SPIKE_STEP * 2.0) as u32;
        (0..count).map(move |index| {
            let along = SPIKE_STEP * 0.5 * (index + 1) as f32;
            let row = if index % 2 == 0 { -0.5 } else { 0.5 };
            let jag = (crate::fx::wobble(index, self.id) % 5) as f32 - 2.0;
            (along, self.width * row + jag)
        })
    }

    /// Where a spike `along` the line and `across` it stands on the ground.
    pub fn at(&self, along: f32, across: f32) -> Vec2 {
        let side = vec2(-self.way.y, self.way.x);
        self.from + self.way * along + side * across
    }
}

/// Whether `at` is in a breath from `center` the way `way`, `range` long and
/// as wide as the angle whose cosine is `cos` either side: one at the
/// wizard's feet is, whichever way it aims.
pub fn in_breath(center: Vec2, way: Vec2, range: f32, cos: f32, at: Vec2) -> bool {
    let to = at - center;
    let distance = to.length();
    distance <= range && (distance < 4.0 || way.dot(to * (1.0 / distance)) >= cos)
}

/// Whether nothing solid stands between `from` and `to`, looked at every few
/// pixels: a breath does not go through a wall, nor up onto high ground from
/// below it.
pub fn clear(world: &World, from: Vec2, to: Vec2) -> bool {
    let up = crate::heights::up_from(&world.map, from);
    let way = to - from;
    let looks = (way.length() / 3.0).ceil().max(1.0) as u32;
    (1..looks).all(|look| !in_wall(world, from + way * (look as f32 / looks as f32), up))
}

/// The dust where a spike breaks out of the ground, drawn on it.
pub const SPIKE_DUST: Emitter = Emitter {
    count: 3,
    life: 18,
    speed: 18.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 2.4,
    gravity: 30.0,
    size: 1.0,
    color: Color::hex(0x636381),
    fade: true,
};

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

/// The few sparks off a nova that pulls before it throws.
pub const NOVA_SPARKS_IN: Emitter = Emitter {
    count: 14,
    life: 12,
    speed: 40.0,
    ..NOVA_SPARKS
};

/// The small spray where an ice lance strikes.
pub const FROST_SPARKS_SMALL: Emitter = Emitter {
    count: 6,
    life: 12,
    ..FROST_SPARKS
};

pub const STORM_SPARKS: Emitter = Emitter {
    count: 8,
    life: 10,
    speed: 90.0,
    angle: 0.0,
    spread: std::f32::consts::TAU,
    gravity: 0.0,
    size: 1.0,
    color: Color::hex(0xfff07a),
    fade: true,
};

/// The flecks a tornado flings out as it ends, and a slam throws up.
pub const WIND_SPARKS: Emitter = Emitter {
    count: 20,
    life: 18,
    speed: 90.0,
    angle: 0.0,
    spread: std::f32::consts::TAU,
    gravity: 0.0,
    size: 1.0,
    color: Color::hex(0xd6e2e6),
    fade: true,
};
pub const SLAM_SPARKS: Emitter = Emitter {
    count: 6,
    life: 12,
    speed: 50.0,
    ..WIND_SPARKS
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
/// and whose wait is over, in the order of the seats. While its card is up a
/// seat casts nothing, and a button held as the card goes is not read until
/// it is let go.
pub fn cast(world: &mut World, held: &[Input; SEATS], events: &mut Vec<Event>) {
    for (seat, input) in held.iter().enumerate() {
        end_breaths(world, seat);
        let slot = &world.seats[seat];
        if !slot.in_play() || slot.wizard.down {
            continue;
        }
        // With its card up or its codex open a seat casts nothing, and a
        // button held as either goes is not read until it is let go.
        if picks::card_up(world, seat) || crate::codex::open(world, seat) {
            world.seats[seat].latched = std::array::from_fn(|button| holds(button, input));
            continue;
        }
        for index in 0..world.seats[seat].open() {
            if world.seats[seat].latched[index] {
                if holds(index, input) {
                    continue;
                }
                world.seats[seat].latched[index] = false;
            }
            let slot = world.seats[seat].slots[index];
            // A breath once begun breathes on to its end, held or not.
            let breathing = slot.spell == Spell::Breath && world.seats[seat].wizard.breath[index] > 0;
            if !(holds(index, input) || breathing) || world.seats[seat].wizard.waits[index] > 0 {
                continue;
            }
            let spell = slot.spell;
            let patches = world.patches.len();
            if cast_one(world, seat, slot) {
                let tick = world.tick;
                let hand = world.seats[seat].wizard.hand();
                let seed = (seat * 3 + index) as u32;
                world
                    .bursts
                    .push(Burst::new(spell.cast_sparks(), hand, tick, seed));
                let wait = slot.wait_of(&world.tuning);
                let breath = world.tuning.spells.breath.clone();
                let wizard = &mut world.seats[seat].wizard;
                wizard.cast_spell = spell;
                wizard.waits[index] = wait;
                wizard.cast_show = CAST_SHOW;
                // A breath puffs again till it runs out, held or let go.
                if spell == Spell::Breath {
                    let every = breath.every.max(1);
                    let breathed = wizard.breath[index] + every;
                    if breathed < breath.steps {
                        wizard.breath[index] = breathed;
                        wizard.waits[index] = every;
                    } else {
                        wizard.breath[index] = 0;
                    }
                }
                // A nova that pulls is heard drawing in now, and its throw
                // when the pull ends.
                if spell == Spell::Nova && world.patches.len() > patches {
                    events.push(Event::Pull { by: seat as u32 });
                    heard(world, seat, "pull", events);
                } else {
                    events.push(Event::Cast {
                        by: seat as u32,
                        spell,
                    });
                    heard(world, seat, cast_sound(spell), events);
                }
            }
        }
    }
}

/// A breath ends early only when its wizard may not cast, or its slot holds
/// another spell; its slot then waits its whole wait from then, as it does
/// when it runs out. Letting go of its button does not end it.
fn end_breaths(world: &mut World, seat: usize) {
    let seated = &world.seats[seat];
    let may = seated.in_play()
        && !seated.wizard.down
        && !picks::card_up(world, seat)
        && !crate::codex::open(world, seat);
    for index in 0..SLOTS {
        let slot = world.seats[seat].slots[index];
        if world.seats[seat].wizard.breath[index] == 0
            || (may && slot.spell == Spell::Breath)
        {
            continue;
        }
        let wait = slot.wait_of(&world.tuning);
        let wizard = &mut world.seats[seat].wizard;
        wizard.breath[index] = 0;
        wizard.waits[index] = wait;
    }
}

/// Whether seat `seat`'s wizard is breathing fire now, from any slot.
pub fn breathing(world: &World, seat: usize) -> bool {
    let seated = &world.seats[seat];
    seated.in_play() && !seated.wizard.down && seated.wizard.breath.iter().any(|b| *b > 0)
}

/// What a fired spell is cast with, before Twin fans it out.
struct Fired {
    spell: Spell,
    damage: u32,
    speed: f32,
    life: u32,
    fan: f32,
    pierce: u32,
    burn: u32,
    jumps: u32,
    jump_reach: f32,
    slow_steps: u32,
    slow: f32,
    splash: u32,
    splash_reach: f32,
}

/// What a lobbed spell is cast with, before Twin adds orbs beside it.
struct Lobbed {
    spell: Spell,
    damage: u32,
    reach: f32,
    range: f32,
    flight: u32,
    slow_steps: u32,
    slow: f32,
    burn: u32,
    leaves: Option<Patch>,
}

/// Casts the spell in `slot` for `seat`, or nothing when the air is full.
/// What it puts in the air is given its numbers here, from the tuning as it
/// is now and the slot's ranks.
fn cast_one(world: &mut World, seat: usize, slot: Slot) -> bool {
    let by = seat as u32;
    // The highest level what this cast reaches: where its wizard stands.
    let up = crate::heights::up_of(world, seat);
    let tuned = &world.tuning;
    let spells = &tuned.spells;
    let count = 1 + slot.more(tuned, Upgrade::Twin);
    // The mastery of the seat's ultimate, for an ultimate's cast.
    // Both ways once the witch doctor has fallen.
    let witch_down = world.waves.witch_down;
    let own = &world.seats[seat];
    let has = |mastery: Mastery| slot.spell.ultimate() && own.masters(mastery, witch_down);
    let masteries = &tuned.masteries;
    let chill = |base: u32, share: f32| {
        let steps = slot.grown(tuned, Upgrade::DeepChill, base as f32).round() as u32;
        (steps, share / slot.grown(tuned, Upgrade::DeepChill, 1.0))
    };
    match slot.spell {
        Spell::Firebolt => {
            let tuning = &spells.firebolt;
            let damage = slot.damage(tuned, tuning.damage);
            let share = tuned.upgrades.burst.each * f32::from(slot.rank(Upgrade::Burst));
            let fired = Fired {
                spell: Spell::Firebolt,
                damage,
                speed: tuning.speed,
                life: tuning.life,
                fan: tuning.fan,
                pierce: slot.more(tuned, Upgrade::Pierce),
                burn: slot.more(tuned, Upgrade::Burning),
                jumps: 0,
                jump_reach: 0.0,
                slow_steps: 0,
                slow: 1.0,
                splash: (damage as f32 * share).round() as u32,
                splash_reach: tuning.burst_reach,
            };
            fire(world, seat, fired, count)
        }
        Spell::Spark => {
            let tuning = &spells.spark;
            let fired = Fired {
                spell: Spell::Spark,
                damage: slot.damage(tuned, tuning.damage),
                speed: tuning.speed,
                life: tuning.life,
                fan: tuning.fan,
                pierce: slot.more(tuned, Upgrade::Pierce),
                burn: 0,
                jumps: tuning.jumps + slot.more(tuned, Upgrade::Arc),
                jump_reach: tuning.jump_reach,
                slow_steps: 0,
                slow: 1.0,
                splash: 0,
                splash_reach: 0.0,
            };
            fire(world, seat, fired, count)
        }
        Spell::Lance => {
            let tuning = &spells.lance;
            let (slow_steps, slow) = chill(tuning.slow_steps, tuning.slow);
            let fired = Fired {
                spell: Spell::Lance,
                damage: slot.damage(tuned, tuning.damage),
                speed: tuning.speed,
                life: tuning.life,
                fan: tuning.fan,
                pierce: tuning.pierce + slot.more(tuned, Upgrade::Pierce),
                burn: 0,
                jumps: 0,
                jump_reach: 0.0,
                slow_steps,
                slow,
                splash: 0,
                splash_reach: 0.0,
            };
            fire(world, seat, fired, count)
        }
        Spell::Frost => {
            let tuning = &spells.frost;
            let (slow_steps, slow) = chill(tuning.slow_steps, tuning.slow);
            let reach = slot.reach(tuned, tuning.reach);
            let rime = tuned.upgrades.rime.each * f32::from(slot.rank(Upgrade::Rime));
            let ice = (rime > 0.0).then(|| Patch {
                life: (tuning.rime_steps as f32 * rime).round().max(1.0) as u32,
                every: tuning.rime_every.max(1),
                slow_steps,
                slow,
                ..Patch::new(Spell::Frost, by, reach)
            });
            let lobbed = Lobbed {
                spell: Spell::Frost,
                damage: slot.damage(tuned, tuning.damage),
                reach,
                range: tuning.range,
                flight: tuning.flight,
                slow_steps,
                slow,
                burn: 0,
                leaves: ice,
            };
            lob(world, seat, lobbed, count)
        }
        Spell::Pot => {
            let tuning = &spells.pot;
            let reach = slot.reach(tuned, tuning.reach);
            let burn = tuning.burn + slot.more(tuned, Upgrade::Burning);
            let patch = Patch {
                id: 0,
                by,
                spell: Spell::Pot,
                pos: vec2(0.0, 0.0),
                reach,
                age: 0,
                life: tuning.patch_steps,
                damage: slot.damage(tuned, tuning.patch_damage),
                every: tuning.patch_every.max(1),
                burn,
                push: 0.0,
                strikes: 0,
                struck_at: 0,
                ..Patch::new(Spell::Pot, by, 0.0)
            };
            let lobbed = Lobbed {
                spell: Spell::Pot,
                damage: slot.damage(tuned, tuning.damage),
                reach,
                range: tuning.range,
                flight: tuning.flight,
                slow_steps: 0,
                slow: 1.0,
                burn,
                leaves: Some(patch),
            };
            lob(world, seat, lobbed, count)
        }
        Spell::Thunder => {
            let tuning = &spells.thunder;
            let reach = slot.reach(tuned, tuning.reach);
            let cloud = Patch {
                id: 0,
                by,
                spell: Spell::Thunder,
                pos: vec2(0.0, 0.0),
                reach,
                age: 0,
                life: tuning.cloud_steps,
                damage: slot.damage(tuned, tuning.strike_damage),
                every: tuning.strike_every.max(1),
                burn: 0,
                push: 0.0,
                strikes: tuning.strikes + slot.more(tuned, Upgrade::Arc),
                struck_at: 0,
                ..Patch::new(Spell::Thunder, by, reach)
            };
            let lobbed = Lobbed {
                spell: Spell::Thunder,
                damage: slot.damage(tuned, tuning.damage),
                reach,
                range: tuning.range,
                flight: tuning.flight,
                slow_steps: 0,
                slow: 1.0,
                burn: 0,
                leaves: Some(cloud),
            };
            lob(world, seat, lobbed, count)
        }
        Spell::Nova => {
            let tuning = &spells.nova;
            let damage = slot.damage(tuned, tuning.damage);
            let reach = slot.reach(tuned, tuning.reach);
            let push = slot.grown(tuned, Upgrade::Force, tuning.push);
            let slam = slam_of(tuned, &slot);
            let center = world.seats[seat].wizard.center();
            let pull = tuned.upgrades.pull.each * f32::from(slot.rank(Upgrade::Pull));
            if pull > 0.0 && room_for(world, Spell::Nova) {
                // Pull: it draws in first, and throws when its patch ends.
                let patch = Patch {
                    id: world.ids.next_id(),
                    pos: center,
                    life: tuning.pull_steps.max(1),
                    every: tuning.pull_steps.max(1),
                    damage,
                    push,
                    slam,
                    pull: tuning.pull,
                    pull_reach: reach * (1.0 + pull),
                    up,
                    ..Patch::new(Spell::Nova, by, reach)
                };
                let tick = world.tick;
                world
                    .bursts
                    .push(Burst::new(NOVA_SPARKS_IN, center, tick, by));
                world.patches.push(patch);
                // It drew the crowd onto itself: nothing hurts it till the
                // throw has them flying.
                let wizard = &mut world.seats[seat].wizard;
                wizard.dodge = wizard.dodge.max(tuning.pull_guard);
                return true;
            }
            let throw = Throw {
                reach,
                damage,
                push,
                slam,
            };
            nova_throw(world, center, throw, by, up);
            true
        }
        Spell::Blink => {
            let tuning = spells.blink.clone();
            let damage = slot.damage(tuned, tuning.damage);
            let reach = slot.reach(tuned, tuning.reach);
            let push = slot.grown(tuned, Upgrade::Force, tuning.push);
            let slam = slam_of(tuned, &slot);
            let wizard = &world.seats[seat].wizard;
            let from = wizard.center();
            let toward = wizard.aim_ground() - from;
            let way = wizard.aim();
            // Toward the pointer, as far as it or the range; with the pointer
            // on the wizard, the whole range the way it faces.
            let length = if toward.length() < 0.5 {
                tuning.range
            } else {
                toward.length().min(tuning.range)
            };
            let body = blink_landing(world, seat, way, length);
            let wizard = &mut world.seats[seat].wizard;
            wizard.body = body;
            wizard.knock = Vec2::ZERO;
            // A blink out of a drop ends the drop.
            if wizard.hop.take().is_some() {
                wizard.dash = 0;
            }
            // Guarded as a dash guards, from the cast: nothing hurts it, and
            // it does not flicker as a wizard just hurt does, which read as a
            // hurt on landing (playtest, 2026-12-16).
            wizard.dodge = wizard.dodge.max(tuning.guard);
            let to = wizard.center();
            let tick = world.tick;
            world.bursts.push(Burst::new(NOVA_SPARKS, from, tick, by));
            world.bursts.push(Burst::new(NOVA_SPARKS, to, tick, by + 7));
            world.blasts.push(Blast {
                to,
                ..Blast::at(BlastKind::Blink, from, 0.0)
            });
            world.blasts.push(Blast::at(BlastKind::Arcane, to, reach));
            // Its burst reaches from where it lands.
            let up = crate::heights::up_of(world, seat);
            for index in 0..world.zombies.len() {
                let away = world.zombies[index].body.center() - to;
                if away.length() > reach || !crate::heights::reaches_zombie(world, up, index) {
                    continue;
                }
                fling(world, index, outward(away) * push, slam, by);
                zombies::hit(world, index, damage, by, to);
            }
            true
        }
        Spell::Chains => {
            let tuning = &spells.chains;
            let reach = slot.reach(tuned, tuning.reach);
            let hold = slot.grown(tuned, Upgrade::Tremor, tuning.hold as f32).round() as u32;
            let circle = Patch {
                life: hold.max(1),
                every: tuning.every.max(1),
                ..Patch::new(Spell::Chains, by, reach)
            };
            let lobbed = Lobbed {
                spell: Spell::Chains,
                damage: slot.damage(tuned, tuning.damage),
                reach,
                range: tuning.range,
                flight: tuning.flight,
                slow_steps: 0,
                slow: 1.0,
                burn: 0,
                leaves: Some(circle),
            };
            lob(world, seat, lobbed, count)
        }
        Spell::Haste => {
            let tuning = spells.haste.clone();
            let reach = slot.reach(tuned, tuning.reach);
            let center = world.seats[seat].wizard.center();
            let near: Vec<usize> = world
                .up()
                .filter(|(other, wizard)| {
                    *other == seat || wizard.center().distance(center) <= reach
                })
                .map(|(other, _)| other)
                .collect();
            let tick = world.tick;
            for other in near {
                let wizard = &mut world.seats[other].wizard;
                wizard.haste = wizard.haste.max(tuning.steps);
                let at = wizard.center();
                world
                    .bursts
                    .push(Burst::new(STORM_SPARKS, at, tick, by * 7 + other as u32));
            }
            world.blasts.push(Blast::at(BlastKind::Storm, center, reach));
            true
        }
        Spell::Gust => {
            let tuning = &spells.gust;
            let range = slot.reach(tuned, tuning.range);
            let damage = slot.damage(tuned, tuning.damage);
            let push = slot.grown(tuned, Upgrade::Slam, tuning.push);
            let slam = slot.grown(tuned, Upgrade::Slam, slot.damage(tuned, tuning.slam) as f32);
            let slam = slam.round() as u32;
            let (sin, cos) = engine::trig::sin_cos(tuning.spread);
            let wizard = &world.seats[seat].wizard;
            let (center, way) = (wizard.center(), wizard.aim());
            world.blasts.push(Blast {
                to: center + way * range,
                ..Blast::at(BlastKind::Wind, center, range * sin)
            });
            for index in 0..world.zombies.len() {
                let at = world.zombies[index].body.center();
                if world.zombies[index].health == 0
                    || !in_breath(center, way, range, cos, at)
                    || !crate::heights::reaches_zombie(world, up, index)
                    || !clear(world, center, at)
                {
                    continue;
                }
                // Out from the wizard; what stands on them, the way they aim.
                let out = at - center;
                let out = if out.length() < 4.0 { way } else { outward(out) };
                zombies::throw(world, index, out * push, slam, by);
                zombies::hit(world, index, damage, by, center);
            }
            true
        }
        Spell::Tornado => {
            let tuning = &spells.tornado;
            let reach = slot.reach(tuned, tuning.reach);
            let slam = slot.grown(tuned, Upgrade::Slam, slot.damage(tuned, tuning.slam) as f32);
            let funnel = Patch {
                life: tuning.steps.max(1),
                every: tuning.every.max(1),
                tick: slot.damage(tuned, tuning.tick),
                damage: slam.round() as u32,
                push: slot.grown(tuned, Upgrade::Slam, tuning.push),
                pull: tuning.spin,
                // It wanders on the way it was thrown.
                vel: world.seats[seat].wizard.aim() * tuning.drift,
                ..Patch::new(Spell::Tornado, by, reach)
            };
            let lobbed = Lobbed {
                spell: Spell::Tornado,
                damage: slot.damage(tuned, tuning.damage),
                reach,
                range: tuning.range,
                flight: tuning.flight,
                slow_steps: 0,
                slow: 1.0,
                burn: 0,
                leaves: Some(funnel),
            };
            lob(world, seat, lobbed, count)
        }
        Spell::Ward => {
            let tuning = spells.ward.clone();
            let (slow_steps, slow) = chill(tuning.slow_steps, tuning.slow);
            let ward = crate::wizards::Ward {
                by,
                hits: tuning.hits,
                steps: tuning.steps,
                damage: slot.damage(tuned, tuning.damage),
                reach: slot.reach(tuned, tuning.burst_reach),
                slow_steps,
                slow,
            };
            let reach = slot.reach(tuned, tuning.reach);
            let center = world.seats[seat].wizard.center();
            let tick = world.tick;
            let near: Vec<usize> = world
                .up()
                .filter(|(other, wizard)| {
                    *other == seat || wizard.center().distance(center) <= reach
                })
                .map(|(other, _)| other)
                .collect();
            for other in near {
                let wizard = &mut world.seats[other].wizard;
                wizard.ward = Some(ward.clone());
                let at = wizard.center();
                world
                    .bursts
                    .push(Burst::new(FROST_SPARKS_SMALL, at, tick, by + other as u32));
            }
            world
                .blasts
                .push(Blast::at(BlastKind::Frost, center, reach));
            true
        }
        Spell::Spikes => {
            if world.spikes.len() >= MOST_SPIKES {
                return false;
            }
            let tuning = &spells.spikes;
            let reach = slot.reach(tuned, tuning.length);
            let stun = slot.grown(tuned, Upgrade::Tremor, tuning.stun as f32).round() as u32;
            let (damage, width, rise, life, big) = (
                slot.damage(tuned, tuning.damage),
                tuning.width,
                tuning.rise.max(1),
                tuning.life,
                tuning.big,
            );
            let wizard = &world.seats[seat].wizard;
            let way = wizard.aim();
            let from = wizard.center();
            // From the wizard's feet as far as its reach or the first wall.
            let mut length = 0.0;
            let up = crate::heights::up_of(world, seat);
            while length < reach && !in_wall(world, from + way * (length + SPIKE_STEP), up) {
                length += SPIKE_STEP;
            }
            let spikes = Spikes {
                id: world.ids.next_id(),
                by,
                from,
                way,
                length,
                width,
                age: 0,
                rise,
                life: life.max(rise + 1),
                damage,
                stun,
                big,
                struck: Vec::new(),
                up,
            };
            world.spikes.push(spikes);
            true
        }
        Spell::Breath => {
            let tuning = &spells.breath;
            let range = slot.reach(tuned, tuning.range);
            let damage = slot.damage(tuned, tuning.damage);
            let burn = tuning.burn + slot.more(tuned, Upgrade::Burning);
            let (_, cos) = engine::trig::sin_cos(tuning.spread);
            let wizard = &world.seats[seat].wizard;
            let (center, way) = (wizard.center(), wizard.aim());
            // The cone lights the wheat at its far end.
            let tip = center + way * (range * 0.75);
            if clear(world, center, tip) {
                crate::fields::ignite(world, tip, range * 0.25, by);
            }
            for index in 0..world.zombies.len() {
                let at = world.zombies[index].body.center();
                if world.zombies[index].health == 0
                    || !in_breath(center, way, range, cos, at)
                    || !crate::heights::reaches_zombie(world, up, index)
                {
                    continue;
                }
                if !clear(world, center, at) {
                    continue;
                }
                zombies::burn(world, index, burn, by);
                // It comes from the wizard: a knight's shield turns it.
                zombies::hit(world, index, damage, by, center);
            }
            true
        }
        Spell::Meteor => {
            let tuning = &spells.meteor;
            // The great meteor is bigger in all; starfall is more and smaller.
            let great = if has(Mastery::GreatMeteor) { masteries.great_meteor } else { 1.0 };
            let (times, count) = if has(Mastery::Starfall) {
                (great * masteries.starfall_share, masteries.starfall.max(1))
            } else {
                (great, 1)
            };
            let fire = Patch {
                life: tuning.patch_steps.max(1),
                damage: tuning.patch_damage,
                every: tuning.patch_every.max(1),
                burn: tuning.burn,
                ..Patch::new(Spell::Pot, by, tuning.patch_reach * times)
            };
            let lobbed = Lobbed {
                spell: Spell::Meteor,
                damage: (tuning.damage as f32 * times).round() as u32,
                reach: tuning.reach * times,
                range: tuning.range,
                flight: tuning.flight.max(1),
                slow_steps: 0,
                slow: 1.0,
                burn: tuning.burn,
                leaves: Some(fire),
            };
            lob(world, seat, lobbed, count)
        }
        Spell::Blizzard => {
            let mut tuning = spells.blizzard.clone();
            let mut hail = (0, SNOW_EVERY);
            if has(Mastery::Whiteout) {
                tuning.reach *= masteries.whiteout;
                tuning.freeze = (tuning.freeze as f32 * masteries.whiteout).round() as u32;
            }
            if has(Mastery::Hailstorm) {
                hail = (masteries.hail_damage, masteries.hail_every.max(1));
                let snow = tuning.snow_steps as f32 * masteries.hail_snow;
                tuning.snow_steps = snow.round() as u32;
            }
            let center = world.seats[seat].wizard.center();
            let tick = world.tick;
            world.bursts.push(Burst::new(FROST_SPARKS, center, tick, by));
            world
                .blasts
                .push(Blast::at(BlastKind::Frost, center, tuning.reach));
            for index in 0..world.zombies.len() {
                let zombie = &world.zombies[index];
                if zombie.health == 0
                    || zombie.body.center().distance(center) > tuning.reach
                    || !crate::heights::reaches_zombie(world, up, index)
                {
                    continue;
                }
                zombies::freeze(world, index, tuning.freeze, tuning.big);
                zombies::hurt(world, index, tuning.damage, by);
            }
            if room_for(world, Spell::Blizzard) {
                let snow = Patch {
                    id: world.ids.next_id(),
                    pos: center,
                    life: tuning.snow_steps.max(1),
                    every: hail.1,
                    damage: hail.0,
                    slow_steps: tuning.slow_steps.max(hail.1),
                    slow: tuning.slow,
                    up,
                    ..Patch::new(Spell::Blizzard, by, tuning.reach)
                };
                world.patches.push(snow);
            }
            true
        }
        Spell::Tempest => {
            if !room_for(world, Spell::Tempest) {
                return false;
            }
            let tuning = &spells.tempest;
            let long = if has(Mastery::LongStorm) { masteries.long_storm } else { 1.0 };
            let strikes = if has(Mastery::Forked) { masteries.forks.max(1) } else { 1 };
            let wizard = &world.seats[seat].wizard;
            let at = toward_pointer(wizard.center(), wizard.aim_ground(), tuning.range);
            let storm = Patch {
                id: world.ids.next_id(),
                pos: at,
                life: ((tuning.steps as f32 * long).round() as u32).max(1),
                damage: tuning.damage,
                every: tuning.every.max(1),
                strikes,
                up: crate::heights::up_on(&world.map, up, at),
                ..Patch::new(Spell::Tempest, by, tuning.reach)
            };
            world.patches.push(storm);
            true
        }
        Spell::Rift => {
            if !room_for(world, Spell::Rift) {
                return false;
            }
            let tuning = &spells.rift;
            let deep = if has(Mastery::DeepPull) { masteries.deep_pull } else { 1.0 };
            let (collapse, push) = if has(Mastery::Collapse) {
                (masteries.collapse, masteries.collapse_push)
            } else {
                (1.0, 1.0)
            };
            let wizard = &world.seats[seat].wizard;
            let at = toward_pointer(wizard.center(), wizard.aim_ground(), tuning.range);
            let rift = Patch {
                id: world.ids.next_id(),
                pos: at,
                life: tuning.steps.max(1),
                every: tuning.every.max(1),
                tick: tuning.tick,
                damage: (tuning.damage as f32 * collapse).round() as u32,
                push: tuning.push * push,
                pull: tuning.pull * deep,
                pull_reach: tuning.pull_reach * deep,
                up: crate::heights::up_on(&world.map, up, at),
                ..Patch::new(Spell::Rift, by, tuning.reach)
            };
            let tick = world.tick;
            world.bursts.push(Burst::new(NOVA_SPARKS_IN, at, tick, by));
            world.patches.push(rift);
            true
        }
        Spell::Quake => {
            if !room_for(world, Spell::Quake) {
                return false;
            }
            let tuning = &spells.quake;
            let far = if has(Mastery::FaultLine) { masteries.fault_line } else { 1.0 };
            let upheaval = if has(Mastery::Upheaval) { masteries.upheaval } else { 1.0 };
            let center = world.seats[seat].wizard.center();
            // The ring runs out at its own pace: a longer one takes longer.
            let rise = ((tuning.rise as f32 * far).round() as u32).max(1);
            let quake = Patch {
                id: world.ids.next_id(),
                pos: center,
                life: rise + QUAKE_SETTLE,
                every: rise,
                damage: (tuning.damage as f32 * upheaval).round() as u32,
                stun: (tuning.stun as f32 * upheaval).round() as u32,
                big: tuning.big,
                up,
                ..Patch::new(Spell::Quake, by, tuning.reach * far)
            };
            world.patches.push(quake);
            let reach = tuning.reach * far;
            shake_near(world, center, reach * 2.0);
            true
        }
        Spell::Holy => {
            if !room_for(world, Spell::Holy) {
                return false;
            }
            let tuning = &spells.holy;
            let center = world.seats[seat].wizard.center();
            let patch = Patch {
                id: world.ids.next_id(),
                by,
                spell: Spell::Holy,
                pos: center,
                reach: slot.reach(tuned, tuning.reach),
                age: 0,
                life: tuning.patch_steps,
                damage: slot.damage(tuned, tuning.damage),
                every: tuning.patch_every.max(1),
                burn: 0,
                push: slot.grown(tuned, Upgrade::Force, tuning.push),
                slam: slam_of(tuned, &slot),
                strikes: 0,
                struck_at: 0,
                up,
                ..Patch::new(Spell::Pot, by, 0.0)
            };
            let tick = world.tick;
            world.bursts.push(Burst::new(NOVA_SPARKS, center, tick, by));
            world
                .blasts
                .push(Blast::at(BlastKind::Arcane, center, patch.reach * 0.6));
            world.patches.push(patch);
            true
        }
    }
}

/// The hurt of a slam for what a spell with `slot`'s ranks throws back: a
/// share of it a rank of Force, and none without.
fn slam_of(tuning: &crate::Tuning, slot: &Slot) -> u32 {
    tuning.zombie.slam.force * u32::from(slot.rank(Upgrade::Force))
}

/// Throws zombie `index` at `knock`, to be hurt by `slam` where it slams if
/// that is any.
fn fling(world: &mut World, index: usize, knock: Vec2, slam: u32, by: u32) {
    if slam > 0 {
        zombies::throw(world, index, knock, slam, by);
    } else {
        world.zombies[index].knock = knock;
    }
}

/// A nova's throw: how far it reaches, its hurt, its speed, and the hurt of a
/// slam for what it throws.
struct Throw {
    reach: f32,
    damage: u32,
    push: f32,
    slam: u32,
}

/// A nova's throw from `center`: every zombie in its reach is hurt and thrown
/// outward. Only what it reaches from level `up` (`heights`).
fn nova_throw(world: &mut World, center: Vec2, throw: Throw, by: u32, up: u8) {
    let tick = world.tick;
    world.bursts.push(Burst::new(NOVA_SPARKS, center, tick, by));
    world
        .blasts
        .push(Blast::at(BlastKind::Arcane, center, throw.reach));
    for index in 0..world.zombies.len() {
        let away = world.zombies[index].body.center() - center;
        if away.length() > throw.reach || !crate::heights::reaches_zombie(world, up, index) {
            continue;
        }
        fling(world, index, outward(away) * throw.push, throw.slam, by);
        zombies::hit(world, index, throw.damage, by, center);
    }
}

/// A throw with no hurt, as a nova's, from `center`: every zombie in `reach`
/// is thrown outward at `push`. A lone wizard's stand-up makes one.
pub fn throw_back(world: &mut World, center: Vec2, reach: f32, push: f32, by: u32) {
    let tick = world.tick;
    world.bursts.push(Burst::new(NOVA_SPARKS, center, tick, by));
    world
        .blasts
        .push(Blast::at(BlastKind::Arcane, center, reach));
    for zombie in &mut world.zombies {
        let away = zombie.body.center() - center;
        if away.length() <= reach {
            zombie.knock = outward(away) * push;
        }
    }
}

/// The way out from a point `away` from a middle, or to the right from on it.
fn outward(away: Vec2) -> Vec2 {
    let distance = away.length();
    if distance > 0.0 {
        away * (1.0 / distance)
    } else {
        vec2(1.0, 0.0)
    }
}

/// Fires `count` bolts of `fired` from `seat`'s wizard, fanned about its aim
/// with the middle one on it: as many as the air has room for.
fn fire(world: &mut World, seat: usize, fired: Fired, count: u32) -> bool {
    if world.bolts.len() >= MOST_BOLTS {
        return false;
    }
    let up = crate::heights::up_of(world, seat);
    let wizard = &world.seats[seat].wizard;
    let (aim, center) = (wizard.aim(), wizard.center());
    for index in 0..count {
        if world.bolts.len() >= MOST_BOLTS {
            break;
        }
        let turn = (index as f32 - (count - 1) as f32 / 2.0) * fired.fan;
        let way = turned(aim, turn);
        world.bolts.push(Bolt {
            id: world.ids.next_id(),
            by: seat as u32,
            spell: fired.spell,
            pos: center + way * 3.0,
            vel: way * fired.speed,
            age: 0,
            damage: fired.damage,
            life: fired.life,
            pierce: fired.pierce,
            struck: Vec::new(),
            burn: fired.burn,
            jumps: fired.jumps,
            jump_reach: fired.jump_reach,
            slow_steps: fired.slow_steps,
            slow: fired.slow,
            splash: fired.splash,
            splash_reach: fired.splash_reach,
            low: false,
            up,
        });
    }
    true
}

/// Throws `count` orbs of `lobbed` from `seat`'s wizard at the feet under the
/// mouse, no farther than its range; Twin's land beside the first, across the
/// throw, one each side.
fn lob(world: &mut World, seat: usize, lobbed: Lobbed, count: u32) -> bool {
    if world.orbs.len() >= MOST_ORBS {
        return false;
    }
    let up = crate::heights::up_of(world, seat);
    let wizard = &world.seats[seat].wizard;
    let from = wizard.center();
    let at = wizard.aim_ground();
    let toward = at - from;
    let to = if toward.length() > lobbed.range {
        from + toward.normalized() * lobbed.range
    } else {
        at
    };
    let across = if toward.length() > 0.5 {
        let way = toward.normalized();
        vec2(-way.y, way.x)
    } else {
        vec2(0.0, 1.0)
    };
    for index in 0..count {
        if world.orbs.len() >= MOST_ORBS {
            break;
        }
        let side = if index % 2 == 1 { 1.0 } else { -1.0 };
        let step = index.div_ceil(2) as f32 * side;
        world.orbs.push(Orb {
            id: world.ids.next_id(),
            by: seat as u32,
            spell: lobbed.spell,
            from,
            to: to + across * (step * lobbed.reach * 1.6),
            age: 0,
            flight: lobbed.flight,
            damage: lobbed.damage,
            reach: lobbed.reach,
            slow_steps: lobbed.slow_steps,
            slow: lobbed.slow,
            burn: lobbed.burn,
            leaves: lobbed.leaves.clone(),
            up,
        });
    }
    true
}

/// `way` turned by `angle` radians, by the engine's trig so every machine
/// turns it the same.
pub fn turned(way: Vec2, angle: f32) -> Vec2 {
    if angle == 0.0 {
        return way;
    }
    let (sin, cos) = engine::trig::sin_cos(angle);
    vec2(way.x * cos - way.y * sin, way.x * sin + way.y * cos)
}

/// Bolts fly and strike, orbs land and burst, patches hurt what stands in
/// them, and blasts fade.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let mut bolts = std::mem::take(&mut world.bolts);
    bolts.retain_mut(|bolt| step_bolt(world, bolt));
    world.bolts = bolts;

    let mut orbs = std::mem::take(&mut world.orbs);
    orbs.retain_mut(|orb| {
        orb.age += 1;
        if orb.age < orb.flight {
            return true;
        }
        land(world, orb, events);
        false
    });
    world.orbs = orbs;

    let mut patches = std::mem::take(&mut world.patches);
    patches.retain_mut(|patch| {
        patch.age += 1;
        if patch.spell == Spell::Thunder {
            if patch.age % patch.every == 0 {
                strike(world, patch, events);
            }
            return patch.age < patch.life;
        }
        if patch.spell == Spell::Tempest {
            if patch.age % patch.every == 0 {
                storm_strike(world, patch, events);
            }
            return patch.age < patch.life;
        }
        if patch.spell == Spell::Quake {
            quake_ring(world, patch);
            return patch.age < patch.life;
        }
        if patch.spell == Spell::Tornado {
            tornado(world, patch);
            return patch.age < patch.life;
        }
        // Chains hold what stands in their circle, seen to every `every`
        // steps, till a step after they sink.
        if patch.spell == Spell::Chains {
            if patch.age % patch.every == 1 % patch.every {
                for index in 0..world.zombies.len() {
                    let away = world.zombies[index].body.center() - patch.pos;
                    if world.zombies[index].health > 0
                        && away.length() <= patch.reach
                        && crate::heights::reaches_zombie(world, patch.up, index)
                    {
                        let left = patch.life.saturating_sub(patch.age);
                        zombies::hold(world, index, (patch.every + 1).min(left + 1));
                    }
                }
            }
            return patch.age < patch.life;
        }
        if patch.spell == Spell::Nova || patch.spell == Spell::Rift {
            let rift = patch.spell == Spell::Rift;
            // A nova draws in toward the edge of its throw, not onto the
            // wizard; a rift into its middle.
            let inner = if rift { RIFT_EYE } else { patch.reach * 0.5 };
            for index in 0..world.zombies.len() {
                let away = world.zombies[index].body.center() - patch.pos;
                let distance = away.length();
                if distance <= patch.pull_reach
                    && distance > inner
                    && crate::heights::reaches_zombie(world, patch.up, index)
                {
                    world.zombies[index].knock = outward(away) * -patch.pull;
                }
            }
            if rift && patch.tick > 0 && patch.age % patch.every == 0 {
                for index in 0..world.zombies.len() {
                    let distance = world.zombies[index].body.center().distance(patch.pos);
                    if world.zombies[index].health > 0
                        && distance <= patch.pull_reach
                        && crate::heights::reaches_zombie(world, patch.up, index)
                    {
                        zombies::hurt(world, index, patch.tick, patch.by);
                    }
                }
            }
            if patch.age >= patch.life {
                let throw = Throw {
                    reach: patch.reach,
                    damage: patch.damage,
                    push: patch.push,
                    slam: patch.slam,
                };
                nova_throw(world, patch.pos, throw, patch.by, patch.up);
                if rift {
                    shake_near(world, patch.pos, patch.reach * 3.0);
                }
                events.push(Event::Burst {
                    by: patch.by,
                    spell: patch.spell,
                });
                return false;
            }
            return true;
        }
        if patch.age % patch.every == 1 % patch.every {
            // Burning ground lights the wheat under it.
            if patch.burn > 0 {
                crate::fields::ignite(world, patch.pos, patch.reach, patch.by);
            }
            for index in 0..world.zombies.len() {
                let away = world.zombies[index].body.center() - patch.pos;
                if away.length() > patch.reach
                    || !crate::heights::reaches_zombie(world, patch.up, index)
                {
                    continue;
                }
                if patch.burn > 0 {
                    zombies::burn(world, index, patch.burn, patch.by);
                }
                if patch.slow_steps > 0 {
                    zombies::chill(&mut world.zombies[index], patch.slow_steps, patch.slow);
                }
                if patch.push > 0.0 {
                    fling(world, index, outward(away) * patch.push, patch.slam, patch.by);
                }
                if patch.damage > 0 {
                    zombies::hurt(world, index, patch.damage, patch.by);
                }
            }
        }
        patch.age < patch.life
    });
    world.patches = patches;

    let mut spikes = std::mem::take(&mut world.spikes);
    spikes.retain_mut(|spikes| {
        step_spikes(world, spikes);
        spikes.age < spikes.life
    });
    world.spikes = spikes;

    world.blasts.retain_mut(|blast| {
        blast.age += 1;
        blast.age < BLAST_LIFE
    });
}

/// How far out of a tornado's middle what it caught is spun, as a share of
/// its reach.
const SPUN_AT: f32 = 0.45;

/// One step of a tornado: it wanders on till a wall stops it, and all in its
/// reach but a boss is caught, spun round its middle and carried along, hurt
/// every so many steps. As it ends it flings them all out, thrown as a gust
/// throws.
fn tornado(world: &mut World, funnel: &mut Patch) {
    let to = funnel.pos + funnel.vel * DT;
    if in_wall(world, to, funnel.up) {
        funnel.vel = Vec2::ZERO;
    } else {
        funnel.pos = to;
    }
    let ends = funnel.age >= funnel.life;
    let hurts = funnel.tick > 0 && funnel.age.is_multiple_of(funnel.every);
    for index in 0..world.zombies.len() {
        let zombie = &mut world.zombies[index];
        let away = zombie.body.center() - funnel.pos;
        let distance = away.length();
        if zombie.health == 0
            || zombie.hop.is_some()
            || distance > funnel.reach
            || !crate::heights::reaches_zombie(world, funnel.up, index)
        {
            continue;
        }
        let out = outward(away);
        if ends {
            zombies::throw(world, index, out * funnel.push, funnel.damage, funnel.by);
        } else {
            let round = vec2(-out.y, out.x) * funnel.pull;
            let back = ((funnel.reach * SPUN_AT - distance) * 5.0).clamp(-90.0, 90.0);
            let turned_left = (funnel.age / 5 + index as u32).is_multiple_of(2);
            zombies::catch(world, index, funnel.vel + round + out * back, turned_left);
        }
        if hurts {
            zombies::hurt(world, index, funnel.tick, funnel.by);
        }
    }
    if ends {
        let tick = world.tick;
        world
            .bursts
            .push(Burst::new(WIND_SPARKS, funnel.pos, tick, funnel.id));
        world
            .blasts
            .push(Blast::at(BlastKind::Wind, funnel.pos, funnel.reach));
    }
}

/// One step of a bolt: it flies, and strikes the first zombie it reaches that
/// it has not struck. Then it jumps if it may, goes on if it pierces, or ends.
/// Whether it is still in the air.
fn step_bolt(world: &mut World, bolt: &mut Bolt) -> bool {
    let before = bolt.pos;
    let lift = wall_lift(world, bolt);
    bolt.pos += bolt.vel * DT;
    bolt.age += 1;
    let mut wall = in_wall(world, bolt.pos + lift, bolt.up);
    if wall && let Some(along) = graze(world, before + lift, bolt.vel, bolt.up) {
        bolt.vel = along;
        bolt.pos = before + along * DT;
        wall = in_wall(world, bolt.pos + lift, bolt.up);
    }
    let struck = (0..world.zombies.len()).find(|&index| {
        let zombie = &world.zombies[index];
        zombie.health > 0
            && crate::heights::reaches_zombie(world, bolt.up, index)
            && zombie.struck_at(bolt.pos)
            && !bolt.struck.contains(&zombie.id)
            && !crate::undead::faded(zombie, world.tick, &world.tuning.zombie.fade)
    });
    if struck.is_some() || wall {
        let tick = world.tick;
        let at = bolt.pos + HAND;
        let (sparks, kind) = match bolt.spell.glow() {
            Glow::Fire => (FIRE_SPARKS, BlastKind::Fire),
            Glow::Storm => (STORM_SPARKS, BlastKind::Fire),
            _ => (FROST_SPARKS_SMALL, BlastKind::Fire),
        };
        world.bursts.push(Burst::new(sparks, at, tick, bolt.id));
        if bolt.spell.glow() == Glow::Fire {
            world.bursts.push(Burst::new(SMOKE, at, tick, bolt.id));
        }
        world.blasts.push(Blast::at(kind, at, 6.0));
    }
    // A firebolt lights the wheat where it ends.
    if bolt.spell.glow() == Glow::Fire
        && (struck.is_some() || wall || bolt.age >= bolt.life)
        && (struck.is_none() || bolt.pierce == 0)
    {
        crate::fields::ignite(world, bolt.pos, 3.0, bolt.by);
    }
    let Some(index) = struck else {
        return !wall && bolt.age < bolt.life;
    };
    if bolt.burn > 0 {
        zombies::burn(world, index, bolt.burn, bolt.by);
    }
    if bolt.slow_steps > 0 {
        zombies::chill(&mut world.zombies[index], bolt.slow_steps, bolt.slow);
    }
    bolt.struck.push(world.zombies[index].id);
    // It comes from behind where it flies.
    let from = bolt.pos - outward(bolt.vel) * 8.0;
    zombies::hit(world, index, bolt.damage, bolt.by, from);
    if bolt.splash > 0 {
        // Burst: what stands round it is caught in the fire, under the armor.
        let here = world.zombies[index].body.center();
        for other in 0..world.zombies.len() {
            let near = world.zombies[other].body.center().distance(here) <= bolt.splash_reach;
            if other != index && near && crate::heights::reaches_zombie(world, bolt.up, other) {
                zombies::hurt(world, other, bolt.splash, bolt.by);
            }
        }
        let tick = world.tick;
        world
            .bursts
            .push(Burst::new(FIRE_SPARKS, here + HAND, tick, bolt.id + 1));
        world
            .blasts
            .push(Blast::at(BlastKind::Fire, here + HAND, bolt.splash_reach));
    }
    if bolt.jumps > 0 {
        let here = world.zombies[index].body.center();
        let next = world
            .zombies
            .iter()
            .enumerate()
            .filter(|(other, zombie)| {
                zombie.health > 0
                    && !bolt.struck.contains(&zombie.id)
                    && crate::heights::reaches_zombie(world, bolt.up, *other)
            })
            .map(|(_, zombie)| zombie)
            .map(|zombie| (zombie.body.center(), zombie.body.center().distance(here)))
            .filter(|(_, distance)| *distance <= bolt.jump_reach)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((there, _)) = next {
            let speed = bolt.vel.length();
            bolt.vel = outward(there - here) * speed;
            bolt.pos = here;
            bolt.age = 0;
            bolt.jumps -= 1;
            world.blasts.push(Blast {
                to: there + HAND,
                ..Blast::at(BlastKind::Storm, here + HAND, 0.0)
            });
            return true;
        }
    }
    if bolt.pierce == 0 {
        return false;
    }
    bolt.pierce -= 1;
    !wall && bolt.age < bolt.life
}

/// One step of a line of spikes: its front runs on, dust rises where each
/// spike breaks out, and every zombie the risen line stands under that it has
/// not struck is hurt and stunned. It comes up from below, so a knight's
/// shield does not turn it.
fn step_spikes(world: &mut World, spikes: &mut Spikes) {
    spikes.age += 1;
    if spikes.age > spikes.rise {
        return;
    }
    let (before, front) = (spikes.front_at(spikes.age - 1), spikes.front_at(spikes.age));
    let tick = world.tick;
    let risen: Vec<Vec2> = spikes
        .each()
        .filter(|(along, _)| *along > before && *along <= front)
        .map(|(along, across)| spikes.at(along, across))
        .collect();
    for (index, at) in risen.into_iter().enumerate() {
        if index % 2 == 0 {
            let seed = spikes.id.wrapping_add(spikes.age * 8 + index as u32);
            world.bursts.push(Burst::new(SPIKE_DUST, at, tick, seed));
        }
    }
    for index in 0..world.zombies.len() {
        let zombie = &world.zombies[index];
        if zombie.health == 0
            || spikes.struck.contains(&zombie.id)
            || !crate::heights::reaches_zombie(world, spikes.up, index)
        {
            continue;
        }
        let to = zombie.body.center() - spikes.from;
        let along = to.dot(spikes.way);
        let across = (to - spikes.way * along).length();
        let side = spikes.width + zombie.kind.width() as f32 / 2.0;
        if along < -4.0 || along > front + 2.0 || across > side {
            continue;
        }
        spikes.struck.push(zombie.id);
        zombies::stun(world, index, spikes.stun, spikes.big);
        zombies::hurt(world, index, spikes.damage, spikes.by);
    }
}

/// The kinds of cell that stop a body but not a spell: low things a spell
/// cast at the height of a wizard's hand goes over. A fence is drawn as a
/// rail and a post in its cell, so a bolt drawn over one read as bursting on
/// nothing when it stopped there (playtest, 2026-12-15). A well too: one
/// that met a well's top edge burst in the air above it (the same day).
pub const LOW: [&str; 6] = ["fence", "trough", "well", "basin", "bars", "river"];

/// Whether a spell at `pos` that reaches level `up` is in a wall, or off the
/// map: a solid cell that is not one of the `LOW` things it goes over, nor
/// an edge of high ground it was cast over from above; or high ground it
/// came at from below (`heights`).
fn in_wall(world: &World, pos: Vec2, up: u8) -> bool {
    world.map.cell_at(pos).is_none_or(|cell| {
        let (kind, solid) = (world.map.kind(cell), world.map.is_solid(cell));
        !(solid && kind.is_some_and(|kind| LOW.contains(&kind)))
            && crate::heights::stops_spell(kind, solid, up)
    })
}

/// Where over its ground a bolt meets walls: where it is drawn, `[spells]
/// wall_height` up. One cast from a hand drawn over a wall's art, as a
/// wizard's is against a wall's south face or in a lane two cells wide,
/// meets them at its ground all its flight, as it did before: fired along
/// the wall or down the lane it flies on, and into the wall it bursts.
fn wall_lift(world: &World, bolt: &mut Bolt) -> Vec2 {
    let lift = vec2(0.0, -world.tuning.spells.wall_height);
    if bolt.age == 0 {
        bolt.low = in_wall(world, bolt.pos + lift, bolt.up);
    }
    if bolt.low { vec2(0.0, 0.0) } else { lift }
}

/// The way a bolt at `from` flying `vel` goes on when its step runs it into
/// a wall's face no steeper than `graze`: along the face, as fast. None
/// when it meets the wall steeper than that, or at a corner, and bursts.
fn graze(world: &World, from: Vec2, vel: Vec2, up: u8) -> Option<Vec2> {
    let (speed, slope) = (vel.length(), world.tuning.spells.graze);
    let step = vel * DT;
    let across_x = in_wall(world, from + vec2(step.x, 0.0), up);
    let across_y = in_wall(world, from + vec2(0.0, step.y), up);
    match (across_x, across_y) {
        // A face along x, met flying into it along y; or one along y.
        (false, true) if vel.y.abs() <= vel.x.abs() * slope => {
            Some(vec2(vel.x.signum() * speed, 0.0))
        }
        (true, false) if vel.x.abs() <= vel.y.abs() * slope => {
            Some(vec2(0.0, vel.y.signum() * speed))
        }
        _ => None,
    }
}

/// A ward takes a bite or a splash for seat `seat`'s wizard: one hit off it,
/// and as it shatters a burst of cold that hurts and slows the zombies near.
/// Whether it took the hit.
pub fn ward_takes(world: &mut World, seat: usize, events: &mut Vec<Event>) -> bool {
    let wizard = &mut world.seats[seat].wizard;
    let Some(ward) = wizard.ward.as_mut() else {
        return false;
    };
    ward.hits = ward.hits.saturating_sub(1);
    let ward = ward.clone();
    if ward.hits == 0 {
        wizard.ward = None;
    }
    let center = wizard.center();
    let tick = world.tick;
    world.bursts.push(Burst::new(
        FROST_SPARKS,
        center,
        tick,
        ward.by + seat as u32,
    ));
    world
        .blasts
        .push(Blast::at(BlastKind::Frost, center, ward.reach));
    let up = crate::heights::up_of(world, seat);
    for index in 0..world.zombies.len() {
        if world.zombies[index].body.center().distance(center) > ward.reach
            || !crate::heights::reaches_zombie(world, up, index)
        {
            continue;
        }
        if ward.slow_steps > 0 {
            world.zombies[index].slow = ward.slow_steps;
            world.zombies[index].slow_share = ward.slow;
        }
        zombies::hurt(world, index, ward.damage, ward.by);
    }
    events.push(Event::Warded {
        on: seat as u32,
        by: ward.by,
    });
    true
}

/// How high a thunderhead's cloud hangs over the ground it strikes.
pub const CLOUD_HIGH: f32 = 26.0;

/// A thunderhead strikes the zombies under it that are up, the nearest its
/// middle first, as many as it has strikes. Lightning comes from above, so a
/// knight's shield does not turn it.
fn strike(world: &mut World, cloud: &mut Patch, events: &mut Vec<Event>) {
    let mut under: Vec<(f32, usize)> = world
        .zombies
        .iter()
        .enumerate()
        .filter(|(index, zombie)| {
            zombie.health > 0 && crate::heights::reaches_zombie(world, cloud.up, *index)
        })
        .map(|(index, zombie)| (zombie.body.center().distance(cloud.pos), index))
        .filter(|(distance, _)| *distance <= cloud.reach)
        .collect();
    if under.is_empty() {
        return;
    }
    under.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let tick = world.tick;
    let top = cloud.pos - vec2(0.0, CLOUD_HIGH);
    for &(_, index) in under.iter().take(cloud.strikes.max(1) as usize) {
        let at = world.zombies[index].body.center();
        zombies::hurt(world, index, cloud.damage, cloud.by);
        world
            .bursts
            .push(Burst::new(STORM_SPARKS, at, tick, cloud.id));
        world.blasts.push(Blast {
            to: at - vec2(0.0, 4.0),
            ..Blast::at(BlastKind::Storm, top, 0.0)
        });
    }
    cloud.struck_at = tick;
    events.push(Event::Strike { by: cloud.by });
}

/// An orb lands: it hurts, slows and sets burning all in its reach, and leaves
/// its patch if it has one and the ground has room.
fn land(world: &mut World, orb: &Orb, events: &mut Vec<Event>) {
    if orb.spell == Spell::Meteor {
        meteor_lands(world, orb, events);
        return;
    }
    let at = orb.to;
    let tick = world.tick;
    let (sparks, kind) = match orb.spell.glow() {
        Glow::Fire => (FIRE_SPARKS, BlastKind::Pot),
        Glow::Storm => (STORM_SPARKS, BlastKind::Frost),
        Glow::Earth => (SPIKE_DUST, BlastKind::Slam),
        Glow::Wind => (WIND_SPARKS, BlastKind::Wind),
        _ => (FROST_SPARKS, BlastKind::Frost),
    };
    world.bursts.push(Burst::new(sparks, at, tick, orb.id));
    world.blasts.push(Blast::at(kind, at, orb.reach));
    let up = crate::heights::up_on(&world.map, orb.up, at);
    for index in 0..world.zombies.len() {
        if world.zombies[index].body.center().distance(at) <= orb.reach
            && crate::heights::reaches_zombie(world, up, index)
        {
            if orb.slow_steps > 0 {
                world.zombies[index].slow = orb.slow_steps;
                world.zombies[index].slow_share = orb.slow;
            }
            if orb.burn > 0 {
                zombies::burn(world, index, orb.burn, orb.by);
            }
            // The armor turns what was thrown at its front.
            zombies::hit(world, index, orb.damage, orb.by, orb.from);
        }
    }
    if let Some(patch) = &orb.leaves
        && room_for(world, patch.spell)
    {
        world.patches.push(Patch {
            id: world.ids.next_id(),
            pos: at,
            up,
            ..patch.clone()
        });
    }
    events.push(Event::Burst {
        by: orb.by,
        spell: orb.spell,
    });
}

/// A meteor lands: all in its reach are hurt from above, so no shield turns
/// it, thrown outward and set burning; the ground is left burning, and the
/// views of the wizards near shake.
fn meteor_lands(world: &mut World, orb: &Orb, events: &mut Vec<Event>) {
    let at = orb.to;
    let tick = world.tick;
    world.bursts.push(Burst::new(FIRE_SPARKS, at, tick, orb.id));
    world.bursts.push(Burst::new(METEOR_SPARKS, at, tick, orb.id + 1));
    world.bursts.push(Burst::new(SMOKE, at, tick, orb.id + 2));
    world.blasts.push(Blast::at(BlastKind::Pot, at, orb.reach));
    world.blasts.push(Blast::at(BlastKind::Fire, at, orb.reach * 1.5));
    let push = world.tuning.spells.meteor.push;
    let up = crate::heights::up_on(&world.map, orb.up, at);
    for index in 0..world.zombies.len() {
        let away = world.zombies[index].body.center() - at;
        if world.zombies[index].health == 0
            || away.length() > orb.reach
            || !crate::heights::reaches_zombie(world, up, index)
        {
            continue;
        }
        world.zombies[index].knock = outward(away) * push;
        zombies::burn(world, index, orb.burn, orb.by);
        zombies::hurt(world, index, orb.damage, orb.by);
    }
    if let Some(patch) = &orb.leaves
        && room_for(world, patch.spell)
    {
        world.patches.push(Patch {
            id: world.ids.next_id(),
            pos: at,
            up,
            ..patch.clone()
        });
    }
    shake_near(world, at, orb.reach * 4.0);
    events.push(Event::Burst {
        by: orb.by,
        spell: Spell::Meteor,
    });
}

/// The sparks a meteor throws up where it lands: many, far and long.
pub const METEOR_SPARKS: Emitter = Emitter {
    count: 40,
    life: 30,
    speed: 90.0,
    ..FIRE_SPARKS
};

/// Steps between two chills of a blizzard's snow on what stands in it.
pub const SNOW_EVERY: u32 = 10;

/// Steps a quake's broken ground shows after its ring has run out.
pub const QUAKE_SETTLE: u32 = 36;

/// How near a rift's middle a zombie is drawn before it stops being dragged.
pub const RIFT_EYE: f32 = 4.0;

/// The ground a spell lands on, toward `aim` from `from` and no farther than
/// `range`.
fn toward_pointer(from: Vec2, aim: Vec2, range: f32) -> Vec2 {
    let toward = aim - from;
    if toward.length() > range {
        from + toward.normalized() * range
    } else {
        aim
    }
}

/// The views of the wizards in play within `reach` of `at` shake, as a hurt
/// shakes them.
pub fn shake_near(world: &mut World, at: Vec2, reach: f32) {
    let steps = world.tuning.wizard.shake_steps;
    for seat in &mut world.seats {
        if seat.in_play() && seat.wizard.center().distance(at) <= reach {
            seat.wizard.shake = seat.wizard.shake.max(steps);
        }
    }
}

/// A tempest strikes one zombie under it that is up, or as many as its
/// strikes (a forked storm's), each chosen by the world's `Rng`, from above.
fn storm_strike(world: &mut World, storm: &mut Patch, events: &mut Vec<Event>) {
    let mut under: Vec<usize> = (0..world.zombies.len())
        .filter(|&index| {
            let zombie = &world.zombies[index];
            zombie.health > 0
                && zombie.body.center().distance(storm.pos) <= storm.reach
                && crate::heights::reaches_zombie(world, storm.up, index)
        })
        .collect();
    for _ in 0..storm.strikes.max(1) {
        if under.is_empty() {
            return;
        }
        let index = under.remove(world.rng.index(under.len()));
        strike_one(world, storm, index, events);
    }
}

/// The tempest strikes zombie `index`.
fn strike_one(world: &mut World, storm: &mut Patch, index: usize, events: &mut Vec<Event>) {
    let at = world.zombies[index].body.center();
    let tick = world.tick;
    zombies::hurt(world, index, storm.damage, storm.by);
    world
        .bursts
        .push(Burst::new(STORM_SPARKS, at, tick, storm.id + storm.age));
    world.blasts.push(Blast {
        to: at - vec2(0.0, 4.0),
        ..Blast::at(BlastKind::Storm, at - vec2(0.0, STORM_HIGH), 0.0)
    });
    storm.struck_at = tick;
    events.push(Event::Strike { by: storm.by });
}

/// How high a tempest's cloud hangs over the ground it strikes.
pub const STORM_HIGH: f32 = 34.0;

/// The ring of a quake at its age: how far out it has run.
pub fn quake_front(patch: &Patch) -> f32 {
    patch.reach * (patch.age as f32 / patch.every.max(1) as f32).min(1.0)
}

/// A quake's ring runs on, and every zombie it reaches that it has not is
/// hurt and stunned, from below; dust rises along it.
fn quake_ring(world: &mut World, quake: &mut Patch) {
    if quake.age > quake.every {
        return;
    }
    let front = quake_front(quake);
    let tick = world.tick;
    if quake.age % 3 == 1 {
        for point in 0..QUAKE_DUST {
            let turn = point as f32 * std::f32::consts::TAU / QUAKE_DUST as f32;
            let at = quake.pos + turned(vec2(front, 0.0), turn);
            if !in_wall(world, at, quake.up) {
                let seed = quake.id.wrapping_add(quake.age * 16 + point);
                world.bursts.push(Burst::new(SPIKE_DUST, at, tick, seed));
            }
        }
    }
    for index in 0..world.zombies.len() {
        let zombie = &world.zombies[index];
        if zombie.health == 0
            || quake.struck.contains(&zombie.id)
            || zombie.body.center().distance(quake.pos) > front
            || !crate::heights::reaches_zombie(world, quake.up, index)
        {
            continue;
        }
        quake.struck.push(zombie.id);
        zombies::stun(world, index, quake.stun, quake.big);
        zombies::hurt(world, index, quake.damage, quake.by);
    }
}

/// The puffs of dust round a quake's ring each time they rise.
const QUAKE_DUST: u32 = 12;

/// Whether `input` holds the ultimate's action: Q or the middle mouse
/// button, a pad's right shoulder, or what the player bound it to.
pub fn holds_ultimate(input: &Input) -> bool {
    input.held(crate::controls::ULT)
}

/// Every wizard that is up and holds an ultimate whose wait is over casts it
/// on a press of its button: a press, not a hold, so the one that took a card
/// or shut the codex casts nothing.
pub fn cast_ultimates(world: &mut World, held: &[Input; SEATS], events: &mut Vec<Event>) {
    for (seat, input) in held.iter().enumerate() {
        let here = &world.seats[seat];
        let Some(spell) = here.ultimate else {
            continue;
        };
        let pressed = holds_ultimate(input) && !holds_ultimate(&world.prev[seat]);
        if !pressed
            || !here.in_play()
            || here.wizard.down
            || here.wizard.ultimate_wait > 0
            || picks::card_up(world, seat)
            || crate::codex::open(world, seat)
        {
            continue;
        }
        if !cast_one(world, seat, Slot::of(spell)) {
            continue;
        }
        let tick = world.tick;
        let hand = world.seats[seat].wizard.hand();
        let sparks = Emitter {
            count: 18,
            life: 16,
            ..spell.cast_sparks()
        };
        world
            .bursts
            .push(Burst::new(sparks, hand, tick, seat as u32 + 11));
        let wait = world.tuning.spells.wait_of(spell).max(1);
        let wizard = &mut world.seats[seat].wizard;
        wizard.cast_spell = spell;
        wizard.ultimate_wait = wait;
        wizard.cast_show = CAST_SHOW;
        events.push(Event::Cast {
            by: seat as u32,
            spell,
        });
        heard(world, seat, cast_sound(spell), events);
    }
}

/// Where seat `seat`'s wizard lands blinking `length` pixels the way `way`:
/// the farthest point on the line where it stands clear, inside the map,
/// out of the shut way on, and on ground it could walk to from where it
/// stands, which is ground the zombies reach too. So it passes through a
/// fence or an inner wall, but never into a shut house or out of the
/// fight. With no such point it stays.
fn blink_landing(world: &World, seat: usize, way: Vec2, length: f32) -> Body {
    let wizard = &world.seats[seat].wizard;
    let start = wizard.body;
    let from = wizard.center();
    let Some(here) = world.map.cell_at(from) else {
        return start;
    };
    let open = world.map.open_kinds();
    let field = world.map.distance_field(&[here], &open, Neighbors::Eight);
    let bounds = world.bounds();
    let shut: Vec<Rect> = if crate::chapters::way_open(world) {
        Vec::new()
    } else {
        crate::chapters::way_cells(world)
            .into_iter()
            .map(|cell| world.map.cell_rect(cell))
            .collect()
    };
    // It lands on its own level or below, never a level up (`heights`).
    let up = crate::heights::up_of(world, seat);
    let mut far = length.floor();
    while far >= 1.0 {
        let center = from + way * far;
        let mut body = start;
        body.x = (center.x - start.w as f32 / 2.0).round() as i32;
        body.y = (center.y - start.h as f32 / 2.0).round() as i32;
        body.rem = Vec2::ZERO;
        let rect = body.rect();
        let clear = bounds.contains(vec2(rect.x, rect.y))
            && bounds.contains(vec2(rect.right() - 0.5, rect.bottom() - 0.5))
            && !world.map.blocks(rect)
            && !shut.iter().any(|cell| cell.overlaps(rect))
            && crate::heights::reaches(
                up,
                crate::heights::under(&world.map, crate::heights::feet_of(&body)),
            );
        let reached = world
            .map
            .cell_at(body.center())
            .is_some_and(|cell| field.distance(cell).is_some());
        if clear && reached {
            return body;
        }
        far -= 1.0;
    }
    start
}

/// The sound a cast of `spell` makes.
pub fn cast_sound(spell: Spell) -> &'static str {
    match spell {
        Spell::Firebolt => "firebolt",
        Spell::Frost => "frost_throw",
        Spell::Nova => "nova",
        Spell::Spark => "spark",
        Spell::Lance => "lance",
        Spell::Pot => "pot_throw",
        Spell::Holy => "holy",
        Spell::Thunder => "thunder_throw",
        Spell::Blink => "blink",
        Spell::Ward => "ward",
        Spell::Spikes => "spikes",
        Spell::Breath => "breath",
        Spell::Chains => "chains_throw",
        Spell::Haste => "haste",
        Spell::Gust => "gust",
        Spell::Tornado => "tornado_throw",
        Spell::Meteor => "meteor",
        Spell::Blizzard => "blizzard",
        Spell::Tempest => "tempest",
        Spell::Rift => "rift",
        Spell::Quake => "quake",
    }
}

/// Seat `seat`'s cast, for its teammates to hear from where it stands.
fn heard(world: &World, seat: usize, sound: &'static str, events: &mut Vec<Event>) {
    let at = world.seats[seat].wizard.center();
    events.push(Event::Heard {
        by: seat as u32,
        sound,
        x: at.x,
        y: at.y,
    });
}
