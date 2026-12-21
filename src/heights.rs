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
//! is a solid `EDGES` kind, a cliff or a parapet, so bodies walk up and down
//! only by the ramps; a spell cast from high ground passes over an edge, as
//! over a fence, and one cast from below bursts on it. A map with none of
//! these kinds is all ground, and plays as it did.
//!
//! Over an edge (2026-12-21, asked by the owner): a wizard's dash from high
//! ground carries on over a cliff or a parapet to the ground below, never
//! up, and blink lands no level up; the light dead drop down after a wizard
//! and stand a moment where they land; and a ghoul climbs an edge, till a
//! hit knocks it off. Each is a [`Hop`], kept on the body while it goes. On
//! a map with edges the dead find their ways by [`ways`], not the engine's
//! distance field: a step through water costs as it slows, and the edges
//! are ways for the kinds that take them.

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

/// The kinds of cell that stop no spell nor anything thrown, whatever level
/// it comes from, though they be solid: deep water, when the crossing's
/// river was a wall (it is waded from 2026-12-21, and stops nothing).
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

/// Deep water, waded at `[chapters] deep` of a walk: the crossing's river.
pub const DEEP: [&str; 1] = ["river"];

/// Whether the map has high ground with an edge. Only there do the dead find
/// their ways by [`ways`]; a map with none plays as it did.
pub fn has_edges(map: &Map) -> bool {
    map.kinds().iter().any(|kind| EDGES.contains(&kind.name.as_str()))
}

/// Going over an edge (2026-12-21): `[zombie.climb]`. A tuning from before
/// it has none: nothing drops and nothing climbs.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClimbTuning {
    /// Pixels a second the lighter dead come down over an edge (0: they go
    /// round by the ramps), and the steps they stand where they land.
    pub drop_speed: f32,
    pub land: u32,
    /// Steps a ghoul takes to climb each cell of an edge (0: it does not
    /// climb), and the steps it is stunned when a hit knocks it off.
    pub steps: u32,
    pub fall_stun: u32,
}

/// How high a drop arcs at its middle, for show.
pub const HOP_ARC: f32 = 5.0;

/// A body going over an edge: a wizard's dash down, one of the dead dropping
/// after them, or a ghoul climbing. It goes straight from where it left to
/// where it lands, through the edge, and nothing moves it on the way.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hop {
    /// The body's top-left corner as it left, and as it lands.
    pub from: Vec2,
    pub to: Vec2,
    pub age: u32,
    pub steps: u32,
    /// A climb up, not a drop.
    pub up: bool,
}

impl Hop {
    /// A hop of `body` to where its corner is `to`, at `speed` pixels a step.
    pub fn down(body: &Body, to: Vec2, speed: f32) -> Hop {
        let from = vec2(body.x as f32, body.y as f32);
        let steps = (from.distance(to) / speed.max(0.01)).ceil().max(1.0) as u32;
        Hop { from, to, age: 0, steps, up: false }
    }

    /// How far along it is, 0 to 1.
    pub fn t(&self) -> f32 {
        (self.age as f32 / self.steps.max(1) as f32).min(1.0)
    }

    /// A step of it: the body is put where it has come to. Whether it has
    /// landed.
    pub fn advance(&mut self, body: &mut Body) -> bool {
        self.age += 1;
        let at = self.from + (self.to - self.from) * self.t();
        body.x = at.x.round() as i32;
        body.y = at.y.round() as i32;
        body.rem = Vec2::ZERO;
        self.age >= self.steps
    }

    /// Puts the body back where it left: a climber knocked off.
    pub fn back(&self, body: &mut Body) {
        body.x = self.from.x.round() as i32;
        body.y = self.from.y.round() as i32;
        body.rem = Vec2::ZERO;
    }

    /// How far over the ground it is drawn: a drop arcs, a climb does not.
    pub fn lift(&self) -> f32 {
        if self.up {
            return 0.0;
        }
        let t = self.t();
        4.0 * HOP_ARC * t * (1.0 - t)
    }
}

/// The feet of a body: the pixel under the middle of its last row.
pub fn feet_of(body: &Body) -> Vec2 {
    vec2((body.x + body.w / 2) as f32, (body.y + body.h) as f32)
}

/// Where a body on high ground that dashes `way` into an edge comes down:
/// the corner of the first place along its way, within `reach` pixels, where
/// it stands clear on the ground below, with nothing between but the edge.
/// None from the ground, with a wall or anything else in the way, or with no
/// ground in reach.
pub fn drop_from(map: &Map, body: &Body, way: Vec2, reach: f32, bounds: Rect) -> Option<Vec2> {
    if way == Vec2::ZERO || under(map, feet_of(body)).high == 0 {
        return None;
    }
    let start = vec2(body.x as f32, body.y as f32);
    let (w, h) = (body.w as f32, body.h as f32);
    let mut over = false;
    for far in 1..=reach.floor() as i32 {
        let at = start + way * far as f32;
        let corner = vec2(at.x.round(), at.y.round());
        let rect = Rect::new(corner.x, corner.y, w, h);
        if !bounds.contains(corner) || !bounds.contains(vec2(rect.right() - 0.5, rect.bottom() - 0.5)) {
            return None;
        }
        let mut solid = false;
        for (cell, kind) in map.cells_in(rect) {
            if map.is_solid(cell) {
                if !EDGES.contains(&kind) {
                    return None;
                }
                solid = true;
            }
        }
        if solid {
            over = true;
            continue;
        }
        if !over {
            return None;
        }
        let feet = vec2(corner.x + (body.w / 2) as f32, corner.y + h);
        return (under(map, feet).high == 0).then_some(corner);
    }
    None
}

/// The most cells of edge between high ground and the ground below that a
/// body goes over: the hill's cliff is two thick on two of its sides.
pub const SPAN: u32 = 2;

/// A way over an edge: from the high cell `top` over `span` cells of edge
/// to the ground cell `foot`, in a straight line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub top: Cell,
    pub foot: Cell,
    pub span: u32,
}

/// Every way over an edge on the map, in the order of their tops.
pub fn links(map: &Map) -> Vec<Link> {
    let mut links = Vec::new();
    let (width, height) = (i64::from(map.width()), i64::from(map.height()));
    let cell_at = |col: i64, row: i64| {
        ((0..width).contains(&col) && (0..height).contains(&row))
            .then(|| Cell::new(col as u32, row as u32))
    };
    for row in 0..height {
        for col in 0..width {
            let top = Cell::new(col as u32, row as u32);
            if map.is_solid(top) || of_kind(map.kind(top)).high == 0 {
                continue;
            }
            for (dc, dr) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                let mut span = 0;
                loop {
                    let far = i64::from(span) + 1;
                    let Some(next) = cell_at(col + dc * far, row + dr * far) else {
                        break;
                    };
                    let kind = map.kind(next);
                    if map.is_solid(next) && kind.is_some_and(|kind| EDGES.contains(&kind)) {
                        span += 1;
                        if span > SPAN {
                            break;
                        }
                        continue;
                    }
                    if span > 0 && !map.is_solid(next) && of_kind(kind).high == 0 {
                        links.push(Link { top, foot: next, span });
                    }
                    break;
                }
            }
        }
    }
    links
}

/// How one of the dead takes an edge of high ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goes {
    /// Round by the ramps, as the heavy dead do.
    Round,
    /// Down over it after a wizard, and up by the ramps.
    Down,
    /// Down over it and up it: a ghoul.
    Up,
}

/// What a step to a cell beside costs, and to one at a corner: a walk over
/// dry ground. Water costs as much more as it slows.
const STEP: f32 = 2.0;
const CORNER: f32 = 3.0;
/// What a drop costs over the cells it crosses, for the stand after it, and
/// what a climb does, for the time it takes.
const DROP: u32 = 3;
const CLIMB: u32 = 8;

const NONE: u32 = u32::MAX;

/// How far each cell of a map with edges is from the nearest goal, and the
/// next cell on the way: [`ways`]. As the engine's `DistanceField`, but a
/// step through water costs more, and the edges are ways too for the dead
/// that take them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ways {
    width: u32,
    height: u32,
    far: Vec<u32>,
    next: Vec<u32>,
}

impl Ways {
    fn index(&self, cell: Cell) -> Option<usize> {
        (cell.col < self.width && cell.row < self.height)
            .then(|| (cell.row * self.width + cell.col) as usize)
    }

    /// What the way from `cell` to the nearest goal costs: 0 on a goal, None
    /// where none is reached.
    pub fn distance(&self, cell: Cell) -> Option<u32> {
        let far = self.far[self.index(cell)?];
        (far != NONE).then_some(far)
    }

    /// The next cell on the way from `cell`: the cell beside it, or over an
    /// edge, the cell the hop lands in. None on a goal and where none is
    /// reached.
    pub fn step_from(&self, cell: Cell) -> Option<Cell> {
        let next = self.next[self.index(cell)?];
        (next != NONE).then(|| Cell::new(next % self.width, next / self.width))
    }
}

/// The ways of the dead that take edges as `goes` to the nearest of `goals`
/// (2026-12-21): the cheapest, where a step costs as the ground under it
/// slows, a drop a little more than the cells it crosses and a climb more.
/// A goal is at 0 whatever its kind. Ties go to the lower cost first, then
/// the lower cell, so every run finds the same ways.
pub fn ways(
    map: &Map,
    goals: &[Cell],
    goes: Goes,
    links: &[Link],
    chapters: &crate::ChaptersTuning,
) -> Ways {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;

    let (width, height) = (map.width(), map.height());
    let count = (width * height) as usize;
    let index = |cell: Cell| (cell.row * width + cell.col) as usize;
    // What it costs to step out of each cell, beside and at a corner: 0 a
    // solid one.
    let mut costs = vec![(0u32, 0u32); count];
    for row in 0..height {
        for col in 0..width {
            let cell = Cell::new(col, row);
            if map.is_solid(cell) {
                continue;
            }
            let share = match map.kind(cell) {
                Some(kind) if DEEP.contains(&kind) => chapters.deep,
                Some("water" | "shallows") => chapters.water,
                _ => 1.0,
            }
            .clamp(0.1, 1.0);
            costs[index(cell)] = ((STEP / share).round() as u32, (CORNER / share).round() as u32);
        }
    }
    // The hops that land in each cell: (where from, what it costs).
    let mut into: Vec<Vec<(u32, u32)>> = vec![Vec::new(); count];
    for link in links {
        let over = (link.span + 1) * STEP as u32;
        if goes != Goes::Round {
            into[index(link.foot)].push((index(link.top) as u32, over + DROP));
        }
        if goes == Goes::Up {
            into[index(link.top)].push((index(link.foot) as u32, over + CLIMB * link.span));
        }
    }

    let mut ways = Ways { width, height, far: vec![NONE; count], next: vec![NONE; count] };
    let mut heap = BinaryHeap::new();
    for goal in goals {
        if let Some(at) = ways.index(*goal)
            && ways.far[at] != 0
        {
            ways.far[at] = 0;
            heap.push(Reverse((0u32, at as u32)));
        }
    }
    let open = |col: i64, row: i64| {
        (0..i64::from(width)).contains(&col)
            && (0..i64::from(height)).contains(&row)
            && costs[(row * i64::from(width) + col) as usize].0 > 0
    };
    while let Some(Reverse((far, at))) = heap.pop() {
        if far > ways.far[at as usize] {
            continue;
        }
        let (col, row) = (i64::from(at % width), i64::from(at / width));
        for (dc, dr) in [(0, -1), (-1, 0), (1, 0), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
            let (from_col, from_row) = (col + dc, row + dr);
            if !open(from_col, from_row) {
                continue;
            }
            let corner = dc != 0 && dr != 0;
            // No step cuts the corner of what is solid.
            if corner && !(open(col + dc, row) && open(col, row + dr)) {
                continue;
            }
            let from = (from_row * i64::from(width) + from_col) as usize;
            let cost = if corner { costs[from].1 } else { costs[from].0 };
            if far + cost < ways.far[from] {
                ways.far[from] = far + cost;
                ways.next[from] = at;
                heap.push(Reverse((far + cost, from as u32)));
            }
        }
        for &(from, cost) in &into[at as usize] {
            if far + cost < ways.far[from as usize] {
                ways.far[from as usize] = far + cost;
                ways.next[from as usize] = at;
                heap.push(Reverse((far + cost, from)));
            }
        }
    }
    ways
}

/// The hop of one of the dead standing in `top` or `foot` to the other, over
/// the edge between: a drop from `from` down to `to`, or a ghoul's climb up.
/// It lands in the middle of the cell along the way it goes, and as far to
/// the side as it stood, kept inside the cell.
pub fn hop_between(map: &Map, body: &Body, from: Cell, to: Cell, climb: &ClimbTuning) -> Option<Hop> {
    let up = of_kind(map.kind(to)).high > of_kind(map.kind(from)).high;
    let span = (from.col.abs_diff(to.col) + from.row.abs_diff(to.row)).saturating_sub(1);
    let land = map.cell_rect(to);
    let (w, h) = (body.w as f32, body.h as f32);
    let start = vec2(body.x as f32, body.y as f32);
    let mut corner = vec2(land.center().x - w / 2.0, land.center().y - h / 2.0);
    if from.col == to.col {
        corner.x = start.x.clamp(land.x, (land.right() - w).max(land.x));
    } else {
        corner.y = start.y.clamp(land.y, (land.bottom() - h).max(land.y));
    }
    let corner = vec2(corner.x.round(), corner.y.round());
    if up {
        (climb.steps > 0).then(|| Hop {
            from: start,
            to: corner,
            age: 0,
            steps: climb.steps * span.max(1),
            up: true,
        })
    } else {
        (climb.drop_speed > 0.0).then(|| Hop::down(body, corner, climb.drop_speed * DT))
    }
}
