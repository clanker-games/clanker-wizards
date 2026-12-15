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

use crate::spells::{SLOTS, Shape, Slot, Spell, holds};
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

/// An upgrade to the spell in a slot. Each fits spells by shape or glow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Upgrade {
    /// A quarter more damage a rank.
    Power,
    /// An eighth less wait a rank.
    QuickHands,
    /// A bigger burst, for lobbed spells and blasts.
    Reach,
}

impl Upgrade {
    pub const ALL: [Upgrade; 3] = [Upgrade::Power, Upgrade::QuickHands, Upgrade::Reach];

    /// Its place in a slot's ranks.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Whether it may go on `spell`.
    pub fn fits(self, spell: Spell) -> bool {
        match self {
            Upgrade::Power => spell.hurts(),
            Upgrade::QuickHands => true,
            Upgrade::Reach => matches!(spell.shape(), Shape::Lobbed | Shape::Blast),
        }
    }

    /// Its name on a panel, twelve letters at most.
    pub fn name(self) -> &'static str {
        match self {
            Upgrade::Power => "POWER",
            Upgrade::QuickHands => "QUICK HANDS",
            Upgrade::Reach => "REACH",
        }
    }

    /// What a rank of it does, in two lines of twelve letters at most.
    pub fn says(self) -> [&'static str; 2] {
        match self {
            Upgrade::Power => ["A QUARTER", "MORE DAMAGE"],
            Upgrade::QuickHands => ["AN EIGHTH", "LESS WAIT"],
            Upgrade::Reach => ["A WIDER", "BURST"],
        }
    }
}

/// The number of upgrades: the length of a slot's ranks.
pub const UPGRADES: usize = Upgrade::ALL.len();

/// One choice on a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Choice {
    /// A rank of `upgrade` for the spell in slot `slot`.
    Upgrade { slot: u8, upgrade: Upgrade },
}

/// A seat's card: up to three choices that differ, dealt in a breather.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub choices: Vec<Choice>,
}

/// The numbers of each upgrade, from `[upgrades.NAME]` of `tuning.toml`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
}

impl UpgradesTuning {
    pub fn of(&self, upgrade: Upgrade) -> &UpgradeTuning {
        match upgrade {
            Upgrade::Power => &self.power,
            Upgrade::QuickHands => &self.quick_hands,
            Upgrade::Reach => &self.reach,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PicksTuning {
    /// The most steps a breather lasts while a wizard in play owes a pick.
    pub hold: u32,
}

/// What a slot's ranks make of its spell's numbers.
impl Slot {
    /// The ranks of `upgrade` in this slot.
    pub fn rank(&self, upgrade: Upgrade) -> u8 {
        self.ranks[upgrade.index()]
    }

    /// `base` damage with the slot's Power.
    pub fn damage(&self, tuning: &Tuning, base: u32) -> u32 {
        let each = tuning.upgrades.power.each;
        let rank = f32::from(self.rank(Upgrade::Power));
        (base as f32 * (1.0 + each * rank)).round() as u32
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
    world.waves.phase == Phase::Breather && slot.in_play() && slot.card.is_some()
}

/// Whether any wizard in play still owes a pick, which holds the breather.
pub fn anyone_owes(world: &World) -> bool {
    world.in_play().any(|(seat, _)| owed(world, seat) > 0)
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
    for (index, slot) in world.seats[seat].slots.iter().enumerate() {
        for upgrade in Upgrade::ALL {
            let tuning = upgrades.of(upgrade);
            if upgrade.fits(slot.spell) && slot.rank(upgrade) < tuning.most && tuning.weight > 0 {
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
/// it could be dealt, by weight, none twice.
fn draw_card(world: &mut World, seat: usize) -> Card {
    let mut could = could_deal(world, seat);
    let mut choices = Vec::new();
    while choices.len() < CHOICES && !could.is_empty() {
        let total: u32 = could.iter().map(|(_, weight)| *weight).sum();
        let mut roll = world.rng.index(total as usize) as u32;
        let mut at = 0;
        while roll >= could[at].1 {
            roll -= could[at].1;
            at += 1;
        }
        choices.push(could.remove(at).0);
    }
    Card { choices }
}

/// In a breather, every seat in play that owes a pick and has no card is
/// dealt one, in the order of the seats. A seat that owes but could be dealt
/// nothing has the pick made for it, empty.
pub fn deal(world: &mut World) {
    if world.waves.phase != Phase::Breather {
        return;
    }
    for seat in 0..SEATS {
        let slot = &world.seats[seat];
        if !slot.in_play() || slot.card.is_some() {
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

/// Every seat whose card is up takes the panel it clicks: a press of the left
/// button this step that was not held the last, over a panel. The buttons
/// held as it takes it are not read until they are let go, so the press that
/// took a card casts nothing.
pub fn take(world: &mut World, held: &[Input; SEATS], events: &mut Vec<Event>) {
    for (seat, input) in held.iter().enumerate() {
        if !card_up(world, seat) {
            continue;
        }
        let pressed = input.mouse_left && !world.prev[seat].mouse_left;
        let Some(card) = &world.seats[seat].card else {
            continue;
        };
        let Some(index) = panel_at(input.pointer, card.choices.len()).filter(|_| pressed) else {
            continue;
        };
        let choice = card.choices[index];
        apply(world, seat, choice);
        let slot = &mut world.seats[seat];
        slot.card = None;
        slot.picked += 1;
        slot.latched = std::array::from_fn(|button| holds(button, input));
        events.push(Event::Picked {
            by: seat as u32,
            choice,
        });
    }
}

/// What a choice does to the seat that takes it.
fn apply(world: &mut World, seat: usize, choice: Choice) {
    match choice {
        Choice::Upgrade { slot, upgrade } => {
            let most = world.tuning.upgrades.of(upgrade).most;
            let rank = &mut world.seats[seat].slots[slot as usize % SLOTS].ranks[upgrade.index()];
            *rank = (*rank + 1).min(most);
        }
    }
}

/// A run that starts over takes every seat's picks: its spells as a run
/// starts them, no ranks, no picks made and no card.
pub fn forget(world: &mut World) {
    for seat in &mut world.seats {
        seat.slots = Slot::START;
        seat.picked = 0;
        seat.card = None;
    }
}
