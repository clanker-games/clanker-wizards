//! Starts other than the farm's own, for tests, screenshots and tuning:
//! `start = "crowd"` in the tuning, or `--set start=crowd` to `sim`.

use engine::prelude::*;

use crate::{Phase, World, Zombie, picks, waves, wizards};

/// Every start, the farm's own first.
pub const STARTS: &[&str] = &["farm", "wave", "crowd", "breather", "picks", "storm"];

/// Sets `world`, new at the farm, to the start `name`.
pub fn build(world: &mut World, name: &str) {
    match name {
        // Wave 1 comes in on the first step.
        "wave" => world.waves.timer = 1,
        // Wave 3 on the map: a crowd all round the wizard, more to come.
        "crowd" => crowd(world, 36, 10),
        // Wave 1 held, the breather begun.
        "breather" => {
            world.waves.wave = 1;
            world.waves.held = 1;
            world.waves.phase = Phase::Breather;
            world.waves.timer = world.tuning.waves.breather;
        }
        // Wave 2 held, every seat here dealt its card: the picks, for
        // screenshots. Seat 1 is one pick behind, as a seat that missed one.
        "picks" => {
            for seat in 1..crate::SEATS {
                wizards::bring_in(world, seat);
            }
            world.waves.wave = 2;
            world.waves.held = 2;
            world.waves.level = 2;
            world.seats[0].picked = 1;
            world.seats[2].picked = 1;
            world.seats[3].picked = 1;
            world.waves.phase = Phase::Breather;
            world.waves.timer = world.tuning.waves.breather;
            picks::deal(world);
        }
        // All four wizards in, wave 3 with a hundred zombies round them: the
        // stress test's start, with as many spells in the air as the rules let.
        "storm" => {
            for seat in 1..crate::SEATS {
                wizards::bring_in(world, seat);
            }
            crowd(world, 100, 40);
        }
        _ => panic!("no start {name:?}: the starts are {}", STARTS.join(", ")),
    }
}

/// Wave 3, with `here` zombies on open ground 40 to 110 pixels from seat 1's
/// wizard and `to_come` still at the gates.
fn crowd(world: &mut World, here: u32, to_come: u32) {
    world.waves.phase = Phase::Wave;
    world.waves.wave = 3;
    world.waves.held = 2;
    world.waves.in_phase = 200;
    world.waves.size = here + to_come;
    world.waves.to_come = to_come;
    world.waves.next_in = world.tuning.waves.every;
    let middle = world.seats[0].wizard.center();
    let open: Vec<Cell> = (0..world.map.height())
        .flat_map(|row| (0..world.map.width()).map(move |col| Cell::new(col, row)))
        .filter(|cell| !world.map.is_solid(*cell))
        .filter(|cell| {
            let distance = world.map.cell_rect(*cell).center().distance(middle);
            (40.0..110.0).contains(&distance)
        })
        .collect();
    for _ in 0..here {
        let cell = open[world.rng.index(open.len())];
        let nudge = world.rng.index(5) as i32 - 2;
        let id = world.ids.next_id();
        let zombie = Zombie::at(&world.map, cell, id, world.tuning.zombie.health, nudge);
        world.zombies.push(zombie);
    }
    let _ = waves::size_of;
}
