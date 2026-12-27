//! The picks: the team's level, the picks each seat owes, and the card of
//! three it is dealt in a breather (`docs/design.md`, "The picks and
//! upgrades").
//!
//! The team's level is the waves held this run. A seat owes the level less
//! the picks it has made, and in a breather a seat in play that owes one and
//! has no card is dealt a card from the world's `Rng`, seats in order, so
//! every client of a match draws the same card on the same frame. A click on
//! a panel takes it. A card not taken stays the seat's until it is.
//!
//! An upgrade fits a spell by its shape or its glow, never by its name, and
//! each rank of it changes the numbers the spell is cast with.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::spells::{Glow, SLOTS, Shape, Slot, Spell, holds};
use crate::{Event, Phase, SEATS, Tuning, World};

/// The most choices on a card.
pub const CHOICES: usize = 3;

/// The panels of a card on the seat's own picture, in canvas pixels: three
/// across the middle, each 100 wide. The step reads them for the click and
/// the view for the picture, so the two never differ.
pub const PANELS: [Rect; CHOICES] = [
    Rect::new(5.0, 42.0, 100.0, 76.0),
    Rect::new(110.0, 42.0, 100.0, 76.0),
    Rect::new(215.0, 42.0, 100.0, 76.0),
];

/// The three slots under the card while a new spell is chosen, in the order
/// of their buttons: a click of the left button on one puts the spell there.
pub const SLOT_BOXES: [Rect; 3] = [
    Rect::new(5.0, 121.0, 100.0, 32.0),
    Rect::new(110.0, 121.0, 100.0, 32.0),
    Rect::new(215.0, 121.0, 100.0, 32.0),
];

/// The four, once the fourth is open.
pub const FOUR_BOXES: [Rect; 4] = [
    Rect::new(5.0, 121.0, 74.0, 32.0),
    Rect::new(83.0, 121.0, 74.0, 32.0),
    Rect::new(161.0, 121.0, 74.0, 32.0),
    Rect::new(239.0, 121.0, 76.0, 32.0),
];

/// The boxes of a seat with `open` slots.
pub fn slot_boxes(open: usize) -> &'static [Rect] {
    if open > 3 { &FOUR_BOXES } else { &SLOT_BOXES }
}

/// The square of each slot in the HUD, over the bar of keys, in canvas
/// pixels, with room beside each for its button. Between waves a click on one, then on another, swaps their
/// spells. The step reads them for the click and the view for the picture.
pub const SLOT_SQUARES: [Rect; SLOTS] = [
    Rect::new(4.0, 154.0, 12.0, 12.0),
    Rect::new(42.0, 154.0, 12.0, 12.0),
    Rect::new(80.0, 154.0, 12.0, 12.0),
    Rect::new(108.0, 154.0, 12.0, 12.0),
];

/// How far round a slot's square a click still takes it, in pixels.
const SQUARE_MARGIN: f32 = 2.0;

/// An upgrade to the spell in a slot. Each fits spells by shape or glow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Upgrade {
    /// A quarter more damage a rank.
    Power,
    /// An eighth less wait a rank.
    QuickHands,
    /// A bigger burst, for lobbed spells and blasts, and a longer sweep.
    Reach,
    /// One more bolt in a narrow fan, or one more orb beside the first.
    Twin,
    /// A fired spell goes through one more zombie.
    Pierce,
    /// What a fire spell hurts burns for longer.
    Burning,
    /// A frost spell's slow is longer and slower.
    DeepChill,
    /// A storm spell jumps to one more zombie.
    Arc,
    /// An arcane spell throws back harder and farther.
    Force,
    /// A firebolt's own: it bursts where it strikes.
    Burst,
    /// A frost orb's own: it leaves ice on the ground that slows.
    Rime,
    /// A nova's own: it pulls the zombies round in, then throws.
    Pull,
    /// An earth spell stuns for longer.
    Tremor,
    /// A wind spell throws harder, and what slams is hurt more.
    Slam,
}

impl Upgrade {
    pub const ALL: [Upgrade; 14] = [
        Upgrade::Power,
        Upgrade::QuickHands,
        Upgrade::Reach,
        Upgrade::Twin,
        Upgrade::Pierce,
        Upgrade::Burning,
        Upgrade::DeepChill,
        Upgrade::Arc,
        Upgrade::Force,
        Upgrade::Burst,
        Upgrade::Rime,
        Upgrade::Pull,
        Upgrade::Tremor,
        Upgrade::Slam,
    ];

    /// Its place in a slot's ranks.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Whether it may go on `spell`.
    pub fn fits(self, spell: Spell) -> bool {
        // An ultimate is the tuning's alone, the same for every wizard.
        if spell.ultimate() {
            return false;
        }
        match self {
            Upgrade::Power => spell.hurts(),
            Upgrade::QuickHands => true,
            Upgrade::Reach => matches!(spell.shape(), Shape::Lobbed | Shape::Blast | Shape::Sweep),
            Upgrade::Twin => matches!(spell.shape(), Shape::Fired | Shape::Lobbed),
            Upgrade::Pierce => spell.shape() == Shape::Fired,
            Upgrade::Burning => spell.glow() == Glow::Fire,
            Upgrade::DeepChill => spell.glow() == Glow::Frost,
            // Haste strikes nothing for an arc to add to.
            Upgrade::Arc => spell.glow() == Glow::Storm && spell != Spell::Haste,
            Upgrade::Force => spell.glow() == Glow::Arcane,
            Upgrade::Burst => spell == Spell::Firebolt,
            Upgrade::Rime => spell == Spell::Frost,
            Upgrade::Pull => spell == Spell::Nova,
            Upgrade::Tremor => spell.glow() == Glow::Earth,
            Upgrade::Slam => spell.glow() == Glow::Wind,
        }
    }

    /// One spell's own upgrade, the one exception to fitting by shape and
    /// glow: dealt only once its slot holds `[picks] own_from` ranks.
    pub fn own(self) -> bool {
        matches!(self, Upgrade::Burst | Upgrade::Rime | Upgrade::Pull)
    }

    /// Its name on a panel, twelve letters at most.
    pub fn name(self) -> &'static str {
        match self {
            Upgrade::Power => "POWER",
            Upgrade::QuickHands => "QUICK HANDS",
            Upgrade::Reach => "REACH",
            Upgrade::Twin => "TWIN",
            Upgrade::Pierce => "PIERCE",
            Upgrade::Burning => "BURNING",
            Upgrade::DeepChill => "DEEP CHILL",
            Upgrade::Arc => "ARC",
            Upgrade::Force => "FORCE",
            Upgrade::Burst => "BURST",
            Upgrade::Rime => "RIME",
            Upgrade::Pull => "PULL",
            Upgrade::Tremor => "TREMOR",
            Upgrade::Slam => "SLAM",
        }
    }

    /// What a rank of it does, in two lines of twelve letters at most.
    pub fn says(self) -> [&'static str; 2] {
        match self {
            Upgrade::Power => ["A QUARTER", "MORE DAMAGE"],
            Upgrade::QuickHands => ["AN EIGHTH", "LESS WAIT"],
            Upgrade::Reach => ["A WIDER", "BURST"],
            Upgrade::Twin => ["ONE MORE,", "EACH WEAKER"],
            Upgrade::Pierce => ["GOES THROUGH", "ONE MORE"],
            Upgrade::Burning => ["IT BURNS 3", "SECONDS MORE"],
            Upgrade::DeepChill => ["SLOWS MORE,", "FOR LONGER"],
            Upgrade::Arc => ["JUMPS TO", "ONE MORE"],
            Upgrade::Force => ["THROWS HARD", "AND SLAMS"],
            Upgrade::Burst => ["BURSTS WHERE", "IT STRIKES"],
            Upgrade::Rime => ["LEAVES ICE", "THAT SLOWS"],
            Upgrade::Pull => ["PULLS IN,", "THEN THROWS"],
            Upgrade::Tremor => ["STUNS FOR", "LONGER"],
            Upgrade::Slam => ["THROWS AND", "SLAMS HARDER"],
        }
    }
}

/// The number of upgrades: the length of a slot's ranks.
pub const UPGRADES: usize = Upgrade::ALL.len();

/// A boon: the wizard's own, in no slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Boon {
    /// One more heart, full at once.
    Heart,
    /// Walks a tenth faster a rank.
    SwiftFeet,
    /// Stands a friend up in half the time.
    SteadyHands,
}

impl Boon {
    pub const ALL: [Boon; 3] = [Boon::Heart, Boon::SwiftFeet, Boon::SteadyHands];

    /// Its place in a seat's boons.
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Boon::Heart => "A HEART MORE",
            Boon::SwiftFeet => "SWIFT FEET",
            Boon::SteadyHands => "STEADY HANDS",
        }
    }

    pub fn says(self) -> [&'static str; 2] {
        match self {
            Boon::Heart => ["ONE MORE", "HEART, FULL"],
            Boon::SwiftFeet => ["WALKS FASTER", "BY A TENTH"],
            Boon::SteadyHands => ["REVIVES", "IN HALF TIME"],
        }
    }
}

/// A mastery of an ultimate: dealt, two to a card, to each wizard that holds
/// an ultimate once the butcher has fallen, and kept for the run (AGENTS.md,
/// 2026-12-16). Two for each ultimate, and the card holds its own two.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mastery {
    /// The meteor half again as big: its damage, reach and fire.
    GreatMeteor,
    /// Three smaller meteors side by side.
    Starfall,
    /// The blizzard reaches farther and freezes longer.
    Whiteout,
    /// Its snow hurts as it slows, and lasts longer.
    Hailstorm,
    /// The tempest lasts twice as long.
    LongStorm,
    /// Each of the tempest's strikes hits three.
    Forked,
    /// The rift drags from farther, harder.
    DeepPull,
    /// Its blow-out hurts double and throws harder.
    Collapse,
    /// The quake's ring runs farther.
    FaultLine,
    /// It stuns longer and hurts more.
    Upheaval,
}

impl Mastery {
    pub const ALL: [Mastery; 10] = [
        Mastery::GreatMeteor,
        Mastery::Starfall,
        Mastery::Whiteout,
        Mastery::Hailstorm,
        Mastery::LongStorm,
        Mastery::Forked,
        Mastery::DeepPull,
        Mastery::Collapse,
        Mastery::FaultLine,
        Mastery::Upheaval,
    ];

    /// The two masteries of `ultimate`, as its card deals them; none for a
    /// spell that is no ultimate.
    pub fn of(ultimate: Spell) -> Vec<Mastery> {
        Mastery::ALL
            .into_iter()
            .filter(|mastery| mastery.ultimate() == ultimate)
            .collect()
    }

    /// The ultimate it masters.
    pub fn ultimate(self) -> Spell {
        match self {
            Mastery::GreatMeteor | Mastery::Starfall => Spell::Meteor,
            Mastery::Whiteout | Mastery::Hailstorm => Spell::Blizzard,
            Mastery::LongStorm | Mastery::Forked => Spell::Tempest,
            Mastery::DeepPull | Mastery::Collapse => Spell::Rift,
            Mastery::FaultLine | Mastery::Upheaval => Spell::Quake,
        }
    }

    /// Its name on a panel, twelve letters at most.
    pub fn name(self) -> &'static str {
        match self {
            Mastery::GreatMeteor => "GREAT METEOR",
            Mastery::Starfall => "STARFALL",
            Mastery::Whiteout => "WHITEOUT",
            Mastery::Hailstorm => "HAILSTORM",
            Mastery::LongStorm => "LONG STORM",
            Mastery::Forked => "FORKED",
            Mastery::DeepPull => "DEEP PULL",
            Mastery::Collapse => "COLLAPSE",
            Mastery::FaultLine => "FAULT LINE",
            Mastery::Upheaval => "UPHEAVAL",
        }
    }

    /// What it does, in two lines of a panel.
    pub fn says(self) -> [&'static str; 2] {
        match self {
            Mastery::GreatMeteor => ["HALF AGAIN", "AS BIG"],
            Mastery::Starfall => ["THREE ROCKS,", "SMALLER"],
            Mastery::Whiteout => ["REACHES AND", "FREEZES MORE"],
            Mastery::Hailstorm => ["ITS SNOW", "HURTS TOO"],
            Mastery::LongStorm => ["LASTS TWICE", "AS LONG"],
            Mastery::Forked => ["EACH STRIKE", "HITS THREE"],
            Mastery::DeepPull => ["PULLS FROM", "FARTHER"],
            Mastery::Collapse => ["ITS BLOW-OUT", "HURTS DOUBLE"],
            Mastery::FaultLine => ["RUNS HALF", "AGAIN AS FAR"],
            Mastery::Upheaval => ["STUNS AND", "HURTS MORE"],
        }
    }
}

/// What the masteries do: `[masteries]`. All naught in a tuning from before
/// them, whose runs never deal one.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MasteriesTuning {
    /// The great meteor's damage, reach and fire, times the meteor's.
    pub great_meteor: f32,
    /// Starfall's meteors, and each one's damage and reach, times one's.
    pub starfall: u32,
    pub starfall_share: f32,
    /// The whiteout's reach and freeze, times the blizzard's.
    pub whiteout: f32,
    /// The hailstorm's snow: what it hurts every so many steps, and how
    /// much longer it lasts, times.
    pub hail_damage: u32,
    pub hail_every: u32,
    pub hail_snow: f32,
    /// The long storm's steps, times the tempest's; the forked storm's
    /// strikes at once.
    pub long_storm: f32,
    pub forks: u32,
    /// The deep pull's reach and pull, times the rift's; the collapse's
    /// damage and throw, times.
    pub deep_pull: f32,
    pub collapse: f32,
    pub collapse_push: f32,
    /// The fault line's reach, times the quake's; the upheaval's stun and
    /// damage, times.
    pub fault_line: f32,
    pub upheaval: f32,
}

/// The number of boons: the length of a seat's boons.
pub const BOONS: usize = Boon::ALL.len();

/// One choice on a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Choice {
    /// A rank of `upgrade` for the spell in slot `slot`.
    Upgrade { slot: u8, upgrade: Upgrade },
    /// A rank of a boon for the wizard.
    Boon { boon: Boon },
    /// A spell the seat does not hold, for the slot its player says.
    Spell { spell: Spell },
    /// An ultimate, the seat's for the run: one of [`Spell::ULTIMATES`].
    Ultimate { spell: Spell },
    /// A mastery of the seat's ultimate, for the run.
    Mastery { mastery: Mastery },
}

impl Choice {
    /// Its name on a panel.
    pub fn name(self) -> &'static str {
        match self {
            Choice::Upgrade { upgrade, .. } => upgrade.name(),
            Choice::Boon { boon } => boon.name(),
            Choice::Spell { spell } | Choice::Ultimate { spell } => spell.name(),
            Choice::Mastery { mastery } => mastery.name(),
        }
    }
}

/// The last pick a seat made, and the step it made it on, for the line its
/// teammates see for a few seconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Took {
    pub choice: Choice,
    pub tick: u32,
}

/// Steps a teammate's pick shows in the HUD.
pub const TOOK_SHOWS: u32 = 180;

/// A seat's card: up to three choices that differ, dealt in a breather.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub choices: Vec<Choice>,
    /// The panel of a new spell chosen and waiting for a slot.
    #[serde(default)]
    pub chosen: Option<u8>,
    /// A card of spells for the fourth slot: one taken goes there.
    #[serde(default)]
    pub fourth: bool,
}

impl Card {
    /// The new spell chosen and waiting for a slot, if one is.
    /// Whether it is a card of ultimates.
    pub fn of_ultimates(&self) -> bool {
        matches!(self.choices.first(), Some(Choice::Ultimate { .. }))
    }

    /// Whether it is a card of masteries.
    pub fn of_masteries(&self) -> bool {
        matches!(self.choices.first(), Some(Choice::Mastery { .. }))
    }

    pub fn chosen_spell(&self) -> Option<Spell> {
        let index = usize::from(self.chosen?);
        match self.choices.get(index)? {
            Choice::Spell { spell } => Some(*spell),
            _ => None,
        }
    }
}

/// The numbers of each upgrade, from `[upgrades.NAME]` of `tuning.toml`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpgradeTuning {
    /// What one rank adds, as a share of the spell's own number.
    pub each: f32,
    /// The most ranks a slot may hold.
    pub most: u8,
    /// How often it is dealt against the others.
    pub weight: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpgradesTuning {
    pub power: UpgradeTuning,
    pub quick_hands: UpgradeTuning,
    pub reach: UpgradeTuning,
    /// `each` is the bolts or orbs a rank adds, and nothing else.
    pub twin: UpgradeTuning,
    /// `each` is the zombies a rank lets it go through.
    pub pierce: UpgradeTuning,
    /// `each` is the steps a rank adds to the burn.
    pub burning: UpgradeTuning,
    /// `each` is the share a rank adds to the slow's steps and takes off the
    /// slowed speed.
    pub deep_chill: UpgradeTuning,
    /// `each` is the zombies a rank lets it jump to.
    pub arc: UpgradeTuning,
    /// `each` is the share a rank adds to the throw.
    pub force: UpgradeTuning,
    /// `each` is the share of a bolt's damage a rank's burst does round
    /// what it strikes.
    pub burst: UpgradeTuning,
    /// `each` is the share of `[spells.frost] rime_steps` a rank's ice lasts.
    pub rime: UpgradeTuning,
    /// `each` is the share of the nova's reach a rank pulls in from beyond it.
    pub pull: UpgradeTuning,
    /// `each` is the share a rank adds to an earth spell's stun. A replay
    /// made before it has none, and is never dealt it.
    #[serde(default)]
    pub tremor: UpgradeTuning,
    /// `each` is the share a rank adds to a wind spell's throw and to what a
    /// slam hurts. A replay from before it is never dealt it.
    #[serde(default)]
    pub slam: UpgradeTuning,
    /// `each` is the hearts a rank adds.
    pub heart: UpgradeTuning,
    /// `each` is the share a rank adds to the wizard's walk.
    pub swift_feet: UpgradeTuning,
    /// `each` is the share a rank takes off the steps to stand a friend up.
    pub steady_hands: UpgradeTuning,
}

impl UpgradesTuning {
    pub fn of(&self, upgrade: Upgrade) -> &UpgradeTuning {
        match upgrade {
            Upgrade::Power => &self.power,
            Upgrade::QuickHands => &self.quick_hands,
            Upgrade::Reach => &self.reach,
            Upgrade::Twin => &self.twin,
            Upgrade::Pierce => &self.pierce,
            Upgrade::Burning => &self.burning,
            Upgrade::DeepChill => &self.deep_chill,
            Upgrade::Arc => &self.arc,
            Upgrade::Force => &self.force,
            Upgrade::Burst => &self.burst,
            Upgrade::Rime => &self.rime,
            Upgrade::Pull => &self.pull,
            Upgrade::Tremor => &self.tremor,
            Upgrade::Slam => &self.slam,
        }
    }

    pub fn of_mut(&mut self, upgrade: Upgrade) -> &mut UpgradeTuning {
        match upgrade {
            Upgrade::Power => &mut self.power,
            Upgrade::QuickHands => &mut self.quick_hands,
            Upgrade::Reach => &mut self.reach,
            Upgrade::Twin => &mut self.twin,
            Upgrade::Pierce => &mut self.pierce,
            Upgrade::Burning => &mut self.burning,
            Upgrade::DeepChill => &mut self.deep_chill,
            Upgrade::Arc => &mut self.arc,
            Upgrade::Force => &mut self.force,
            Upgrade::Burst => &mut self.burst,
            Upgrade::Rime => &mut self.rime,
            Upgrade::Pull => &mut self.pull,
            Upgrade::Tremor => &mut self.tremor,
            Upgrade::Slam => &mut self.slam,
        }
    }

    /// Deals only `upgrade`: every other upgrade and boon's weight to 0. For
    /// tests and for trying one upgrade in `sim`.
    pub fn only(&mut self, upgrade: Upgrade) {
        for other in Upgrade::ALL {
            if other != upgrade {
                self.of_mut(other).weight = 0;
            }
        }
        for boon in Boon::ALL {
            self.of_boon_mut(boon).weight = 0;
        }
    }

    pub fn of_boon_mut(&mut self, boon: Boon) -> &mut UpgradeTuning {
        match boon {
            Boon::Heart => &mut self.heart,
            Boon::SwiftFeet => &mut self.swift_feet,
            Boon::SteadyHands => &mut self.steady_hands,
        }
    }

    pub fn of_boon(&self, boon: Boon) -> &UpgradeTuning {
        match boon {
            Boon::Heart => &self.heart,
            Boon::SwiftFeet => &self.swift_feet,
            Boon::SteadyHands => &self.steady_hands,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PicksTuning {
    /// The most steps a breather lasts while a wizard in play owes a pick.
    pub hold: u32,
    /// How often a new spell is dealt against the upgrades, each spell.
    pub spell_weight: u32,
    /// The ranks a slot holds before its spell's own upgrade is dealt.
    pub own_from: u32,
    /// The chapter whose start brings each seat a card of ultimates, dealt in
    /// the breather before the way to it opens. A replay made before the
    /// ultimates has none: it is never.
    #[serde(default = "never")]
    pub ultimate_from: u32,
    /// Steps from a breather's start when a card takes no press, so a click
    /// still meant for the wave's last zombie takes nothing (playtest,
    /// 2026-12-16).
    #[serde(default)]
    pub guard: u32,
    /// Steps the breather still has, at least, once the last pick is made,
    /// for the team to swap its slots (playtest, 2026-12-16: the last to
    /// pick had no time to).
    #[serde(default)]
    pub ready: u32,
    /// The bottom tier a run's spells are drawn from (playtest, 2026-12-16):
    /// each seat starts with one fired spell of it in its first slot and two
    /// others of it at random. Empty: every seat starts with `Slot::START`.
    #[serde(default)]
    pub kit: Vec<Spell>,
}

fn never() -> u32 {
    u32::MAX
}

/// What a slot's ranks make of its spell's numbers.
impl Slot {
    /// The slot with `spell` in place of its own: the ranks that fit the new
    /// spell stay and the rest are lost.
    pub fn with(&self, spell: Spell) -> Slot {
        let mut slot = Slot::of(spell);
        for upgrade in Upgrade::ALL {
            if upgrade.fits(spell) {
                slot.ranks[upgrade.index()] = self.rank(upgrade);
            }
        }
        slot
    }

    /// The ranks of `upgrade` in this slot.
    pub fn rank(&self, upgrade: Upgrade) -> u8 {
        self.ranks[upgrade.index()]
    }

    /// `base` damage with the slot's Power, and with Twin the less each of
    /// what is cast at once does (`[spells] twin_less`).
    pub fn damage(&self, tuning: &Tuning, base: u32) -> u32 {
        let each = tuning.upgrades.power.each;
        let rank = f32::from(self.rank(Upgrade::Power));
        let twin = f32::from(self.rank(Upgrade::Twin));
        let share = (1.0 - tuning.spells.twin_less * twin).max(0.1);
        (base as f32 * (1.0 + each * rank) * share).round() as u32
    }

    /// `base` steps of wait with the slot's Quick hands, one at least.
    pub fn wait(&self, tuning: &Tuning, base: u32) -> u32 {
        let each = tuning.upgrades.quick_hands.each;
        let rank = f32::from(self.rank(Upgrade::QuickHands));
        let share = (1.0 - each * rank).max(0.1);
        ((base as f32 * share).round() as u32).max(1)
    }

    /// A burst's `base` radius with the slot's Reach.
    pub fn reach(&self, tuning: &Tuning, base: f32) -> f32 {
        let each = tuning.upgrades.reach.each;
        base * (1.0 + each * f32::from(self.rank(Upgrade::Reach)))
    }

    /// The whole-number count a rank of `upgrade` adds, times the slot's ranks.
    pub fn more(&self, tuning: &Tuning, upgrade: Upgrade) -> u32 {
        let each = tuning.upgrades.of(upgrade).each;
        (each * f32::from(self.rank(upgrade))).round() as u32
    }

    /// `base` as a share grown by `upgrade`'s ranks: `base * (1 + each * rank)`.
    pub fn grown(&self, tuning: &Tuning, upgrade: Upgrade, base: f32) -> f32 {
        let each = tuning.upgrades.of(upgrade).each;
        base * (1.0 + each * f32::from(self.rank(upgrade)))
    }

    /// Steps between two casts of this slot.
    pub fn wait_of(&self, tuning: &Tuning) -> u32 {
        self.wait(tuning, tuning.spells.wait_of(self.spell))
    }
}

/// The picks seat `seat` owes: the team's level less the picks it has made.
pub fn owed(world: &World, seat: usize) -> u32 {
    world.waves.level.saturating_sub(world.seats[seat].picked)
}

/// Whether seat `seat`'s card is up on its picture now: in a breather, while
/// its wizard is in play.
pub fn card_up(world: &World, seat: usize) -> bool {
    let slot = &world.seats[seat];
    (world.waves.phase == Phase::Breather && slot.in_play() && slot.card.is_some())
        || (slot.in_play() && crate::chapters::choosing(world))
}

/// Whether seat `seat` is owed its ultimate: it has none, and the team has
/// held the chapters before `[picks] ultimate_from`, or is in the breather
/// after the last wave of the one before it.
pub fn owes_ultimate(world: &World, seat: usize) -> bool {
    let from = world.tuning.picks.ultimate_from;
    // In Chapter II the square is the farm and the palace the town
    // (`chapters::role`).
    let chapter = crate::chapters::role(world.chapter);
    world.seats[seat].ultimate.is_none()
        && (chapter >= from || (chapter.saturating_add(1) == from && crate::chapters::done(world)))
}

/// Whether a card up takes a press: the breather's first `[picks] guard`
/// steps are over.
pub fn card_ready(world: &World) -> bool {
    world.waves.in_phase >= world.tuning.picks.guard
}

/// Whether seat `seat` is owed a mastery of its ultimate: it holds one and
/// no mastery, and the butcher has fallen this run.
pub fn owes_mastery(world: &World, seat: usize) -> bool {
    let own = &world.seats[seat];
    world.waves.butcher_down && own.ultimate.is_some() && own.mastery.is_none()
}

/// Whether seat `seat` is owed a spell for its fourth slot: in the second
/// act, with the slot still empty.
pub fn owes_fourth(world: &World, seat: usize) -> bool {
    crate::chapters::in_act_two(world) && !world.seats[seat].fourth
}

/// Whether any wizard in play still owes a pick, its ultimate or its
/// mastery, which holds the breather.
pub fn anyone_owes(world: &World) -> bool {
    world.in_play().any(|(seat, _)| owes(world, seat))
}

/// Whether seat `seat` still owes a pick, its ultimate, its mastery or its
/// fourth spell.
pub fn owes(world: &World, seat: usize) -> bool {
    owed(world, seat) > 0
        || owes_ultimate(world, seat)
        || owes_mastery(world, seat)
        || owes_fourth(world, seat)
}

/// The panel under `pointer` on a card of `count` choices.
pub fn panel_at(pointer: Option<(i32, i32)>, count: usize) -> Option<usize> {
    let (x, y) = pointer?;
    let at = vec2(x as f32, y as f32);
    PANELS
        .iter()
        .take(count)
        .position(|panel| panel.contains(at))
}

/// Every choice seat `seat` could be dealt now, with how often it is dealt.
pub fn could_deal(world: &World, seat: usize) -> Vec<(Choice, u32)> {
    let upgrades = &world.tuning.upgrades;
    let mut could = Vec::new();
    for boon in Boon::ALL {
        let tuning = upgrades.of_boon(boon);
        if world.seats[seat].boons[boon.index()] < tuning.most && tuning.weight > 0 {
            could.push((Choice::Boon { boon }, tuning.weight));
        }
    }
    let held = world.seats[seat].held();
    let given_up = &world.seats[seat].given_up;
    let weight = world.tuning.picks.spell_weight;
    if weight > 0 {
        for spell in Spell::ALL {
            if !held.contains(&spell) && !given_up.contains(&spell) {
                could.push((Choice::Spell { spell }, weight));
            }
        }
    }
    let open = world.seats[seat].open();
    for (index, slot) in world.seats[seat].slots[..open].iter().enumerate() {
        for upgrade in Upgrade::ALL {
            let tuning = upgrades.of(upgrade);
            let held: u32 = slot.ranks.iter().map(|rank| u32::from(*rank)).sum();
            let ready = !upgrade.own() || held >= world.tuning.picks.own_from;
            if upgrade.fits(slot.spell)
                && ready
                && slot.rank(upgrade) < tuning.most
                && tuning.weight > 0
            {
                let choice = Choice::Upgrade {
                    slot: index as u8,
                    upgrade,
                };
                could.push((choice, tuning.weight));
            }
        }
    }
    could
}

/// Draws a card for seat `seat` from the world's `Rng`: up to three of what
/// it could be dealt, by weight, none twice, and at most one new spell. A
/// spell on another seat's card is not dealt while there are others to deal,
/// so a team spreads out.
fn draw_card(world: &mut World, seat: usize) -> Card {
    let mut could = could_deal(world, seat);
    let elsewhere: Vec<Spell> = (0..SEATS)
        .filter(|other| *other != seat)
        .filter_map(|other| world.seats[other].card.as_ref())
        .flat_map(|card| card.choices.iter())
        .filter_map(|choice| match choice {
            Choice::Spell { spell } => Some(*spell),
            _ => None,
        })
        .collect();
    let fresh = |choice: &Choice| match choice {
        Choice::Spell { spell } => !elsewhere.contains(spell),
        _ => true,
    };
    let is_spell = |choice: &Choice| matches!(choice, Choice::Spell { .. });
    if could
        .iter()
        .any(|(choice, _)| is_spell(choice) && fresh(choice))
    {
        could.retain(|(choice, _)| fresh(choice));
    }
    let mut choices = Vec::new();
    while choices.len() < CHOICES && !could.is_empty() {
        let total: u32 = could.iter().map(|(_, weight)| *weight).sum();
        let mut roll = world.rng.index(total as usize) as u32;
        let mut at = 0;
        while roll >= could[at].1 {
            roll -= could[at].1;
            at += 1;
        }
        let choice = could.remove(at).0;
        if is_spell(&choice) {
            could.retain(|(other, _)| !is_spell(other));
        }
        choices.push(choice);
    }
    Card {
        choices,
        chosen: None,
        fourth: false,
    }
}

/// A card of spells for seat `seat`'s fourth slot: three it does not hold
/// nor gave up, those on a teammate's card last.
fn draw_fourth(world: &mut World, seat: usize) -> Card {
    let held = world.seats[seat].held();
    let given_up = world.seats[seat].given_up.clone();
    let mut could: Vec<Spell> = Spell::ALL
        .into_iter()
        .filter(|spell| !held.contains(spell) && !given_up.contains(spell))
        .collect();
    if could.len() < CHOICES {
        could = Spell::ALL
            .into_iter()
            .filter(|spell| !held.contains(spell))
            .collect();
    }
    let mut choices = Vec::new();
    while choices.len() < CHOICES && !could.is_empty() {
        let spell = could.remove(world.rng.index(could.len()));
        choices.push(Choice::Spell { spell });
    }
    Card {
        choices,
        chosen: None,
        fourth: true,
    }
}

/// A card of ultimates for seat `seat`, from the world's `Rng`: three of
/// them, none that a teammate holds or has on its card while there are three
/// others, so a team spreads out.
fn draw_ultimates(world: &mut World, seat: usize) -> Card {
    let taken: Vec<Spell> = (0..SEATS)
        .filter(|other| *other != seat && world.seats[*other].here)
        .flat_map(|other| {
            let on_card = world.seats[other]
                .card
                .iter()
                .flat_map(|card| card.choices.iter())
                .filter_map(|choice| match choice {
                    Choice::Ultimate { spell } => Some(*spell),
                    _ => None,
                });
            world.seats[other].ultimate.into_iter().chain(on_card)
        })
        .collect();
    let mut could: Vec<Spell> = Spell::ULTIMATES.to_vec();
    let fresh: Vec<Spell> = could
        .iter()
        .copied()
        .filter(|spell| !taken.contains(spell))
        .collect();
    if fresh.len() >= CHOICES {
        could = fresh;
    }
    let mut choices = Vec::new();
    while choices.len() < CHOICES && !could.is_empty() {
        let spell = could.remove(world.rng.index(could.len()));
        choices.push(Choice::Ultimate { spell });
    }
    Card {
        choices,
        chosen: None,
        fourth: false,
    }
}

/// In a breather, every seat in play that owes its ultimate or a pick and has
/// no card is dealt one, in the order of the seats: the ultimate first. A
/// seat that owes but could be dealt nothing has the pick made for it, empty.
pub fn deal(world: &mut World) {
    if world.waves.phase != Phase::Breather {
        return;
    }
    for seat in 0..SEATS {
        let slot = &world.seats[seat];
        if !slot.in_play() || slot.card.is_some() {
            continue;
        }
        if owes_ultimate(world, seat) {
            let card = draw_ultimates(world, seat);
            world.seats[seat].card = Some(card);
            continue;
        }
        if owes_mastery(world, seat) {
            let ultimate = world.seats[seat].ultimate.expect("owes for its ultimate");
            let choices = Mastery::of(ultimate)
                .into_iter()
                .map(|mastery| Choice::Mastery { mastery })
                .collect();
            world.seats[seat].card = Some(Card {
                choices,
                chosen: None,
                fourth: false,
            });
            continue;
        }
        if owes_fourth(world, seat) {
            let card = draw_fourth(world, seat);
            world.seats[seat].card = Some(card);
            continue;
        }
        while owed(world, seat) > 0 && world.seats[seat].card.is_none() {
            let card = draw_card(world, seat);
            if card.choices.is_empty() {
                world.seats[seat].picked += 1;
            } else {
                world.seats[seat].card = Some(card);
            }
        }
    }
}

/// The slot box under `pointer`, while a new spell is chosen for a seat
/// with `open` slots.
pub fn slot_box_at(pointer: Option<(i32, i32)>, open: usize) -> Option<usize> {
    let (x, y) = pointer?;
    let at = vec2(x as f32, y as f32);
    slot_boxes(open).iter().position(|slot| slot.contains(at))
}

/// Every seat whose card is up takes what it presses. A press is a button
/// down this step that was not the last. The left button on a panel of an
/// upgrade or a boon takes it, and on a panel of a new spell chooses it; with
/// a spell chosen, the button of a slot puts it there (the left button on a
/// slot's box puts it in that slot). The buttons held as the card goes are
/// not read until they are let go, so the press that took it casts nothing.
pub fn take(world: &mut World, held: &[Input; SEATS], events: &mut Vec<Event>) {
    for (seat, input) in held.iter().enumerate() {
        // The codex lies over the card: a click on it is the codex's.
        if !card_up(world, seat) || crate::codex::open(world, seat) {
            continue;
        }
        // A press is a button down this step that was not the last, so one
        // held through the guard takes nothing when it ends either.
        if !card_ready(world) {
            continue;
        }
        let prev = world.prev[seat];
        let open = world.seats[seat].open();
        let pressed: [bool; SLOTS] = std::array::from_fn(|button| {
            button < open && holds(button, input) && !holds(button, &prev)
        });
        // The click: the left mouse button, or the first slot's wherever it
        // is bound, a pad's right trigger.
        let click = crate::controls::clicks(input) && !crate::controls::clicks(&prev);
        let Some(card) = world.seats[seat].card.as_mut() else {
            continue;
        };
        let panel = panel_at(input.pointer, card.choices.len()).filter(|_| click);
        let mut taken = None;
        if let Some(index) = panel {
            match card.choices[index] {
                // A spell for the fourth slot goes there at once.
                Choice::Spell { spell } if card.fourth => {
                    taken = Some((Choice::Spell { spell }, Some((SLOTS - 1) as u8)));
                }
                Choice::Spell { .. } => card.chosen = Some(index as u8),
                choice => taken = Some((choice, None)),
            }
        } else if let Some(spell) = card.chosen_spell() {
            let slot = if click {
                Some(slot_box_at(input.pointer, open).unwrap_or(0))
            } else {
                (1..open).find(|button| pressed[*button])
            };
            if let Some(slot) = slot {
                taken = Some((Choice::Spell { spell }, Some(slot as u8)));
            }
        }
        let Some((choice, slot)) = taken else {
            continue;
        };
        // The ultimate, its mastery and the fourth slot's spell are no
        // picks: the level is owed in picks as before.
        let fourth = !world.seats[seat].fourth && slot == Some((SLOTS - 1) as u8);
        apply(world, seat, choice, slot);
        let seated = &mut world.seats[seat];
        seated.card = None;
        if !matches!(choice, Choice::Ultimate { .. } | Choice::Mastery { .. }) && !fourth {
            seated.picked += 1;
        }
        seated.took = Some(Took {
            choice,
            tick: world.tick,
        });
        seated.latched = std::array::from_fn(|button| holds(button, input));
        events.push(Event::Picked {
            by: seat as u32,
            choice,
            slot,
        });
    }
}

/// The slot whose square in the HUD is under `pointer`, or near it.
pub fn slot_square_at(pointer: Option<(i32, i32)>) -> Option<usize> {
    let (x, y) = pointer?;
    let at = vec2(x as f32, y as f32);
    SLOT_SQUARES.iter().position(|square| {
        Rect::new(
            square.x - SQUARE_MARGIN,
            square.y - SQUARE_MARGIN,
            square.w + 2.0 * SQUARE_MARGIN,
            square.h + 2.0 * SQUARE_MARGIN,
        )
        .contains(at)
    })
}

/// Whether seat `seat` may swap its slots now: between waves, in play, with
/// no card up and its codex shut.
pub fn may_swap(world: &World, seat: usize) -> bool {
    matches!(
        world.waves.phase,
        Phase::Lead | Phase::Breather | Phase::Way
    ) && world.seats[seat].in_play()
        && !card_up(world, seat)
        && !crate::codex::open(world, seat)
}

/// Between waves, a press of the left button on a slot's square in the HUD
/// takes it up, and one on another swaps the two: the spells, their ranks
/// and their waits change buttons. A press on the one taken up puts it
/// down. The press casts nothing.
pub fn swap(world: &mut World, held: &[Input; SEATS], events: &mut Vec<Event>) {
    for (seat, input) in held.iter().enumerate() {
        if !may_swap(world, seat) {
            world.seats[seat].swap_from = None;
            continue;
        }
        let prev = world.prev[seat];
        if !crate::controls::clicks(input) || crate::controls::clicks(&prev) {
            continue;
        }
        let Some(square) = slot_square_at(input.pointer)
            .filter(|square| *square < world.seats[seat].open())
        else {
            continue;
        };
        let seated = &mut world.seats[seat];
        seated.latched[0] = true;
        match seated.swap_from.take() {
            None => seated.swap_from = Some(square as u8),
            Some(from) if usize::from(from) == square => {}
            Some(from) => {
                let from_index = usize::from(from) % SLOTS;
                seated.slots.swap(from_index, square);
                seated.wizard.waits.swap(from_index, square);
                seated.wizard.breath.swap(from_index, square);
                events.push(Event::Swapped {
                    by: seat as u32,
                    from,
                    to: square as u8,
                });
            }
        }
    }
}

/// What a choice does to the seat that takes it.
fn apply(world: &mut World, seat: usize, choice: Choice, slot: Option<u8>) {
    match choice {
        Choice::Spell { spell } => {
            let index = usize::from(slot.unwrap_or(0)) % SLOTS;
            let had = world.seats[seat].slots[index];
            // The fourth slot opens with its spell, and gave nothing up.
            if index >= world.seats[seat].open() {
                world.seats[seat].fourth = true;
                world.seats[seat].slots[index] = Slot::of(spell);
                return;
            }
            world.seats[seat].slots[index] = had.with(spell);
            // What it gave up is not dealt to it again this run.
            let given_up = &mut world.seats[seat].given_up;
            if had.spell != spell && !given_up.contains(&had.spell) {
                given_up.push(had.spell);
            }
        }
        Choice::Upgrade { slot, upgrade } => {
            let most = world.tuning.upgrades.of(upgrade).most;
            let rank = &mut world.seats[seat].slots[slot as usize % SLOTS].ranks[upgrade.index()];
            *rank = (*rank + 1).min(most);
        }
        Choice::Ultimate { spell } => {
            world.seats[seat].ultimate = Some(spell);
            world.seats[seat].wizard.ultimate_wait = 0;
        }
        Choice::Mastery { mastery } => {
            world.seats[seat].mastery = Some(mastery);
            world.seats[seat].wizard.ultimate_wait = 0;
        }
        Choice::Boon { boon } => {
            let most = world.tuning.upgrades.of_boon(boon).most;
            let rank = &mut world.seats[seat].boons[boon.index()];
            *rank = (*rank + 1).min(most);
            if boon == Boon::Heart {
                let full = world.seats[seat].hearts_most(&world.tuning, world.chapter);
                world.seats[seat].wizard.hearts = full;
            }
        }
    }
}

/// The spells seat `seat` starts a run with, drawn from `[picks] kit` by
/// `rng`: a fired one in the first slot, then two others at random; with no
/// kit, `Slot::START`. The fourth slot is shut till the second act.
pub fn kit_of(tuning: &PicksTuning, rng: &mut Rng) -> [Slot; SLOTS] {
    let fired: Vec<Spell> = tuning
        .kit
        .iter()
        .copied()
        .filter(|spell| spell.shape() == Shape::Fired)
        .collect();
    if fired.is_empty() {
        return Slot::START;
    }
    let first = fired[rng.index(fired.len())];
    let mut rest: Vec<Spell> = tuning.kit.iter().copied().filter(|spell| *spell != first).collect();
    rest.dedup();
    let mut slots = Slot::START;
    slots[0] = Slot::of(first);
    for slot in slots.iter_mut().take(SLOTS - 1).skip(1) {
        if rest.is_empty() {
            break;
        }
        *slot = Slot::of(rest.remove(rng.index(rest.len())));
    }
    slots[SLOTS - 1] = Slot::of(first);
    slots
}

/// Each seat's spells for a run, as `kit_of` draws them. The draws are of
/// an rng of their own, from the world's as it stands, so the waves' rolls
/// are as they were.
pub fn deal_kits(world: &mut World) {
    let mut kits = world.rng.clone();
    let salt = u64::from(kits.u32());
    for seat in 0..SEATS {
        let mut rng = Rng::new(salt.wrapping_add(seat as u64 * 0x9e37_79b9));
        world.seats[seat].slots = kit_of(&world.tuning.picks, &mut rng);
    }
}

/// A run that starts over takes every seat's picks: its spells as a run
/// starts them, no ranks, no picks made and no card.
pub fn forget(world: &mut World) {
    deal_kits(world);
    for seat in &mut world.seats {
        seat.boons = [0; BOONS];
        seat.picked = 0;
        seat.card = None;
        seat.ultimate = None;
        seat.mastery = None;
        seat.fourth = false;
        seat.given_up.clear();
        seat.swap_from = None;
        seat.took = None;
        seat.downed = 0;
        seat.stood_up = 0;
        seat.never_down = false;
        seat.helped = false;
        seat.helped_on_last_heart = false;
    }
}
