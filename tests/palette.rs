//! The palette: every material a ramp, a robe ramp for each of the four
//! players, and the last four keys of the 32 the undead's.

use engine::assets::{Assets, MAX_COLORS, Palette};
use engine::prelude::*;
use wizards::World;

fn palette() -> Palette {
    match Assets::load(World::ASSETS) {
        Ok(assets) => assets.palette().clone(),
        Err(errors) => panic!("assets:\n{errors}"),
    }
}

#[test]
fn every_material_is_a_ramp_and_only_ink_and_bone_stand_apart() {
    let palette = palette();
    let names: Vec<&str> = palette
        .ramps()
        .iter()
        .map(|ramp| ramp.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "stone", "earth", "moss", "skin", "crimson", "azure", "violet", "ochre", "undead"
        ]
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
fn the_undead_are_the_last_four_keys_and_fill_the_palette() {
    let palette = palette();
    assert_eq!(palette.swatches().len(), MAX_COLORS);
    let ramp = palette.ramps().iter().find(|ramp| ramp.name == "undead");
    let ramp = ramp.unwrap_or_else(|| panic!("no ramp undead"));
    assert_eq!(ramp.keys, ['z', 'Z', 'q', 'Q']);
    let last: Vec<char> = palette.swatches()[MAX_COLORS - 4..]
        .iter()
        .map(|swatch| swatch.key)
        .collect();
    assert_eq!(last, ramp.keys);
}
