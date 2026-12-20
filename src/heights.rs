//! High ground (2026-12-20, asked by the owner): a second level over the
//! ground on some maps, such as Chapter III's hill and its bridge over the
//! river. A spell reaches what stands on its own level or below it, never
//! what stands a level up; a spitter's bile and an archer's arrow are held
//! to the same rule, and a bite reaches only what stands on its own level.
//!
//! A level is read from the kind of the cell under a body's feet, never kept
//! in the state: ground is level 0, a `HIGH` kind level 1, and a `RAMPS`
//! kind, the slope or the stair between them, both at once, so what stands
//! on a ramp reaches up and is reached from below. The edge of high ground
//! is a solid `EDGES` kind, a cliff or a parapet, so bodies come up and down
//! only by the ramps; a spell cast from high ground passes over an edge, as
//! over a fence, and one cast from below bursts on it. A map with none of
//! these kinds is all ground, and plays as it did.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::World;

/// The kinds of cell that are high ground: a level up.
pub const HIGH: [&str; 2] = ["hill", "deck"];

/// The kinds of cell between the ground and high ground: a ramp is both.
pub const RAMPS: [&str; 2] = ["slope", "ramp"];

/// The solid kinds at the edge of high ground: the cliff round the hill
/// and the parapet along the bridge. A spell from high ground goes over
/// them; one from below bursts on them.
pub const EDGES: [&str; 2] = ["cliff", "parapet"];

/// A level: the lowest and the highest a body there stands on. Ground is
/// `0..=0`, high ground `1..=1` and a ramp `0..=1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Level {
    pub low: u8,
    pub high: u8,
}

impl Level {
    pub const GROUND: Level = Level { low: 0, high: 0 };
    pub const UP: Level = Level { low: 1, high: 1 };
    pub const RAMP: Level = Level { low: 0, high: 1 };
}

/// The level of the kind `kind`.
pub fn of_kind(kind: Option<&str>) -> Level {
    match kind {
        Some(kind) if HIGH.contains(&kind) => Level::UP,
        Some(kind) if RAMPS.contains(&kind) => Level::RAMP,
        _ => Level::GROUND,
    }
}

/// The level of the ground at `at`: off the map, ground.
pub fn at(map: &Map, at: Vec2) -> Level {
    of_kind(map.cell_at(at).and_then(|cell| map.kind(cell)))
}

/// The level a body stands on, its `feet` the pixel under its last row as
/// `feet()` gives them: the cell of its last row, as water is read.
pub fn under(map: &Map, feet: Vec2) -> Level {
    at(map, feet - vec2(0.0, 1.0))
}

/// Whether what is cast from a level whose highest is `up` reaches
/// something standing on `target`: its level or below.
pub fn reaches(up: u8, target: Level) -> bool {
    target.low <= up
}

/// The highest level what is cast from `from` reaches: its own highest.
pub fn up_from(map: &Map, from: Vec2) -> u8 {
    at(map, from).high
}

/// The highest level what lies on the ground at `at`, cast from a level
/// whose highest is `up`, reaches: a patch on high ground cast from below
/// reaches nothing up there, and one cast down from high ground reaches
/// only the ground it lies on.
pub fn up_on(map: &Map, up: u8, at: Vec2) -> u8 {
    up.min(self::at(map, at).high)
}

/// The highest level seat `seat`'s wizard reaches from where it stands.
pub fn up_of(world: &World, seat: usize) -> u8 {
    under(&world.map, world.seats[seat].wizard.feet()).high
}

/// Whether what is cast reaching `up` reaches zombie `index`.
pub fn reaches_zombie(world: &World, up: u8, index: usize) -> bool {
    reaches(up, under(&world.map, world.zombies[index].feet()))
}

/// Whether what is thrown from `from` reaches seat `seat`'s wizard: bile,
/// an arrow or a hex.
pub fn reaches_wizard(world: &World, from: Vec2, seat: usize) -> bool {
    reaches(up_from(&world.map, from), under(&world.map, world.seats[seat].wizard.feet()))
}

/// Whether two bodies with their feet at `a` and `b` stand on one level, as
/// a bite needs: their levels meet.
pub fn level_with(map: &Map, a: Vec2, b: Vec2) -> bool {
    let (a, b) = (under(map, a), under(map, b));
    a.low <= b.high && b.low <= a.high
}

/// Whether a cell of kind `kind` stops a spell that reaches `up`: an edge
/// stops one from below, and high ground itself one from below that flies
/// up a ramp onto it.
pub fn stops_spell(kind: Option<&str>, solid: bool, up: u8) -> bool {
    if solid {
        return !(up >= 1 && kind.is_some_and(|kind| EDGES.contains(&kind)));
    }
    of_kind(kind).low > up
}

/// The kinds of cell that stop a body but no spell nor anything thrown,
/// whatever level it comes from: deep water.
pub const OPEN: [&str; 1] = ["river"];

/// Whether what an enemy throws, flying at `pos` from a level whose highest
/// is `up`, stops there: off the map, at a wall, at an edge of high ground
/// from below, or at high ground itself from below. Deep water stops none.
pub fn thrown_stops(map: &Map, pos: Vec2, up: u8) -> bool {
    map.cell_at(pos).is_none_or(|cell| {
        let kind = map.kind(cell);
        !kind.is_some_and(|kind| OPEN.contains(&kind)) && stops_spell(kind, map.is_solid(cell), up)
    })
}

/// Whether an enemy with its feet at `feet` may shoot from `from` at a
/// wizard at `to` with its feet at `target`: the wizard stands on its level
/// or below, and nothing stops a shot on the way.
pub fn shot_between(map: &Map, feet: Vec2, from: Vec2, to: Vec2, target: Vec2) -> bool {
    let up = under(map, feet).high;
    if !reaches(up, under(map, target)) {
        return false;
    }
    let way = to - from;
    let looks = (way.length() / 3.0).ceil().max(1.0) as u32;
    (1..looks).all(|look| !thrown_stops(map, from + way * (look as f32 / looks as f32), up))
}
