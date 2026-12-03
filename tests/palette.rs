//! The palette: every material a ramp, a robe ramp for each of the four
//! players, and four keys of the 32 kept for the undead.

use engine::assets::{Assets, MAX_COLORS, Palette};
use engine::prelude::*;
use wizards::World;

const KEPT_FOR_THE_UNDEAD: usize = 4;

fn palette() -> Palette {
    match Assets::load(World::ASSETS) {
        Ok(assets) => assets.palette().clone(),
        Err(errors) => panic!("assets:\n{errors}"),
    }
}

#[test]
fn every_material_is_a_ramp_and_only_ink_and_bone_stand_apart() {
    let palette = palette();
    let names: Vec<&str> = palette.ramps().iter().map(|ramp| ramp.name.as_str()).collect();
    assert_eq!(
        names,
        ["stone", "earth", "moss", "skin", "crimson", "azure", "violet", "ochre"]
    );
    for swatch in palette.swatches() {
        let in_a_ramp = palette.ramp_of(swatch.color).is_some();
        let apart = matches!(swatch.key, 'k' | 'w');
        assert_eq!(in_a_ramp, !apart, "{} {}", swatch.key, swatch.name);
    }
}

#[test]
fn four_players_have_four_robe_ramps_of_three_shades() {
    let palette = palette();
    for name in ["crimson", "azure", "violet", "ochre"] {
        let ramp = palette.ramps().iter().find(|ramp| ramp.name == name);
        let ramp = ramp.unwrap_or_else(|| panic!("no ramp {name}"));
        assert_eq!(ramp.keys.len(), 3, "{name}");
    }
}

#[test]
fn four_keys_are_left_for_the_undead() {
    let used = palette().swatches().len();
    assert!(
        used + KEPT_FOR_THE_UNDEAD <= MAX_COLORS,
        "{used} keys leave fewer than {KEPT_FOR_THE_UNDEAD} of {MAX_COLORS}"
    );
}
