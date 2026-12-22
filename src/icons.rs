//! The icons of the spells, the ultimates, the upgrades, the boons and the
//! campaigns (2026-12-21): ten pixels square, each drawn in the four colors of
//! a glow, `0` its ember to `3` its core, so an upgrade's icon takes the glow
//! of the spell it goes on. They are here and not in `figures.sprites` since
//! the glow colors are not the palette's. The HUD, the cards and the codex
//! draw them; the world never reads them.

use engine::prelude::*;

use crate::picks::{Boon, Choice, Upgrade};
use crate::spells::Spell;
use crate::view::{HEART_GONE, INK};

/// An icon's rows, `.` for nothing.
pub type Icon = [&'static str; 10];

/// The side of an icon, in pixels.
pub const SIDE: f32 = 10.0;

/// The icon of `spell`, a slot's or an ultimate.
pub fn of_spell(spell: Spell) -> &'static Icon {
    match spell {
        Spell::Firebolt => &FIREBOLT,
        Spell::Frost => &FROST,
        Spell::Nova => &NOVA,
        Spell::Spark => &SPARK,
        Spell::Lance => &LANCE,
        Spell::Pot => &POT,
        Spell::Holy => &HOLY,
        Spell::Thunder => &THUNDER,
        Spell::Blink => &BLINK,
        Spell::Ward => &WARD,
        Spell::Spikes => &SPIKES,
        Spell::Breath => &BREATH,
        Spell::Chains => &CHAINS,
        Spell::Haste => &HASTE,
        Spell::Gust => &GUST,
        Spell::Tornado => &TORNADO,
        Spell::Meteor => &METEOR,
        Spell::Blizzard => &BLIZZARD,
        Spell::Tempest => &TEMPEST,
        Spell::Rift => &RIFT,
        Spell::Quake => &QUAKE,
    }
}

/// The icon of `upgrade`, drawn in the glow of the spell it goes on.
pub fn of_upgrade(upgrade: Upgrade) -> &'static Icon {
    match upgrade {
        Upgrade::Power => &POWER,
        Upgrade::QuickHands => &QUICK_HANDS,
        Upgrade::Reach => &REACH,
        Upgrade::Twin => &TWIN,
        Upgrade::Pierce => &PIERCE,
        Upgrade::Burning => &BURNING,
        Upgrade::DeepChill => &DEEP_CHILL,
        Upgrade::Arc => &ARC,
        Upgrade::Force => &FORCE,
        Upgrade::Burst => &BURST,
        Upgrade::Rime => &RIME,
        Upgrade::Pull => &PULL,
        Upgrade::Tremor => &TREMOR,
        Upgrade::Slam => &SLAM,
    }
}

/// The icon of `boon`.
pub fn of_boon(boon: Boon) -> &'static Icon {
    match boon {
        Boon::Heart => &HEART,
        Boon::SwiftFeet => &SWIFT_FEET,
        Boon::SteadyHands => &STEADY_HANDS,
    }
}

/// The icon of a card's panel: a mastery's is its ultimate's.
pub fn of_choice(choice: Choice) -> &'static Icon {
    match choice {
        Choice::Upgrade { upgrade, .. } => of_upgrade(upgrade),
        Choice::Boon { boon } => of_boon(boon),
        Choice::Spell { spell } | Choice::Ultimate { spell } => of_spell(spell),
        Choice::Mastery { mastery } => of_spell(mastery.ultimate()),
    }
}

/// The icon of campaign `index` on a new run's card.
pub fn of_campaign(index: usize) -> &'static Icon {
    [&COUNTRY, &CITY, &CROSSING][index.min(2)]
}

/// The grays of an icon whose spell is still coming back.
const SPENT: [Color; 4] = [
    Color::hex(0x24223a),
    HEART_GONE,
    Color::hex(0x636381),
    Color::hex(0x9294a8),
];

/// `from` mixed toward `to` by `share`, 0 to 1.
pub fn mix(from: Color, to: Color, share: f32) -> Color {
    let part = |a: u8, b: u8| {
        (f32::from(a) + (f32::from(b) - f32::from(a)) * share.clamp(0.0, 1.0)).round() as u8
    };
    Color::rgb(part(from.r, to.r), part(from.g, to.g), part(from.b, to.b))
}

/// Draws `icon` with its top left at `at`, its lowest `ready` rows in `glow`
/// and the rest in gray: a spell coming back fills from the bottom. Pixels
/// alike side by side are one rectangle.
pub fn draw(
    d: &mut DrawList,
    icon: &Icon,
    at: Vec2,
    glow: &[Color; 4],
    ready: u32,
    tag: (&'static str, u32),
) {
    for (y, row) in icon.iter().enumerate() {
        let lit = y as u32 + ready >= SIDE as u32;
        let colors = if lit { glow } else { &SPENT };
        let row = row.as_bytes();
        let mut x = 0;
        while x < row.len() {
            let tone = row[x];
            let from = x;
            while x < row.len() && row[x] == tone {
                x += 1;
            }
            if tone == b'.' {
                continue;
            }
            let color = colors[usize::from(tone - b'0').min(3)];
            let run = Rect::new(at.x + from as f32, at.y + y as f32, (x - from) as f32, 1.0);
            d.rect(run, color).tag(tag.0, tag.1);
        }
    }
}

/// A tile with `icon` in the middle of `square`: the dark of its glow under it
/// and a frame round it, both gray while its spell comes back.
pub fn tile(
    d: &mut DrawList,
    icon: &Icon,
    square: Rect,
    glow: &[Color; 4],
    ready: u32,
    tag: (&'static str, u32),
) {
    let whole = ready >= SIDE as u32;
    let (under, frame) = if whole {
        (mix(INK, glow[0], 0.3), mix(glow[0], glow[1], 0.4))
    } else {
        (INK, HEART_GONE)
    };
    d.rect(square, under).tag(tag.0, tag.1);
    d.rect_outline(square, frame).tag(tag.0, tag.1);
    let inset = ((square.w - SIDE) / 2.0).floor();
    let at = vec2(square.x + inset, square.y + inset);
    draw(d, icon, at, glow, ready, ("icon", tag.1));
}

const FIREBOLT: Icon = [
    "......111.",
    "....112221",
    "...1223321",
    "1.11233321",
    ".111233321",
    "1.11223221",
    "..1112221.",
    ".1.11111..",
    "...1......",
    ".1........",
];

const FROST: Icon = [
    "...1111...",
    ".11222211.",
    ".12332221.",
    "1233222221",
    "1232222211",
    "1222222111",
    "1222221110",
    ".12221110.",
    ".11111100.",
    "...1000...",
];

const NOVA: Icon = [
    "2...11...2",
    ".2.1..1.2.",
    "..1....1..",
    ".1..33..1.",
    "1..3333..1",
    "1..3333..1",
    ".1..33..1.",
    "..1....1..",
    ".2.1..1.2.",
    "2...11...2",
];

const SPARK: Icon = [
    ".....222..",
    "....222...",
    "...222....",
    "..2223332.",
    "..333322..",
    "....232...",
    "...232....",
    "...22.....",
    "..22......",
    "..2.......",
];

const LANCE: Icon = [
    ".......333",
    "......3333",
    ".....12332",
    "....12221.",
    "...12221..",
    "..12221...",
    ".12221....",
    "112.1.....",
    ".11.......",
    "1.1.......",
];

const POT: Icon = [
    "....2.....",
    "...23.2...",
    "...2332...",
    "....22....",
    "..222222..",
    "...0000...",
    "..011110..",
    ".01211110.",
    ".01111110.",
    "..000000..",
];

const HOLY: Icon = [
    "....33....",
    "....33....",
    "..333333..",
    "..333333..",
    "....33....",
    ".1..33..1.",
    "1...33...1",
    "1........1",
    ".11....11.",
    "...1111...",
];

const THUNDER: Icon = [
    "...1111...",
    ".11122111.",
    "1112222111",
    "1111111111",
    ".11111111.",
    "....33....",
    "...33.....",
    "..3333....",
    "...33.....",
    "...3......",
];

const BLINK: Icon = [
    "......2...",
    "......3...",
    ".....232..",
    "...2333332",
    ".....232..",
    ".1....3...",
    "111...2...",
    ".1.1......",
    "....0.....",
    "..0.......",
];

const WARD: Icon = [
    ".11111111.",
    "1222332221",
    "1222332221",
    "1233333321",
    "1233333321",
    "1222332221",
    "1222332221",
    ".12233221.",
    "..122221..",
    "...1111...",
];

const SPIKES: Icon = [
    "....3.....",
    "....32....",
    "...3321...",
    "...3321.3.",
    ".3.3221.32",
    ".323221332",
    "3323221321",
    "3222211321",
    "3222111221",
    "0000000000",
];

const BREATH: Icon = [
    ".......1.1",
    ".....11121",
    "...1122211",
    ".112233221",
    "3333333321",
    "3333333321",
    ".112233221",
    "...1122211",
    ".....11121",
    ".......1.1",
];

const CHAINS: Icon = [
    ".333......",
    "3...3.....",
    "3..222....",
    "3.2.3.2...",
    ".3332.2...",
    "..2..333..",
    "..2.3.2.3.",
    "...222..3.",
    "....3...3.",
    ".....333..",
];

const HASTE: Icon = [
    "2...2.....",
    "32..32....",
    "332.332...",
    ".332.332..",
    "..332.332.",
    "..332.332.",
    ".332.332..",
    "332.332...",
    "32..32....",
    "2...2.....",
];

const GUST: Icon = [
    ".....222..",
    "....2...2.",
    "........3.",
    "33333333..",
    "..........",
    "2222222222",
    "..........",
    "1111111...",
    ".......2..",
    "....222...",
];

const TORNADO: Icon = [
    ".22333322.",
    "2211111122",
    ".22222222.",
    "..333332..",
    "..21112...",
    "...3332...",
    "....212...",
    "....33....",
    "...22.....",
    "..1.2.1...",
];

const METEOR: Icon = [
    ".......2.1",
    ".....2.21.",
    "....2.221.",
    "..1122221.",
    ".100122.1.",
    "10010122..",
    "1000001...",
    "1001001...",
    ".10001....",
    "..111.....",
];

const BLIZZARD: Icon = [
    "....33....",
    "..2.22.2..",
    "...2222...",
    ".2..22..2.",
    "3222332223",
    "3222332223",
    ".2..22..2.",
    "...2222...",
    "..2.22.2..",
    "....33....",
];

const TEMPEST: Icon = [
    "1222222221",
    ".11111111.",
    "..2222221.",
    "..111111..",
    "3..22222..",
    "33..1111.3",
    ".3..222.33",
    "33...11..3",
    "3....2..33",
    "....2...3.",
];

const RIFT: Icon = [
    "...1111...",
    ".112222...",
    ".12....21.",
    "12..33..21",
    "12.3..3.21",
    "12.3.33.21",
    "12..3..21.",
    ".12...221.",
    "..122221..",
    "....11....",
];

const QUAKE: Icon = [
    "1...3....1",
    "11..33..11",
    "111..3.111",
    "111.33.111",
    "11.33..111",
    "11.3..1111",
    "11..3.1111",
    "111.33.111",
    "111..3.111",
    "111.3.1111",
];

const POWER: Icon = [
    "....33....",
    "...3333...",
    "..333333..",
    ".33333333.",
    "...2222...",
    "...2222...",
    "...2222...",
    "...1111...",
    "..........",
    "...1111...",
];

const QUICK_HANDS: Icon = [
    "2222222222",
    ".2......2.",
    ".23333332.",
    "..233332..",
    "...2332...",
    "...2332...",
    "..2.33.2..",
    ".2..33..2.",
    ".23333332.",
    "2222222222",
];

const REACH: Icon = [
    "333....333",
    "33......33",
    "3.1....1.3",
    "...1..1...",
    "....22....",
    "....22....",
    "...1..1...",
    "3.1....1.3",
    "33......33",
    "333....333",
];

const TWIN: Icon = [
    "..222.....",
    ".23322....",
    ".22222....",
    ".22222....",
    "..222.222.",
    ".....23322",
    ".....22222",
    ".....22222",
    "......222.",
    "..........",
];

const PIERCE: Icon = [
    "...11.....",
    "...11.....",
    "...11..3..",
    "...11..33.",
    "3333333333",
    "3333333333",
    "...11..33.",
    "...11..3..",
    "...11.....",
    "...11.....",
];

const BURNING: Icon = [
    "....2.....",
    "....22....",
    "..2.222...",
    "..22232.2.",
    ".222332.2.",
    ".12333222.",
    "1223333221",
    "1223333221",
    ".12233221.",
    "..111111..",
];

const DEEP_CHILL: Icon = [
    "2222222222",
    "3333333333",
    "2332332332",
    ".32.32.32.",
    ".32.32.32.",
    ".3..32..3.",
    ".3..32..3.",
    "....3.....",
    "....3.....",
    "..........",
];

const ARC: Icon = [
    ".......33.",
    "......233.",
    ".....2....",
    "33.22.....",
    "3322......",
    "3322......",
    "33.22.....",
    ".....2....",
    "......233.",
    ".......33.",
];

const FORCE: Icon = [
    "......3...",
    "...2...3..",
    "1...2...3.",
    ".1...2..3.",
    ".1...2...3",
    ".1...2...3",
    ".1...2..3.",
    "1...2...3.",
    "...2...3..",
    "......3...",
];

const BURST: Icon = [
    "1...22...1",
    ".2..22..2.",
    "..223322..",
    "..233332..",
    "2233333322",
    "2233333322",
    "..233332..",
    "..223322..",
    ".2..22..2.",
    "1...22...1",
];

const RIME: Icon = [
    "....3.....",
    "..3.3.3...",
    "...333....",
    "..3.3.3...",
    "....3.....",
    "..111111..",
    ".12222221.",
    "1222232221",
    ".12222221.",
    "..111111..",
];

const PULL: Icon = [
    "3........3",
    ".3.3..3.3.",
    "..33..33..",
    ".333..333.",
    "....22....",
    "....22....",
    ".333..333.",
    "..33..33..",
    ".3.3..3.3.",
    "3........3",
];

const SLAM: Icon = [
    "........11",
    "......2.12",
    ".......211",
    "1.....3.12",
    "2233333311",
    "2233333312",
    "1.....3.11",
    ".......212",
    "......2.11",
    "........12",
];

const TREMOR: Icon = [
    "....3.....",
    "....3.....",
    "...33.....",
    "...3.3..3.",
    "33.3.3.3.3",
    "..3..33...",
    "..3..3....",
    ".....3....",
    "..........",
    "1111111111",
];

const HEART: Icon = [
    ".11....11.",
    "1221..1111",
    "1221111111",
    "1111111111",
    "1111111111",
    ".11111111.",
    "..111111..",
    "...1111...",
    "....11....",
    "..........",
];

const SWIFT_FEET: Icon = [
    "...222....",
    "...222....",
    "...222....",
    "0..222....",
    ".0.222....",
    "0..2222...",
    "...222222.",
    ".0.2222222",
    "0..1111111",
    "..........",
];

const STEADY_HANDS: Icon = [
    "...1111...",
    "...1221...",
    "...1221...",
    "1111221111",
    "1222222221",
    "1222222221",
    "1111221111",
    "...1221...",
    "...1221...",
    "...1111...",
];

const COUNTRY: Icon = [
    "....22....",
    "...2222...",
    "..222222..",
    ".22222222.",
    "2222222222",
    ".11111111.",
    ".11133111.",
    ".11133111.",
    ".11100111.",
    ".11100111.",
];

const CITY: Icon = [
    "2.2....2.2",
    "222....222",
    "131....131",
    "111.22.111",
    "1112222111",
    "1111111111",
    "1311331131",
    "1111331111",
    "1111001111",
    "1111001111",
];

const CROSSING: Icon = [
    "..........",
    "...3333...",
    ".33333333.",
    "3322222233",
    "222....222",
    "22......22",
    "22......22",
    "..........",
    "11.111.111",
    ".111.111.1",
];
