//! The farm's fields burn (playtest, 2026-12-16): fire that lands on a cell
//! of wheat, a firebolt's end, a fire pot's or a meteor's burning ground or
//! the breath's cone, sets it alight. A burning cell sets the undead that
//! stand in it burning, catches its neighbours of wheat now and then, and
//! burns out to stubble, which no fire lights again. The wizards walk
//! through it unhurt: it is their fire.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{World, zombies};

/// The kind of map cell that burns, and what it burns out to.
pub const FIELD: &str = "field";
pub const STUBBLE: &str = "stubble";

/// Its numbers: `[fields]`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldsTuning {
    /// Steps a cell burns before it is stubble (0: fields never burn).
    pub life: u32,
    /// Steps between two tries to catch each neighbour of wheat, and the
    /// share of tries that catch.
    pub spread_every: u32,
    pub spread: f32,
    /// Steps a zombie in a burning cell burns, renewed while it stands there.
    pub burn: u32,
    /// The most cells burning at once.
    pub most: u32,
}

/// A cell of wheat on fire.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fire {
    pub col: u32,
    pub row: u32,
    /// Steps it has burned.
    pub age: u32,
    /// The seat whose fire it is, for a burn it gives.
    pub by: u32,
}

impl Fire {
    pub fn cell(&self) -> Cell {
        Cell {
            col: self.col,
            row: self.row,
        }
    }

    /// What is left of its burning, 1 to 0.
    pub fn left(&self, tuning: &FieldsTuning) -> f32 {
        1.0 - self.age as f32 / tuning.life.max(1) as f32
    }
}

/// Fire lands at `at` and reaches `reach` round it: each cell of wheat whose
/// middle is in reach, or that `at` is in, catches.
pub fn ignite(world: &mut World, at: Vec2, reach: f32, by: u32) {
    if world.tuning.fields.life == 0 {
        return;
    }
    let (w, h) = world.map.cell_size();
    let span = Rect::new(at.x - reach, at.y - reach, reach * 2.0, reach * 2.0);
    let under = world.map.cell_at(at);
    let cells: Vec<Cell> = world
        .map
        .cells_in(span)
        .into_iter()
        .filter(|(_, kind)| *kind == FIELD)
        .map(|(cell, _)| cell)
        .filter(|cell| {
            let middle = vec2((cell.col * w) as f32 + w as f32 / 2.0, (cell.row * h) as f32 + h as f32 / 2.0);
            Some(*cell) == under || middle.distance(at) <= reach
        })
        .collect();
    for cell in cells {
        catch(world, cell, by);
    }
}

/// Cell `cell` of wheat catches, unless it burns already or the most burn.
fn catch(world: &mut World, cell: Cell, by: u32) {
    if world.fires.len() >= world.tuning.fields.most as usize
        || world.map.kind(cell) != Some(FIELD)
        || world.fires.iter().any(|fire| fire.cell() == cell)
    {
        return;
    }
    world.fires.push(Fire {
        col: cell.col,
        row: cell.row,
        age: 0,
        by,
    });
}

/// A roll of 0 to 1 from a cell and a step, the same on every machine and
/// apart from the world's rng, so a field on fire leaves the waves' rolls as
/// they were.
fn roll(cell: Cell, tick: u32, side: u32) -> f32 {
    let mut x = cell.col.wrapping_mul(0x9e37_79b9)
        ^ cell.row.wrapping_mul(0x85eb_ca6b)
        ^ tick.wrapping_mul(0xc2b2_ae35)
        ^ side.wrapping_mul(0x27d4_eb2f);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297a_2d39);
    x ^= x >> 15;
    (x % 10_000) as f32 / 10_000.0
}

/// A step of the fields: each fire burns on, now and then catches its
/// neighbours, sets the undead in it burning, and burns out to stubble.
pub fn step(world: &mut World) {
    if world.fires.is_empty() {
        return;
    }
    let tuning = world.tuning.fields.clone();
    let tick = world.tick;
    let (w, h) = world.map.cell_size();
    let mut caught = Vec::new();
    for fire in &mut world.fires {
        fire.age += 1;
        if tuning.spread_every > 0 && fire.age % tuning.spread_every == 0 {
            let cell = fire.cell();
            let around = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            for (side, (dx, dy)) in around.into_iter().enumerate() {
                let (Some(col), Some(row)) = (
                    cell.col.checked_add_signed(dx),
                    cell.row.checked_add_signed(dy),
                ) else {
                    continue;
                };
                if roll(cell, tick, side as u32) < tuning.spread {
                    caught.push((Cell { col, row }, fire.by));
                }
            }
        }
    }
    for (cell, by) in caught {
        catch(world, cell, by);
    }
    for index in 0..world.zombies.len() {
        let feet = world.zombies[index].feet();
        let (col, row) = ((feet.x / w as f32) as u32, ((feet.y - 1.0) / h as f32) as u32);
        if feet.x < 0.0 || feet.y < 1.0 || world.zombies[index].health == 0 {
            continue;
        }
        if let Some(fire) = world.fires.iter().find(|fire| fire.col == col && fire.row == row) {
            let by = fire.by;
            zombies::burn(world, index, tuning.burn, by);
        }
    }
    let mut out = Vec::new();
    world.fires.retain(|fire| {
        let burning = fire.age < tuning.life;
        if !burning {
            out.push(fire.cell());
        }
        burning
    });
    for cell in out {
        world.map.set(cell, STUBBLE);
    }
}
