//! The codex: every spell, upgrade, boon and kind of undead with its numbers,
//! on a seat's own picture while its player reads.
//!
//! `start` opens and shuts it. It is the seat's own: the match goes on for
//! the others, and for the reader too, whose wizard stands where it is and
//! casts nothing. A hit on that wizard shuts it. Its pages are a list on the
//! left and what the chosen row says on the right; left and right turn the
//! page, up and down choose a row, and the left mouse button on a tab or a row
//! goes there.
//!
//! Every number is read from the tuning when the page is drawn, so a page is
//! never behind `tuning.toml`. A spell's numbers are its own, before any
//! upgrade: the ranks a seat holds are listed under them.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::picks::{Boon, Upgrade};
use crate::spells::{BUTTONS, Glow, Shape, Spell};
use crate::view::{BONE, DIM, HEART_GONE, INK, LICH};
use crate::{Kind, SEATS, Tuning, World, fx, lich, waves};

/// A page of the codex.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    #[default]
    Spells,
    Upgrades,
    Boons,
    Undead,
}

impl Page {
    pub const ALL: [Page; 4] = [Page::Spells, Page::Upgrades, Page::Boons, Page::Undead];

    /// Its place among the pages.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Its name on its tab.
    pub fn name(self) -> &'static str {
        match self {
            Page::Spells => "SPELLS",
            Page::Upgrades => "UPGRADES",
            Page::Boons => "BOONS",
            Page::Undead => "UNDEAD",
        }
    }

    /// The rows of its list.
    pub fn rows(self) -> usize {
        match self {
            Page::Spells => Spell::ALL.len(),
            Page::Upgrades => Upgrade::ALL.len(),
            Page::Boons => Boon::ALL.len(),
            Page::Undead => KINDS.len(),
        }
    }
}

/// The undead in the order the codex lists them: those of the gates as they
/// first come in, then the lich.
pub const KINDS: [Kind; 6] = [
    Kind::Walker,
    Kind::Runner,
    Kind::Brute,
    Kind::Spitter,
    Kind::Knight,
    Kind::Lich,
];

/// A seat's codex: whether it is open, and the page and row it is on, which
/// it comes back to when opened again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Codex {
    pub open: bool,
    pub page: Page,
    pub row: u8,
}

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

/// The columns of the first two lines, which a spell's orb or a zombie's
/// figure stands beside.
pub const BESIDE_COLS: usize = 21;

/// The green of the undead's names.
pub const UNDEAD: Color = Color::hex(0x9ac060);

/// The color of a line that says what a thing is, between a name's and a
/// heading's.
pub const SOFT: Color = Color::hex(0x9490b4);

/// The tab of `page`, in canvas pixels. The step reads it for the click and
/// the view for the picture, as a card's panels are.
pub fn tab_rect(page: Page) -> Rect {
    let width = |page: Page| 8.0 * page.name().len() as f32 + 8.0;
    let before: f32 = Page::ALL[..page.index()]
        .iter()
        .map(|other| width(*other) + 4.0)
        .sum();
    Rect::new(2.0 + before, 13.0, width(page), 11.0)
}

/// Row `row` of the list.
pub fn row_rect(row: usize) -> Rect {
    Rect::new(2.0, LIST_Y + ROW_H * row as f32, 104.0, ROW_H)
}

/// The tab under `pointer`.
pub fn tab_at(pointer: Option<(i32, i32)>) -> Option<Page> {
    let (x, y) = pointer?;
    let at = vec2(x as f32, y as f32);
    Page::ALL
        .into_iter()
        .find(|page| tab_rect(*page).contains(at))
}

/// The row of `page`'s list under `pointer`.
pub fn row_at(pointer: Option<(i32, i32)>, page: Page) -> Option<usize> {
    let (x, y) = pointer?;
    let at = vec2(x as f32, y as f32);
    (0..page.rows()).find(|row| row_rect(*row).contains(at))
}

/// Whether seat `seat`'s codex is on its picture now.
pub fn open(world: &World, seat: usize) -> bool {
    let slot = &world.seats[seat];
    slot.here && slot.codex.open
}

/// Every seat that is here opens or shuts its codex with a press of `start`,
/// and reads it while it is open. A press is a button down this step that was
/// not the last.
pub fn step(world: &mut World, held: &[Input; SEATS]) {
    for (seat, input) in held.iter().enumerate() {
        let prev = world.prev[seat];
        let slot = &mut world.seats[seat];
        // A seat just come in pressed nothing: what it holds was held before.
        if !slot.here || prev.away {
            continue;
        }
        let pressed = input.newly_pressed(&prev);
        let codex = &mut slot.codex;
        if pressed.start {
            codex.open = !codex.open;
            continue;
        }
        if !codex.open {
            continue;
        }
        let pages = Page::ALL.len();
        let turn = |codex: &mut Codex, page: Page| {
            if codex.page != page {
                codex.page = page;
                codex.row = 0;
            }
        };
        if pressed.right {
            let next = Page::ALL[(codex.page.index() + 1) % pages];
            turn(codex, next);
        } else if pressed.left {
            let next = Page::ALL[(codex.page.index() + pages - 1) % pages];
            turn(codex, next);
        }
        let rows = codex.page.rows();
        let row = usize::from(codex.row).min(rows - 1);
        if pressed.down {
            codex.row = ((row + 1) % rows) as u8;
        } else if pressed.up {
            codex.row = ((row + rows - 1) % rows) as u8;
        }
        if pressed.mouse_left {
            if let Some(page) = tab_at(input.pointer) {
                turn(codex, page);
            } else if let Some(row) = row_at(input.pointer, codex.page) {
                codex.row = row as u8;
            }
        }
    }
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

    /// Its width in glyphs.
    pub fn width(&self) -> usize {
        self.parts.iter().map(|(text, _)| text.len()).sum()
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
    }
}

pub fn glow_name(glow: Glow) -> &'static str {
    match glow {
        Glow::Fire => "FIRE",
        Glow::Frost => "FROST",
        Glow::Storm => "STORM",
        Glow::Arcane => "ARCANE",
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
    }
}

/// What a kind is, in a line beside its figure, and what to do about it.
fn kind_says(kind: Kind) -> [&'static str; 2] {
    match kind {
        Kind::Walker => ["SLOW, AND MANY", "WALKS AT WHO IS NEAREST"],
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
    }
}

/// The wave the lich rises in: the one after every chapter's.
pub fn lich_wave(tuning: &Tuning) -> u32 {
    let chapters = crate::chapters::CHAPTERS.len() as u32;
    let held: u32 = (0..chapters)
        .map(|chapter| tuning.chapters.waves_of(chapter))
        .sum();
    held + 1
}

/// The name of slot `slot`'s button, as the codex writes it.
fn button(slot: usize) -> String {
    BUTTONS[slot % BUTTONS.len()].to_uppercase()
}

/// A spell's own numbers, before any upgrade, a line each.
pub fn spell_numbers(tuning: &Tuning, spell: Spell) -> Vec<String> {
    let spells = &tuning.spells;
    let damage = |damage: u32| format!("DAMAGE {damage}");
    let wait = format!("WAIT {}", seconds(spells.wait_of(spell)));
    let lands = |reach: f32, range: f32| format!("REACH {}, RANGE {}", whole(reach), whole(range));
    let slows =
        |share: f32, steps: u32| format!("SLOWS TO {} FOR {}", percent(share), seconds(steps));
    match spell {
        Spell::Firebolt => vec![damage(spells.firebolt.damage), wait],
        Spell::Frost => {
            let frost = &spells.frost;
            vec![
                damage(frost.damage),
                wait,
                lands(frost.reach, frost.range),
                slows(frost.slow, frost.slow_steps),
            ]
        }
        Spell::Nova => vec![
            damage(spells.nova.damage),
            wait,
            format!("REACH {}", whole(spells.nova.reach)),
        ],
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
                lands(pot.reach, pot.range),
                format!("WHAT IT HURTS BURNS {}", seconds(pot.burn)),
                format!(
                    "ITS FIRE: {} EVERY {}",
                    pot.patch_damage,
                    seconds(pot.patch_every)
                ),
                format!("ITS FIRE LASTS {}", seconds(pot.patch_steps)),
            ]
        }
        Spell::Holy => {
            let holy = &spells.holy;
            vec![
                format!("DAMAGE {} EVERY {}", holy.damage, seconds(holy.patch_every)),
                wait,
                format!("REACH {}", whole(holy.reach)),
                format!("LASTS {}", seconds(holy.patch_steps)),
            ]
        }
        Spell::Thunder => {
            let thunder = &spells.thunder;
            vec![
                damage(thunder.damage),
                wait,
                lands(thunder.reach, thunder.range),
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
                format!("REACH {}, LEAPS {}", whole(blink.reach), whole(blink.range)),
                format!("NO BITES FOR {}", seconds(blink.guard)),
            ]
        }
        Spell::Ward => {
            let ward = &spells.ward;
            vec![
                format!("SHATTERS FOR {}", ward.damage),
                wait,
                format!("TAKES HITS: {}", ward.hits),
                format!("LASTS {}", seconds(ward.steps)),
                format!("FRIENDS WITHIN {}", whole(ward.reach)),
                slows(ward.slow, ward.slow_steps),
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
        Upgrade::Twin => format!("+{} AT ONCE A RANK", whole(each)),
        Upgrade::Pierce => format!("THROUGH +{} A RANK", whole(each)),
        Upgrade::Burning => format!("BURNS +{} A RANK", seconds(whole(each))),
        Upgrade::DeepChill => format!("SLOWS {} MORE A RANK", percent(each)),
        Upgrade::Arc => format!("JUMPS TO +{} A RANK", whole(each)),
        Upgrade::Force => format!("+{} THROW A RANK", percent(each)),
        Upgrade::Burst => format!("{} OF DAMAGE A RANK", percent(each)),
        Upgrade::Rime => {
            let steps = tuning.spells.frost.rime_steps as f32 * each;
            format!("ICE FOR {} A RANK", seconds(whole(steps)))
        }
        Upgrade::Pull => format!("PULLS {} FARTHER A RANK", percent(each)),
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
    let shapes: Vec<Shape> = [Shape::Fired, Shape::Lobbed, Shape::Blast]
        .into_iter()
        .filter(|shape| fitting.iter().any(|spell| spell.shape() == *shape))
        .collect();
    if Spell::ALL
        .iter()
        .all(|spell| fits(spell) == shapes.contains(&spell.shape()))
    {
        let names: Vec<&str> = shapes.into_iter().map(shape_name).collect();
        return format!("{} SPELLS", names.join(" AND "));
    }
    let glows: Vec<Glow> = [Glow::Fire, Glow::Frost, Glow::Storm, Glow::Arcane]
        .into_iter()
        .filter(|glow| fitting.iter().any(|spell| spell.glow() == *glow))
        .collect();
    if Spell::ALL
        .iter()
        .all(|spell| fits(spell) == glows.contains(&spell.glow()))
    {
        let names: Vec<&str> = glows.into_iter().map(glow_name).collect();
        return format!("{} SPELLS", names.join(" AND "));
    }
    let names: Vec<&str> = fitting.into_iter().map(Spell::name).collect();
    names.join(", ")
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
            let held = own.slots.iter().any(|slot| slot.spell == spell);
            (spell.name(), fx::colors_of(spell)[2], held)
        }
        Page::Upgrades => {
            let upgrade = Upgrade::ALL[row % Upgrade::ALL.len()];
            let held = own.slots.iter().any(|slot| slot.rank(upgrade) > 0);
            (upgrade.name(), lit(held), held)
        }
        Page::Boons => {
            let boon = Boon::ALL[row % Boon::ALL.len()];
            let held = own.boons[boon.index()] > 0;
            (boon.name(), lit(held), held)
        }
        Page::Undead => {
            let kind = KINDS[row % KINDS.len()];
            let color = if kind == Kind::Lich { LICH } else { UNDEAD };
            (kind_name(kind), color, false)
        }
    }
}

/// What row `row` of `page` says to seat `seat`, a line each, with what the
/// seat holds of it.
pub fn detail(world: &World, seat: usize, page: Page, row: usize) -> Vec<Line> {
    match page {
        Page::Spells => spell_lines(world, seat, Spell::ALL[row % Spell::ALL.len()]),
        Page::Upgrades => upgrade_lines(world, seat, Upgrade::ALL[row % Upgrade::ALL.len()]),
        Page::Boons => boon_lines(world, seat, Boon::ALL[row % Boon::ALL.len()]),
        Page::Undead => kind_lines(world, KINDS[row % KINDS.len()]),
    }
}

fn spell_lines(world: &World, seat: usize, spell: Spell) -> Vec<Line> {
    let tuning = &world.tuning;
    let glow = fx::colors_of(spell);
    let held = (world.seats[seat].slots.iter()).position(|slot| slot.spell == spell);
    let mut name = Line::of(spell.name(), glow[2]);
    if let Some(slot) = held {
        name = name.then(format!("  ON {}", button(slot)), BONE);
    }
    let kind = format!("{}, {}", shape_name(spell.shape()), glow_name(spell.glow()));
    let mut lines = vec![name, Line::of(kind, SOFT)];
    wrapped(&mut lines, &spell.says().join(" "), SOFT);
    for number in spell_numbers(tuning, spell) {
        lines.push(Line::of(number, BONE));
    }
    // The upgrades that fit it, each with the ranks the seat holds of it.
    lines.push(Line::of("UPGRADES THAT FIT", DIM));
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
    for line in wrap(&fits.join(", "), DETAIL_COLS) {
        lines.push(Line::of(line.replace('\u{1}', " "), BONE));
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
    for (index, slot) in world.seats[seat].slots.iter().enumerate() {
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
        Boon::Heart => format!("YOUR HEARTS: {}", own.hearts_most(tuning)),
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
    let from = if kind == Kind::Lich {
        lich_wave(tuning)
    } else {
        own.map_or(1, |own| own.from)
    };
    let wave = world.waves.wave.max(from).max(1);
    let color = if kind == Kind::Lich { LICH } else { UNDEAD };
    let [what, how] = kind_says(kind);
    let mut lines = vec![Line::of(kind_name(kind), color), Line::of(what, SOFT)];
    wrapped(&mut lines, how, SOFT);
    // Its health in the wave it first comes in, or this one if it has come.
    let health = if kind == Kind::Lich {
        lich::health_in(world, wave)
    } else {
        waves::health_of(tuning, wave, kind)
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
    d.rect(PANEL, INK).tag("codex", 0);
    for tab in Page::ALL {
        let at = tab_rect(tab);
        let index = tab.index() as u32;
        let on = tab == page;
        if on {
            d.rect(at, HEART_GONE).tag("codex_tab", index);
        }
        d.text(
            vec2(at.x + 4.0, at.y + 2.0),
            tab.name(),
            if on { BONE } else { DIM },
        )
        .tag("codex_tab", index);
    }
    d.rect(Rect::new(2.0, 25.0, 316.0, 1.0), HEART_GONE)
        .tag("codex", 1);
    d.rect(Rect::new(109.0, LIST_Y, 1.0, 140.0), HEART_GONE)
        .tag("codex", 1);

    for row in 0..page.rows() {
        let at = row_rect(row);
        let (name, color, held) = entry(world, seat, page, row);
        if row == chosen {
            d.rect(at, HEART_GONE).tag("codex_row", row as u32);
        }
        if held {
            d.rect(Rect::new(at.x + 1.0, at.y + 2.0, 2.0, 6.0), color)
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
        let mut x = DETAIL_AT.x;
        let y = DETAIL_AT.y + ROW_H * index as f32;
        for (text, color) in &line.parts {
            d.text(vec2(x, y), text.clone(), *color)
                .tag("codex_line", index as u32);
            x += 8.0 * text.len() as f32;
        }
    }

    // Beside the first lines: a spell's orb in its glow, as on a card, or the
    // zombie itself, shambling.
    match page {
        Page::Spells => {
            let glow = fx::colors_of(Spell::ALL[chosen]);
            let at = vec2(306.0, 35.0);
            d.circle(at, 6.0, glow[1]).tag("codex_icon", 0);
            d.circle(at, 3.0, glow[3]).tag("codex_icon", 0);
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
        Page::Upgrades | Page::Boons => {}
    }
}

/// The bar of keys while the codex is open.
pub fn hints() -> Vec<Hint> {
    vec![
        Hint::key(buttons::START, "close"),
        Hint::key("WASD", "browse"),
        Hint::key("LMB", "choose"),
    ]
}

/// The tab or row under `pointer`, for the view to light from the mouse as it
/// is.
pub fn lit(world: &World, seat: usize, pointer: Option<(i32, i32)>) -> Option<Rect> {
    let page = world.seats[seat].codex.page;
    tab_at(pointer)
        .map(tab_rect)
        .or_else(|| row_at(pointer, page).map(row_rect))
}
