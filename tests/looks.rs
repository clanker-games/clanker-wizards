//! How the HUD and the crowd look (2026-12-21): an icon for each thing a
//! player holds or is dealt, the top line clear of the teammates' hearts, the
//! arrows at the screen's edge clear of the words, a crowd in more than one
//! dress, and the heap one of the dead leaves.

use engine::assets::Assets;
use engine::prelude::*;
use engine::{Overlay, rasterize_at};
use wizards::picks::{Boon, Upgrade};
use wizards::spells::Spell;
use wizards::{SEATS, Tuning, World, icons, view};

fn start(name: &str) -> World {
    let tuning = Tuning {
        start: name.into(),
        ..Default::default()
    };
    World::new(3, tuning)
}

/// `count` seats in play with nothing held, the rest away.
fn hands(count: usize) -> [Input; SEATS] {
    let mut held = [Input::AWAY; SEATS];
    held[..count].fill(wizards::controls::IDLE);
    held
}

fn run(world: &mut World, steps: u32, count: usize) {
    let mut events = Vec::new();
    for _ in 0..steps {
        world.step_players(&hands(count), &mut events);
    }
}

fn drawn(world: &World, seat: usize) -> DrawList {
    let mut list = DrawList::new();
    world.draw_seat(seat as u32, &mut list);
    list
}

#[test]
fn every_icon_is_its_own_and_drawn_in_the_four_tones() {
    let spells = Spell::ALL.iter().chain(&Spell::ULTIMATES);
    let mut all: Vec<&icons::Icon> = spells.map(|spell| icons::of_spell(*spell)).collect();
    all.extend(Upgrade::ALL.iter().map(|upgrade| icons::of_upgrade(*upgrade)));
    all.extend(Boon::ALL.iter().map(|boon| icons::of_boon(*boon)));
    all.extend((0..3).map(icons::of_campaign));
    for (index, icon) in all.iter().enumerate() {
        for row in icon.iter() {
            assert_eq!(row.len(), icons::SIDE as usize, "{icon:?}");
            assert!(row.chars().all(|tone| ".0123".contains(tone)), "{row}");
        }
        assert!(!all[..index].contains(icon), "two alike: {icon:?}");
    }
}

#[test]
fn a_spell_coming_back_fills_its_icon_from_the_bottom() {
    let glow = view::FROST;
    let lit = |ready: u32| {
        let mut list = DrawList::new();
        let icon = icons::of_spell(Spell::Ward);
        icons::draw(&mut list, icon, Vec2::ZERO, &glow, ready, ("icon", 0));
        let mut rows: Vec<i32> = (list.tagged("icon"))
            .filter_map(|command| match &command.op {
                engine::Op::Rect { rect, color, .. } if glow.contains(color) => Some(rect.y as i32),
                _ => None,
            })
            .collect();
        rows.dedup();
        rows
    };
    assert_eq!(lit(0), Vec::<i32>::new());
    assert_eq!(lit(3), [7, 8, 9]);
    assert_eq!(lit(10).len(), 10);
}

/// The right end of the top line, and the left of the first teammate.
fn top(list: &DrawList) -> (f32, f32) {
    let line = (list.tagged("wave"))
        .filter_map(|command| match &command.op {
            engine::Op::Text { pos, text, .. } => Some(pos.x + 8.0 * text.len() as f32),
            _ => None,
        })
        .fold(0.0, f32::max);
    let friends = (list.tagged("teammate"))
        .filter_map(|command| match &command.op {
            engine::Op::Rect { rect, .. } => Some(rect.x),
            _ => None,
        })
        .fold(view::CANVAS_W, f32::min);
    (line, friends)
}

#[test]
fn the_top_line_never_runs_into_the_teammates() {
    for name in wizards::scenarios::STARTS {
        let mut world = start(name);
        for _ in 0..4 {
            run(&mut world, 40, SEATS);
            for seat in 0..SEATS {
                let list = drawn(&world, seat);
                let (line, friends) = top(&list);
                assert!(friends < view::CANVAS_W, "{name}: no teammates");
                assert!(line <= friends, "{name}: the line ends at {line}, a friend is at {friends}");
            }
        }
    }
}

/// The box round every triangle tagged with one of the arrows' kinds.
fn arrows(list: &DrawList) -> Vec<Rect> {
    ["gate_warn", "boss_arrow", "task_arrow", "way_arrow", "friend_arrow"]
        .iter()
        .flat_map(|kind| list.tagged(kind))
        .filter_map(|command| match &command.op {
            engine::Op::Triangle { a, b, c, .. } => {
                let (left, top) = (a.x.min(b.x).min(c.x), a.y.min(b.y).min(c.y));
                let (right, low) = (a.x.max(b.x).max(c.x), a.y.max(b.y).max(c.y));
                Some(Rect::new(left, top, right - left, low - top))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn no_arrow_lies_over_the_words_or_a_boss_s_health() {
    let mut seen = 0;
    for name in wizards::scenarios::STARTS {
        let mut world = start(name);
        for _ in 0..6 {
            run(&mut world, 30, 2);
            let list = drawn(&world, 0);
            let under: Vec<Rect> = ["codex_word", "dash_word", "ready_word", "swap_word", "boss_bar", "slot", "ultimate"]
                .iter()
                .flat_map(|kind| list.tagged(kind))
                .filter_map(|command| match &command.op {
                    engine::Op::Rect { rect, .. } => Some(*rect),
                    _ => None,
                })
                .collect();
            for arrow in arrows(&list) {
                seen += 1;
                for word in &under {
                    assert!(!arrow.overlaps(*word), "{name}: an arrow {arrow:?} over {word:?}");
                }
            }
        }
    }
    assert!(seen > 100, "{seen} arrows looked at");
}

#[test]
fn a_crowd_of_walkers_is_in_more_than_one_dress() {
    let mut world = start("crowd");
    run(&mut world, 1, 1);
    for look in view::WALKERS {
        let worn = world.zombies.iter().filter(|zombie| view::sprite_of(zombie) == look).count();
        assert!(worn >= world.zombies.len() / 6, "{look}: {worn} of {}", world.zombies.len());
    }
}

#[test]
fn one_of_the_dead_leaves_a_heap_till_its_dust_settles() {
    let mut world = start("crowd");
    run(&mut world, 1, 1);
    let heaps = |world: &World| drawn(world, 0).tagged("heap").count();
    assert_eq!(heaps(&world), 0);
    world.zombies[0].health = 0;
    run(&mut world, 1, 1);
    assert_eq!(heaps(&world), 1);
    run(&mut world, wizards::zombies::DUST.life + 1, 1);
    assert_eq!(heaps(&world), 0);
}

/// The start that comes into each map.
const MAPS: [(&str, &str); 11] = [
    ("farm", "farm"),
    ("town", "town"),
    ("keep", "keep_in"),
    ("crypt", "crypt_in"),
    ("fen", "fen_in"),
    ("abbey", "abbey_in"),
    ("barrow", "barrow_in"),
    ("square", "chapter_two"),
    ("palace", "palace_in"),
    ("dungeon", "dungeon_in"),
    ("crossing", "crossing_in"),
];

/// Pictures of every map, whole, in the folder `SHOTS`: by day as its tiles
/// are (`NAME-day`), and lit as it is played (`NAME`).
#[test]
#[ignore = "pictures to look at: SHOTS=dir"]
fn pictures_of_the_maps() {
    let Ok(folder) = std::env::var("SHOTS") else {
        println!("set SHOTS to a folder for the pictures");
        return;
    };
    std::fs::create_dir_all(&folder).unwrap();
    let assets = Assets::of::<World>().unwrap();
    for (name, from) in MAPS {
        let mut world = start(from);
        run(&mut world, 2, 1);
        let bounds = world.bounds();
        let size = (bounds.w as u32, bounds.h as u32);
        let mut day = DrawList::new();
        day.tiles(&world.map);
        let mut lit = DrawList::new();
        lit.clear(world.tuning.bg_color);
        view::scene(&world, Vec2::ZERO, &mut lit);
        for (list, name) in [(day, format!("{name}-day")), (lit, name.to_string())] {
            let frame = rasterize_at(&list, assets, size, Overlay::Off);
            frame.write_png(format!("{folder}/{name}.png"), 2).unwrap();
        }
    }
}

/// The props drawn as one sprite over a block of cells, and the block's size.
const PROPS: [(&str, u32, u32); 3] = [("oak", 3, 3), ("hay", 2, 2), ("stall", 4, 2)];

/// Each such prop stands whole on its own block, solid all through, so its
/// one picture covers just what stops a body, and two never touch.
#[test]
fn every_prop_stands_whole_on_its_own_cells() {
    for (name, from) in MAPS {
        let world = start(from);
        let map = &world.map;
        let is = |col: i64, row: i64, kind: &str| {
            col >= 0
                && row >= 0
                && map.kind(Cell::new(col as u32, row as u32)) == Some(kind)
        };
        for (kind, wide, tall) in PROPS {
            let (mut corners, mut cells) = (0, 0);
            for row in 0..i64::from(map.height()) {
                for col in 0..i64::from(map.width()) {
                    if !is(col, row, kind) {
                        continue;
                    }
                    cells += 1;
                    assert!(map.is_solid(Cell::new(col as u32, row as u32)));
                    if is(col - 1, row, kind) || is(col, row - 1, kind) {
                        continue;
                    }
                    corners += 1;
                    for (x, y) in (0..i64::from(tall))
                        .flat_map(|y| (0..i64::from(wide)).map(move |x| (x, y)))
                    {
                        assert!(is(col + x, row + y, kind), "{name}: the {kind} at {col},{row}");
                    }
                }
            }
            assert_eq!(cells, corners * wide * tall, "{name}: a {kind} touches another");
        }
    }
}

/// The farm's track runs unbroken from its middle to the way on and to each
/// gate it was laid to, so a team new to the map can follow it out.
#[test]
fn the_farm_s_track_leads_to_the_way_on() {
    let world = start("farm");
    let map = &world.map;
    let dirt = |cell: Cell| map.kind(cell) == Some("dirt");
    let first = Cell::new(29, 17);
    assert!(dirt(first));
    let (mut seen, mut queue) = (vec![first], vec![first]);
    while let Some(cell) = queue.pop() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next = Cell::new(cell.col.wrapping_add_signed(dx), cell.row.wrapping_add_signed(dy));
            if next.col < map.width() && next.row < map.height() && dirt(next) && !seen.contains(&next) {
                seen.push(next);
                queue.push(next);
            }
        }
    }
    let ends = map.spawns_of("way").chain(map.spawns_of("gate").filter(|gate| dirt(*gate)));
    for end in ends {
        assert!(seen.contains(&end), "the track does not reach {end}");
    }
}
