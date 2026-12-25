//! The menu Esc opens, a spellbook (the engine's A201).

use engine::prelude::*;
use engine::buttons::{Device, Names};
use wizards::codex::Reticle;
use wizards::{Tuning, World, controls, menu};

fn world() -> World {
    World::new(1, Tuning::default())
}

/// Every word of a drawing with its left and right ends, where it is.
fn words(d: &DrawList) -> Vec<(String, f32, f32, f32)> {
    let mut named = d.clone();
    named.name_marks(&Names::begin(World::ACTIONS, Device::Keyboard));
    (named.commands().iter())
        .filter_map(|command| match &command.op {
            Op::Text { pos, text, .. } => {
                // The last column of a letter is its gap.
                Some((text.clone(), pos.x, pos.x + text.len() as f32 * 8.0 - 1.0, pos.y))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_menu_is_a_book_with_every_word_on_its_page() {
    let world = world();
    for settings in [false, true] {
        let mut view = menu_of(&world, 0, settings).unwrap();
        view.note = Some(("Unsaved play is lost".to_string(), true));
        let mut d = DrawList::new();
        world.draw_menu(0, &view, &mut d);
        for (text, left, right, y) in words(&d) {
            let page = if left < menu::RIGHT.x { menu::LEFT } else { menu::RIGHT };
            assert!(left >= page.x && right <= page.right(), "`{text}` from {left} to {right}");
            assert!(y >= page.y && y + 8.0 <= page.bottom(), "`{text}` at {y}");
        }
    }
}

#[test]
fn the_right_page_says_the_wave_and_each_spell_by_its_button() {
    let mut world = world();
    let at = |world: &World, name: &str| {
        let lines = menu::run_lines(world, 0);
        lines.into_iter().find(|(own, _)| own == name).map(|(_, at)| at)
    };
    assert_eq!(at(&world, "NEXT WAVE").as_deref(), Some("1"));
    assert_eq!(at(&world, controls::MARKS[0]).as_deref(), Some(world.seats[0].slots[0].spell.name()));
    assert_eq!(at(&world, controls::MARKS[3]), None, "the fourth is the second act's");
    for _ in 0..3600 {
        world.step(&controls::IDLE, &mut Vec::new());
        if world.waves.wave == 1 {
            break;
        }
    }
    assert_eq!(at(&world, "WAVE").as_deref(), Some("1"));
    let left = world.waves.to_come as usize + world.zombies.len();
    assert_eq!(at(&world, "LEFT"), Some(left.to_string()));
}

/// The longest names fit the page beside the longest of the first buttons.
#[test]
fn no_spells_name_meets_its_button() {
    let mut world = world();
    for spell in wizards::Spell::ALL {
        for slot in &mut world.seats[0].slots {
            slot.spell = spell;
        }
        world.seats[0].ultimate = Some(spell);
        let view = menu_of(&world, 0, false).unwrap();
        let mut d = DrawList::new();
        world.draw_menu(0, &view, &mut d);
        let all = words(&d);
        for (text, left, right, y) in &all {
            let beside = all.iter().find(|(_, from, _, at)| at == y && from > left);
            if let Some((other, from, ..)) = beside {
                assert!(right <= from, "`{text}` meets `{other}`");
            }
        }
    }
}

#[test]
fn the_reticle_is_turned_in_the_menu() {
    let mut world = world();
    for own in Reticle::ALL {
        world.seats[0].reticle = own;
        let values = world.menu_values(0, "reticle").unwrap();
        assert_eq!(values.of[values.at], own.name());
        // The action goes through them in the menu's order.
        let next = values.of[(values.at + 1) % values.of.len()].clone();
        assert_eq!(next, own.next().name());
    }
    assert_eq!(world.menu_values(0, "codex"), None);
}
