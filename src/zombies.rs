//! The undead: they come in at the gates, walk the map's distance field to the
//! nearest wizard who is up, push apart as a crowd, and bite.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::spells::{Blast, BlastKind, SLAM_SPARKS};
use crate::{Event, World};
use engine::trig;

/// A zombie's body: its feet.
pub const ZOMBIE_W: i32 = 6;
pub const ZOMBIE_H: i32 = 4;

/// Zombies nearer each other than this push apart.
pub const APART: f32 = 7.0;

/// How near a zombie's middle comes to a wizard's to bite.
pub const BITE_REACH: f32 = 7.0;

/// The side of a cell of the grid the crowd is sorted into each step: no less
/// than [`APART`], so what pushes a zombie is in its cell or one beside it.
pub const GRID: f32 = 8.0;

/// A share of the way a zombie turns toward what it wants each step: less
/// is a heavier crowd that jitters less.
pub const TURN: f32 = 0.2;

/// How much of a knock-back is left after a step.
pub const KNOCK_KEEP: f32 = 0.85;

/// Steps a hit zombie flashes.
pub const FLASH: u32 = 6;

/// Dust where a zombie goes down.
pub const DUST: Emitter = Emitter {
    count: 14,
    life: 26,
    speed: 30.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 2.4,
    gravity: 60.0,
    size: 1.0,
    color: Color::hex(0x6e9a48),
    fade: false,
};

/// Dust where one of the dead lands that came down over an edge.
pub const LANDING: Emitter = Emitter {
    count: 6,
    life: 16,
    speed: 22.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 2.8,
    gravity: 70.0,
    size: 1.0,
    color: Color::hex(0x80553a),
    fade: false,
};

/// What kind of zombie: each walks, bites and is drawn its own way, and comes
/// in from its own wave, as `[zombie.runner]` and `[zombie.brute]` say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Slow, walks at the nearest wizard: `[zombie]` itself.
    #[default]
    Walker,
    /// Fast and thin, with little health.
    Runner,
    /// Big and slow, with much health; its bite throws a wizard back.
    Brute,
    /// Stops at range and lobs bile that lands where a wizard stood.
    Spitter,
    /// Armored in front: hit it from the side or behind.
    Knight,
    /// The crypt's last wave: stands off and casts back, and raises the
    /// fallen. It never comes in at a gate (`lich.rs`).
    Lich,
    /// The town's boss: charges and slams (`butcher.rs`). It never comes in
    /// at a gate.
    Butcher,
    /// Swollen and slow; bursts in gas as it goes down (`undead.rs`).
    Bloater,
    /// Stands off and looses arrows after a draw that shows.
    Archer,
    /// Drifts through walls, fading in and out: hit only while it shows.
    Wraith,
    /// The fen's dead: rise from the water where no gate is, and wade it
    /// unslowed.
    Bog,
    /// The barrow's grave knights: a tall shield that turns a spell from the
    /// front all but whole.
    Grave,
    /// The fen's boss (`witch.rs`), and the totems it plants, round which
    /// the undead heal.
    Witch,
    Totem,
    /// The run's last boss (`king.rs`).
    King,
    /// Chapter II's bosses (2026-12-19): the palace's Mad Regent
    /// (`regent.rs`) and the dungeon's Jailer (`jailer.rs`).
    Regent,
    Jailer,
    /// The keep's Hollow Rider (2026-12-19, `rider.rs`): a dead knight on a
    /// dead horse that gallops through the wizards in passes. It comes in at
    /// the gates in the keep's last two waves, never by a roll; unhorsed, it
    /// is a bone knight.
    Rider,
    /// Thin and quick on all fours (2026-12-21): it climbs the edges of high
    /// ground, cliff and parapet, where the rest go round by the ramps. A
    /// hit knocks it off its climb. It comes only on a map with edges.
    Ghoul,
}

impl Kind {
    /// The kinds that come in at the gates: not the lich, which rises at its
    /// slab.
    pub const ALL: [Kind; 11] = [
        Kind::Walker,
        Kind::Runner,
        Kind::Brute,
        Kind::Spitter,
        Kind::Knight,
        Kind::Bloater,
        Kind::Archer,
        Kind::Wraith,
        Kind::Bog,
        Kind::Grave,
        Kind::Ghoul,
    ];

    /// Whether it is a boss, whose wave comes in surges till it falls.
    pub fn boss(self) -> bool {
        matches!(
            self,
            Kind::Lich | Kind::Butcher | Kind::Witch | Kind::King | Kind::Regent | Kind::Jailer
        )
    }

    /// Whether nothing throws it: a boss, or a totem planted.
    pub fn planted(self) -> bool {
        self.boss() || self == Kind::Totem
    }

    /// Whether it wades water as dry ground.
    pub fn wades(self) -> bool {
        matches!(self, Kind::Bog | Kind::Wraith | Kind::King | Kind::Totem)
    }

    /// How it takes the edge of high ground (`heights`): the light dead drop
    /// down over it, a ghoul climbs it too, and the rest go round.
    pub fn goes(self) -> crate::heights::Goes {
        match self {
            Kind::Ghoul => crate::heights::Goes::Up,
            Kind::Walker | Kind::Runner => crate::heights::Goes::Down,
            _ => crate::heights::Goes::Round,
        }
    }

    /// Its sprite in `figures.sprites`.
    pub fn sprite(self) -> &'static str {
        match self {
            Kind::Walker => "walker",
            Kind::Runner => "runner",
            Kind::Brute => "brute",
            Kind::Spitter => "spitter",
            Kind::Knight => "knight",
            Kind::Lich => "lich",
            Kind::Butcher => "butcher",
            Kind::Bloater => "bloater",
            Kind::Archer => "archer",
            Kind::Wraith => "wraith",
            Kind::Bog => "bog_dead",
            Kind::Grave => "grave_knight",
            Kind::Witch => "witch_doctor",
            Kind::Totem => "totem",
            Kind::King => "barrow_king",
            Kind::Regent => "regent",
            Kind::Jailer => "jailer",
            Kind::Rider => "rider",
            Kind::Ghoul => "ghoul",
        }
    }

    /// Its feet, the body that walks the map. A brute's are no wider than a
    /// walker's: a gate in the farm's wall is one cell, and wider feet stick
    /// in it. Its bulk is in its sprite, its shadow and the room it keeps.
    pub fn size(self) -> (i32, i32) {
        match self {
            Kind::Walker
            | Kind::Brute
            | Kind::Spitter
            | Kind::Knight
            | Kind::Lich
            | Kind::Butcher
            | Kind::Bloater
            | Kind::Archer
            | Kind::Wraith
            | Kind::Bog
            | Kind::Grave
            | Kind::Witch
            | Kind::Totem
            | Kind::King
            | Kind::Regent
            | Kind::Jailer
            | Kind::Rider => (ZOMBIE_W, ZOMBIE_H),
            Kind::Runner | Kind::Ghoul => (5, 4),
        }
    }

    /// How wide its shadow and the flames of a burn on it are.
    pub fn width(self) -> i32 {
        match self {
            Kind::Walker | Kind::Spitter | Kind::Archer => 6,
            Kind::Runner => 5,
            Kind::Ghoul => 7,
            Kind::Bloater => 10,
            Kind::Wraith => 7,
            Kind::Brute | Kind::Lich => 10,
            Kind::Knight => 8,
            Kind::Butcher => 14,
            Kind::Bog | Kind::Totem => 6,
            Kind::Grave | Kind::Witch => 9,
            Kind::King => 20,
            Kind::Regent => 12,
            Kind::Jailer => 14,
            Kind::Rider => 18,
        }
    }

    /// Half the gap it keeps from another: two keep the sum of theirs, never
    /// more than [`GRID`].
    pub fn room(self) -> f32 {
        match self {
            Kind::Walker | Kind::Spitter | Kind::Archer => APART / 2.0,
            Kind::Runner | Kind::Wraith | Kind::Ghoul => 3.0,
            Kind::Bloater => 4.0,
            Kind::Brute | Kind::Knight | Kind::Lich => 4.0,
            Kind::Butcher => 5.0,
            Kind::Bog => APART / 2.0,
            Kind::Grave | Kind::Witch | Kind::Totem => 4.0,
            Kind::King => 7.0,
            Kind::Regent => 5.0,
            Kind::Jailer => 6.0,
            Kind::Rider => 5.0,
        }
    }

    /// Its sprite's height from its feet to the top of its head.
    pub fn height(self) -> i32 {
        match self {
            Kind::Walker | Kind::Spitter | Kind::Archer => 12,
            Kind::Bloater => 13,
            Kind::Wraith => 11,
            Kind::Runner => 9,
            Kind::Ghoul => 8,
            Kind::Brute => 15,
            Kind::Knight => 14,
            Kind::Lich => 19,
            Kind::Butcher => 20,
            Kind::Bog | Kind::Totem => 12,
            Kind::Grave => 14,
            Kind::Witch => 16,
            Kind::King => 28,
            Kind::Regent => 18,
            Kind::Jailer => 20,
            Kind::Rider => 20,
        }
    }

    /// How near its middle comes to a wizard's to bite.
    pub fn bite_reach(self) -> f32 {
        match self {
            Kind::Brute | Kind::Lich => BITE_REACH + 2.0,
            Kind::Butcher => BITE_REACH + 3.0,
            Kind::King => BITE_REACH + 5.0,
            Kind::Regent => BITE_REACH + 2.0,
            Kind::Jailer | Kind::Rider => BITE_REACH + 3.0,
            _ => BITE_REACH,
        }
    }

    /// Steps a frame of its walk lasts.
    pub fn shamble(self) -> u32 {
        match self {
            Kind::Walker | Kind::Knight => 14,
            Kind::Runner => 5,
            Kind::Ghoul => 6,
            Kind::Brute => 16,
            Kind::Spitter | Kind::Archer => 12,
            Kind::Lich | Kind::Butcher => 18,
            Kind::Bloater => 16,
            Kind::Wraith => 10,
            Kind::Bog => 15,
            Kind::Grave => 16,
            Kind::Witch => 12,
            Kind::Totem => 1_000,
            Kind::King => 20,
            Kind::Regent => 16,
            Kind::Jailer => 18,
            Kind::Rider => 9,
        }
    }
}

/// A walker's lunge: `[zombie.lunge]`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LungeTuning {
    /// How near a wizard's middle comes to a walker's for it to crouch.
    pub reach: f32,
    /// Steps it crouches, following the wizard.
    pub windup: u32,
    /// Steps it leaps, and how far.
    pub leap: u32,
    pub pixels: f32,
    /// Steps it stands after.
    pub rest: u32,
    /// Steps from the end of one lunge to the next it may start.
    pub wait: u32,
    /// The most walkers crouching or leaping at one wizard at once.
    pub most: u32,
}

impl LungeTuning {
    /// Pixels a second it leaps at.
    pub fn speed(&self) -> f32 {
        self.pixels / (self.leap.max(1) as f32 * DT)
    }
}

/// Where a walker is in its lunge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lunge {
    /// It crouches, its eyes lit, turning to follow the wizard.
    Windup,
    /// It leaps the way it sprang, and bites what it reaches.
    Leap,
    /// It stands after, and bites nothing.
    Rest,
}

/// What wind threw a zombie with: the hurt a slam does, to it and to what it
/// slams into, and whose wind it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Thrown {
    pub damage: u32,
    pub by: u32,
}

/// A slam, `[zombie.slam]`: a zombie that wind threw into a wall or another
/// zombie at `speed` pixels a second or more is hurt and stunned for `stun`
/// steps, `big` of them for the big, and the other is thrown on with `pass`
/// of its speed. What a spell with Force throws slams too, for `force` a rank.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlamTuning {
    pub speed: f32,
    pub stun: u32,
    pub big: f32,
    pub pass: f32,
    pub force: u32,
}

/// A kind's numbers, besides the walker's own in `[zombie]`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindTuning {
    /// Its health, times a walker's in the same wave.
    pub health: f32,
    /// Pixels a second.
    pub speed: f32,
    /// The first wave it comes in, its share of each wave then, what the
    /// share grows each wave after, and the most it grows to.
    pub from: u32,
    pub share: f32,
    pub grow: f32,
    pub most: f32,
    /// How hard its bite throws a wizard back, pixels a second.
    pub knock: f32,
}

impl KindTuning {
    /// Its share of wave `wave`: none before `from`.
    pub fn share_in(&self, wave: u32) -> f32 {
        if wave < self.from {
            return 0.0;
        }
        (self.share + self.grow * (wave - self.from) as f32).min(self.most)
    }
}

/// What a spitter's bile does: `[zombie.spit]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpitTuning {
    /// How near a spitter comes to the nearest wizard before it stops and
    /// spits, pixels.
    pub range: f32,
    /// Steps between two spits, and the steps a lob flies.
    pub wait: u32,
    pub flight: u32,
    /// How far from where it lands the bile reaches a wizard.
    pub splash: f32,
}

/// A knight's armor: `[zombie.armor]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArmorTuning {
    /// The share of a spell's damage that a hit on its front does.
    pub share: f32,
    /// How far either side of where it faces its front reaches, degrees.
    pub front: f32,
}

/// The most bile in the air: one lob for each seat's wizard.
pub const MOST_BILES: usize = crate::SEATS;

/// A lob of bile from a spitter, to land on where a wizard stood when it
/// spat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bile {
    pub id: u32,
    /// The seat whose wizard it was spat at: each has one lob coming at most.
    pub at_seat: u32,
    pub from: Vec2,
    pub to: Vec2,
    pub age: u32,
    pub flight: u32,
    /// The highest level it reaches: the spitter's (`heights`).
    #[serde(default)]
    pub up: u8,
}

/// How high a lob of bile arcs at its middle, for show.
pub const BILE_ARC: f32 = 14.0;

impl Bile {
    /// How far along its flight it is, 0 to 1.
    pub fn t(&self) -> f32 {
        (self.age as f32 / self.flight.max(1) as f32).min(1.0)
    }

    /// Where it is over the ground: its shadow.
    pub fn ground(&self) -> Vec2 {
        self.from + (self.to - self.from) * self.t()
    }

    /// Where it is in the air, as drawn.
    pub fn pos(&self) -> Vec2 {
        let t = self.t();
        self.ground() - vec2(0.0, 8.0 * (1.0 - t) + 4.0 * BILE_ARC * t * (1.0 - t))
    }
}

/// Bile splashing where it lands.
pub const SPLASH: Emitter = Emitter {
    count: 12,
    life: 22,
    speed: 34.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 2.6,
    gravity: 90.0,
    size: 1.0,
    color: Color::hex(0x9ab83a),
    fade: false,
};

/// A zombie.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Zombie {
    pub id: u32,
    #[serde(default)]
    pub kind: Kind,
    pub body: Body,
    /// Where it walks, pixels a second.
    pub vel: Vec2,
    /// What a spell threw it with, fading.
    pub knock: Vec2,
    /// What it has left of its health, in the points a spell's damage is in.
    pub health: u32,
    /// Steps until it may bite again.
    pub bite: u32,
    /// Steps left of a frost's slow, and the share of its speed it walks at.
    pub slow: u32,
    pub slow_share: f32,
    /// Steps left of a burn, and the seat whose fire it is.
    pub burn: u32,
    pub burn_by: u32,
    /// Thrown by wind: what a slam does while it flies fast enough.
    #[serde(default)]
    pub thrown: Option<Thrown>,
    /// Steps left in a tornado, which sees to it again each step: it neither
    /// walks nor bites.
    #[serde(default)]
    pub caught: u32,
    /// Steps left of the flash of a hit.
    pub flash: u32,
    /// The seat that last hurt it.
    pub last_by: u32,
    pub walk: u32,
    pub facing_left: bool,
    /// A spitter's steps until it may spit.
    #[serde(default)]
    pub spit: u32,
    /// Steps left of the glint of a hit that its armor took.
    #[serde(default)]
    pub clink: u32,
    /// The lich's casts so far, and its steps until it may raise the dead;
    /// its steps until it may cast are in `spit`.
    #[serde(default)]
    pub casts: u32,
    #[serde(default)]
    pub raise: u32,
    /// Steps left of a stun: it stands where it is, and neither bites nor
    /// spits, though a spell may still throw it.
    #[serde(default)]
    pub stun: u32,
    /// Steps left held in a circle of chains: it stands where it is, but
    /// bites and spits as it may (no boss is held).
    #[serde(default)]
    pub held: u32,
    /// Steps left of a freeze, a blizzard's: a stun that stands it in ice.
    #[serde(default)]
    pub frozen: u32,
    /// A walker's steps into its lunge, 0 when it is not lunging; the seat
    /// it lunges at, and the way it leaps, set as it springs.
    #[serde(default)]
    pub lunge: u32,
    #[serde(default)]
    pub lunge_on: u32,
    #[serde(default)]
    pub lunge_way: Vec2,
    /// Steps until it may start a lunge.
    #[serde(default)]
    pub lunge_wait: u32,
    /// The butcher's steps into its charge, 0 when it is not charging; the
    /// seat it charges, its way, the steps it has run, whether it has met a
    /// wall, the seats it has run into (a bit each), and the steps until it
    /// may charge again.
    #[serde(default)]
    pub charge: u32,
    #[serde(default)]
    pub charge_on: u32,
    #[serde(default)]
    pub charge_way: Vec2,
    #[serde(default)]
    pub charge_ran: u32,
    #[serde(default)]
    pub charge_done: bool,
    #[serde(default)]
    pub charge_struck: u8,
    #[serde(default)]
    pub charge_wait: u32,
    /// Its steps with its fists raised, 0 when they are not, and until it
    /// may slam again.
    #[serde(default)]
    pub slam: u32,
    #[serde(default)]
    pub slam_wait: u32,
    /// A bone archer's steps into its draw, 0 when it is not drawing, and
    /// the seat it draws on; its steps until it may draw are in `spit`.
    #[serde(default)]
    pub draw: u32,
    #[serde(default)]
    pub draw_on: u32,
    /// Its health as it came in, the most a totem heals it to.
    #[serde(default)]
    pub full: u32,
    /// A bog dead's steps left rising from the water: it stands and bites
    /// nothing.
    #[serde(default)]
    pub rise: u32,
    /// The witch doctor's steps until its next totem and doll, its steps
    /// into a drum (0, none), and the drums it has done; the king's parts
    /// reached are counted in `drums` too.
    #[serde(default)]
    pub totem_wait: u32,
    #[serde(default)]
    pub doll_wait: u32,
    #[serde(default)]
    pub drum: u32,
    #[serde(default)]
    pub drums: u32,
    /// The witch doctor's steps until it drums again on its own (`[zombie.
    /// witchcraft] drum_every`), apart from the drums at a half and a quarter.
    #[serde(default)]
    pub drum_wait: u32,
    /// The king's steps into its sweep (0, none), the seat and way it
    /// sweeps, and until the next; its steps into a stamp and until the
    /// next; and at bay, until it calls wraiths.
    #[serde(default)]
    pub sweep: u32,
    #[serde(default)]
    pub sweep_on: u32,
    #[serde(default)]
    pub sweep_way: Vec2,
    #[serde(default)]
    pub sweep_wait: u32,
    #[serde(default)]
    pub stamp: u32,
    #[serde(default)]
    pub stamp_wait: u32,
    #[serde(default)]
    pub summon_wait: u32,
    /// Chapter II's bosses (2026-12-19): the Mad Regent's steps until its
    /// next decree and its next purse of gold, and whether it has left its
    /// throne (its sceptre's swing is in `slam` and `slam_wait`); the
    /// Jailer's steps until it turns its keys, its steps into drawing its
    /// chain (0, none), the seat and the way it draws on, the steps until it
    /// may draw again, and whether it has let the flood in.
    #[serde(default)]
    pub decree_wait: u32,
    #[serde(default)]
    pub gold_wait: u32,
    #[serde(default)]
    pub risen: bool,
    #[serde(default)]
    pub keys_wait: u32,
    #[serde(default)]
    pub chain: u32,
    #[serde(default)]
    pub chain_on: u32,
    #[serde(default)]
    pub chain_way: Vec2,
    #[serde(default)]
    pub chain_wait: u32,
    #[serde(default)]
    pub flooded: bool,
    /// Its way over an edge of high ground while it goes (`heights`): a
    /// drop down after a wizard, or a ghoul's climb; and the steps left it
    /// stands where it landed, biting nothing.
    #[serde(default)]
    pub hop: Option<crate::heights::Hop>,
    #[serde(default)]
    pub land: u32,
}

impl Zombie {
    /// A walker with its feet in the middle of `cell`'s bottom half.
    pub fn at(map: &Map, cell: Cell, id: u32, health: u32, nudge: i32) -> Zombie {
        Zombie::of(Kind::Walker, map, cell, id, health, nudge)
    }

    /// A zombie of `kind` with its feet in the middle of `cell`'s bottom half.
    pub fn of(kind: Kind, map: &Map, cell: Cell, id: u32, health: u32, nudge: i32) -> Zombie {
        let square = map.cell_rect(cell);
        let (w, h) = kind.size();
        let x = square.center().x as i32 - w / 2 + nudge;
        let y = square.center().y as i32 - h / 2;
        Zombie {
            id,
            kind,
            body: Body::new(x, y, w, h),
            vel: Vec2::ZERO,
            knock: Vec2::ZERO,
            health,
            bite: 0,
            slow: 0,
            slow_share: 1.0,
            burn: 0,
            burn_by: 0,
            thrown: None,
            caught: 0,
            flash: 0,
            last_by: 0,
            walk: 0,
            facing_left: false,
            spit: 0,
            clink: 0,
            casts: 0,
            raise: 0,
            stun: 0,
            held: 0,
            frozen: 0,
            lunge: 0,
            lunge_on: 0,
            lunge_way: Vec2::ZERO,
            lunge_wait: 0,
            charge: 0,
            charge_on: 0,
            charge_way: Vec2::ZERO,
            charge_ran: 0,
            charge_done: false,
            charge_struck: 0,
            charge_wait: 0,
            slam: 0,
            slam_wait: 0,
            draw: 0,
            draw_on: 0,
            full: health,
            rise: 0,
            totem_wait: 0,
            doll_wait: 0,
            drum: 0,
            drums: 0,
            drum_wait: 0,
            sweep: 0,
            sweep_on: 0,
            sweep_way: Vec2::ZERO,
            sweep_wait: 0,
            stamp: 0,
            stamp_wait: 0,
            summon_wait: 0,
            decree_wait: 0,
            gold_wait: 0,
            risen: false,
            keys_wait: 0,
            chain: 0,
            chain_on: 0,
            chain_way: Vec2::ZERO,
            chain_wait: 0,
            flooded: false,
            hop: None,
            land: 0,
        }
    }

    /// Where it is in its lunge, if it lunges.
    pub fn lunging(&self, tuning: &LungeTuning) -> Option<Lunge> {
        match self.lunge {
            0 => None,
            t if t <= tuning.windup => Some(Lunge::Windup),
            t if t <= tuning.windup + tuning.leap => Some(Lunge::Leap),
            _ => Some(Lunge::Rest),
        }
    }

    /// Where it faces: where it walks, or its side when it stands.
    pub fn facing(&self) -> Vec2 {
        if self.vel.length() >= 2.0 {
            self.vel.normalized()
        } else if self.facing_left {
            vec2(-1.0, 0.0)
        } else {
            vec2(1.0, 0.0)
        }
    }

    pub fn feet(&self) -> Vec2 {
        vec2(
            (self.body.x + self.body.w / 2) as f32,
            (self.body.y + self.body.h) as f32,
        )
    }

    /// Whether a bolt over the ground at `at` strikes it. A bolt is drawn at
    /// a wizard's hand's height over its ground, so it strikes what it is
    /// drawn across: an oval round the sprite as drawn, a little past its
    /// edges, and as tall as it is. Its feet alone, as it once was, sat under
    /// a bolt that crossed the sprite's legs, and one flying left or right
    /// went by.
    pub fn struck_at(&self, at: Vec2) -> bool {
        let height = self.kind.height() as f32;
        let middle = self.feet() - vec2(0.0, height / 2.0) - crate::wizards::HAND;
        let across = self.kind.width() as f32 / 2.0 + STRUCK_SIDE;
        let up = height / 2.0 + STRUCK_END;
        let off = at - middle;
        (off.x / across).powi(2) + (off.y / up).powi(2) < 1.0
    }
}

/// How far past a sprite's sides, and over its head and under its feet, a
/// bolt still strikes it, in pixels: about the bolt's own size.
pub const STRUCK_SIDE: f32 = 3.0;
pub const STRUCK_END: f32 = 2.0;

/// Seat `by` hurts zombie `index` by `damage`. A zombie with no health left
/// goes at the start of the zombies' step.
pub fn hurt(world: &mut World, index: usize, damage: u32, by: u32) {
    // A wraith faded is not there to hurt.
    if crate::undead::faded(&world.zombies[index], world.tick, &world.tuning.zombie.fade) {
        return;
    }
    // The barrow king's armor takes the most of a hit till its stones break.
    let damage = if world.zombies[index].kind == Kind::King {
        crate::king::through(world, &world.zombies[index], damage)
    } else {
        damage
    };
    let zombie = &mut world.zombies[index];
    if zombie.health == 0 {
        return;
    }
    zombie.health = zombie.health.saturating_sub(damage);
    zombie.flash = FLASH;
    zombie.last_by = by;
    // A hit knocks a ghoul off its climb: back where it started, stunned.
    if let Some(hop) = zombie.hop.filter(|hop| hop.up && damage > 0) {
        hop.back(&mut zombie.body);
        zombie.hop = None;
        zombie.vel = Vec2::ZERO;
        zombie.stun = zombie.stun.max(world.tuning.zombie.climb.fall_stun);
    }
}

/// Seat `by` hits zombie `index` by `damage` with a spell that comes from
/// `from`: a knight's armor takes the most of a hit on its front. Burns and
/// what burns or shines on the ground hurt with [`hurt`], under the armor.
pub fn hit(world: &mut World, index: usize, damage: u32, by: u32, from: Vec2) {
    let zombie = &world.zombies[index];
    let share = match zombie.kind {
        Kind::Knight => world.tuning.zombie.armor.share,
        Kind::Grave => world.tuning.zombie.shield_share,
        _ => 1.0,
    };
    let damage = if share < 1.0 && armored(zombie, from, &world.tuning.zombie.armor) {
        world.zombies[index].clink = FLASH;
        ((damage as f32 * share).round() as u32).max(1)
    } else {
        damage
    };
    hurt(world, index, damage, by);
}

/// Whether a hit from `from` meets a zombie's front, as `armor` reaches.
pub fn armored(zombie: &Zombie, from: Vec2, armor: &ArmorTuning) -> bool {
    let to = from - zombie.body.center();
    if to.length() < 0.5 {
        return false;
    }
    let (_, cos) = trig::sin_cos(armor.front.to_radians());
    zombie.facing().dot(to.normalized()) >= cos
}

/// Slows a zombie for `steps` to `share` of its speed. A slow still running
/// keeps the harder of the two; one that has run out is forgotten, so an old
/// deep chill never makes a later, milder one bite harder than it says.
pub fn chill(zombie: &mut Zombie, steps: u32, share: f32) {
    if zombie.slow == 0 {
        zombie.slow_share = 1.0;
    }
    zombie.slow = zombie.slow.max(steps);
    zombie.slow_share = zombie.slow_share.min(share);
}

/// Holds zombie `index` in chains for `steps`, or longer if it is held
/// longer already. No boss nor totem is held.
pub fn hold(world: &mut World, index: usize, steps: u32) {
    let zombie = &mut world.zombies[index];
    if zombie.kind.planted() {
        return;
    }
    zombie.held = zombie.held.max(steps);
}

/// Stuns zombie `index` for `steps`, or longer if it is stunned longer
/// already. A brute or a bone knight shakes it off in `big` of the steps, and
/// the lich is never stunned.
pub fn stun(world: &mut World, index: usize, steps: u32, big: f32) {
    let butcher = world.tuning.zombie.charge.stun_share;
    let witch = world.tuning.zombie.witchcraft.stun_share;
    let king = world.tuning.zombie.kingship.stun_share;
    let regent = world.tuning.zombie.regency.stun_share;
    let jailer = world.tuning.zombie.jail.stun_share;
    let rider = world.tuning.zombie.riding.stun_share;
    let zombie = &mut world.zombies[index];
    let steps = match zombie.kind {
        Kind::Lich | Kind::Totem => 0,
        Kind::Butcher => (steps as f32 * big * butcher).round() as u32,
        Kind::Witch => (steps as f32 * big * witch).round() as u32,
        Kind::King => (steps as f32 * big * king).round() as u32,
        Kind::Regent => (steps as f32 * big * regent).round() as u32,
        Kind::Jailer => (steps as f32 * big * jailer).round() as u32,
        Kind::Rider => (steps as f32 * big * rider).round() as u32,
        Kind::Brute | Kind::Knight | Kind::Grave => (steps as f32 * big).round() as u32,
        _ => steps,
    };
    zombie.stun = zombie.stun.max(steps);
}

/// A blizzard freezes zombie `index` for `steps`: a stun, as [`stun`] gives
/// it, that stands it in ice for as long.
pub fn freeze(world: &mut World, index: usize, steps: u32, big: f32) {
    stun(world, index, steps, big);
    let zombie = &mut world.zombies[index];
    if zombie.stun > 0 {
        zombie.frozen = zombie.stun;
    }
}

/// Seat `by` sets zombie `index` burning for `steps`, or longer if it burns
/// longer already.
pub fn burn(world: &mut World, index: usize, steps: u32, by: u32) {
    let zombie = &mut world.zombies[index];
    if steps >= zombie.burn {
        zombie.burn = steps;
        zombie.burn_by = by;
    }
}

/// Wind of seat `by` throws zombie `index` at `knock`, to be hurt by `damage`
/// where it slams. No boss nor totem is thrown.
pub fn throw(world: &mut World, index: usize, knock: Vec2, damage: u32, by: u32) {
    let zombie = &mut world.zombies[index];
    if zombie.kind.planted() {
        return;
    }
    zombie.knock = knock;
    zombie.caught = 0;
    zombie.thrown = Some(Thrown { damage, by });
}

/// A tornado has zombie `index` this step and moves it at `vel`; a lunge it
/// was at is broken off. No boss nor totem is caught.
pub fn catch(world: &mut World, index: usize, vel: Vec2, facing_left: bool) {
    let zombie = &mut world.zombies[index];
    if zombie.kind.planted() {
        return;
    }
    zombie.knock = vel;
    zombie.thrown = None;
    zombie.lunge = 0;
    zombie.caught = 2;
    zombie.facing_left = facing_left;
}

/// How high off the ground a zombie in a tornado is drawn.
pub fn caught_lift(zombie: &Zombie, tick: u32) -> f32 {
    if zombie.caught == 0 {
        return 0.0;
    }
    let (sin, _) = trig::sin_cos(tick as f32 * 0.15 + zombie.id as f32 * 1.7);
    (7.0 + 3.0 * sin).round()
}

/// The slams of a step, once all have moved: those thrown into a wall, by
/// their place in `walls`, then each still flying fast that has run into
/// another it was not thrown along with. A slam hurts under any armor.
fn slams(world: &mut World, walls: &[usize], events: &mut Vec<Event>) {
    let tuning = world.tuning.zombie.slam.clone();
    let mut rung: Vec<u32> = Vec::new();
    for &index in walls {
        let Some(thrown) = world.zombies[index].thrown.take() else {
            continue;
        };
        world.zombies[index].knock = Vec2::ZERO;
        slam(world, index, thrown, &tuning);
        rung.push(thrown.by);
    }
    let flying: Vec<usize> = (0..world.zombies.len())
        .filter(|&index| world.zombies[index].thrown.is_some())
        .collect();
    if !flying.is_empty() {
        let centers: Vec<Vec2> = world.zombies.iter().map(|z| z.body.center()).collect();
        let grid = Grid::new(world.bounds(), &centers);
        for index in flying {
            let zombie = &world.zombies[index];
            let Some(thrown) = zombie.thrown else {
                continue;
            };
            if zombie.knock.length() < tuning.speed {
                world.zombies[index].thrown = None;
                continue;
            }
            let mut met: Option<(f32, usize)> = None;
            grid.near(centers[index], |other| {
                let there = &world.zombies[other];
                let to = centers[other] - centers[index];
                let gap = to.length();
                let near = (zombie.kind.width() + there.kind.width()) as f32 / 2.0 + 1.0;
                if other != index
                    && there.health > 0
                    && gap <= near
                    && to.dot(zombie.knock) > 0.0
                    && (zombie.knock - there.knock).length() >= tuning.speed
                    && crate::heights::level_with(&world.map, zombie.feet(), there.feet())
                    && met.is_none_or(|(best, _)| gap < best)
                {
                    met = Some((gap, other));
                }
            });
            let Some((_, other)) = met else {
                continue;
            };
            let knock = world.zombies[index].knock;
            world.zombies[index].thrown = None;
            world.zombies[index].knock = knock * (1.0 - tuning.pass);
            if !world.zombies[other].kind.planted() {
                world.zombies[other].knock += knock * tuning.pass;
            }
            slam(world, index, thrown, &tuning);
            slam(world, other, thrown, &tuning);
            rung.push(thrown.by);
        }
    }
    rung.sort_unstable();
    rung.dedup();
    events.extend(rung.into_iter().map(|by| Event::Slam { by }));
}

/// The blasts in the world past which a slam shows no more of its own.
const SLAMS_SHOWN: usize = 48;

/// Zombie `index` is hurt and stunned by a slam.
fn slam(world: &mut World, index: usize, thrown: Thrown, tuning: &SlamTuning) {
    let at = world.zombies[index].body.center();
    let (tick, id) = (world.tick, world.zombies[index].id);
    stun(world, index, tuning.stun, tuning.big);
    hurt(world, index, thrown.damage, thrown.by);
    // A slam past the most is felt and not shown: a crowd thrown together
    // slams by the dozen, and what is shown is saved with the world.
    if world.blasts.len() < SLAMS_SHOWN {
        world.bursts.push(Burst::new(SLAM_SPARKS, at, tick, id));
        world.blasts.push(Blast::at(BlastKind::Wind, at, 7.0));
    }
}

/// The crowd sorted into the cells of a grid over the map, as it was when the
/// grid was made: what is near a point without a look at every zombie.
pub struct Grid {
    cols: usize,
    rows: usize,
    /// For each cell, where its zombies begin in `order`, and one more.
    starts: Vec<u32>,
    /// The zombies' indices, cell by cell, in each cell in their own order.
    order: Vec<u32>,
}

impl Grid {
    pub fn new(bounds: Rect, centers: &[Vec2]) -> Grid {
        let cols = (bounds.w / GRID) as usize + 1;
        let rows = (bounds.h / GRID) as usize + 1;
        let mut grid = Grid {
            cols,
            rows,
            starts: vec![0; cols * rows + 1],
            order: vec![0; centers.len()],
        };
        for center in centers {
            let cell = grid.cell(*center);
            grid.starts[cell + 1] += 1;
        }
        for at in 1..grid.starts.len() {
            grid.starts[at] += grid.starts[at - 1];
        }
        let mut next = grid.starts.clone();
        for (index, center) in centers.iter().enumerate() {
            let cell = grid.cell(*center);
            grid.order[next[cell] as usize] = index as u32;
            next[cell] += 1;
        }
        grid
    }

    fn col_row(&self, pos: Vec2) -> (usize, usize) {
        let col = ((pos.x.max(0.0) / GRID) as usize).min(self.cols - 1);
        let row = ((pos.y.max(0.0) / GRID) as usize).min(self.rows - 1);
        (col, row)
    }

    fn cell(&self, pos: Vec2) -> usize {
        let (col, row) = self.col_row(pos);
        row * self.cols + col
    }

    /// Calls `each` with the index of every zombie in the cell of `pos` and the
    /// eight around it, in an order that depends on nothing but the grid.
    pub fn near(&self, pos: Vec2, mut each: impl FnMut(usize)) {
        let (col, row) = self.col_row(pos);
        for row in row.saturating_sub(1)..=(row + 1).min(self.rows - 1) {
            for col in col.saturating_sub(1)..=(col + 1).min(self.cols - 1) {
                let cell = row * self.cols + col;
                for at in self.starts[cell]..self.starts[cell + 1] {
                    each(self.order[at as usize] as usize);
                }
            }
        }
    }
}

/// The zombies that are down go, the rest walk and bite.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let tick = world.tick;
    let mut index = 0;
    while index < world.zombies.len() {
        let zombie = &world.zombies[index];
        if zombie.health > 0 {
            index += 1;
            continue;
        }
        // A rider's horse goes down, and it gets up on foot.
        if zombie.kind == Kind::Rider {
            crate::rider::unhorse(world, index, events);
            index += 1;
            continue;
        }
        let (by, id, feet, kind) = (zombie.last_by, zombie.id, zombie.feet(), zombie.kind);
        let fall = match kind {
            Kind::Lich => crate::lich::FALL,
            Kind::Butcher => crate::butcher::FALL,
            Kind::Witch => crate::witch::FALL,
            Kind::King => crate::king::FALL,
            Kind::Regent => crate::regent::FALL,
            Kind::Jailer => crate::jailer::FALL,
            _ => DUST,
        };
        world.bursts.push(Burst::new(fall, feet, tick, id));
        if kind == Kind::Bloater {
            crate::undead::pop(world, feet, id, events);
        }
        crate::lich::grave(world, kind, feet);
        world.waves.downed += 1;
        events.push(Event::ZombieDown { by, zombie: id });
        if let Some(seat) = world.seats.get_mut(by as usize) {
            seat.downed += 1;
        }
        world.zombies.remove(index);
    }

    for zombie in &mut world.zombies {
        zombie.bite = zombie.bite.saturating_sub(1);
        zombie.slow = zombie.slow.saturating_sub(1);
        zombie.flash = zombie.flash.saturating_sub(1);
        zombie.stun = zombie.stun.saturating_sub(1);
        zombie.held = zombie.held.saturating_sub(1);
        zombie.caught = zombie.caught.saturating_sub(1);
        zombie.land = zombie.land.saturating_sub(1);
        zombie.frozen = zombie.frozen.saturating_sub(1).min(zombie.stun);
    }

    // A knight's armor that took a hit this step rings, once a step for each
    // seat that hit it.
    let mut rung: Vec<u32> = Vec::new();
    for zombie in &mut world.zombies {
        if zombie.clink == FLASH && !rung.contains(&zombie.last_by) {
            rung.push(zombie.last_by);
        }
        zombie.clink = zombie.clink.saturating_sub(1);
    }
    events.extend(rung.into_iter().map(|by| Event::Clink { by }));

    // Burns hurt every so many steps while they last, by the world's clock
    // and the zombie's number, never by the steps left: those are set again
    // by each hit, so what was hit often enough was never hurt by its burn at
    // all (till 2026-12-21).
    let (damage, every) = (
        world.tuning.zombie.burn_damage,
        world.tuning.zombie.burn_every.max(1),
    );
    for index in 0..world.zombies.len() {
        let zombie = &mut world.zombies[index];
        if zombie.burn == 0 {
            continue;
        }
        zombie.burn -= 1;
        if tick.wrapping_add(zombie.id).is_multiple_of(every) {
            let by = zombie.burn_by;
            hurt(world, index, damage, by);
        }
    }

    lunge(world, events);
    crate::butcher::step(world, events);
    crate::witch::step(world, events);
    crate::king::step(world, events);
    crate::regent::step(world, events);
    crate::jailer::step(world, events);
    crate::rider::step(world, events);
    walk(world, events);
    spit(world, events);
    fly_bile(world, events);
    crate::undead::step(world, events);
    crate::lich::step(world, events);
    bite(world, events);
}

/// Each zombie turns a part of the way toward the next cell of the field, held
/// apart from the crowd, and moves; every want is worked out from where the
/// crowd stood before any of it moved, so the order of the list decides
/// nothing.
fn walk(world: &mut World, events: &mut Vec<Event>) {
    let goals: Vec<(Cell, Vec2)> = world
        .up()
        .filter_map(|(_, wizard)| {
            let center = wizard.center();
            world.map.cell_at(center).map(|cell| (cell, center))
        })
        .collect();
    let tuning = world.tuning.zombie.clone();
    let centers: Vec<Vec2> = world.zombies.iter().map(|z| z.body.center()).collect();
    let cells: Vec<Cell> = goals.iter().map(|(cell, _)| *cell).collect();
    // A map with edges of high ground has ways of its own, one field for
    // each way the dead on it take an edge (`heights::ways`).
    let edged = crate::heights::has_edges(&world.map);
    let field = if goals.is_empty() || edged {
        None
    } else {
        let open = world.map.open_kinds();
        Some(world.map.distance_field(&cells, &open, Neighbors::Eight))
    };
    let mut ways: [Option<crate::heights::Ways>; 3] = [None, None, None];
    if edged && !goals.is_empty() {
        let links = crate::heights::links(&world.map);
        for zombie in &world.zombies {
            let goes = goes_now(zombie.kind, &tuning.climb);
            if ways[goes as usize].is_none() {
                let found = crate::heights::ways(&world.map, &cells, goes, &links, &world.tuning.chapters);
                ways[goes as usize] = Some(found);
            }
        }
    }
    // The hop each zombie's way takes from the cell it stands in, if any:
    // the cell it leaves and the cell it lands in.
    let mut hops: Vec<Option<(Cell, Cell)>> = vec![None; centers.len()];
    let grid = Grid::new(world.bounds(), &centers);
    // The Mad Regent's gold on the floor, where the dead near it go.
    let golds = crate::regent::lures(world);
    let pull = tuning.regency.gold_pull;

    let mut wants = Vec::with_capacity(centers.len());
    for (index, center) in centers.iter().enumerate() {
        let zombie = &world.zombies[index];
        let own = speed_of(&tuning, zombie.kind);
        let speed = if zombie.slow > 0 {
            own * zombie.slow_share
        } else {
            own
        };
        let near = goals
            .iter()
            .map(|(_, at)| at.distance(*center))
            .fold(f32::INFINITY, f32::min);
        // A purse of the Mad Regent's gold within its pull draws the dead
        // near it, but a boss, a totem or a wraith, to it.
        let lure = if zombie.kind.planted() || zombie.kind == Kind::Wraith {
            None
        } else {
            golds
                .iter()
                .copied()
                .filter(|at| at.distance(*center) <= pull)
                .min_by(|a, b| a.distance(*center).total_cmp(&b.distance(*center)))
        };
        // The next cell on its way and how far it has to go, by the field.
        let here = world.map.cell_at(*center);
        let found = here.and_then(|cell| {
            let goes = goes_now(zombie.kind, &tuning.climb);
            if let Some(ways) = &ways[goes as usize] {
                Some((cell, ways.step_from(cell), ways.distance(cell)))
            } else {
                field.as_ref().map(|field| (cell, field.step_from(cell), field.distance(cell)))
            }
        });
        let chase = match found {
            _ if lure.is_some() => {
                let at = lure.unwrap_or(*center);
                if at.distance(*center) < crate::regent::GATHER {
                    Vec2::ZERO
                } else {
                    (at - *center).normalized()
                }
            }
            // A spitter in range stands and spits.
            _ if zombie.kind == Kind::Spitter && near <= tuning.spit.range => Vec2::ZERO,
            // So does a bone archer that can see one in its range, and draws.
            _ if zombie.kind == Kind::Archer && crate::undead::in_range(world, zombie) => {
                Vec2::ZERO
            }
            // A wraith goes straight at the nearest, through what is solid.
            _ if zombie.kind == Kind::Wraith => {
                let mut goal = *center;
                let mut nearest = f32::INFINITY;
                for (_, at) in &goals {
                    let distance = at.distance(*center);
                    if distance < nearest {
                        (goal, nearest) = (*at, distance);
                    }
                }
                (goal - *center).normalized()
            }
            // So does the lich, and casts.
            _ if zombie.kind == Kind::Lich && near <= tuning.cast.range => Vec2::ZERO,
            // The witch doctor keeps off: away from the nearest within its
            // `keep_off`, standing within its range.
            _ if zombie.kind == Kind::Witch && near <= tuning.witchcraft.range => {
                if near <= tuning.witchcraft.keep_off {
                    let mut from = *center;
                    let mut nearest = f32::INFINITY;
                    for (_, at) in &goals {
                        let distance = at.distance(*center);
                        if distance < nearest {
                            (from, nearest) = (*at, distance);
                        }
                    }
                    (*center - from).normalized()
                } else {
                    Vec2::ZERO
                }
            }
            Some((cell, Some(next), _)) => {
                // A next cell not beside this one is over an edge.
                if cell.col.abs_diff(next.col) > 1 || cell.row.abs_diff(next.row) > 1 {
                    hops[index] = Some((cell, next));
                }
                (world.map.cell_rect(next).center() - *center).normalized()
            }
            // On a wizard's own cell: straight at the nearest there.
            Some((_, None, Some(0))) => {
                let mut goal = *center;
                let mut nearest = f32::INFINITY;
                for (_, at) in &goals {
                    let distance = at.distance(*center);
                    if distance < nearest {
                        (goal, nearest) = (*at, distance);
                    }
                }
                (goal - *center).normalized()
            }
            _ => Vec2::ZERO,
        };
        let mut push = Vec2::ZERO;
        grid.near(*center, |other| {
            if other == index {
                return;
            }
            let from = *center - centers[other];
            let gap = from.length();
            let apart = zombie.kind.room() + world.zombies[other].kind.room();
            if gap >= apart {
                return;
            }
            // Two on one point part by their ids.
            let way = if gap > 0.0 {
                from * (1.0 / gap)
            } else if zombie.id < world.zombies[other].id {
                vec2(-1.0, 0.0)
            } else {
                vec2(1.0, 0.0)
            };
            push += way * ((apart - gap) / apart);
        });
        let mut want = chase * speed + push * (tuning.push * speed);
        let length = want.length();
        if length > speed {
            want *= speed / length;
        }
        wants.push(want);
    }

    let map = &world.map;
    let bounds = world.bounds();
    let lunge = &tuning.lunge;
    let chapters = &world.tuning.chapters;
    let climb = &tuning.climb;
    let (bursts, tick) = (&mut world.bursts, world.tick);
    // Those wind threw into a wall this step.
    let slam_speed = tuning.slam.speed;
    let mut walls: Vec<usize> = Vec::new();
    for (index, (zombie, want)) in world.zombies.iter_mut().zip(wants).enumerate() {
        // Over an edge it goes straight to where it lands, and stands there.
        if let Some(mut hop) = zombie.hop {
            let landed = hop.advance(&mut zombie.body);
            zombie.vel = Vec2::ZERO;
            zombie.knock = Vec2::ZERO;
            zombie.thrown = None;
            zombie.walk = zombie.walk.saturating_add(1);
            zombie.hop = (!landed).then_some(hop);
            if landed && !hop.up {
                zombie.land = climb.land;
                bursts.push(Burst::new(LANDING, zombie.feet(), tick, zombie.id));
            }
            continue;
        }
        zombie.vel += (want - zombie.vel) * TURN;
        // A lunging walker crouches and stands still, and leaps straight.
        match zombie.lunging(lunge) {
            Some(Lunge::Windup | Lunge::Rest) => zombie.vel = Vec2::ZERO,
            Some(Lunge::Leap) => zombie.vel = zombie.lunge_way * lunge.speed(),
            None => {}
        }
        // The butcher's charge and slam say how it moves while they last.
        if let Some(vel) = crate::butcher::moving(zombie, &tuning.charge) {
            zombie.vel = vel;
        }
        if let Some(vel) = crate::witch::moving(zombie)
            .or_else(|| crate::king::moving(zombie))
            .or_else(|| crate::regent::moving(zombie, &tuning.regency))
            .or_else(|| crate::jailer::moving(zombie))
            .or_else(|| crate::rider::moving(zombie, &tuning.riding))
        {
            zombie.vel = vel;
        }
        // A stunned zombie stands where it is, and so does one in chains,
        // and one that has just landed.
        if zombie.stun > 0 || zombie.held > 0 || zombie.land > 0 || zombie.caught > 0 {
            zombie.vel = Vec2::ZERO;
        }
        // At an edge its way goes over, it goes: down in an arc, or a ghoul
        // up hand over hand.
        if let Some((top, foot)) = hops[index]
            && zombie.stun == 0
            && zombie.held == 0
            && zombie.caught == 0
            && zombie.land == 0
            && zombie.lunge == 0
            && zombie.rise == 0
        {
            zombie.hop = crate::heights::hop_between(map, &zombie.body, top, foot, climb);
            if zombie.hop.is_some() {
                zombie.vel = Vec2::ZERO;
                zombie.facing_left = match foot.col.cmp(&top.col) {
                    std::cmp::Ordering::Less => true,
                    std::cmp::Ordering::Greater => false,
                    std::cmp::Ordering::Equal => zombie.facing_left,
                };
                continue;
            }
        }
        // Spells do not throw a boss, nor a totem.
        if zombie.kind.planted() {
            zombie.knock = Vec2::ZERO;
        }
        // Water slows what wades it, as it does a wizard.
        let slowed = if zombie.kind.wades() {
            1.0
        } else {
            wade_share(map, zombie.feet(), chapters)
        };
        let (moved, flew) = (zombie.vel * slowed + zombie.knock, zombie.knock);
        zombie.knock *= KNOCK_KEEP;
        if zombie.knock.length() < 1.0 {
            zombie.knock = Vec2::ZERO;
        }
        if zombie.kind == Kind::Wraith {
            crate::undead::drift(&mut zombie.body, moved * DT);
        } else {
            let met = map.move_body(&mut zombie.body, moved * DT);
            if zombie.thrown.is_some()
                && (met.hit_x.is_some() && flew.x.abs() >= slam_speed
                    || met.hit_y.is_some() && flew.y.abs() >= slam_speed)
            {
                walls.push(index);
            }
        }
        // Off the map is no cell of the field: a spell that throws one out
        // through a gate would leave it standing there, and the wave unheld.
        crate::wizards::keep_inside(&mut zombie.body, bounds);
        if zombie.vel.x.abs() > speed_of(&tuning, zombie.kind) / 4.0 {
            zombie.facing_left = zombie.vel.x < 0.0;
        }
        zombie.walk = if zombie.vel.length() < 2.0 {
            0
        } else {
            zombie.walk.saturating_add(1)
        };
    }
    slams(world, &walls, events);
}

/// Whether `feet` stand in water: the fen's and the fountain's, or the
/// crossing's shallows and its river.
pub fn in_water(map: &Map, feet: Vec2) -> bool {
    let feet = feet - vec2(0.0, 1.0);
    map.cell_at(feet)
        .is_some_and(|cell| matches!(map.kind(cell), Some("water" | "shallows" | "river")))
}

/// The share of its walk what stands at `feet` keeps: all of it on dry
/// ground, `[chapters] water` in water, and `[chapters] deep` in deep water,
/// the crossing's river.
pub fn wade_share(map: &Map, feet: Vec2, chapters: &crate::ChaptersTuning) -> f32 {
    let feet = feet - vec2(0.0, 1.0);
    match map.cell_at(feet).and_then(|cell| map.kind(cell)) {
        Some(kind) if crate::heights::DEEP.contains(&kind) => chapters.deep,
        Some("water" | "shallows") => chapters.water,
        _ => 1.0,
    }
}

/// How a zombie of `kind` takes an edge under `climb`: with no drop or no
/// climb in the tuning, as the kinds that do without.
fn goes_now(kind: Kind, climb: &crate::heights::ClimbTuning) -> crate::heights::Goes {
    use crate::heights::Goes;
    match kind.goes() {
        Goes::Up if climb.steps > 0 && climb.drop_speed > 0.0 => Goes::Up,
        Goes::Up | Goes::Down if climb.drop_speed > 0.0 => Goes::Down,
        _ => Goes::Round,
    }
}

/// Pixels a second a zombie of `kind` walks.
pub fn speed_of(tuning: &crate::ZombieTuning, kind: Kind) -> f32 {
    tuning.of(kind).map_or(tuning.speed, |kind| kind.speed)
}

/// Walkers lunge. One lunging goes on: crouched, it turns to follow its
/// wizard, and gives up if they are down or gone; at the end of its crouch
/// it springs at where they stand; after its rest it walks again. A stun
/// ends a lunge. Then a walker that may starts one at the nearest wizard who
/// is up, if they are within its reach and farther than its bite, with no wall
/// between, and fewer than the most lunge at them: in the list's order, so the
/// crowd's order decides which, as it does for bites.
fn lunge(world: &mut World, events: &mut Vec<Event>) {
    let tuning = world.tuning.zombie.lunge.clone();
    let ups: Vec<(usize, Vec2)> = world
        .up()
        .map(|(seat, wizard)| (seat, wizard.center()))
        .collect();
    let center_of = |seat: u32| {
        ups.iter()
            .find(|(up, _)| *up == seat as usize)
            .map(|(_, at)| *at)
    };
    let mut at_each = [0u32; crate::SEATS];
    for zombie in &mut world.zombies {
        if zombie.kind != Kind::Walker {
            continue;
        }
        zombie.lunge_wait = zombie.lunge_wait.saturating_sub(1);
        if zombie.lunge == 0 {
            continue;
        }
        let end = |zombie: &mut Zombie| {
            zombie.lunge = 0;
            zombie.lunge_wait = tuning.wait;
        };
        if zombie.stun > 0 || zombie.held > 0 {
            end(zombie);
            continue;
        }
        zombie.lunge += 1;
        let target = center_of(zombie.lunge_on);
        let from = zombie.body.center();
        match (zombie.lunging(&tuning), target) {
            (Some(Lunge::Windup), None) => end(zombie),
            (Some(Lunge::Windup), Some(at)) => {
                if (at.x - from.x).abs() >= 1.0 {
                    zombie.facing_left = at.x < from.x;
                }
            }
            (Some(Lunge::Leap), target) if zombie.lunge_way == Vec2::ZERO => {
                let way = target.map_or(Vec2::ZERO, |at| (at - from).normalized());
                if way == Vec2::ZERO {
                    end(zombie);
                } else {
                    zombie.lunge_way = way;
                }
            }
            (Some(Lunge::Rest), _) if zombie.lunge > tuning.windup + tuning.leap + tuning.rest => {
                end(zombie);
            }
            _ => {}
        }
        if matches!(zombie.lunging(&tuning), Some(Lunge::Windup | Lunge::Leap)) {
            at_each[zombie.lunge_on as usize % crate::SEATS] += 1;
        }
    }

    for index in 0..world.zombies.len() {
        let zombie = &world.zombies[index];
        if zombie.kind != Kind::Walker
            || zombie.lunge > 0
            || zombie.lunge_wait > 0
            || zombie.bite > 0
            || zombie.stun > 0
            || zombie.held > 0
            || zombie.health == 0
            || zombie.hop.is_some()
            || zombie.land > 0
        {
            continue;
        }
        let from = zombie.body.center();
        let reach = zombie.kind.bite_reach();
        let nearest = ups
            .iter()
            .map(|(seat, at)| (*seat, *at, at.distance(from)))
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((seat, at, distance)) = nearest else {
            continue;
        };
        if distance > tuning.reach
            || distance < reach
            || at_each[seat] >= tuning.most
            || !open_between(&world.map, from, at)
        {
            continue;
        }
        at_each[seat] += 1;
        let zombie = &mut world.zombies[index];
        zombie.lunge = 1;
        zombie.lunge_on = seat as u32;
        zombie.lunge_way = Vec2::ZERO;
        events.push(Event::Lunge {
            on: seat as u32,
            zombie: zombie.id,
        });
    }
}

/// Whether nothing solid stands between `from` and `to`, looked at every few
/// pixels: not a fence either, which a leap does not clear as a spell does.
pub fn open_between(map: &Map, from: Vec2, to: Vec2) -> bool {
    let way = to - from;
    let looks = (way.length() / 3.0).ceil().max(1.0) as u32;
    (1..looks).all(|look| {
        let at = from + way * (look as f32 / looks as f32);
        map.cell_at(at).is_some_and(|cell| !map.is_solid(cell))
    })
}

/// A zombie next to a wizard who is up bites it, when it may bite and the
/// wizard is not guarded. Each bitten wizard is bitten once a step, by the
/// first zombie in the list that reaches it.
fn bite(world: &mut World, events: &mut Vec<Event>) {
    let wait = world.tuning.zombie.bite_wait;
    let lunge = world.tuning.zombie.lunge.clone();
    for index in 0..world.zombies.len() {
        let zombie = &world.zombies[index];
        if zombie.bite > 0 || zombie.stun > 0 || zombie.caught > 0 {
            continue;
        }
        // Standing after a lunge, it is open, and bites nothing.
        let lunging = world.zombies[index].lunging(&lunge);
        if lunging == Some(Lunge::Rest) {
            continue;
        }
        // The butcher bites only when it neither charges nor slams: those
        // are its blows. A wraith faded bites nothing.
        let butcher = &world.zombies[index];
        if butcher.charge > 0
            || butcher.slam > 0
            || butcher.rise > 0
            || butcher.hop.is_some()
            || butcher.land > 0
            || butcher.kind == Kind::Totem
            || butcher.sweep > 0
            || crate::undead::faded(butcher, world.tick, &world.tuning.zombie.fade)
        {
            continue;
        }
        let center = world.zombies[index].body.center();
        let feet = world.zombies[index].feet();
        let kind = world.zombies[index].kind;
        let reach = kind.bite_reach();
        let target = world
            .up()
            .filter(|(_, wizard)| !wizard.guarded())
            // A bite reaches only a wizard on its own level (`heights`).
            .filter(|(_, wizard)| crate::heights::level_with(&world.map, feet, wizard.feet()))
            .find(|(_, wizard)| wizard.center().distance(center) < reach)
            .map(|(seat, _)| seat);
        let Some(seat) = target else {
            continue;
        };
        world.zombies[index].bite = wait;
        // A leap that bites ends there, and it stands.
        if lunging == Some(Lunge::Leap) {
            world.zombies[index].lunge = lunge.windup + lunge.leap + 1;
        }
        let knock = world.tuning.zombie.of(kind).map_or(0.0, |kind| kind.knock);
        let away = (world.seats[seat].wizard.center() - center).normalized();
        let away = if away == Vec2::ZERO {
            vec2(1.0, 0.0)
        } else {
            away
        };
        wound(world, seat, away * knock, events);
    }
}

/// Seat `seat`'s wizard loses a heart, thrown with `knock`, and is guarded a
/// while; with none left it is down.
pub fn wound(world: &mut World, seat: usize, knock: Vec2, events: &mut Vec<Event>) {
    let guard = world.tuning.wizard.guard;
    // A hit shuts the codex of one who was reading, ward or no ward.
    world.seats[seat].codex.open = false;
    // A ward takes it: no heart lost, nor thrown, and the guard as if bitten.
    if crate::spells::ward_takes(world, seat, events) {
        world.seats[seat].wizard.guard = guard;
        return;
    }
    let wizard = &mut world.seats[seat].wizard;
    if knock != Vec2::ZERO {
        wizard.knock = knock;
    }
    wizard.hearts = wizard.hearts.saturating_sub(1);
    wizard.guard = guard;
    let shake = world.tuning.wizard.shake_steps;
    wizard.shake = if wizard.hearts == 0 { shake * 2 } else { shake };
    events.push(Event::Hurt {
        on: seat as u32,
        hearts: wizard.hearts,
    });
    if wizard.hearts == 0 {
        wizard.down = true;
        wizard.revive = 0;
        world.seats[seat].never_down = false;
        world.waves.wizards_downed += 1;
        events.push(Event::Downed { on: seat as u32 });
    }
}

/// A spitter that may spit and has a wizard who is up in its range lobs bile
/// at where that wizard stands, the nearest first. A wizard with a lob coming
/// already is spat at by no other till it lands: one ring at a time to step
/// out of, however many spitters stand round.
fn spit(world: &mut World, events: &mut Vec<Event>) {
    let tuning = world.tuning.zombie.spit.clone();
    for index in 0..world.zombies.len() {
        let zombie = &mut world.zombies[index];
        if zombie.kind != Kind::Spitter || zombie.health == 0 || zombie.stun > 0 {
            continue;
        }
        if zombie.spit > 0 {
            zombie.spit -= 1;
            continue;
        }
        let from = zombie.body.center();
        let up = crate::heights::under(&world.map, zombie.feet()).high;
        let mut target = None;
        let mut nearest = tuning.range;
        for (seat, wizard) in world.up() {
            if world.biles.iter().any(|bile| bile.at_seat == seat as u32) {
                continue;
            }
            // Bile reaches no wizard a level up (`heights`).
            if !crate::heights::reaches(up, crate::heights::under(&world.map, wizard.feet())) {
                continue;
            }
            let distance = wizard.center().distance(from);
            if distance <= nearest {
                (target, nearest) = (Some((seat, wizard.center())), distance);
            }
        }
        let Some((seat, to)) = target else {
            continue;
        };
        if world.biles.len() >= MOST_BILES {
            continue;
        }
        world.zombies[index].spit = tuning.wait;
        let id = world.ids.next_id();
        world.biles.push(Bile {
            id,
            at_seat: seat as u32,
            from,
            to,
            age: 0,
            flight: tuning.flight,
            up,
        });
        events.push(Event::Spat);
    }
}

/// Bile flies, and where it lands it splashes every wizard who is up and not
/// guarded in its reach.
fn fly_bile(world: &mut World, events: &mut Vec<Event>) {
    let splash = world.tuning.zombie.spit.splash;
    let tick = world.tick;
    let mut landed = Vec::new();
    world.biles.retain_mut(|bile| {
        bile.age += 1;
        if bile.age < bile.flight {
            return true;
        }
        landed.push((bile.id, bile.to, bile.up));
        false
    });
    for (id, at, up) in landed {
        let up = crate::heights::up_on(&world.map, up, at);
        world.bursts.push(Burst::new(SPLASH, at, tick, id));
        events.push(Event::Splat);
        let hit: Vec<usize> = world
            .up()
            .filter(|(_, wizard)| {
                !wizard.guarded()
                    && wizard.center().distance(at) <= splash
                    && crate::heights::reaches(up, crate::heights::under(&world.map, wizard.feet()))
            })
            .map(|(seat, _)| seat)
            .collect();
        for seat in hit {
            wound(world, seat, Vec2::ZERO, events);
        }
    }
}
