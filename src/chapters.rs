//! The run's chapters: the farm, the town, the keep, then the crypt. When a chapter's last wave is
//! held and its breather is over, the way to the next opens; once the team
//! stands in it, or a while after the first wizard does, the next chapter's
//! map is loaded with the team at its starts, and the way shuts behind them.
//! A fall starts the run again at the farm.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Phase, SEATS, World, wizards};

/// One chapter: its name on the HUD and its map.
pub struct Chapter {
    pub name: &'static str,
    pub map: &'static str,
    /// Its name in the line that says the way to it is open.
    pub way: &'static str,
}

/// The chapters, in the order a run plays them.
pub const CHAPTERS: [Chapter; 4] = [
    Chapter {
        name: "THE FARM",
        map: "farm",
        way: "THE ROAD TO TOWN",
    },
    Chapter {
        name: "THE TOWN",
        map: "town",
        way: "THE KEEP",
    },
    Chapter {
        name: "THE KEEP",
        map: "keep",
        way: "THE CRYPT",
    },
    Chapter {
        name: "THE CRYPT",
        map: "crypt",
        way: "THE DAWN",
    },
];

/// How many waves each chapter holds before the way on opens (0: it never
/// opens), how long the way waits on the team once a wizard stands in it,
/// and the lead-in of the next chapter.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChaptersTuning {
    pub farm: u32,
    pub town: u32,
    pub keep: u32,
    pub crypt: u32,
    pub gather: u32,
    pub lead: u32,
    /// The dark of the town, the keep and the crypt, in place of the farm's dusk
    /// (the tuning's `ambient`).
    pub town_ambient: Color,
    pub keep_ambient: Color,
    pub crypt_ambient: Color,
    /// What the dark lifts to when the lich is down.
    pub dawn_ambient: Color,
}

impl ChaptersTuning {
    pub fn waves_of(&self, chapter: u32) -> u32 {
        match chapter {
            0 => self.farm,
            1 => self.town,
            2 => self.keep,
            3 => self.crypt,
            _ => 0,
        }
    }
}

/// The light over the chapter the team is in where no lamp reaches: the
/// farm's dusk, the town's night, the keep's darker night, the crypt's dark.
/// In the dawn, the dark lifts toward `dawn_ambient` over its first
/// `DAWN_RISE` steps.
pub fn ambient(world: &World) -> Color {
    let dark = match world.chapter {
        0 => world.tuning.ambient,
        1 => world.tuning.chapters.town_ambient,
        2 => world.tuning.chapters.keep_ambient,
        _ => world.tuning.chapters.crypt_ambient,
    };
    if world.waves.phase != Phase::Dawn {
        return dark;
    }
    let t = (world.waves.in_phase as f32 / DAWN_RISE as f32).min(1.0);
    let dawn = world.tuning.chapters.dawn_ambient;
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color::rgb(
        mix(dark.r, dawn.r),
        mix(dark.g, dawn.g),
        mix(dark.b, dawn.b),
    )
}

/// The steps the dark takes to lift in the dawn.
pub const DAWN_RISE: u32 = 240;

/// The chapter the team is in.
pub fn chapter(world: &World) -> &'static Chapter {
    &CHAPTERS[(world.chapter as usize).min(CHAPTERS.len() - 1)]
}

/// Whether the chapter's waves are all held and a chapter comes after it.
pub fn done(world: &World) -> bool {
    let waves = world.tuning.chapters.waves_of(world.chapter);
    waves > 0
        && (world.chapter as usize) + 1 < CHAPTERS.len()
        && world.waves.wave.saturating_sub(world.waves.chapter_from) >= waves
}

/// Whether the way on is open.
pub fn way_open(world: &World) -> bool {
    world.waves.phase == Phase::Way
}

/// The cells of the way on, on this chapter's map.
pub fn way_cells(world: &World) -> Vec<Cell> {
    world.map.spawns_of("way").collect()
}

/// Whether `body` stands on a cell of the way.
pub fn in_way(world: &World, body: &Body, way: &[Cell]) -> bool {
    way.iter().any(|&cell| {
        let square = world.map.cell_rect(cell);
        let feet = vec2(body.center().x, (body.y + body.h) as f32 - 1.0);
        square.contains(feet)
    })
}

/// Whether `body` overlaps a cell of the way at all: a shut way keeps
/// wizards out.
pub fn touches_way(world: &World, body: &Body, way: &[Cell]) -> bool {
    way.iter()
        .any(|&cell| world.map.cell_rect(cell).overlaps(body.rect()))
}

/// The way opens: the breather after the chapter's last wave is over.
pub fn open(world: &mut World, events: &mut Vec<Event>) {
    world.waves.enter(Phase::Way, 0);
    world.waves.gathering = 0;
    events.push(Event::WayOpen {
        chapter: world.chapter,
    });
}

/// A step with the way open: the team goes on once every wizard in play
/// stands in it, or `gather` steps after the first one does.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    let way = way_cells(world);
    let mut in_play = 0;
    let mut there = 0;
    for (_, seat) in world.in_play() {
        in_play += 1;
        if in_way(world, &seat.wizard.body, &way) {
            there += 1;
        }
    }
    if in_play == 0 {
        return;
    }
    if there > 0 || world.waves.gathering > 0 {
        world.waves.gathering += 1;
    }
    let gather = world.tuning.chapters.gather;
    if there == in_play || (world.waves.gathering > gather && there > 0) {
        go_on(world, events);
    }
}

/// The team goes on: the next chapter's map, the team at its starts with
/// every wizard up, nothing of the last chapter left, and its lead-in.
pub fn go_on(world: &mut World, events: &mut Vec<Event>) {
    world.chapter += 1;
    load(world);
    for seat in 0..SEATS {
        if world.seats[seat].in_play() {
            wizards::bring_in(world, seat);
        }
    }
    world.waves.chapter_from = world.waves.wave;
    let lead = world.tuning.chapters.lead;
    world.waves.enter(Phase::Lead, lead);
    events.push(Event::WentOn {
        chapter: world.chapter,
    });
}

/// The map of the chapter the team is in, with nothing on it.
pub fn load(world: &mut World) {
    world.map = Map::load::<World>(chapter(world).map);
    world.waves.lone_stood = 0;
    world.waves.lone_down = 0;
    world.zombies.clear();
    world.bolts.clear();
    world.orbs.clear();
    world.biles.clear();
    world.gases.clear();
    world.arrows.clear();
    world.hexes.clear();
    world.graves.clear();
    world.patches.clear();
    world.blasts.clear();
}
