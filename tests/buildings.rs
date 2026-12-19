//! The farm's buildings and the keep's: the farmhouse is thatch over daub
//! over fieldstone with a candle in a window, the barn shingles over planks
//! with its doors two cells by two, the well stands by the field; the keep
//! is battlements with a tower whose front holds the way down, between
//! banners, over wards of grass. All of it solid, and all of it drawn.

use engine::assets::Assets;
use engine::prelude::*;
use wizards::{Tuning, World, chapters};

fn chapter(index: u32) -> World {
    let mut world = World::new(1, Tuning::default().chapter_one());
    world.chapter = index;
    chapters::load(&mut world);
    world
}

fn kind(world: &World, col: u32, row: u32) -> &str {
    world.map.kind(Cell { col, row }).unwrap_or("")
}

/// Every cell of the map of one of `kinds`.
fn cells_of(world: &World, kinds: &[&str]) -> Vec<Cell> {
    let mut found = Vec::new();
    for row in 0..world.map.height() {
        for col in 0..world.map.width() {
            if kinds.contains(&kind(world, col, row)) {
                found.push(Cell { col, row });
            }
        }
    }
    found
}

/// The columns and rows a block of cells spans: left, right, top, bottom.
fn span(cells: &[Cell]) -> (u32, u32, u32, u32) {
    let cols = cells.iter().map(|cell| cell.col);
    let rows = cells.iter().map(|cell| cell.row);
    (
        cols.clone().min().unwrap(),
        cols.max().unwrap(),
        rows.clone().min().unwrap(),
        rows.max().unwrap(),
    )
}

#[test]
fn the_farmhouse_is_thatch_over_daub_over_fieldstone() {
    let farm = chapter(0);
    let house = cells_of(
        &farm,
        &[
            "thatch_far",
            "thatch_near",
            "daub",
            "pane",
            "door",
            "fieldstone",
        ],
    );
    let (left, right, top, bottom) = span(&house);
    assert_eq!(
        house.len() as u32,
        (right - left + 1) * (bottom - top + 1),
        "one block, with nothing else in it"
    );
    // Down any column: the far slope, the near one, a floor of daub and
    // windows, and a ground floor of stone with the door in it.
    let order = |name: &str| match name {
        "thatch_far" => 0,
        "thatch_near" => 1,
        "daub" | "pane" => 2,
        _ => 3,
    };
    for col in left..=right {
        let column: Vec<u32> = (top..=bottom)
            .map(|row| order(kind(&farm, col, row)))
            .collect();
        assert!(column.is_sorted(), "column {col}: {column:?}");
        assert_eq!(column.first(), Some(&0));
        assert_eq!(column.last(), Some(&3));
    }
    for cell in &house {
        assert!(farm.map.is_solid(*cell), "{cell} is solid");
    }
    let doors = cells_of(&farm, &["door"]);
    assert_eq!(doors.len(), 1);
    assert_eq!(doors[0].row, bottom);
    let step = Cell::new(doors[0].col, bottom + 1);
    assert!(!farm.map.is_solid(step), "the door opens on the yard");
    // One window has a candle in it, and it is a window.
    let lit: Vec<Cell> = farm.map.spawns_of("lit").collect();
    assert_eq!(lit.len(), 1);
    assert_eq!(farm.map.kind(lit[0]), Some("pane"));
    // The front's last panel shows its corner post, on grass as on cobbles.
    assert_eq!(kind(&farm, right + 1, bottom - 1), "grass");
}

#[test]
fn the_barn_is_shingles_over_planks_with_doors_two_by_two() {
    let farm = chapter(0);
    let barn = cells_of(
        &farm,
        &["shingle_far", "shingle_near", "planks", "barn_door"],
    );
    let (left, right, top, bottom) = span(&barn);
    assert_eq!(
        barn.len() as u32,
        (right - left + 1) * (bottom - top + 1),
        "one block, with nothing else in it"
    );
    let order = |name: &str| match name {
        "shingle_far" => 0,
        "shingle_near" => 1,
        _ => 2,
    };
    for col in left..=right {
        let column: Vec<u32> = (top..=bottom)
            .map(|row| order(kind(&farm, col, row)))
            .collect();
        assert!(column.is_sorted(), "column {col}: {column:?}");
        assert_eq!(column.first(), Some(&0));
        assert_eq!(column.last(), Some(&2));
    }
    for cell in &barn {
        assert!(farm.map.is_solid(*cell), "{cell} is solid");
    }
    // The doors: one block two by two at the foot of the front, in its
    // middle, with open ground before it.
    let doors = cells_of(&farm, &["barn_door"]);
    assert_eq!(span(&doors), (left + 4, right - 4, bottom - 1, bottom));
    assert_eq!(doors.len(), 4);
    for col in left + 4..=right - 4 {
        assert!(!farm.map.is_solid(Cell::new(col, bottom + 1)));
    }
    // A torch stands by the doors, so the front shows at dusk.
    assert!(
        (farm.map.spawns_of("torch"))
            .any(|torch| torch.row == bottom + 1 && (left..=right).contains(&torch.col)),
        "a torch before the barn"
    );
}

#[test]
fn a_well_stands_on_the_farm_and_in_the_keep_s_yard() {
    for (index, ground) in [(0, "grass"), (2, "paving")] {
        let world = chapter(index);
        let well = cells_of(&world, &["well"]);
        assert_eq!(well.len(), 4, "chapter {index}");
        let (left, right, top, bottom) = span(&well);
        assert_eq!((right - left, bottom - top), (1, 1), "two cells by two");
        for cell in &well {
            assert!(world.map.is_solid(*cell));
        }
        assert_eq!(kind(&world, left - 1, top), ground);
        assert_eq!(kind(&world, right + 1, bottom), ground);
    }
}

#[test]
fn the_keep_is_battlements_and_its_tower_has_a_front() {
    let keep = chapter(2);
    assert!(
        cells_of(&keep, &["wall"]).is_empty(),
        "no plain wall in the keep"
    );
    let front = ["keep_face", "slit", "banner"];
    let faces = cells_of(&keep, &front);
    assert!(!faces.is_empty());
    for cell in &faces {
        assert!(keep.map.is_solid(*cell), "{cell} is solid");
        // A face hangs under the battlements, and stands on open ground,
        // on more face or beside the door.
        let above = kind(&keep, cell.col, cell.row - 1);
        assert!(
            above == "rampart" || front.contains(&above),
            "{cell} is under {above}"
        );
        let below = Cell::new(cell.col, cell.row + 1);
        assert!(
            !keep.map.is_solid(below) || front.contains(&kind(&keep, below.col, below.row)),
            "{cell} stands on {}",
            kind(&keep, below.col, below.row)
        );
    }
    // The way down is the door in the tower's front: face either side of
    // it and over it.
    let way = chapters::way_cells(&keep);
    assert_eq!(way.len(), 2);
    let (left, right, row, _) = span(&way);
    assert_eq!(kind(&keep, left - 1, row), "keep_face");
    assert_eq!(kind(&keep, right + 1, row), "keep_face");
    for col in left..=right {
        assert_eq!(kind(&keep, col, row - 1), "keep_face");
    }
    // Two banners, each two cells tall, one either side of the door.
    let banners = cells_of(&keep, &["banner"]);
    assert_eq!(banners.len(), 4);
    for side in [
        |cell: &&Cell, door: u32| cell.col < door,
        |cell: &&Cell, door: u32| cell.col > door,
    ] {
        let hung: Vec<&Cell> = banners.iter().filter(|cell| side(cell, left)).collect();
        assert_eq!(hung.len(), 2);
        assert_eq!(hung[0].col, hung[1].col);
        assert_eq!(hung[0].row + 1, hung[1].row);
    }
    // A brazier burns either side of the door, on the cobbles before it.
    let by_door = (keep.map.spawns_of("brazier"))
        .filter(|cell| cell.row == row + 1)
        .count();
    assert_eq!(by_door, 2);
}

#[test]
fn the_keep_s_wards_are_grass_and_the_crypt_has_none() {
    let keep = chapter(2);
    let grass = cells_of(&keep, &["grass"]).len();
    let open = (0..keep.map.height())
        .flat_map(|row| (0..keep.map.width()).map(move |col| Cell::new(col, row)))
        .filter(|cell| !keep.map.is_solid(*cell))
        .count();
    assert!(grass * 4 > open, "{grass} of {open} open cells are grass");
    // The postern's track is dirt from the gate on.
    let postern: Vec<Cell> = (keep.map.spawns_of("gate"))
        .filter(|gate| gate.col == keep.map.width() - 1)
        .collect();
    assert!(!postern.is_empty());
    for gate in postern {
        assert_eq!(keep.map.kind(gate), Some("dirt"));
    }
    let crypt = chapter(3);
    assert!(cells_of(&crypt, &["grass", "rampart", "keep_face"]).is_empty());
}

#[test]
fn every_building_is_drawn_with_tiles_the_assets_have() {
    // A frame of each chapter names only tiles, sprites and frames the
    // assets have, which is the engine's check of every frame in `sim`.
    let assets = Assets::of::<World>().unwrap();
    for index in 0..4 {
        let world = chapter(index);
        let mut list = DrawList::new();
        world.draw(&mut list);
        if let Err(problem) = list.check_names(assets) {
            panic!("chapter {index}: {problem}");
        }
    }
}
