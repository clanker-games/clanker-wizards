//! The run kept at its middle (2026-12-16, asked by the owner): when the
//! team climbs out of the crypt into the fen, what each seat holds is kept,
//! and a game loaded from it starts in the fen with it, to play the second
//! act another night. What is kept is the game's own and small, never the
//! `World`: each seat's spells and ranks, boons, ultimate and its mastery,
//! and the team's level and waves.

use serde::{Deserialize, Serialize};

use crate::picks::{BOONS, Mastery};
use crate::spells::{SLOTS, Slot, Spell};
use crate::{Phase, SEATS, World, chapters, wizards};

/// What a save holds: nothing kept, a new run; or the run at the fen.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    /// The chapter the run is kept at: 0, a new run, or the fen's.
    #[serde(default)]
    pub chapter: u32,
    #[serde(default)]
    pub wave: u32,
    #[serde(default)]
    pub level: u32,
    #[serde(default)]
    pub held: u32,
    #[serde(default)]
    pub butcher_down: bool,
    #[serde(default)]
    pub seats: Vec<KeptSeat>,
}

/// One seat's kit, kept.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeptSeat {
    pub slots: [Slot; SLOTS],
    #[serde(default)]
    pub fourth: bool,
    pub boons: [u8; BOONS],
    pub picked: u32,
    #[serde(default)]
    pub ultimate: Option<Spell>,
    #[serde(default)]
    pub mastery: Option<Mastery>,
    #[serde(default)]
    pub given_up: Vec<Spell>,
    /// Someone had played it: its kit is theirs, not a new seat's.
    #[serde(default)]
    pub played: bool,
}

impl Kept {
    /// The run as it is now.
    pub fn of(world: &World) -> Kept {
        Kept {
            chapter: world.chapter,
            wave: world.waves.wave,
            level: world.waves.level,
            held: world.waves.held,
            butcher_down: world.waves.butcher_down,
            seats: world
                .seats
                .iter()
                .map(|seat| KeptSeat {
                    slots: seat.slots,
                    fourth: seat.fourth,
                    boons: seat.boons,
                    picked: seat.picked,
                    ultimate: seat.ultimate,
                    mastery: seat.mastery,
                    given_up: seat.given_up.clone(),
                    played: seat.played || seat.here,
                })
                .collect(),
        }
    }

    /// A line for the slot on the title screen.
    pub fn summary(&self) -> String {
        if self.chapter == 0 {
            "A new run".to_string()
        } else {
            format!("The fen, wave {}", self.wave + 1)
        }
    }
}

/// The run is kept as it is: a save is written after this step.
pub fn keep(world: &mut World) {
    world.kept = Some(Kept::of(world));
}

/// A world of `seed` and `tuning` with `kept` put back: at the fen's lead-in
/// with each seat's kit, or a new run.
pub fn load(mut world: World, kept: &Kept) -> World {
    if kept.chapter == 0 {
        return world;
    }
    world.chapter = kept.chapter.min(chapters::CHAPTERS.len() as u32 - 1);
    chapters::load(&mut world);
    world.waves.wave = kept.wave;
    world.waves.chapter_from = kept.wave;
    world.waves.level = kept.level;
    world.waves.held = kept.held;
    world.waves.butcher_down = kept.butcher_down;
    for (seat, own) in kept.seats.iter().take(SEATS).enumerate() {
        let to = &mut world.seats[seat];
        to.slots = own.slots;
        to.fourth = own.fourth;
        to.boons = own.boons;
        to.picked = own.picked;
        to.ultimate = own.ultimate;
        to.mastery = own.mastery;
        to.given_up = own.given_up.clone();
        // A seat with a kit plays at once, as one played before does.
        to.played = own.played;
    }
    for seat in 0..SEATS {
        if world.seats[seat].here {
            wizards::bring_in(&mut world, seat);
        }
    }
    let lead = world.tuning.chapters.lead;
    world.waves.enter(Phase::Lead, lead);
    world.kept = Some(kept.clone());
    world
}
