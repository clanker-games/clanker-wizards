//! The town's houses: each is a roof over a front, far slope, near slope,
//! then daub with a door that opens on a street, solid all through; the well
//! and the trough stand in the square; and a lit window shows its glass and
//! throws its light.

use engine::prelude::*;
use wizards::{Tuning, World, chapters};

const ROOFS: [(&str, &str); 3] = [
    ("tiles_far", "tiles_near"),
    ("thatch_far", "thatch_near"),
    ("slate_far", "slate_near"),
];
const FRONT: [&str; 3] = ["daub", "pane", "door"];

fn town() -> World {
    let mut world = World::new(1, Tuning::default().chapter_one());
    world.chapter = 1;
    chapters::load(&mut world);
    world
}

fn kind(world: &World, col: u32, row: u32) -> &str {
    world.map.kind(Cell { col, row }).unwrap_or("")
}

/// Every cell of the map with its kind.
fn cells(world: &World) -> Vec<(u32, u32, &str)> {
    let mut all = Vec::new();
    for row in 0..world.map.height() {
        for col in 0..world.map.width() {
            all.push((col, row, kind(world, col, row)));
        }
    }
    all
}

#[test]
fn a_house_is_a_far_slope_over_a_near_slope_over_a_front() {
    let world = town();
    let mut roofs = [0; 3];
    for (col, row, here) in cells(&world) {
        let above = kind(&world, col, row - u32::from(row > 0));
        let below = kind(&world, col, row + 1);
        for (index, (far, near)) in ROOFS.into_iter().enumerate() {
            if here == far {
                roofs[index] += 1;
                assert!(
                    above == far || !world.map.is_solid(Cell { col, row: row - 1 }),
                    "{col},{row}: a far slope is a roof's top, under {above}"
                );
                assert!(
                    below == far || below == near,
                    "{col},{row}: a far slope runs down to its ridge, not to {below}"
                );
            }
            if here == near {
                assert!(
                    above == far || above == near,
                    "{col},{row}: a near slope hangs from its ridge, not from {above}"
                );
                assert!(
                    below == near || FRONT.contains(&below),
                    "{col},{row}: a near slope ends over the front, not over {below}"
                );
            }
        }
        if FRONT.contains(&here) {
            assert!(
                world.map.is_solid(Cell { col, row }),
                "{col},{row}: a front is solid"
            );
            let roofed = ROOFS.iter().any(|(_, near)| above == *near);
            assert!(
                roofed || FRONT.contains(&above),
                "{col},{row}: a front stands under an eave or a floor above, not under {above}"
            );
        }
    }
    for ((far, _), count) in ROOFS.into_iter().zip(roofs) {
        assert!(count > 0, "the town has a roof of {far}");
    }
}

#[test]
fn every_house_has_a_door_on_a_street_and_ends_in_a_corner_post() {
    let world = town();
    let fronts: Vec<(u32, u32, &str)> = (cells(&world).into_iter())
        .filter(|(_, _, kind)| FRONT.contains(kind))
        .collect();
    // A front's rows, each a run of cells side by side; the lowest of a
    // house's is the one on the street.
    let mut houses = 0;
    for &(col, row, _) in &fronts {
        let starts = !FRONT.contains(&kind(&world, col - 1, row));
        let lowest = !FRONT.contains(&kind(&world, col, row + 1));
        if !starts || !lowest {
            continue;
        }
        houses += 1;
        let run: Vec<&str> = (col..world.map.width())
            .map(|at| kind(&world, at, row))
            .take_while(|kind| FRONT.contains(kind))
            .collect();
        assert!(run.contains(&"door"), "the house at {col},{row} has a door");
        assert_eq!(
            run.last(),
            Some(&"daub"),
            "the front at {col},{row} ends in a panel, which draws its corner post"
        );
        for (along, here) in run.iter().enumerate() {
            let under = Cell {
                col: col + along as u32,
                row: row + 1,
            };
            assert!(
                !world.map.is_solid(under),
                "the {here} at {},{row} opens on a street",
                under.col
            );
        }
    }
    assert!(houses >= 12, "the town is houses: {houses}");
}

#[test]
fn the_well_and_the_trough_stand_in_the_square() {
    let world = town();
    for name in ["well", "trough"] {
        let block: Vec<(u32, u32)> = (cells(&world).into_iter())
            .filter(|(_, _, kind)| *kind == name)
            .map(|(col, row, _)| (col, row))
            .collect();
        assert_eq!(block.len(), 4, "the {name} is two cells by two");
        let (col, row) = block[0];
        assert_eq!(
            block,
            [(col, row), (col + 1, row), (col, row + 1), (col + 1, row + 1)],
            "the {name}'s picture is cut for a block two by two"
        );
        for (col, row) in block {
            assert!(world.map.is_solid(Cell { col, row }), "the {name} is solid");
        }
        // Paving all round it: it stands in the square.
        for (dx, dy) in [(-1, 0), (2, 0), (0, -1), (0, 2)] {
            let beside = kind(&world, (col as i32 + dx) as u32, (row as i32 + dy) as u32);
            assert_eq!(beside, "paving", "the {name} stands on the square");
        }
    }
}

#[test]
fn a_lit_window_shows_its_glass_and_throws_its_light() {
    let world = town();
    let lit: Vec<Cell> = world.map.spawns_of("lit").collect();
    assert!(lit.len() >= 6, "some of the town's windows are lit");
    for cell in &lit {
        assert_eq!(world.map.kind(*cell), Some("pane"), "what is lit is a window");
    }
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("window_light").count(), lit.len());
    let glass: Vec<u32> = (list.tagged("lit_window"))
        .filter_map(|command| command.tag.map(|tag| tag.id))
        .collect();
    for index in 0..lit.len() as u32 {
        assert!(glass.contains(&index), "window {index}'s glass is drawn");
    }

    // The farm has one house with a candle in it, the farmhouse.
    let farm = World::new(1, Tuning::default().chapter_one());
    let mut list = DrawList::new();
    farm.draw(&mut list);
    assert_eq!(list.tagged("window_light").count(), 1);
    assert_eq!(list.tagged("lit_window").count(), 2, "its glass and its bar");
}
