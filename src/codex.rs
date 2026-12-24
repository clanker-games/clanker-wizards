//! The codex: every spell, upgrade, boon and kind of undead with its numbers,
//! on a seat's own picture while its player reads.
//!
//! `start` or the codex's action opens and shuts it: Enter or Tab, a pad's
//! Y or Start. It is the seat's own: the match goes on for the others, and for
//! the reader too, whose wizard stands where it is and casts nothing. A hit on
//! that wizard shuts it. `Codex` in the menu Esc opens is the same pages read
//! while the game is paused, a page of the engine's menu (its A201), worked on
//! a copy of the world that is dropped as it closes. Its pages are a list on the
//! left and what the chosen row says on the right; left and right turn the
//! page, up and down choose a row, and the left mouse button (or a pad's
//! right trigger, its stick moving a cursor) on a tab or a row goes there.
//!
//! Every number is read from the tuning when the page is drawn, so a page is
//! never behind `tuning.toml`. A spell's numbers are its own, before any
//! upgrade: the ranks a seat holds are listed under them.
//!
//! The spells' page has a stage over its lines, where a wizard in the seat's
//! robe casts the chosen spell at a few zombies, again and again. It is no
//! film: the stage is a small world of its own on the map `stage`, stepped by
//! the game's own wizards, spells and zombies from its start to the step
//! shown each time it is drawn, so what it shows is what the spell does, with
//! the ranks the seat holds of it, and the match's world holds none of it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::picks::{Boon, Upgrade};
use crate::spells::{self, BUTTONS, Glow, Shape, Slot, Spell};
use crate::view::{BONE, DIM, HEART_GONE, INK, LICH};
use crate::wizards::{self, HAND, Wizard};
use crate::zombies::{self, ZOMBIE_H, ZOMBIE_W, Zombie};
use crate::{Kind, SEATS, Tuning, World, fx, lich, waves};

/// A page of the codex.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    #[default]
    Spells,
    Ultimates,
    Upgrades,
    Boons,
    Undead,
    /// The seat's own reticle, one of three (playtest, 2026-12-16: asked of
    /// the Esc menu, which is the engine's, `for-the-engine-controls.md`).
    Aim,
}

impl Page {
    pub const ALL: [Page; 6] = [
        Page::Spells,
        Page::Ultimates,
        Page::Upgrades,
        Page::Boons,
        Page::Undead,
        Page::Aim,
    ];

    /// Its place among the pages.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Its name on its tab.
    pub fn name(self) -> &'static str {
        match self {
            Page::Spells => "SPELLS",
            Page::Ultimates => "ULTIMATES",
            Page::Upgrades => "UPGRADES",
            Page::Boons => "BOONS",
            Page::Undead => "UNDEAD",
            Page::Aim => "AIM",
        }
    }

    /// The rows of its list.
    pub fn rows(self) -> usize {
        match self {
            Page::Spells => Spell::ALL.len(),
            Page::Ultimates => Spell::ULTIMATES.len(),
            Page::Upgrades => Upgrade::ALL.len(),
            Page::Boons => Boon::ALL.len(),
            Page::Undead => KINDS.len(),
            Page::Aim => Reticle::ALL.len(),
        }
    }

    /// The spell of row `row`, on a page of spells, which has a stage.
    pub fn spell(self, row: usize) -> Option<Spell> {
        let of = |spells: &[Spell]| spells[row.min(spells.len() - 1)];
        match self {
            Page::Spells => Some(of(&Spell::ALL)),
            Page::Ultimates => Some(of(&Spell::ULTIMATES)),
            _ => None,
        }
    }
}

/// The mark a seat aims with, chosen on the codex's last page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reticle {
    /// Four short arms round a dot: the first, and the one a seat starts with.
    #[default]
    Cross,
    /// A dot ringed in ink, that hides the least.
    Dot,
    /// A ring round a dot, that is easiest to find.
    Ring,
}

impl Reticle {
    pub const ALL: [Reticle; 3] = [Reticle::Cross, Reticle::Dot, Reticle::Ring];

    /// The one after it, round to the first: the menu's `Reticle` turns them.
    pub fn next(self) -> Reticle {
        let at = Reticle::ALL.iter().position(|one| *one == self).unwrap_or(0);
        Reticle::ALL[(at + 1) % Reticle::ALL.len()]
    }

    pub fn name(self) -> &'static str {
        match self {
            Reticle::Cross => "CROSS",
            Reticle::Dot => "DOT",
            Reticle::Ring => "RING",
        }
    }

    pub fn says(self) -> &'static str {
        match self {
            Reticle::Cross => "FOUR SHORT ARMS ROUND A DOT.",
            Reticle::Dot => "A DOT RINGED IN INK, THAT HIDES THE LEAST.",
            Reticle::Ring => "A RING ROUND A DOT, THE EASIEST TO FIND.",
        }
    }

    /// The mark drawn with its middle at `at`, in the seat's robe `color`,
    /// over an ink shadow so it reads on any ground.
    pub fn draw(self, d: &mut DrawList, at: Vec2, color: Color, tag: (&'static str, u32)) {
        let (kind, index) = tag;
        match self {
            Reticle::Cross => {
                for (from, to) in [
                    (vec2(-4.0, 0.0), vec2(-2.0, 0.0)),
                    (vec2(2.0, 0.0), vec2(4.0, 0.0)),
                    (vec2(0.0, -4.0), vec2(0.0, -2.0)),
                    (vec2(0.0, 2.0), vec2(0.0, 4.0)),
                ] {
                    d.line(at + from, at + to, INK).tag(kind, index);
                    d.line(at + from - vec2(0.0, 1.0), at + to - vec2(0.0, 1.0), color)
                        .tag(kind, index);
                }
                d.rect(Rect::new(at.x, at.y, 1.0, 1.0), color).tag(kind, index);
            }
            Reticle::Dot => {
                d.rect(Rect::new(at.x - 1.0, at.y - 1.0, 3.0, 3.0), INK)
                    .tag(kind, index);
                d.rect(Rect::new(at.x, at.y, 1.0, 1.0), color).tag(kind, index);
                d.rect(Rect::new(at.x - 1.0, at.y - 2.0, 3.0, 1.0), color)
                    .tag(kind, index);
            }
            Reticle::Ring => {
                let points = fx::ring(at + vec2(0.5, 1.5), 5.0, 5.0, 16);
                d.stroke(&points, 1.0, INK).closed().tag(kind, index);
                let points = fx::ring(at + vec2(0.5, 0.5), 5.0, 5.0, 16);
                d.stroke(&points, 1.0, color).closed().tag(kind, index);
                d.rect(Rect::new(at.x, at.y, 1.0, 1.0), color).tag(kind, index);
            }
        }
    }
}

/// The undead in the order the codex lists them: those of the gates as they
/// first come in, then the bosses as they come.
pub const KINDS: [Kind; 18] = [
    Kind::Walker,
    Kind::Runner,
    Kind::Brute,
    Kind::Spitter,
    Kind::Knight,
    Kind::Bloater,
    Kind::Archer,
    Kind::Wraith,
    Kind::Bog,
    Kind::Grave,
    Kind::Ghoul,
    Kind::Butcher,
    Kind::Rider,
    Kind::Lich,
    Kind::Witch,
    Kind::King,
    Kind::Regent,
    Kind::Jailer,
];

/// A seat's codex: whether it is open, and the page and row it is on, which
/// it comes back to when opened again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Codex {
    pub open: bool,
    pub page: Page,
    pub row: u8,
    /// The step it was opened on or its row last chosen: the stage shows a
    /// spell from its start then.
    #[serde(default)]
    pub since: u32,
    /// Whether this is the copy of the world the menu's page is worked on.
    /// Nothing done to it is kept, so the aim page, which gives the seat its
    /// reticle, is left out: the menu's `Reticle` turns it. Never so in a
    /// match's own world.
    #[serde(skip)]
    pub paused: bool,
}

impl Codex {
    /// The pages its reader may turn to.
    pub fn pages(&self) -> &'static [Page] {
        let left_out = usize::from(self.paused);
        &PAGES[..PAGES.len() - left_out]
    }
}

/// The pages in order, the aim page last.
const PAGES: [Page; 6] = Page::ALL;

/// The part of the canvas the codex covers: all between the bars.
pub const PANEL: Rect = Rect::new(0.0, 11.0, 320.0, 158.0);

/// The height of a row of the list, and the top of its first.
pub const ROW_H: f32 = 10.0;
const LIST_Y: f32 = 27.0;

/// Where the chosen row's lines start, the columns a line may hold and the
/// most lines there is room for.
pub const DETAIL_AT: Vec2 = vec2(114.0, 28.0);
pub const DETAIL_COLS: usize = 25;
pub const DETAIL_ROWS: usize = 14;

/// The columns of the first two lines of the undead's page, which a zombie's
/// figure stands beside.
pub const BESIDE_COLS: usize = 21;

/// The stage on the spells' page, where the chosen spell is cast: a window in
/// the codex onto the map `stage`, which is as large. A spell's lines start
/// under it, and there are fewer of them.
pub const STAGE: Rect = Rect::new(114.0, 28.0, 200.0, 56.0);
pub const STAGE_MAP: &str = "stage";
pub const STAGE_DUSK: Color = Color::hex(0x8a84a6);
pub const STAGE_ROWS: usize = 8;

/// Where the chosen row's lines start on `page`.
pub fn detail_at(page: Page) -> Vec2 {
    match page {
        Page::Spells | Page::Ultimates => vec2(DETAIL_AT.x, STAGE.bottom() + 3.0),
        _ => DETAIL_AT,
    }
}

/// The most lines there is room for on `page`.
pub fn detail_rows(page: Page) -> usize {
    match page {
        Page::Spells | Page::Ultimates => STAGE_ROWS,
        _ => DETAIL_ROWS,
    }
}

/// The green of the undead's names.
pub const UNDEAD: Color = Color::hex(0x9ac060);

/// The color of a line that says what a thing is, between a name's and a
/// heading's.
pub const SOFT: Color = Color::hex(0x9490b4);

/// The tab of `page`, in canvas pixels. The step reads it for the click and
/// the view for the picture, as a card's panels are.
pub fn tab_rect(page: Page) -> Rect {
    let width = |page: Page| 8.0 * page.name().len() as f32 + 2.0;
    let before: f32 = Page::ALL[..page.index()]
        .iter()
        .map(|other| width(*other) + 1.0)
        .sum();
    Rect::new(2.0 + before, 13.0, width(page), 11.0)
}

/// Row `row` of the list.
pub fn row_rect(page: Page, row: usize) -> Rect {
    let high = list_h(page);
    // A list too long for the panel even drawn closer, the undead's since
    // the ghoul (2026-12-21), starts as much higher, close under the tabs.
    let over = (LIST_Y + high * page.rows() as f32 - PANEL.bottom()).max(0.0);
    Rect::new(2.0, LIST_Y - over + high * row as f32, 104.0, high)
}

/// The most rows a list holds a line apart; a longer one, the undead's since
/// Chapter II's bosses (2026-12-19), is drawn closer, a capital's height and
/// a pixel apart.
const LIST_ROWS: usize = 14;

/// The height of a row of `page`'s list.
pub fn list_h(page: Page) -> f32 {
    if page.rows() > LIST_ROWS { ROW_H - 2.0 } else { ROW_H }
}

/// The tab of `pages` under `pointer`.
pub fn tab_at(pointer: Option<(i32, i32)>, pages: &[Page]) -> Option<Page> {
    let (x, y) = pointer?;
    let at = vec2(x as f32, y as f32);
    (pages.iter().copied()).find(|page| tab_rect(*page).contains(at))
}

/// The row of `page`'s list under `pointer`.
pub fn row_at(pointer: Option<(i32, i32)>, page: Page) -> Option<usize> {
    let (x, y) = pointer?;
    let at = vec2(x as f32, y as f32);
    (0..page.rows()).find(|row| row_rect(page, *row).contains(at))
}

/// Whether seat `seat`'s codex is on its picture now.
pub fn open(world: &World, seat: usize) -> bool {
    let slot = &world.seats[seat];
    slot.here && slot.codex.open
}

/// Every seat that is here opens or shuts its codex with a press of `start`
/// or of its action (Enter or Tab, a pad's Y or Start, or the menu Esc opens),
/// and reads it while it is open. A press is a button down this step that was
/// not the last.
pub fn step(world: &mut World, held: &[Input; SEATS]) {
    let tick = world.tick;
    for (seat, input) in held.iter().enumerate() {
        let prev = world.prev[seat];
        let slot = &mut world.seats[seat];
        // A seat just come in pressed nothing: what it holds was held before.
        if !slot.here || prev.away {
            continue;
        }
        let pressed = input.newly_pressed(&prev);
        let codex = &mut slot.codex;
        if pressed.start || pressed.held(crate::controls::CODEX) {
            codex.open = !codex.open;
            codex.since = tick;
            continue;
        }
        if !codex.open {
            continue;
        }
        let before = (codex.page, codex.row);
        let pages = codex.pages();
        let reticle = slot.reticle as u8;
        let turn = |codex: &mut Codex, page: Page| {
            if codex.page != page {
                codex.page = page;
                // The aim page opens on the reticle the seat has.
                codex.row = if page == Page::Aim { reticle } else { 0 };
            }
        };
        if pressed.right {
            let next = pages[(codex.page.index() + 1) % pages.len()];
            turn(codex, next);
        } else if pressed.left {
            let next = pages[(codex.page.index() + pages.len() - 1) % pages.len()];
            turn(codex, next);
        }
        let rows = codex.page.rows();
        let row = usize::from(codex.row).min(rows - 1);
        if pressed.down {
            codex.row = ((row + 1) % rows) as u8;
        } else if pressed.up {
            codex.row = ((row + rows - 1) % rows) as u8;
        }
        if crate::controls::clicks(&pressed) {
            if let Some(page) = tab_at(input.pointer, pages) {
                turn(codex, page);
            } else if let Some(row) = row_at(input.pointer, codex.page) {
                codex.row = row as u8;
            }
        }
        if (codex.page, codex.row) != before {
            codex.since = tick;
            // On the aim page, the row chosen is the seat's reticle.
            if codex.page == Page::Aim {
                let row = usize::from(codex.row).min(Reticle::ALL.len() - 1);
                slot.reticle = Reticle::ALL[row];
            }
        }
    }
}

/// Opens the codex for seat `seat` in `world`, the copy that the page of the
/// engine's menu is worked on, at the page and row the seat last read.
pub fn open_paused(world: &mut World, seat: usize) {
    let slot = &mut world.seats[seat];
    slot.here = true;
    slot.codex.open = true;
    slot.codex.paused = true;
    slot.codex.since = world.tick;
    if slot.codex.page == Page::Aim {
        slot.codex.page = Page::Spells;
        slot.codex.row = 0;
    }
}

/// A step of the page in that copy: the seat reads with `input`, having held
/// `prev` the step before, and the stage plays, while no wizard, zombie or
/// wave moves. The codex's own keys close the page, as Esc does.
pub fn step_paused(world: &mut World, seat: usize, input: &Input, prev: &Input) -> PageStep {
    world.tick = world.tick.wrapping_add(1);
    world.prev = [Input::NONE; SEATS];
    world.prev[seat] = *prev;
    let mut held = [Input::NONE; SEATS];
    held[seat] = *input;
    crate::controls::read_sticks(world, &mut held);
    step(world, &held);
    if open(world, seat) {
        PageStep::Stay
    } else {
        PageStep::Close
    }
}

/// How a spell is shown on the stage: where the wizard stands and aims, the
/// zombies that walk at it, a friend for a spell that reaches one, the step
/// the wizard starts to hold the spell's button from, and the steps of the
/// show before it starts again. Places are feet on the stage, in its pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Show {
    pub wizard: (f32, f32),
    pub aim: (f32, f32),
    pub zombies: &'static [(f32, f32)],
    pub friend: Option<(f32, f32)>,
    pub cast_at: u32,
    pub steps: u32,
    /// Whether the zombies bite, once each: only where the bite is the show.
    pub bites: bool,
}

/// How `spell` is shown: a fired spell down the track at zombies coming up
/// it, a lobbed one onto a knot of them, a blast with them all round.
pub fn show_of(spell: Spell) -> Show {
    let down_the_track = Show {
        wizard: (20.0, 32.0),
        aim: (190.0, 32.0),
        zombies: &[],
        friend: None,
        cast_at: 20,
        steps: 210,
        bites: false,
    };
    let in_the_middle = Show {
        wizard: (100.0, 32.0),
        aim: (150.0, 32.0),
        ..down_the_track
    };
    match spell {
        Spell::Firebolt => Show {
            zombies: &[(112.0, 32.0), (140.0, 28.0), (168.0, 35.0), (190.0, 31.0)],
            ..down_the_track
        },
        Spell::Spark => Show {
            zombies: &[
                (104.0, 32.0),
                (126.0, 18.0),
                (132.0, 46.0),
                (158.0, 30.0),
                (184.0, 38.0),
            ],
            ..down_the_track
        },
        Spell::Lance => Show {
            zombies: &[
                (96.0, 32.0),
                (116.0, 32.0),
                (136.0, 32.0),
                (156.0, 32.0),
                (180.0, 32.0),
            ],
            ..down_the_track
        },
        Spell::Frost => Show {
            aim: (122.0, 32.0),
            zombies: &[
                (116.0, 28.0),
                (124.0, 37.0),
                (131.0, 27.0),
                (160.0, 32.0),
                (176.0, 25.0),
                (190.0, 38.0),
            ],
            steps: 240,
            ..down_the_track
        },
        Spell::Pot => Show {
            aim: (118.0, 32.0),
            zombies: &[
                (114.0, 28.0),
                (122.0, 37.0),
                (130.0, 29.0),
                (156.0, 32.0),
                (172.0, 24.0),
                (188.0, 38.0),
            ],
            steps: 300,
            ..down_the_track
        },
        Spell::Thunder => Show {
            aim: (124.0, 30.0),
            zombies: &[
                (118.0, 28.0),
                (128.0, 36.0),
                (140.0, 26.0),
                (160.0, 34.0),
                (178.0, 28.0),
                (192.0, 36.0),
            ],
            steps: 330,
            ..down_the_track
        },
        Spell::Nova => Show {
            zombies: &[
                (62.0, 32.0),
                (138.0, 32.0),
                (72.0, 12.0),
                (128.0, 12.0),
                (72.0, 52.0),
                (128.0, 52.0),
            ],
            cast_at: 36,
            steps: 170,
            ..in_the_middle
        },
        Spell::Holy => Show {
            zombies: &[
                (48.0, 32.0),
                (152.0, 32.0),
                (60.0, 12.0),
                (140.0, 12.0),
                (60.0, 52.0),
                (140.0, 52.0),
            ],
            cast_at: 15,
            steps: 300,
            ..in_the_middle
        },
        Spell::Blink => Show {
            wizard: (36.0, 32.0),
            aim: (100.0, 32.0),
            zombies: &[(98.0, 26.0), (106.0, 36.0), (112.0, 28.0), (94.0, 38.0)],
            cast_at: 40,
            steps: 150,
            ..down_the_track
        },
        Spell::Chains => Show {
            aim: (124.0, 32.0),
            zombies: &[
                (118.0, 28.0),
                (126.0, 37.0),
                (134.0, 27.0),
                (160.0, 32.0),
                (178.0, 26.0),
                (192.0, 38.0),
            ],
            steps: 330,
            ..down_the_track
        },
        // Quickened, the wizard and a friend outrun the crowd, and the
        // wizard's firebolts come quicker.
        Spell::Haste => Show {
            wizard: (88.0, 32.0),
            zombies: &[(40.0, 32.0), (150.0, 36.0)],
            friend: Some((112.0, 36.0)),
            cast_at: 10,
            steps: 180,
            ..in_the_middle
        },
        // The near ones are thrown into those behind.
        Spell::Gust => Show {
            zombies: &[
                (60.0, 32.0),
                (66.0, 24.0),
                (68.0, 40.0),
                (92.0, 32.0),
                (94.0, 20.0),
                (96.0, 45.0),
                (124.0, 30.0),
            ],
            cast_at: 30,
            steps: 210,
            ..down_the_track
        },
        Spell::Tornado => Show {
            aim: (96.0, 32.0),
            zombies: &[
                (98.0, 26.0),
                (108.0, 38.0),
                (122.0, 28.0),
                (134.0, 36.0),
                (150.0, 30.0),
                (166.0, 24.0),
                (180.0, 37.0),
            ],
            steps: 330,
            ..down_the_track
        },
        Spell::Ward => Show {
            wizard: (88.0, 32.0),
            zombies: &[(56.0, 32.0), (146.0, 36.0)],
            friend: Some((112.0, 36.0)),
            cast_at: 10,
            steps: 150,
            bites: true,
            ..in_the_middle
        },
        Spell::Spikes => Show {
            zombies: &[
                (54.0, 32.0),
                (62.0, 26.0),
                (68.0, 37.0),
                (76.0, 31.0),
                (132.0, 33.0),
                (156.0, 27.0),
            ],
            steps: 240,
            ..down_the_track
        },
        Spell::Breath => Show {
            zombies: &[
                (60.0, 32.0),
                (68.0, 25.0),
                (72.0, 39.0),
                (96.0, 30.0),
                (112.0, 36.0),
            ],
            cast_at: 30,
            steps: 270,
            ..down_the_track
        },
        // The ultimates: lobbed onto a crowd, or with one all round.
        Spell::Meteor | Spell::Tempest | Spell::Rift => Show {
            wizard: (24.0, 32.0),
            aim: (134.0, 32.0),
            zombies: &[
                (112.0, 24.0),
                (122.0, 38.0),
                (130.0, 28.0),
                (140.0, 40.0),
                (146.0, 22.0),
                (156.0, 33.0),
                (176.0, 28.0),
            ],
            cast_at: 20,
            steps: match spell {
                Spell::Meteor => 240,
                Spell::Tempest => 270,
                _ => 210,
            },
            ..down_the_track
        },
        Spell::Blizzard | Spell::Quake => Show {
            zombies: &[
                (60.0, 32.0),
                (140.0, 32.0),
                (74.0, 14.0),
                (126.0, 14.0),
                (74.0, 50.0),
                (126.0, 50.0),
                (44.0, 24.0),
                (160.0, 42.0),
            ],
            cast_at: 30,
            steps: 240,
            ..in_the_middle
        },
    }
}

/// A wait no show lasts: a zombie on the stage that has bitten, or is not to
/// bite, does not again.
const NEVER: u32 = 1_000_000;

/// The stage `steps` steps into the show of the spell in `slot`, cast by a
/// wizard in seat `seat`'s robe with that slot's ranks. It is worked from its
/// start every time, by the game's own steps of the wizards, the spells and
/// the zombies, so it is the same for the same four things and keeps nothing.
pub fn stage(tuning: &Tuning, seat: usize, slot: Slot, steps: u32) -> World {
    let show = show_of(slot.spell);
    let mut tuning = tuning.clone();
    tuning.start = crate::FARM.to_string();
    // No card of the campaigns over the stage: a wizard casts nothing while
    // one is up, so from 2026-12-19 no spell was shown in play.
    tuning = tuning.chapter_one();
    tuning.zombie.bite_wait = NEVER;
    // An early dusk, lighter than the farm's, so the zombies show.
    tuning.ambient = STAGE_DUSK;
    let mut world = World::on(STAGE_MAP, 1, tuning);
    let seat = seat.min(SEATS - 1);
    let friend = (seat + 1) % SEATS;
    let aim = vec2(show.aim.0, show.aim.1) + HAND;
    let stand = |world: &mut World, seat: usize, feet: (f32, f32)| {
        let hearts = world.tuning.wizard.hearts;
        let seated = &mut world.seats[seat];
        seated.here = true;
        seated.played = true;
        seated.wizard = Wizard::new(vec2(feet.0, feet.1), hearts);
        seated.wizard.aim_at = aim;
    };
    stand(&mut world, seat, show.wizard);
    // The spell is on the first slot, whichever of the seat's it is on; an
    // ultimate is the seat's own, on its press of its action.
    let ultimate = slot.spell.ultimate();
    if ultimate {
        world.seats[seat].ultimate = Some(slot.spell);
    } else {
        world.seats[seat].slots[0] = slot;
    }
    if let Some(feet) = show.friend {
        stand(&mut world, friend, feet);
    }
    for &(x, y) in show.zombies {
        let id = world.ids.next_id();
        let health = world.tuning.zombie.health;
        let mut zombie = Zombie::at(&world.map, Cell::new(0, 0), id, health, 0);
        zombie.body.x = x as i32 - ZOMBIE_W / 2;
        zombie.body.y = y as i32 - ZOMBIE_H;
        if !show.bites {
            zombie.bite = NEVER;
        }
        world.zombies.push(zombie);
    }
    let mut events = Vec::new();
    for step in 0..steps.min(show.steps) {
        let mut held = [Input::AWAY; SEATS];
        held[seat] = Input::NONE;
        if !ultimate && step >= show.cast_at {
            held[seat] = held[seat].holding(crate::controls::SLOT_1);
        }
        if ultimate && step == show.cast_at {
            held[seat] = held[seat].holding(crate::controls::ULT);
        }
        if show.friend.is_some() {
            held[friend] = Input::NONE;
        }
        world.tick += 1;
        let tick = world.tick;
        world.bursts.retain(|burst| !burst.finished(tick));
        wizards::step(&mut world, &held, &mut events);
        spells::cast(&mut world, &held, &mut events);
        spells::cast_ultimates(&mut world, &held, &mut events);
        spells::step(&mut world, &mut events);
        zombies::step(&mut world, &mut events);
        world.prev = held;
        events.clear();
    }
    world
}

/// The slot the stage shows `spell` with for seat `seat`: the seat's own if
/// it holds the spell, with its ranks, or the spell with none.
pub fn shown_slot(world: &World, seat: usize, spell: Spell) -> Slot {
    (world.seats[seat].slots[..world.seats[seat].open()].iter())
        .find(|slot| slot.spell == spell)
        .copied()
        .unwrap_or(Slot::of(spell))
}

/// The stage of seat `seat`'s codex as it is now, while the codex is open on
/// the spells' page: the chosen spell's show, as far in as the steps since
/// the row was chosen, round and round.
pub fn staged(world: &World, seat: usize) -> Option<World> {
    let codex = world.seats[seat].codex;
    if !open(world, seat) {
        return None;
    }
    let spell = codex.page.spell(usize::from(codex.row))?;
    let steps = world.tick.wrapping_sub(codex.since) % show_of(spell).steps;
    Some(stage(
        &world.tuning,
        seat,
        shown_slot(world, seat, spell),
        steps,
    ))
}

/// Where the canvas's top-left is on the stage's map, for its top-left to
/// lie on the stage's.
pub fn stage_camera() -> Vec2 {
    vec2(-STAGE.x, -STAGE.y)
}

/// The words over the stage: the spell's shape and glow, and the button the
/// seat holds it on, if it holds it.
pub fn stage_caption(world: &World, seat: usize, spell: Spell) -> (String, Option<String>) {
    let kind = format!("{}, {}", shape_name(spell.shape()), glow_name(spell.glow()));
    if spell.ultimate() {
        let held = world.seats[seat].ultimate == Some(spell);
        return (kind, held.then(|| format!("ON {}", crate::controls::ULT_MARK)));
    }
    let held = (world.seats[seat].slots[..world.seats[seat].open()].iter()).position(|slot| slot.spell == spell);
    (kind, held.map(|slot| format!("ON {}", button(slot))))
}

/// Numbers two to a line where two fit side by side.
pub fn packed(numbers: &[String]) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for number in numbers {
        match lines.last_mut() {
            Some(last) if !last.contains("  ") && last.len() + 2 + number.len() <= DETAIL_COLS => {
                last.push_str("  ");
                last.push_str(number);
            }
            _ => lines.push(number.clone()),
        }
    }
    lines
}

/// One line of what a row says: its words, each run of them in a color.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub parts: Vec<(String, Color)>,
}

impl Line {
    fn of(text: impl Into<String>, color: Color) -> Line {
        Line {
            parts: vec![(text.into(), color)],
        }
    }

    /// The line with `text` after it in `color`.
    fn then(mut self, text: impl Into<String>, color: Color) -> Line {
        self.parts.push((text.into(), color));
        self
    }

    /// Its words as one string.
    pub fn text(&self) -> String {
        self.parts.iter().map(|(text, _)| text.as_str()).collect()
    }

    /// Its width in glyphs, a button's mark as wide as the name it shows.
    pub fn width(&self) -> usize {
        (self.parts.iter())
            .map(|(text, _)| crate::controls::shown_len(text))
            .sum()
    }
}

/// Steps as seconds to a tenth: `1.5S`.
pub fn seconds(steps: u32) -> String {
    let tenths = (steps * 10 + 30) / 60;
    format!("{}.{}S", tenths / 10, tenths % 10)
}

/// A share as a percent, to a tenth where it has one: `25%`, `12.5%`.
pub fn percent(share: f32) -> String {
    let tenths = (share * 1000.0).round().max(0.0) as u32;
    if tenths.is_multiple_of(10) {
        format!("{}%", tenths / 10)
    } else {
        format!("{}.{}%", tenths / 10, tenths % 10)
    }
}

fn whole(value: f32) -> u32 {
    value.round().max(0.0) as u32
}

/// `text` cut at its spaces into lines of `cols` glyphs at most.
pub fn wrap(text: &str, cols: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split(' ') {
        if !line.is_empty() && line.len() + 1 + word.len() > cols {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn wrapped(lines: &mut Vec<Line>, text: &str, color: Color) {
    for line in wrap(text, DETAIL_COLS) {
        lines.push(Line::of(line, color));
    }
}

pub fn shape_name(shape: Shape) -> &'static str {
    match shape {
        Shape::Fired => "FIRED",
        Shape::Lobbed => "LOBBED",
        Shape::Blast => "BLAST",
        Shape::Sweep => "SWEEP",
    }
}

pub fn glow_name(glow: Glow) -> &'static str {
    match glow {
        Glow::Fire => "FIRE",
        Glow::Frost => "FROST",
        Glow::Storm => "STORM",
        Glow::Arcane => "ARCANE",
        Glow::Earth => "EARTH",
        Glow::Wind => "WIND",
    }
}

pub fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Walker => "WALKER",
        Kind::Runner => "RUNNER",
        Kind::Brute => "BRUTE",
        Kind::Spitter => "SPITTER",
        Kind::Knight => "BONE KNIGHT",
        Kind::Lich => "THE LICH",
        Kind::Butcher => "THE BUTCHER",
        Kind::Bloater => "BLOATER",
        Kind::Archer => "BONE ARCHER",
        Kind::Wraith => "WRAITH",
        Kind::Bog => "BOG DEAD",
        Kind::Grave => "GRAVE KNIGHT",
        Kind::Witch => "WITCH DOCTOR",
        Kind::Totem => "TOTEM",
        Kind::King => "BARROW KING",
        Kind::Regent => "THE REGENT",
        Kind::Jailer => "THE JAILER",
        Kind::Rider => "HOLLOW RIDER",
        Kind::Ghoul => "GHOUL",
    }
}

/// What a kind is, in a line beside its figure, and what to do about it.
fn kind_says(kind: Kind) -> [&'static str; 2] {
    match kind {
        Kind::Walker => ["SLOW, AND MANY", "CROUCHES, THEN LUNGES: DASH ASIDE"],
        Kind::Runner => ["FAST AND THIN", "DOWN IN A HIT OR TWO"],
        Kind::Brute => ["BIG, SLOW AND TOUGH", "ITS BITE THROWS YOU BACK"],
        Kind::Spitter => [
            "STANDS OFF AND SPITS",
            "ITS BILE LANDS WHERE YOU STOOD: KEEP MOVING",
        ],
        Kind::Knight => ["ARMORED IN FRONT", "HIT IT FROM THE SIDE OR BEHIND"],
        Kind::Lich => [
            "RAISES THE FALLEN",
            "STRIKE IT DOWN AND THE DEAD FALL WITH IT",
        ],
        Kind::Bloater => ["SWOLLEN AND SLOW", "BURSTS IN GAS: STRIKE IT FROM AFAR"],
        Kind::Archer => [
            "STANDS OFF AND SHOOTS",
            "IT DRAWS, THEN LOOSES STRAIGHT: STEP ASIDE",
        ],
        Kind::Wraith => [
            "DRIFTS THROUGH WALLS",
            "FADES AWAY: STRIKE IT WHILE IT SHOWS",
        ],
        Kind::Bog => ["RISES FROM THE WATER", "WADES AS FAST AS IT WALKS"],
        Kind::Grave => [
            "A TALL SHIELD",
            "ITS SHIELD TURNS ALL BUT A SCRATCH: FLANK IT",
        ],
        Kind::Witch => [
            "TOTEMS AND HEX DOLLS",
            "BREAK ITS TOTEMS, AND DASH FROM A DOLL",
        ],
        Kind::Totem => [
            "THE UNDEAD HEAL BY IT",
            "BREAK IT",
        ],
        Kind::King => [
            "THE LICH'S MASTER",
            "BREAK ITS STONES: STAND BY EACH TILL IT CRACKS",
        ],
        Kind::Butcher => [
            "IT CHARGES AT YOU",
            "DASH OUT OF ITS LANE, OR LET IT RUN INTO A WALL",
        ],
        Kind::Regent => [
            "DECREES AND GOLD",
            "LEAVE A MARKED BAND, AND KEEP CLEAR OF ITS GOLD",
        ],
        Kind::Jailer => [
            "IT OPENS THE CELLS",
            "STEP OFF ITS CHAIN'S LINE, OR DASH",
        ],
        Kind::Rider => [
            "GALLOPS THROUGH YOU",
            "DASH ACROSS ITS WAY AS IT COMES, OR LEAD IT INTO A WALL",
        ],
        Kind::Ghoul => [
            "CLIMBS UP TO YOU",
            "A HIT KNOCKS IT OFF ITS CLIMB",
        ],
    }
}

/// The wave the lich rises in: the one after every chapter's of the first
/// act.
pub fn lich_wave(tuning: &Tuning) -> u32 {
    let held: u32 = (0..=crate::chapters::CRYPT)
        .map(|chapter| tuning.chapters.waves_of(chapter))
        .sum();
    held + 1
}

/// The wave the barrow king rises in: the one after every chapter's of the
/// second act, the lich's counted.
pub fn king_wave(tuning: &Tuning) -> u32 {
    let held: u32 = (0..=crate::chapters::BARROW)
        .map(|chapter| tuning.chapters.waves_of(chapter))
        .sum();
    held + 2
}

/// The wave the Mad Regent rises in: Chapter II's palace's last.
pub fn regent_wave(tuning: &Tuning) -> u32 {
    tuning.chapters.square + tuning.chapters.palace
}

/// The wave the Jailer rises in: the one after every chapter's of Chapter II.
pub fn jailer_wave(tuning: &Tuning) -> u32 {
    tuning.chapters.square + tuning.chapters.palace + tuning.chapters.dungeon + 1
}

/// The wave the witch doctor comes in: the fen's last.
pub fn witch_wave(tuning: &Tuning) -> u32 {
    let held: u32 = (0..=crate::chapters::FEN)
        .map(|chapter| tuning.chapters.waves_of(chapter))
        .sum();
    held + 1
}

/// The wave the butcher comes in: the town's last.
/// The wave the first Hollow Rider comes in: the keep's last but one.
pub fn rider_wave(tuning: &Tuning) -> u32 {
    let before: u32 = (0..crate::chapters::KEEP)
        .map(|chapter| tuning.chapters.waves_of(chapter))
        .sum();
    before + tuning.chapters.waves_of(crate::chapters::KEEP).saturating_sub(1).max(1)
}

pub fn butcher_wave(tuning: &Tuning) -> u32 {
    let chapter = crate::butcher::TOWN;
    (0..=chapter).map(|chapter| tuning.chapters.waves_of(chapter)).sum()
}

/// The mark of slot `slot`'s button, as the codex writes it: the window
/// names it for the device in hand.
fn button(slot: usize) -> String {
    BUTTONS[slot % BUTTONS.len()].to_string()
}

/// A spell's own numbers, before any upgrade, a line each.
pub fn spell_numbers(tuning: &Tuning, spell: Spell) -> Vec<String> {
    let spells = &tuning.spells;
    let damage = |damage: u32| format!("DAMAGE {damage}");
    let wait = format!("WAIT {}", seconds(spells.wait_of(spell)));
    let reach = |reach: f32| format!("REACH {}", whole(reach));
    let range = |range: f32| format!("RANGE {}", whole(range));
    let slows =
        |share: f32, steps: u32| format!("SLOWS TO {} FOR {}", percent(share), seconds(steps));
    match spell {
        Spell::Firebolt => vec![damage(spells.firebolt.damage), wait],
        Spell::Frost => {
            let frost = &spells.frost;
            vec![
                damage(frost.damage),
                wait,
                reach(frost.reach),
                range(frost.range),
                slows(frost.slow, frost.slow_steps),
            ]
        }
        Spell::Nova => vec![damage(spells.nova.damage), wait, reach(spells.nova.reach)],
        Spell::Spark => vec![
            damage(spells.spark.damage),
            wait,
            format!("JUMPS TO {} MORE", spells.spark.jumps),
        ],
        Spell::Lance => {
            let lance = &spells.lance;
            vec![
                damage(lance.damage),
                wait,
                format!("GOES THROUGH {}", lance.pierce),
                slows(lance.slow, lance.slow_steps),
            ]
        }
        Spell::Pot => {
            let pot = &spells.pot;
            vec![
                damage(pot.damage),
                wait,
                reach(pot.reach),
                range(pot.range),
                format!("BURNS {}", seconds(pot.burn)),
                format!("FIRE FOR {}", seconds(pot.patch_steps)),
                format!(
                    "FIRE HURTS {} EVERY {}",
                    pot.patch_damage,
                    seconds(pot.patch_every)
                ),
            ]
        }
        Spell::Holy => {
            let holy = &spells.holy;
            vec![
                format!("DAMAGE {} EVERY {}", holy.damage, seconds(holy.patch_every)),
                wait,
                reach(holy.reach),
                format!("LASTS {}", seconds(holy.patch_steps)),
            ]
        }
        Spell::Thunder => {
            let thunder = &spells.thunder;
            vec![
                damage(thunder.damage),
                wait,
                reach(thunder.reach),
                range(thunder.range),
                format!(
                    "STRIKES {} EVERY {}",
                    thunder.strike_damage,
                    seconds(thunder.strike_every)
                ),
                format!("CLOUD LASTS {}", seconds(thunder.cloud_steps)),
            ]
        }
        Spell::Blink => {
            let blink = &spells.blink;
            vec![
                damage(blink.damage),
                wait,
                reach(blink.reach),
                format!("LEAPS {}", whole(blink.range)),
                format!("NO BITES FOR {}", seconds(blink.guard)),
            ]
        }
        Spell::Ward => {
            let ward = &spells.ward;
            let hits = if ward.hits == 1 { "HIT" } else { "HITS" };
            vec![
                format!("SHATTER {}", ward.damage),
                wait,
                format!("BLOCKS {} {hits}", ward.hits),
                format!("LASTS {}", seconds(ward.steps)),
                format!("FRIENDS WITHIN {}", whole(ward.reach)),
                slows(ward.slow, ward.slow_steps),
            ]
        }
        Spell::Spikes => {
            let spikes = &spells.spikes;
            vec![
                damage(spikes.damage),
                wait,
                format!("LINE {}", whole(spikes.length)),
                format!("STUNS {}", seconds(spikes.stun)),
                format!("BRUTES, KNIGHTS {}", percent(spikes.big)),
                "THE LICH IS NOT STUNNED".to_string(),
            ]
        }
        Spell::Chains => {
            let chains = &spells.chains;
            vec![
                damage(chains.damage),
                wait,
                reach(chains.reach),
                range(chains.range),
                format!("HOLDS FOR {}", seconds(chains.hold)),
                "BOSSES ARE NOT HELD".to_string(),
            ]
        }
        Spell::Haste => {
            let haste = &spells.haste;
            let every = haste.every.max(1) as f32;
            vec![
                wait,
                format!("LASTS {}", seconds(haste.steps)),
                format!("FRIENDS WITHIN {}", whole(haste.reach)),
                format!("WALK {} FASTER", percent(haste.speed)),
                format!("WAITS {} FASTER", percent(1.0 / every)),
            ]
        }
        Spell::Gust => {
            let gust = &spells.gust;
            vec![
                damage(gust.damage),
                wait,
                reach(gust.range),
                format!("A SLAM HURTS {}", gust.slam),
                format!("AND STUNS {}", seconds(tuning.zombie.slam.stun)),
                "BOSSES ARE NOT THROWN".to_string(),
            ]
        }
        Spell::Tornado => {
            let tornado = &spells.tornado;
            vec![
                damage(tornado.damage),
                wait,
                reach(tornado.reach),
                range(tornado.range),
                format!("LASTS {}", seconds(tornado.steps)),
                format!("HURTS {} EVERY {}", tornado.tick, seconds(tornado.every)),
                format!("A SLAM HURTS {}", tornado.slam),
            ]
        }
        Spell::Breath => {
            let breath = &spells.breath;
            vec![
                format!("DAMAGE {} EVERY {}", breath.damage, seconds(breath.every)),
                wait,
                reach(breath.range),
                format!("BURNS {}", seconds(breath.burn)),
                format!("BREATHES {} AT MOST", seconds(breath.steps)),
            ]
        }
        Spell::Meteor => {
            let meteor = &spells.meteor;
            vec![
                damage(meteor.damage),
                wait,
                reach(meteor.reach),
                range(meteor.range),
                format!("FALLS IN {}", seconds(meteor.flight)),
                format!("BURNS {}", seconds(meteor.burn)),
                format!("FIRE FOR {}", seconds(meteor.patch_steps)),
                "NO SHIELD TURNS IT".to_string(),
            ]
        }
        Spell::Blizzard => {
            let blizzard = &spells.blizzard;
            vec![
                damage(blizzard.damage),
                wait,
                reach(blizzard.reach),
                format!("FREEZES {}", seconds(blizzard.freeze)),
                format!("BRUTES, KNIGHTS {}", percent(blizzard.big)),
                format!("SNOW FOR {}", seconds(blizzard.snow_steps)),
                slows(blizzard.slow, blizzard.slow_steps),
            ]
        }
        Spell::Tempest => {
            let tempest = &spells.tempest;
            vec![
                format!("STRIKES {} EVERY {}", tempest.damage, seconds(tempest.every)),
                wait,
                reach(tempest.reach),
                range(tempest.range),
                format!("LASTS {}", seconds(tempest.steps)),
            ]
        }
        Spell::Rift => {
            let rift = &spells.rift;
            vec![
                damage(rift.damage),
                wait,
                format!("DRAGS IN FROM {}", whole(rift.pull_reach)),
                range(rift.range),
                format!("FOR {}, {} EVERY {}", seconds(rift.steps), rift.tick, seconds(rift.every)),
            ]
        }
        Spell::Quake => {
            let quake = &spells.quake;
            vec![
                damage(quake.damage),
                wait,
                reach(quake.reach),
                format!("STUNS {}", seconds(quake.stun)),
                format!("BRUTES, KNIGHTS {}", percent(quake.big)),
                "THE LICH IS NOT STUNNED".to_string(),
            ]
        }
    }
}

/// What one rank of an upgrade adds, from its `each`.
pub fn upgrade_rank(tuning: &Tuning, upgrade: Upgrade) -> String {
    let each = tuning.upgrades.of(upgrade).each;
    match upgrade {
        Upgrade::Power => format!("+{} DAMAGE A RANK", percent(each)),
        Upgrade::QuickHands => format!("-{} WAIT A RANK", percent(each)),
        Upgrade::Reach => format!("+{} REACH A RANK", percent(each)),
        Upgrade::Twin => format!(
            "+{}, EACH {} WEAKER",
            whole(each),
            percent(tuning.spells.twin_less)
        ),
        Upgrade::Pierce => format!("THROUGH +{} A RANK", whole(each)),
        Upgrade::Burning => format!("BURNS +{} A RANK", seconds(whole(each))),
        Upgrade::DeepChill => format!("SLOWS {} MORE A RANK", percent(each)),
        Upgrade::Arc => format!("JUMPS TO +{} A RANK", whole(each)),
        Upgrade::Force => format!(
            "+{} THROW, SLAMS FOR {}",
            percent(each),
            tuning.zombie.slam.force
        ),
        Upgrade::Burst => format!("{} OF DAMAGE A RANK", percent(each)),
        Upgrade::Rime => {
            let steps = tuning.spells.frost.rime_steps as f32 * each;
            format!("ICE FOR {} A RANK", seconds(whole(steps)))
        }
        Upgrade::Pull => format!("PULLS {} FARTHER A RANK", percent(each)),
        Upgrade::Tremor => format!("STUNS {} LONGER A RANK", percent(each)),
        Upgrade::Slam => format!("+{} THROW AND SLAM", percent(each)),
    }
}

/// The spells an upgrade fits, in words worked from [`Upgrade::fits`]: every
/// spell, the spells of some shapes or glows, one spell, or their names.
pub fn fits_says(upgrade: Upgrade) -> String {
    let fits = |spell: &Spell| upgrade.fits(*spell);
    let fitting: Vec<Spell> = Spell::ALL.into_iter().filter(fits).collect();
    if fitting.len() == Spell::ALL.len() {
        return "EVERY SPELL".to_string();
    }
    if let [only] = fitting[..] {
        return format!("{} ONLY", only.name());
    }
    // All but one: the one named.
    if let [but] = Spell::ALL
        .into_iter()
        .filter(|spell| !fits(spell))
        .collect::<Vec<_>>()[..]
    {
        return format!("EVERY SPELL BUT {}", but.name());
    }
    let shapes: Vec<Shape> = Shape::ALL
        .into_iter()
        .filter(|shape| fitting.iter().any(|spell| spell.shape() == *shape))
        .collect();
    if Spell::ALL
        .iter()
        .all(|spell| fits(spell) == shapes.contains(&spell.shape()))
    {
        let names: Vec<&str> = shapes.into_iter().map(shape_name).collect();
        return format!("{} SPELLS", listed(&names));
    }
    let glows: Vec<Glow> = Glow::ALL
        .into_iter()
        .filter(|glow| fitting.iter().any(|spell| spell.glow() == *glow))
        .collect();
    if Spell::ALL
        .iter()
        .all(|spell| fits(spell) == glows.contains(&spell.glow()))
    {
        let names: Vec<&str> = glows.into_iter().map(glow_name).collect();
        return format!("{} SPELLS", listed(&names));
    }
    let names: Vec<&str> = fitting.into_iter().map(Spell::name).collect();
    names.join(", ")
}

/// Names as a list in words: `A`, `A AND B`, `A, B AND C`.
fn listed(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [only] => only.to_string(),
        [first @ .., last] => format!("{} AND {last}", first.join(", ")),
    }
}

/// What one rank of a boon adds, from its `each`.
pub fn boon_rank(tuning: &Tuning, boon: Boon) -> String {
    let each = tuning.upgrades.of_boon(boon).each;
    match boon {
        Boon::Heart => format!("+{} HEART A RANK", whole(each)),
        Boon::SwiftFeet => format!("+{} WALK A RANK", percent(each)),
        Boon::SteadyHands => format!("-{} TIME A RANK", percent(each)),
    }
}

/// A row of a page's list for seat `seat`: its name, its color, and whether
/// the seat holds it.
pub fn entry(world: &World, seat: usize, page: Page, row: usize) -> (&'static str, Color, bool) {
    let own = &world.seats[seat];
    let lit = |held: bool| if held { BONE } else { DIM };
    match page {
        Page::Spells => {
            let spell = Spell::ALL[row % Spell::ALL.len()];
            let held = own.slots[..own.open()].iter().any(|slot| slot.spell == spell);
            (spell.name(), fx::colors_of(spell)[2], held)
        }
        Page::Ultimates => {
            let spell = Spell::ULTIMATES[row % Spell::ULTIMATES.len()];
            (spell.name(), fx::colors_of(spell)[2], own.ultimate == Some(spell))
        }
        Page::Upgrades => {
            let upgrade = Upgrade::ALL[row % Upgrade::ALL.len()];
            let held = own.slots[..own.open()].iter().any(|slot| slot.rank(upgrade) > 0);
            (upgrade.name(), lit(held), held)
        }
        Page::Boons => {
            let boon = Boon::ALL[row % Boon::ALL.len()];
            let held = own.boons[boon.index()] > 0;
            (boon.name(), lit(held), held)
        }
        Page::Undead => {
            let kind = KINDS[row % KINDS.len()];
            let color = if kind.boss() { LICH } else { UNDEAD };
            (kind_name(kind), color, false)
        }
        Page::Aim => {
            let reticle = Reticle::ALL[row % Reticle::ALL.len()];
            let held = own.reticle == reticle;
            (reticle.name(), lit(held), held)
        }
    }
}

/// What row `row` of `page` says to seat `seat`, a line each, with what the
/// seat holds of it.
pub fn detail(world: &World, seat: usize, page: Page, row: usize) -> Vec<Line> {
    match page {
        Page::Spells => spell_lines(world, seat, Spell::ALL[row % Spell::ALL.len()]),
        Page::Ultimates => ultimate_lines(world, Spell::ULTIMATES[row % Spell::ULTIMATES.len()]),
        Page::Upgrades => upgrade_lines(world, seat, Upgrade::ALL[row % Upgrade::ALL.len()]),
        Page::Boons => boon_lines(world, seat, Boon::ALL[row % Boon::ALL.len()]),
        Page::Undead => kind_lines(world, KINDS[row % KINDS.len()]),
        Page::Aim => aim_lines(world, seat, Reticle::ALL[row % Reticle::ALL.len()]),
    }
}

fn aim_lines(world: &World, seat: usize, reticle: Reticle) -> Vec<Line> {
    let mut lines = vec![Line::of(reticle.name(), BONE)];
    wrapped(&mut lines, reticle.says(), SOFT);
    lines.push(Line::of("THE MARK YOU AIM WITH.", BONE));
    lines.push(Line::of("CHOOSE A ROW TO TAKE IT:", BONE));
    lines.push(Line::of("YOURS ALONE, AND KEPT.", BONE));
    if world.seats[seat].reticle == reticle {
        lines.push(Line::of("YOU AIM WITH IT", SOFT));
    }
    lines
}

fn spell_lines(world: &World, seat: usize, spell: Spell) -> Vec<Line> {
    let tuning = &world.tuning;
    let held = (world.seats[seat].slots[..world.seats[seat].open()].iter()).position(|slot| slot.spell == spell);
    let mut lines = Vec::new();
    wrapped(&mut lines, &spell.says().join(" "), SOFT);
    for numbers in packed(&spell_numbers(tuning, spell)) {
        lines.push(Line::of(numbers, BONE));
    }
    // The upgrades that fit it, each with the ranks the seat holds of it.
    let fits: Vec<String> = Upgrade::ALL
        .into_iter()
        .filter(|upgrade| upgrade.fits(spell))
        .map(|upgrade| {
            let rank = held.map_or(0, |slot| world.seats[seat].slots[slot].rank(upgrade));
            // A name of two words keeps them together where the line turns.
            let name = upgrade.name().replace(' ', "\u{1}");
            if rank > 0 {
                format!("{name}\u{1}{rank}")
            } else {
                name
            }
        })
        .collect();
    let fits = format!("{FITS} {}", fits.join(", "));
    for (index, line) in wrap(&fits, DETAIL_COLS).into_iter().enumerate() {
        let line = line.replace('\u{1}', " ");
        lines.push(match line.strip_prefix(FITS) {
            Some(rest) if index == 0 => Line::of(FITS, DIM).then(rest, BONE),
            _ => Line::of(line, BONE),
        });
    }
    lines
}

/// The word before the upgrades that fit a spell.
const FITS: &str = "FITS";

/// What an ultimate says: what it does, its numbers, and when it is had.
fn ultimate_lines(world: &World, spell: Spell) -> Vec<Line> {
    let mut lines = Vec::new();
    wrapped(&mut lines, &spell.says().join(" "), SOFT);
    for numbers in packed(&spell_numbers(&world.tuning, spell)) {
        lines.push(Line::of(numbers, BONE));
    }
    // Chosen at the farm's end; its two masteries, one chosen when the
    // butcher falls.
    let masteries: Vec<&str> = crate::Mastery::of(spell)
        .into_iter()
        .map(crate::Mastery::name)
        .collect();
    if !masteries.is_empty() {
        lines.push(Line::of("FARM, THEN AT THE BUTCHER", DIM));
        lines.push(Line::of(masteries.join(" OR "), fx::colors_of(spell)[2]));
    }
    lines
}

fn upgrade_lines(world: &World, seat: usize, upgrade: Upgrade) -> Vec<Line> {
    let tuning = &world.tuning;
    let most = tuning.upgrades.of(upgrade).most;
    let mut lines = vec![Line::of(upgrade.name(), BONE)];
    wrapped(&mut lines, &upgrade.says().join(" "), SOFT);
    lines.push(Line::of(upgrade_rank(tuning, upgrade), BONE));
    lines.push(Line::of(format!("UP TO {most} RANKS A SPELL"), BONE));
    wrapped(&mut lines, &format!("FITS {}", fits_says(upgrade)), BONE);
    if upgrade.own() {
        let from = tuning.picks.own_from;
        let dealt = format!("DEALT ONCE ITS SLOT HOLDS {from} RANKS");
        wrapped(&mut lines, &dealt, SOFT);
    }
    lines.push(Line::of("YOUR SPELLS", DIM));
    let mut any = false;
    for (index, slot) in world.seats[seat].slots[..world.seats[seat].open()].iter().enumerate() {
        if !upgrade.fits(slot.spell) {
            continue;
        }
        any = true;
        let line = format!(
            "{} {} {}/{most}",
            button(index),
            slot.spell.name(),
            slot.rank(upgrade)
        );
        lines.push(Line::of(line, fx::colors_of(slot.spell)[2]));
    }
    if !any {
        lines.push(Line::of("NONE OF YOURS TAKE IT", DIM));
    }
    lines
}

fn boon_lines(world: &World, seat: usize, boon: Boon) -> Vec<Line> {
    let tuning = &world.tuning;
    let own = &world.seats[seat];
    let most = tuning.upgrades.of_boon(boon).most;
    let mut lines = vec![Line::of(boon.name(), BONE)];
    wrapped(&mut lines, &boon.says().join(" "), SOFT);
    lines.push(Line::of(boon_rank(tuning, boon), BONE));
    lines.push(Line::of(format!("UP TO {most} RANKS"), BONE));
    let held = own.boons[boon.index()];
    lines.push(Line::of(format!("YOU HOLD {held} OF {most}"), SOFT));
    let yours = match boon {
        Boon::Heart => format!("YOUR HEARTS: {}", own.hearts_most(tuning, world.chapter)),
        Boon::SwiftFeet => format!("YOUR WALK: {}", percent(own.walk_share(tuning))),
        Boon::SteadyHands => {
            format!("YOU STAND ONE UP IN {}", seconds(own.revive_steps(tuning)))
        }
    };
    lines.push(Line::of(yours, BONE));
    lines
}

fn kind_lines(world: &World, kind: Kind) -> Vec<Line> {
    let tuning = &world.tuning;
    let zombie = &tuning.zombie;
    let own = zombie.of(kind);
    let from = match kind {
        Kind::Lich => lich_wave(tuning),
        Kind::Butcher => butcher_wave(tuning),
        Kind::Witch | Kind::Totem => witch_wave(tuning),
        Kind::King => king_wave(tuning),
        Kind::Regent => regent_wave(tuning),
        Kind::Jailer => jailer_wave(tuning),
        Kind::Rider => rider_wave(tuning),
        _ => own.map_or(1, |own| own.from),
    };
    let wave = world.waves.wave.max(from).max(1);
    let color = if kind.boss() { LICH } else { UNDEAD };
    let [what, how] = kind_says(kind);
    let mut lines = vec![Line::of(kind_name(kind), color), Line::of(what, SOFT)];
    wrapped(&mut lines, how, SOFT);
    // Its health in the wave it first comes in, or this one if it has come.
    let health = match kind {
        Kind::Lich => lich::health_in(world, wave),
        Kind::Butcher => crate::butcher::health_in(world, wave),
        Kind::Witch | Kind::King | Kind::Regent | Kind::Jailer => {
            crate::butcher::boss_health(world, kind, wave)
        }
        _ => waves::health_of(tuning, wave, kind),
    };
    let health = format!("HEALTH {health} IN WAVE {wave}");
    lines.push(Line::of(health, BONE));
    let speed = own.map_or(zombie.speed, |own| own.speed);
    let walks = format!("WALKS {}, YOU {}", whole(speed), whole(tuning.wizard.speed));
    lines.push(Line::of(walks, BONE));
    let bites = format!("BITES EVERY {}", seconds(zombie.bite_wait));
    lines.push(Line::of(bites, BONE));
    match (kind, own) {
        (Kind::Lich, _) => {
            let cast = &zombie.cast;
            lines.push(Line::of("RISES IN THE LAST WAVE", BONE));
            let casts = format!("CASTS EVERY {}", seconds(cast.wait));
            lines.push(Line::of(casts, BONE));
            let raises = format!(
                "RAISES {} DEAD EVERY {}",
                cast.raise,
                seconds(cast.raise_wait)
            );
            lines.push(Line::of(raises, BONE));
        }
        (Kind::Witch, _) => {
            let craft = &zombie.witchcraft;
            lines.push(Line::of("ENDS THE FEN", BONE));
            let totems = format!("A TOTEM EVERY {}", seconds(craft.totem_every));
            lines.push(Line::of(totems, BONE));
            let dolls = format!("A DOLL EVERY {}", seconds(craft.doll_every));
            lines.push(Line::of(dolls, BONE));
        }
        (Kind::King, _) => {
            let reign = &zombie.kingship;
            lines.push(Line::of("ENDS THE RUN", BONE));
            let sweeps = format!("SWEEPS WITHIN {}", whole(reign.sweep_reach));
            lines.push(Line::of(sweeps, BONE));
            let armor = format!("UNBROKEN, {} GETS IN", percent(reign.armored));
            lines.push(Line::of(armor, BONE));
        }
        (Kind::Regent, _) => {
            let regency = &zombie.regency;
            lines.push(Line::of("ENDS THE PALACE", BONE));
            let decrees = format!("A DECREE EVERY {}", seconds(regency.decree_every));
            lines.push(Line::of(decrees, BONE));
            let gold = format!("GOLD EVERY {}", seconds(regency.gold_every));
            lines.push(Line::of(gold, BONE));
        }
        (Kind::Jailer, _) => {
            let jail = &zombie.jail;
            lines.push(Line::of("ENDS CHAPTER II", BONE));
            let keys = format!("OPENS {} CELLS EVERY {}", jail.keys_cells, seconds(jail.keys_every));
            lines.push(Line::of(keys, BONE));
            let flood = format!("FLOODS AT {} HEALTH", percent(jail.flood_at));
            lines.push(Line::of(flood, BONE));
        }
        (Kind::Rider, _) => {
            let riding = &zombie.riding;
            lines.push(Line::of("THE KEEP'S LAST TWO WAVES", BONE));
            let gallops = format!(
                "GALLOPS {}, WITHIN {}",
                whole(riding.gallop_speed),
                whole(riding.reach)
            );
            lines.push(Line::of(gallops, BONE));
            let foot = format!("ON FOOT, A KNIGHT OF {}", percent(riding.foot_health));
            lines.push(Line::of(foot, BONE));
        }
        (Kind::Butcher, _) => {
            let charge = &zombie.charge;
            lines.push(Line::of("ENDS THE TOWN", BONE));
            let charges = format!("CHARGES EVERY {}", seconds(charge.wait + charge.windup));
            lines.push(Line::of(charges, BONE));
            let slams = format!("SLAMS WITHIN {}", whole(charge.slam_near));
            lines.push(Line::of(slams, BONE));
        }
        (_, Some(own)) => {
            lines.push(Line::of(format!("FROM WAVE {}", own.from), BONE));
            let share = format!("UP TO {} OF A WAVE", percent(own.most));
            lines.push(Line::of(share, BONE));
        }
        (_, None) => lines.push(Line::of("FROM WAVE 1", BONE)),
    }
    match kind {
        Kind::Spitter => {
            let spit = &zombie.spit;
            let spits = format!(
                "SPITS EVERY {}, FROM {}",
                seconds(spit.wait),
                whole(spit.range)
            );
            lines.push(Line::of(spits, BONE));
        }
        Kind::Knight => {
            let through = format!("A HIT ON ITS FRONT: {}", percent(zombie.armor.share));
            lines.push(Line::of(through, BONE));
        }
        Kind::Grave => {
            let through = format!("A HIT ON ITS SHIELD: {}", percent(zombie.shield_share));
            lines.push(Line::of(through, BONE));
        }
        Kind::Bloater => {
            let gas = &zombie.gas;
            lines.push(Line::of(format!("ITS GAS LASTS {}", seconds(gas.life)), BONE));
        }
        Kind::Archer => {
            let bow = &zombie.bow;
            let looses = format!("LOOSES EVERY {}", seconds(bow.wait + bow.draw));
            lines.push(Line::of(looses, BONE));
        }
        Kind::Wraith => {
            let fade = &zombie.fade;
            let shows = format!(
                "SHOWS {}, FADES {}",
                seconds(fade.shown),
                seconds(fade.hidden)
            );
            lines.push(Line::of(shows, BONE));
        }
        _ => {}
    }
    lines
}

/// The codex on seat `seat`'s picture: the tabs, the page's list with the
/// chosen row lit and what the seat holds marked, and what that row says.
pub fn draw(world: &World, seat: usize, d: &mut DrawList) {
    let codex = world.seats[seat].codex;
    let page = codex.page;
    let chosen = usize::from(codex.row).min(page.rows() - 1);
    if page.spell(0).is_some() {
        // All of the panel but the stage, which the frame under it shows.
        let (left, right) = (STAGE.x - PANEL.x, PANEL.right() - STAGE.right());
        for part in [
            Rect::new(PANEL.x, PANEL.y, PANEL.w, STAGE.y - PANEL.y),
            Rect::new(PANEL.x, STAGE.y, left, STAGE.h),
            Rect::new(STAGE.right(), STAGE.y, right, STAGE.h),
            Rect::new(
                PANEL.x,
                STAGE.bottom(),
                PANEL.w,
                PANEL.bottom() - STAGE.bottom(),
            ),
        ] {
            d.rect(part, INK).tag("codex", 0);
        }
    } else {
        d.rect(PANEL, INK).tag("codex", 0);
    }
    for &tab in codex.pages() {
        let at = tab_rect(tab);
        let index = tab.index() as u32;
        let on = tab == page;
        if on {
            d.rect(at, HEART_GONE).tag("codex_tab", index);
        }
        d.text(
            vec2(at.x + 1.0, at.y + 2.0),
            tab.name(),
            if on { BONE } else { SOFT },
        )
        .tag("codex_tab", index);
    }
    d.rect(Rect::new(2.0, 25.0, 316.0, 1.0), HEART_GONE)
        .tag("codex", 1);
    d.rect(Rect::new(109.0, LIST_Y, 1.0, 140.0), HEART_GONE)
        .tag("codex", 1);

    for row in 0..page.rows() {
        let at = row_rect(page, row);
        let (name, color, held) = entry(world, seat, page, row);
        if row == chosen {
            d.rect(at, HEART_GONE).tag("codex_row", row as u32);
        }
        if held {
            d.rect(Rect::new(at.x + 1.0, at.y + at.h / 2.0 - 3.0, 2.0, 6.0), color)
                .tag("codex_held", row as u32);
        }
        // A name not held is dim, which the chosen row's band would hide.
        let color = if row == chosen && color == DIM {
            BONE
        } else {
            color
        };
        d.text(vec2(at.x + 6.0, at.y + 1.0), name, color)
            .tag("codex_row", row as u32);
    }

    for (index, line) in detail(world, seat, page, chosen).iter().enumerate() {
        let mut x = detail_at(page).x;
        let y = detail_at(page).y + ROW_H * index as f32;
        for (text, color) in &line.parts {
            d.text(vec2(x, y), text.clone(), *color)
                .tag("codex_line", index as u32);
            x += 8.0 * crate::controls::shown_len(text) as f32;
        }
    }

    // Over the stage, a spell's shape and glow and the button it is held on;
    // beside the first lines of the undead's page, the zombie itself.
    match page {
        Page::Spells | Page::Ultimates => {
            let spell = page.spell(chosen).unwrap_or(Spell::Firebolt);
            let glow = fx::colors_of(spell);
            let frame = Rect::new(STAGE.x - 1.0, STAGE.y - 1.0, STAGE.w + 2.0, STAGE.h + 2.0);
            d.rect_outline(frame, glow[0]).tag("codex_stage", 0);
            let (kind, held) = stage_caption(world, seat, spell);
            let mut caption = |x: f32, text: String, color: Color| {
                let at = vec2(x, STAGE.y + 2.0);
                d.text(at + vec2(1.0, 1.0), text.clone(), INK)
                    .tag("codex_stage", 1);
                d.text(at, text, color).tag("codex_stage", 1);
            };
            caption(STAGE.x + 3.0, kind, glow[2]);
            if let Some(held) = held {
                let x = STAGE.right() - 3.0 - 8.0 * crate::controls::shown_len(&held) as f32;
                caption(x, held, BONE);
            }
        }
        Page::Undead => {
            // On a patch of dusk, which a figure shaded for the dark shows on.
            let kind = KINDS[chosen];
            d.rect(Rect::new(293.0, 28.0, 22.0, 22.0), HEART_GONE)
                .tag("codex_icon", 1);
            d.sprite(kind.sprite(), vec2(304.0, 48.0))
                .frame((world.tick / kind.shamble()) % 2)
                .tag("codex_icon", 0);
        }
        Page::Aim => {
            // The chosen mark, large enough to see, on a patch of dusk.
            let reticle = Reticle::ALL[chosen % Reticle::ALL.len()];
            // Under the page's lines, which run the panel's width.
            let patch = Rect::new(DETAIL_AT.x, 100.0, 44.0, 44.0);
            d.rect(patch, HEART_GONE).tag("codex_icon", 1);
            let color = crate::view::ROBE_COLORS[seat.min(SEATS - 1)];
            reticle.draw(d, patch.center(), color, ("codex_icon", 0));
        }
        Page::Upgrades | Page::Boons => {}
    }
}

/// The bar of keys while the codex is open.
pub fn hints() -> Vec<Hint> {
    vec![
        Hint::key(crate::controls::CODEX_MARK, "close"),
        Hint::key("WASD", "browse"),
        Hint::key(BUTTONS[0], "choose"),
    ]
}

/// The tab or row under `pointer`, for the view to light from the mouse as it
/// is.
pub fn lit(world: &World, seat: usize, pointer: Option<(i32, i32)>) -> Option<Rect> {
    let codex = world.seats[seat].codex;
    let page = codex.page;
    tab_at(pointer, codex.pages())
        .map(tab_rect)
        .or_else(|| row_at(pointer, page).map(|row| row_rect(page, row)))
}
