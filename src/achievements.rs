//! The achievements (2026-12-25), the engine's (its A206): what a player may
//! earn, once and for good. The engine says each over the picture as it is
//! earned and keeps it beside the saves, and the launcher shows it to the
//! player and their friends. Nothing in the game comes of one.
//!
//! Each is said from the world alone, for the seat asked about. In a match a
//! player earns only what turns true while they are in it, so each is said of
//! a seat its player left as it would be of one played: nothing here turns
//! true because someone came in. A name is for good, since players have it
//! under it; the words may change, and then `cargo ship achievements` writes
//! them to `achievements.json`.

use engine::prelude::*;

use crate::spells::Glow;
use crate::{Kind, Phase, Seat, Spell, World, chapters, heights};

/// Every one, in the order the launcher lists them: roughly as a run reaches
/// them, then those that take a friend, then the hard ones, the hidden last.
pub const ACHIEVEMENTS: &[Achievement] = &[
    Achievement::of("first_wave", "Still Standing", "Hold a wave"),
    Achievement::of("burnt_harvest", "Harvest Fire", "Set the farm's wheat on fire"),
    Achievement::of("first_ultimate", "The Big One", "Cast your ultimate"),
    Achievement::of("butcher_down", "Shop's Closed", "Bring down the butcher"),
    Achievement::of("butcher_wall", "Mind the Wall", "Lead the butcher's charge into a wall"),
    Achievement::of("regent_down", "Abdication", "Bring down the Mad Regent"),
    Achievement::of("cart_home", "Special Delivery", "See the cart over the river"),
    Achievement::of("three_of_a_kind", "Three of a Kind", "Hold three spells of one kind of magic"),
    Achievement::of("chained_fire", "Chain Fire", "Have 5 zombies burning in chains"),
    Achievement::of("helping_hand", "Helping Hand", "Stand a friend up"),
    Achievement::of("last_heart", "Last Heart", "On your last heart, stand a friend up"),
    Achievement::of("fire_and_ice", "Fire and Ice", "With a friend, burn and freeze a zombie"),
    Achievement::of("six_kinds", "All Six", "Hold all six kinds of magic as a team"),
    Achievement::of("lich_down", "Out of the Crypt", "Bring down the lich and see the dawn"),
    Achievement::of("jailer_down", "Jailbreak", "Bring down the Jailer in the dungeon"),
    Achievement::of("witch_down", "The Drums Stop", "Bring down the witch doctor in the fen"),
    Achievement::of("never_down", "Never Down", "Win a run without once going down"),
    Achievement::of("true_dawn", "The True Dawn", "Bring down the barrow king").hidden(),
];

/// The zombies `chained_fire` asks for, as its sentence says.
pub const CHAINED: usize = 5;

/// Says which hold for seat `seat`, every one on every call. It runs on every
/// step played, so nothing here goes through the map.
pub fn say(world: &World, seat: usize, earned: &mut Earned) {
    let own = &world.seats[seat];
    let waves = &world.waves;
    let dawn_in = |chapter| world.chapter == chapter && waves.phase == Phase::Dawn;
    // The Mad Regent's fall sets the butcher's flag too, for the masteries.
    let boss_down_in = |campaign| waves.butcher_down && chapters::campaign_of(world.chapter) == campaign;

    // The team's, whoever is asked about.
    earned.when("first_wave", waves.phase == Phase::Breather);
    earned.when("butcher_down", boss_down_in(0));
    earned.when("regent_down", boss_down_in(1));
    earned.when("cart_home", dawn_in(chapters::CROSSING));
    earned.when("six_kinds", all_six(world));
    // A run kept at the fen has the lich behind it.
    earned.when("lich_down", dawn_in(chapters::CRYPT) || chapters::in_act_two(world));
    earned.when("jailer_down", dawn_in(chapters::DUNGEON));
    earned.when("witch_down", waves.witch_down);
    earned.when("true_dawn", dawn_in(chapters::BARROW));

    // The seat's own.
    earned.when("burnt_harvest", world.fires.iter().any(|fire| fire.by == seat as u32));
    earned.when("first_ultimate", own.wizard.ultimate_wait > 0);
    earned.when("butcher_wall", led_into_a_wall(world, seat));
    earned.when("three_of_a_kind", three_of_a_kind(own));
    earned.when("chained_fire", burning_in_chains(world, seat) >= CHAINED);
    earned.when("helping_hand", own.helped);
    earned.when("last_heart", own.helped_on_last_heart);
    earned.when("fire_and_ice", fire_and_ice(world, seat));
    earned.when("never_down", waves.phase == Phase::Dawn && own.never_down);
}

/// Whether the butcher stands dazed at a wall it ran into after this seat,
/// which it did not hit on the way.
fn led_into_a_wall(world: &World, seat: usize) -> bool {
    world.zombies.iter().any(|zombie| {
        // The Hollow Rider's gallop is kept in the same fields.
        zombie.kind == Kind::Butcher
            && zombie.health > 0
            && zombie.charge_done
            && zombie.charge_on == seat as u32
            && zombie.charge_struck & (1 << seat) == 0
    })
}

fn three_of_a_kind(own: &Seat) -> bool {
    let held = own.held();
    Glow::ALL.into_iter().any(|glow| held.iter().filter(|spell| spell.glow() == glow).count() >= 3)
}

/// Whether the spells and ultimates of the team are of all six kinds: of the
/// wizards in play, and of those who left after a pick this run. A seat whose
/// player left in an earlier run was dealt a kit nobody holds. No wizard alone
/// can hold more than five kinds: four slots and an ultimate.
fn all_six(world: &World) -> bool {
    let has = |glow| {
        (world.seats.iter().filter(|seat| seat.in_play() || seat.picked > 0))
            .any(|seat| seat.held().into_iter().chain(seat.ultimate).any(|spell| spell.glow() == glow))
    };
    Glow::ALL.into_iter().all(has)
}

/// The zombies held in chains, anyone's, that burn by this seat's fire.
pub fn burning_in_chains(world: &World, seat: usize) -> usize {
    (world.zombies.iter())
        .filter(|zombie| zombie.health > 0 && zombie.held > 0 && zombie.burn > 0 && zombie.burn_by == seat as u32)
        .count()
}

/// Whether a zombie frozen in one wizard's blizzard burns by another's fire,
/// one of the two this seat's. Only a blizzard freezes, and its snow lies
/// longer than the ice holds.
fn fire_and_ice(world: &World, seat: usize) -> bool {
    let seat = seat as u32;
    let snows = || world.patches.iter().filter(|patch| patch.spell == Spell::Blizzard);
    if snows().next().is_none() {
        return false;
    }
    (world.zombies.iter().enumerate()).any(|(index, zombie)| {
        zombie.health > 0
            && zombie.frozen > 0
            && zombie.burn > 0
            && snows().any(|snow| {
                snow.by != zombie.burn_by
                    && (snow.by == seat || zombie.burn_by == seat)
                    && zombie.body.center().distance(snow.pos) <= snow.reach
                    && heights::reaches_zombie(world, snow.up, index)
            })
    })
}
