//! The run's chapters: the farm, the town, the keep and the crypt, the first
//! act, which ends in the lich and the dawn; then, when the tuning has them,
//! the second act, the fen, the abbey and the barrow, which ends in the
//! barrow king and the true dawn. When a chapter's last wave is
//! held and its breather is over, the way to the next opens; once the team
//! stands in it, or a while after the first wizard does, the next chapter's
//! map is loaded with the team at its starts, and the way shuts behind them.
//! A fall starts the run again at the farm.
//!
//! Chapter II (2026-12-19, asked by the owner) is a second set of chapters a
//! run plays instead, from scratch: the square, the palace and the dungeon,
//! with the same undead. A new run opens on the farm with a card of the two;
//! the team's vote decides, and Chapter II loads the square in the farm's
//! place (`choose_step`). "Chapter" in the code is one section's map, as it
//! was; the owner's chapters are "campaigns" here.
//!
//! Chapter III (2026-12-20, asked by the owner) is one map for now, the
//! crossing: a bridge over a river and a small hill, to try high ground on
//! (`heights`). It plays by the crypt's rules: its waves, then the lich's
//! wave on the bridge, and its dawn ends the run.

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
pub const CHAPTERS: [Chapter; 11] = [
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
    Chapter {
        name: "THE FEN",
        map: "fen",
        way: "THE ABBEY",
    },
    Chapter {
        name: "THE ABBEY",
        map: "abbey",
        way: "THE BARROW",
    },
    Chapter {
        name: "THE BARROW",
        map: "barrow",
        way: "THE DAWN",
    },
    // Chapter II (2026-12-19).
    Chapter {
        name: "THE SQUARE",
        map: "square",
        way: "THE PALACE GATE",
    },
    Chapter {
        name: "THE PALACE",
        map: "palace",
        way: "THE DUNGEON STAIR",
    },
    Chapter {
        name: "THE DUNGEON",
        map: "dungeon",
        way: "THE DAWN",
    },
    // Chapter III (2026-12-20).
    Chapter {
        name: "THE CROSSING",
        map: "crossing",
        way: "THE DAWN",
    },
];

/// The chapters by their place in the run.
pub const FARM: u32 = 0;
pub const TOWN: u32 = 1;
pub const KEEP: u32 = 2;
pub const CRYPT: u32 = 3;
pub const FEN: u32 = 4;
pub const ABBEY: u32 = 5;
pub const BARROW: u32 = 6;
/// Chapter II: the square, the palace and the dungeon.
pub const SQUARE: u32 = 7;
pub const PALACE: u32 = 8;
pub const DUNGEON: u32 = 9;
/// Chapter III: the crossing, its one map so far.
pub const CROSSING: u32 = 10;

/// The first chapter of each campaign: Chapter I opens on the farm,
/// Chapter II on the square and Chapter III at the crossing.
pub const FIRSTS: [u32; 3] = [FARM, SQUARE, CROSSING];

/// The campaign `chapter` is in: 0 for Chapter I, 1 for Chapter II, 2 for
/// Chapter III.
pub fn campaign_of(chapter: u32) -> u32 {
    if chapter >= CROSSING {
        2
    } else {
        u32::from(chapter >= SQUARE)
    }
}

/// The first chapter of the campaign `chapter` is in.
pub fn first_of(chapter: u32) -> u32 {
    FIRSTS[campaign_of(chapter) as usize]
}

/// The chapter of Chapter I whose rules a chapter plays by: the square is
/// the farm (its last wave held, the card of ultimates), the palace the town
/// (its last wave the butcher's, which deals the masteries) and the dungeon
/// the crypt (the two hearts more, the lich's wave and the dawn). Every
/// chapter of Chapter I is its own. Chapter III's crossing, its first and
/// last map at once, is the crypt too: the ultimates from its first
/// breather, the two hearts more, and the lich's wave and the dawn.
pub fn role(chapter: u32) -> u32 {
    match chapter {
        SQUARE => FARM,
        PALACE => TOWN,
        DUNGEON | CROSSING => CRYPT,
        other => other,
    }
}

/// Whether the run has a second act: a tuning from before it has no fen.
pub fn act_two(world: &World) -> bool {
    world.tuning.chapters.fen > 0
}

/// Whether the team is in the second act.
pub fn in_act_two(world: &World) -> bool {
    (FEN..=BARROW).contains(&world.chapter)
}

/// Whether `chapter` ends in a boss whose fall is the end of an act, so its
/// way on never opens of itself: the crypt's lich and the barrow's king.
pub fn ends_an_act(chapter: u32) -> bool {
    chapter == CRYPT || chapter == BARROW || chapter == DUNGEON || chapter == CROSSING
}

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
    /// The second act's chapters (2026-12-16). None in a tuning from before
    /// it, and the run ends at the lich's dawn as it did.
    #[serde(default)]
    pub fen: u32,
    #[serde(default)]
    pub abbey: u32,
    #[serde(default)]
    pub barrow: u32,
    pub gather: u32,
    pub lead: u32,
    /// The dark of the town, the keep and the crypt, in place of the farm's dusk
    /// (the tuning's `ambient`).
    pub town_ambient: Color,
    pub keep_ambient: Color,
    pub crypt_ambient: Color,
    /// What the dark lifts to when the lich is down.
    pub dawn_ambient: Color,
    /// The share of its speed what wades water walks at, wizards and the
    /// undead but those at home in it (1: water as dry ground).
    #[serde(default = "dry")]
    pub water: f32,
    /// The share of its speed what wades deep water walks at: the crossing's
    /// river (2026-12-21), slower than its ford.
    #[serde(default = "deep")]
    pub deep: f32,
    /// The fen's morning, the abbey's dusk and the barrow's dark.
    #[serde(default = "morning")]
    pub fen_ambient: Color,
    #[serde(default = "dusk")]
    pub abbey_ambient: Color,
    #[serde(default = "dark")]
    pub barrow_ambient: Color,
    /// Chapter II's chapters (2026-12-19): the waves each holds, the
    /// dungeon's before its last boss's, as the crypt's before the lich's.
    /// None in a tuning from before it, and the card offers no Chapter II.
    #[serde(default)]
    pub square: u32,
    #[serde(default)]
    pub palace: u32,
    #[serde(default)]
    pub dungeon: u32,
    /// The square's night, the palace's lamplit dusk and the dungeon's dark.
    #[serde(default = "night")]
    pub square_ambient: Color,
    #[serde(default = "dusk")]
    pub palace_ambient: Color,
    #[serde(default = "dark")]
    pub dungeon_ambient: Color,
    /// Chapter III (2026-12-20): the waves the crossing holds before the
    /// lich's, and its dusk. None in a tuning from before it, and the card
    /// offers no Chapter III.
    #[serde(default)]
    pub crossing: u32,
    #[serde(default = "dusk")]
    pub crossing_ambient: Color,
    /// The steps the card of the two campaigns waits for a new run's votes
    /// before the farm's lead-in goes on with the votes there are (0: no
    /// card, and every run is Chapter I).
    #[serde(default)]
    pub choose: u32,
}

fn night() -> Color {
    Color::hex(0x3a3a5c)
}

fn dry() -> f32 {
    1.0
}

fn deep() -> f32 {
    0.4
}

fn morning() -> Color {
    Color::hex(0xb8a8a0)
}

fn dusk() -> Color {
    Color::hex(0x5a4a64)
}

fn dark() -> Color {
    Color::hex(0x221c30)
}

impl ChaptersTuning {
    pub fn waves_of(&self, chapter: u32) -> u32 {
        match chapter {
            0 => self.farm,
            1 => self.town,
            2 => self.keep,
            3 => self.crypt,
            4 => self.fen,
            5 => self.abbey,
            6 => self.barrow,
            7 => self.square,
            8 => self.palace,
            9 => self.dungeon,
            10 => self.crossing,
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
        3 => world.tuning.chapters.crypt_ambient,
        4 => world.tuning.chapters.fen_ambient,
        5 => world.tuning.chapters.abbey_ambient,
        6 => world.tuning.chapters.barrow_ambient,
        SQUARE => world.tuning.chapters.square_ambient,
        PALACE => world.tuning.chapters.palace_ambient,
        CROSSING => world.tuning.chapters.crossing_ambient,
        _ => world.tuning.chapters.dungeon_ambient,
    };
    // The barrow king at bay brings the barrow's dark down.
    let at_bay = crate::king::king(world)
        .is_some_and(|king| crate::king::reign(king) == crate::king::Reign::AtBay);
    if world.chapter == BARROW && at_bay {
        return world.tuning.zombie.kingship.dark;
    }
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
        && !ends_an_act(world.chapter)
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
    // Out of the crypt the lich's wave is behind the team: the fen's first
    // is no last wave.
    world.waves.last = false;
    world.waves.boss = false;
    let lead = world.tuning.chapters.lead;
    world.waves.enter(Phase::Lead, lead);
    events.push(Event::WentOn {
        chapter: world.chapter,
    });
}

/// The map of the chapter the team is in, with nothing on it.
pub fn load(world: &mut World) {
    world.map = Map::load::<World>(chapter(world).map);
    world.objective = None;
    world.waves.lone_stood = 0;
    world.waves.lone_down = 0;
    world.zombies.clear();
    world.bolts.clear();
    world.orbs.clear();
    world.biles.clear();
    world.gases.clear();
    world.arrows.clear();
    world.dolls.clear();
    world.decrees.clear();
    world.golds.clear();
    world.hooks.clear();
    world.stones.clear();
    world.hexes.clear();
    world.graves.clear();
    world.patches.clear();
    world.fires.clear();
    world.blasts.clear();
}

/// The campaigns on a new run's card: their names, what they are called
/// and the chapters they hold.
pub const CAMPAIGNS: [(&str, &str, [&str; 2]); 3] = [
    ("CHAPTER I", "THE COUNTRY", ["FARM TO", "CRYPT AND ON"]),
    ("CHAPTER II", "THE CITY", ["SQUARE TO", "DUNGEON"]),
    ("CHAPTER III", "THE CROSSING", ["ONE MAP:", "HIGH GROUND"]),
];

/// The card's three panels, side by side in the middle of the screen, each
/// wide enough for a line of twelve letters.
pub const CARD: [Rect; 3] = [
    Rect::new(8.0, 42.0, 100.0, 76.0),
    Rect::new(110.0, 42.0, 100.0, 76.0),
    Rect::new(212.0, 42.0, 100.0, 76.0),
];

/// Whether the tuning has Chapter II to offer.
pub fn offers_two(world: &World) -> bool {
    world.tuning.chapters.square > 0
}

/// Whether the tuning has Chapter III to offer.
pub fn offers_three(world: &World) -> bool {
    world.tuning.chapters.crossing > 0
}

/// Whether the card offers campaign `campaign`: Chapter I always, the
/// others when the tuning has them.
pub fn offers(world: &World, campaign: usize) -> bool {
    match campaign {
        0 => true,
        1 => offers_two(world),
        2 => offers_three(world),
        _ => false,
    }
}

/// Whether a new run's card of the two campaigns is up: the farm's first
/// lead-in, before anyone has voted it through, with Chapter II in the
/// tuning and `[chapters] choose` more than 0.
pub fn choosing(world: &World) -> bool {
    world.tuning.chapters.choose > 0
        && (offers_two(world) || offers_three(world))
        && !world.waves.chosen
        && world.waves.phase == Phase::Lead
        && world.chapter == FARM
        && world.waves.wave == 0
}

/// The panel of the card under `pointer`.
pub fn panel_at(pointer: Option<(i32, i32)>) -> Option<usize> {
    let (x, y) = pointer?;
    let at = vec2(x as f32, y as f32);
    CARD.iter().position(|panel| panel.contains(at))
}

/// A step of the card: a seat in play votes by a click on a panel, and may
/// change its vote till the card goes. Once every seat in play has voted, or
/// `[chapters] choose` steps are over, the team goes with the most votes, a
/// tie going the way of the lowest seat that voted, and with no vote at all
/// Chapter I. The farm's lead-in waits while it is up.
pub fn choose_step(world: &mut World, held: &[Input; SEATS], events: &mut Vec<Event>) {
    if !choosing(world) {
        return;
    }
    if world.waves.in_phase >= world.tuning.picks.guard {
        for (seat, input) in held.iter().enumerate() {
            if !world.seats[seat].in_play() || crate::codex::open(world, seat) {
                continue;
            }
            let prev = world.prev[seat];
            let click = crate::controls::clicks(input) && !crate::controls::clicks(&prev);
            if let Some(panel) = panel_at(input.pointer)
                .filter(|_| click)
                .filter(|&panel| offers(world, panel))
            {
                world.waves.votes[seat] = Some(panel as u8);
                // The press that voted casts nothing, even once the card is
                // gone: its buttons are not read till they are let go.
                world.seats[seat].latched =
                    std::array::from_fn(|button| crate::spells::holds(button, input));
                events.push(Event::Voted {
                    by: seat as u32,
                    campaign: panel as u32,
                });
            }
        }
    }
    let seats: Vec<usize> = world.in_play().map(|(seat, _)| seat).collect();
    let all = !seats.is_empty() && seats.iter().all(|&seat| world.waves.votes[seat].is_some());
    if all || world.waves.in_phase >= world.tuning.chapters.choose {
        let campaign = tally(world, &seats);
        decide(world, campaign, events);
    }
}

/// The campaign the votes of `seats` choose: the most votes, a tie the
/// lowest voter's among the tied, none Chapter I.
pub fn tally(world: &World, seats: &[usize]) -> u32 {
    let last = CAMPAIGNS.len() - 1;
    let mut count = [0u32; CAMPAIGNS.len()];
    let mut order = Vec::new();
    for &seat in seats {
        if let Some(vote) = world.waves.votes[seat] {
            let vote = usize::from(vote).min(last);
            count[vote] += 1;
            order.push(vote);
        }
    }
    let most = count.iter().copied().max().unwrap_or(0);
    order
        .into_iter()
        .find(|&vote| count[vote] == most)
        .map_or(0, |vote| vote as u32)
}

/// The card goes: the run plays `campaign`, from its first chapter's
/// lead-in, every wizard in play at its start there.
pub fn decide(world: &mut World, campaign: u32, events: &mut Vec<Event>) {
    world.waves.chosen = true;
    world.waves.votes = [None; SEATS];
    events.push(Event::Chose { campaign });
    let first = FIRSTS[(campaign as usize).min(FIRSTS.len() - 1)];
    if first != world.chapter {
        go_to(world, first);
    }
}

/// The team straight into chapter `chapter`, as the run's start: its map,
/// the wizards in play at its starts, its lead-in the run's first.
pub fn go_to(world: &mut World, chapter: u32) {
    world.chapter = chapter;
    load(world);
    for seat in 0..SEATS {
        if world.seats[seat].in_play() {
            wizards::bring_in(world, seat);
        }
    }
    world.waves.chapter_from = world.waves.wave;
    let first = world.tuning.waves.first;
    world.waves.enter(Phase::Lead, first);
}
