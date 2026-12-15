//! The undead: they come in at the gates, walk the map's distance field to the
//! nearest wizard who is up, push apart as a crowd, and bite.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, World};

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

/// A zombie.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Zombie {
    pub id: u32,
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
    /// Steps left of the flash of a hit.
    pub flash: u32,
    /// The seat that last hurt it.
    pub last_by: u32,
    pub walk: u32,
    pub facing_left: bool,
}

impl Zombie {
    /// A zombie with its feet in the middle of `cell`'s bottom half.
    pub fn at(map: &Map, cell: Cell, id: u32, health: u32, nudge: i32) -> Zombie {
        let square = map.cell_rect(cell);
        let x = square.center().x as i32 - ZOMBIE_W / 2 + nudge;
        let y = square.center().y as i32 - ZOMBIE_H / 2;
        Zombie {
            id,
            body: Body::new(x, y, ZOMBIE_W, ZOMBIE_H),
            vel: Vec2::ZERO,
            knock: Vec2::ZERO,
            health,
            bite: 0,
            slow: 0,
            slow_share: 1.0,
            burn: 0,
            burn_by: 0,
            flash: 0,
            last_by: 0,
            walk: 0,
            facing_left: false,
        }
    }

    pub fn feet(&self) -> Vec2 {
        vec2(
            (self.body.x + self.body.w / 2) as f32,
            (self.body.y + self.body.h) as f32,
        )
    }
}

/// Seat `by` hurts zombie `index` by `damage`. A zombie with no health left
/// goes at the start of the zombies' step.
pub fn hurt(world: &mut World, index: usize, damage: u32, by: u32) {
    let zombie = &mut world.zombies[index];
    if zombie.health == 0 {
        return;
    }
    zombie.health = zombie.health.saturating_sub(damage);
    zombie.flash = FLASH;
    zombie.last_by = by;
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
        let (by, id, feet) = (zombie.last_by, zombie.id, zombie.feet());
        world.bursts.push(Burst::new(DUST, feet, tick, id));
        world.waves.downed += 1;
        events.push(Event::ZombieDown { by, zombie: id });
        world.zombies.remove(index);
    }

    for zombie in &mut world.zombies {
        zombie.bite = zombie.bite.saturating_sub(1);
        zombie.slow = zombie.slow.saturating_sub(1);
        zombie.flash = zombie.flash.saturating_sub(1);
    }

    // Burns hurt every so many steps while they last.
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
        if zombie.burn.is_multiple_of(every) {
            let by = zombie.burn_by;
            hurt(world, index, damage, by);
        }
    }

    walk(world);
    bite(world, events);
}

/// Each zombie turns a part of the way toward the next cell of the field, held
/// apart from the crowd, and moves; every want is worked out from where the
/// crowd stood before any of it moved, so the order of the list decides
/// nothing.
fn walk(world: &mut World) {
    let goals: Vec<(Cell, Vec2)> = world
        .up()
        .filter_map(|(_, wizard)| {
            let center = wizard.center();
            world.map.cell_at(center).map(|cell| (cell, center))
        })
        .collect();
    let tuning = world.tuning.zombie.clone();
    let centers: Vec<Vec2> = world.zombies.iter().map(|z| z.body.center()).collect();
    let field = if goals.is_empty() {
        None
    } else {
        let cells: Vec<Cell> = goals.iter().map(|(cell, _)| *cell).collect();
        let open = world.map.open_kinds();
        Some(world.map.distance_field(&cells, &open, Neighbors::Eight))
    };
    let grid = Grid::new(world.bounds(), &centers);

    let mut wants = Vec::with_capacity(centers.len());
    for (index, center) in centers.iter().enumerate() {
        let zombie = &world.zombies[index];
        let speed = if zombie.slow > 0 {
            tuning.speed * zombie.slow_share
        } else {
            tuning.speed
        };
        let chase = match (&field, world.map.cell_at(*center)) {
            (Some(field), Some(cell)) => match field.step_from(cell) {
                Some(next) => (world.map.cell_rect(next).center() - *center).normalized(),
                // On a wizard's own cell: straight at the nearest there.
                None if field.distance(cell) == Some(0) => {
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
                None => Vec2::ZERO,
            },
            _ => Vec2::ZERO,
        };
        let mut push = Vec2::ZERO;
        grid.near(*center, |other| {
            if other == index {
                return;
            }
            let from = *center - centers[other];
            let gap = from.length();
            if gap >= APART {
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
            push += way * ((APART - gap) / APART);
        });
        let mut want = chase * speed + push * (tuning.push * speed);
        let length = want.length();
        if length > speed {
            want *= speed / length;
        }
        wants.push(want);
    }

    let map = &world.map;
    for (zombie, want) in world.zombies.iter_mut().zip(wants) {
        zombie.vel += (want - zombie.vel) * TURN;
        let moved = zombie.vel + zombie.knock;
        zombie.knock *= KNOCK_KEEP;
        if zombie.knock.length() < 1.0 {
            zombie.knock = Vec2::ZERO;
        }
        map.move_body(&mut zombie.body, moved * DT);
        if zombie.vel.x.abs() > tuning.speed / 4.0 {
            zombie.facing_left = zombie.vel.x < 0.0;
        }
        zombie.walk = if zombie.vel.length() < 2.0 {
            0
        } else {
            zombie.walk.saturating_add(1)
        };
    }
}

/// A zombie next to a wizard who is up bites it, when it may bite and the
/// wizard is not guarded. Each bitten wizard is bitten once a step, by the
/// first zombie in the list that reaches it.
fn bite(world: &mut World, events: &mut Vec<Event>) {
    let wait = world.tuning.zombie.bite_wait;
    let guard = world.tuning.wizard.guard;
    for index in 0..world.zombies.len() {
        if world.zombies[index].bite > 0 {
            continue;
        }
        let center = world.zombies[index].body.center();
        let target = world
            .up()
            .filter(|(_, wizard)| wizard.guard == 0)
            .find(|(_, wizard)| wizard.center().distance(center) < BITE_REACH)
            .map(|(seat, _)| seat);
        let Some(seat) = target else {
            continue;
        };
        world.zombies[index].bite = wait;
        let wizard = &mut world.seats[seat].wizard;
        wizard.hearts = wizard.hearts.saturating_sub(1);
        wizard.guard = guard;
        events.push(Event::Hurt {
            on: seat as u32,
            hearts: wizard.hearts,
        });
        if wizard.hearts == 0 {
            wizard.down = true;
            wizard.revive = 0;
            world.waves.wizards_downed += 1;
            events.push(Event::Downed { on: seat as u32 });
        }
    }
}
