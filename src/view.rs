//! The frame each seat sees: the farm at dusk around its own wizard, the
//! figures, the lights, the spells' glow, and the HUD.
//!
//! The frame's order is fixed (AGENTS.md): map, shadows, figures, lights, glow
//! layer, HUD.

use engine::prelude::*;

use crate::codex::SOFT;
use crate::picks::{self, Choice, PANELS, Upgrade};
use crate::spells::{BUTTONS, SLOTS, Spell};
use crate::wizards::Wizard;
use crate::zombies::Lunge;
use crate::{Phase, SEATS, World, chapters, codex, fx, icons, waves};

pub const CANVAS_W: f32 = 320.0;
pub const CANVAS_H: f32 = 180.0;

/// Each seat's wizard sprite, and its robe's color, dark and light.
pub const ROBES: [&str; SEATS] = [
    "wizard_crimson",
    "wizard_azure",
    "wizard_violet",
    "wizard_ochre",
];
/// Each seat's name, as its teammates read it.
pub const NAMES: [&str; SEATS] = ["CRIMSON", "AZURE", "VIOLET", "OCHRE"];

pub const ROBE_COLORS: [Color; SEATS] = [
    Color::hex(0xc8524a),
    Color::hex(0x5c9adf),
    Color::hex(0x9a62d0),
    Color::hex(0xe0b040),
];

/// The wizard's frames: standing, four of a walk, casting, down.
pub const STAND: u32 = 0;
pub const WALK: [u32; 4] = [1, 2, 3, 4];
pub const CAST: u32 = 5;
pub const BREATHE: u32 = 6;
pub const WALK_STEPS: u32 = 7;

/// The colors of each glow, from ember to core.
pub const FIRE: [Color; 4] = [
    Color::hex(0xc0301a),
    Color::hex(0xff7a1e),
    Color::hex(0xffc24a),
    Color::hex(0xfff2b0),
];
pub const FROST: [Color; 4] = [
    Color::hex(0x2a6cd8),
    Color::hex(0x5cc8ff),
    Color::hex(0xbff4ff),
    Color::hex(0xffffff),
];
pub const ARCANE: [Color; 4] = [
    Color::hex(0x4a1aa8),
    Color::hex(0x9a3cff),
    Color::hex(0xe07bff),
    Color::hex(0xffd6ff),
];
pub const STORM: [Color; 4] = [
    Color::hex(0x3a5cc8),
    Color::hex(0x9ab8ff),
    Color::hex(0xfff07a),
    Color::hex(0xfffbe0),
];
/// Earth's: the glow in the cracks of ground that splits, a dull amber, away
/// from fire's reds and the undead's green.
pub const EARTH: [Color; 4] = [
    Color::hex(0x6a3e1c),
    Color::hex(0xb07a3a),
    Color::hex(0xe0b26a),
    Color::hex(0xfbe6b8),
];

/// Wind's: a pale silver with no hue of its own, apart from frost's blues.
pub const WIND: [Color; 4] = [
    Color::hex(0x48566a),
    Color::hex(0x92a6b4),
    Color::hex(0xd6e2e6),
    Color::hex(0xffffff),
];

pub const TORCH_LIGHT: Color = Color::hex(0xff9a3c);
pub const BRAZIER_LIGHT: Color = Color::hex(0xff7a30);
/// A candle behind a window: its light on the street, and its glass.
pub const WINDOW_LIGHT: Color = Color::hex(0xe89a4a);
pub const WINDOW_GLASS: Color = Color::hex(0xffc24a);
/// How far a torch's light and a window's reach up a house, past the 8
/// pixels a light soaks into a wall, so a roof shows by the fire under it.
pub const HOUSE_SOAK: u32 = 20;
/// How far a brazier's light reaches up the keep's walls and its tower: over
/// the tower's front and onto the battlements above it, so the top of a wall
/// by a fire shows its walk and its merlons.
pub const KEEP_SOAK: u32 = 40;
pub const STAFF_LIGHT: Color = Color::hex(0x9a8cb8);
pub const INK: Color = Color::hex(0x140f1f);
pub const BONE: Color = Color::hex(0xefe6cf);
pub const HEART: Color = Color::hex(0xc8524a);
pub const HEART_GONE: Color = Color::hex(0x3e3d57);
pub const DIM: Color = Color::hex(0x636381);
/// A faded wraith's eyes, a faint pale green over the dark.
pub const WRAITH_EYES: Color = Color::hex(0x5a6a3a);

/// The witch doctor's bog green and the king's grave gold, for their names
/// and health; a standing stone's light while it stands.
pub const WITCH: Color = Color::hex(0x9ec23a);
pub const KING: Color = Color::hex(0xe0b84a);
pub const STONE_LIT: Color = Color::hex(0x9ab8ff);

/// The butcher's blood red, for its name and its health.
pub const BUTCHER: Color = Color::hex(0xd8402a);

/// The lich's own violet, for its name and its health.
pub const LICH: Color = Color::hex(0xc070e8);
/// Chapter II's bosses (2026-12-19): the Mad Regent's gold and the Jailer's
/// rust.
pub const REGENT: Color = Color::hex(0xe8c050);
pub const JAILER: Color = Color::hex(0xc87a3a);
/// The dawn's gold.
pub const DAWN: Color = Color::hex(0xe0b040);

/// The bar of keys at the bottom, between waves and while the codex is open:
/// in a wave each spell has its button beside its square. When three long spell words leave no room,
/// walking goes first: every button that casts keeps its word.
pub const BAR: HintBar = HintBar {
    spare: &["WASD", buttons::SHIFT],
    actions: crate::controls::ACTIONS,
    ..HintBar::new(Rect::new(0.0, 169.0, 320.0, 11.0))
};

/// How far past the map's top and bottom edges the camera may look, so the
/// cells on those edges (gates, and the way on) clear the bars over them.
const BAR_H: f32 = 11.0;

/// The top-left of the canvas on the map for `seat`: its own wizard in the
/// middle, or the first wizard in play while it has none, kept to the map
/// (and its top and bottom edge rows out from under the bars) and to whole
/// pixels so nothing on screen shimmers as the camera moves.
pub fn camera_of(world: &World, seat: usize) -> Vec2 {
    let own = &world.seats[seat.min(SEATS - 1)];
    let follow = if own.in_play() {
        Some(own.wizard.center())
    } else {
        world.in_play().next().map(|(_, seat)| seat.wizard.center())
    };
    let bounds = world.bounds();
    let middle = follow.unwrap_or(bounds.center());
    // A map narrower or shorter than the canvas sits in its middle.
    let keep_to = |at: f32, low: f32, high: f32| {
        if high < low {
            (low + high) / 2.0
        } else {
            at.clamp(low, high)
        }
    };
    let x = keep_to(
        middle.x - CANVAS_W / 2.0,
        bounds.x,
        bounds.right() - CANVAS_W,
    );
    let y = keep_to(
        middle.y - CANVAS_H / 2.0,
        bounds.y - BAR_H,
        bounds.bottom() - CANVAS_H + BAR_H,
    );
    vec2(x.round(), y.round()) + shake_of(world, seat)
}

/// How far a seat's view is shaken now: by its wizard's hurt, a whole pixel
/// or more each way while it lasts and none after. It is worked from the
/// shake left and the seat alone, so the step that reads the pointer sees
/// the camera the frame was drawn with.
pub fn shake_of(world: &World, seat: usize) -> Vec2 {
    let Some(own) = world.seats.get(seat).filter(|own| own.in_play()) else {
        return Vec2::ZERO;
    };
    let tuning = &world.tuning.wizard;
    let left = own.wizard.shake;
    if left == 0 || tuning.shake <= 0.0 || tuning.shake_steps == 0 {
        return Vec2::ZERO;
    }
    let share = (left as f32 / tuning.shake_steps as f32).min(1.0);
    let most = (tuning.shake * share).ceil() as u32;
    let span = 2 * most + 1;
    let roll = crate::fx::wobble(left, seat as u32 + 1);
    let x = (roll % span) as f32 - most as f32;
    let y = ((roll >> 11) % span) as f32 - most as f32;
    vec2(x, y)
}

enum Figure {
    /// A task's cart on its road, and its beacon (`objectives`).
    Cart(Vec2),
    Beacon(Vec2),
    Wizard(usize),
    Zombie(usize),
    Torch(usize),
    Brazier(usize),
    /// A stone spike: where it stands, its frame, and which way it leans.
    Spike(Vec2, u32, bool),
}

/// A walker's frames of its lunge in `figures.sprites`: crouched, and leaping.
pub const CROUCH: u32 = 2;
pub const LEAP: u32 = 3;
/// A ghoul's frame on an edge, climbing or coming down.
pub const CLIMBING: u32 = 2;
/// A Hollow Rider's frames: the first of its two of a gallop, and the one it
/// wheels in with its lance lowered; its trot is 0 and 1.
pub const GALLOP: u32 = 2;
pub const LOWERED: u32 = 4;

/// A walker's looks, one of three by its id, so a crowd is not one figure many
/// times over. They differ in dress alone.
pub const WALKERS: [&str; 3] = ["walker", "walker_gray", "walker_bare"];

/// The sprite `zombie` is drawn with.
pub fn sprite_of(zombie: &crate::Zombie) -> &'static str {
    if zombie.kind == crate::Kind::Walker {
        WALKERS[fx::wobble(zombie.id, 7) as usize % WALKERS.len()]
    } else {
        zombie.kind.sprite()
    }
}

/// The flare of a walker's eyes as it crouches to lunge, and their bloom.
pub const LUNGE_EYES: Color = Color::hex(0xffffe8);
pub const LUNGE_BLOOM: Color = Color::hex(0xc8ff50);

/// Where a walker is drawn: its feet, and crouched to lunge, a pixel to one
/// side or the other every two steps, so it trembles.
pub fn zombie_drawn_at(zombie: &crate::Zombie, lunge: Option<Lunge>) -> Vec2 {
    let shake = match lunge {
        Some(Lunge::Windup) if (zombie.lunge / 2).is_multiple_of(2) => -1.0,
        Some(Lunge::Windup) => 1.0,
        _ => 0.0,
    };
    zombie.feet() + vec2(shake, 0.0)
}

/// Where a crouched walker's eyes are, a pixel each: two pixels apart, seven
/// over its feet as drawn, the same either way it faces.
pub fn lunge_eyes(zombie: &crate::Zombie) -> [Vec2; 2] {
    let feet = zombie_drawn_at(zombie, Some(Lunge::Windup));
    [feet + vec2(-2.0, -7.0), feet + vec2(1.0, -7.0)]
}

/// Where a Hollow Rider's eyes are in frame `frame`, a pixel each: its
/// knight's visor, as `figures.sprites` places it in each pose.
pub fn rider_eyes(zombie: &crate::Zombie, frame: u32) -> [Vec2; 2] {
    let (x, y) = match frame {
        1 => (0.0, 1.0),
        2 => (1.0, 1.0),
        3 => (1.0, 2.0),
        _ => (0.0, 0.0),
    };
    let feet = zombie.feet();
    // The visor's eyes are three and one pixels left of its origin, sixteen
    // up; flipped, the sprite's columns mirror about its origin.
    [-3.0, -1.0].map(|left| {
        let across = if zombie.facing_left { -(left + x) - 1.0 } else { left + x };
        vec2(feet.x + across, feet.y - 16.0 + y)
    })
}

fn wizard_frame(wizard: &Wizard) -> u32 {
    if wizard.down {
        BREATHE
    } else if wizard.cast_show > 0 {
        CAST
    } else if wizard.walk == 0 {
        STAND
    } else {
        WALK[((wizard.walk - 1) / WALK_STEPS) as usize % WALK.len()]
    }
}

pub fn draw(world: &World, seat: usize, d: &mut DrawList) {
    d.clear(world.tuning.bg_color);
    // A seat that reads the codex sees its pages, and on the spells' page the
    // stage through them; the match is under the pages, not drawn.
    let reader = seat.min(SEATS - 1);
    match codex::staged(world, reader) {
        Some(stage) => scene(&stage, codex::stage_camera(), d),
        None if codex::open(world, reader) => {}
        None => {
            scene(world, camera_of(world, seat), d);
            own_hearts(world, seat, d);
        }
    }
    d.camera(Vec2::ZERO);
    if codex::open(world, reader) {
        // The bars over and under the pages are the pages' ink, on any page.
        let (top, bottom) = (codex::PANEL.y, codex::PANEL.bottom());
        d.rect(Rect::new(0.0, 0.0, CANVAS_W, top), INK);
        d.rect(Rect::new(0.0, bottom, CANVAS_W, CANVAS_H - bottom), INK);
    }
    hud(world, seat, d);
}

/// Under the seat's own wizard, and no other, a row of its hearts: the one
/// figure on the map that is the player's own, picked out from teammates of
/// like robes. Drawn after the lights, so the dark does not hide it.
fn own_hearts(world: &World, seat: usize, d: &mut DrawList) {
    let Some(own) = world.seats.get(seat) else {
        return;
    };
    if !own.in_play() || own.wizard.down {
        return;
    }
    let max = own.hearts_most(&world.tuning, world.chapter);
    let width = (max * OWN_PIP) as f32 + 1.0;
    let feet = own.wizard.feet();
    let left = (feet.x - width / 2.0).round();
    let top = feet.y + 2.0;
    d.rect(Rect::new(left, top, width, 4.0), INK)
        .tag("own_hearts", seat as u32);
    for heart in 0..max {
        let color = if heart < own.wizard.hearts {
            HEART
        } else {
            HEART_GONE
        };
        let x = left + 1.0 + (heart * OWN_PIP) as f32;
        d.rect(Rect::new(x, top + 1.0, (OWN_PIP - 1) as f32, 2.0), color)
            .tag("own_heart", heart);
    }
}

/// The steps before a breather's most when the top line counts the picking down.
const PICK_COUNTED: u32 = 600;

/// The pixels a heart takes in the row under one's own wizard, its gap with it.
const OWN_PIP: u32 = 4;

/// The world under the HUD, as seen with the canvas's top-left at `camera`
/// on the map: the map, the shadows, the figures, the lights and the glow.
pub fn scene(world: &World, camera: Vec2, d: &mut DrawList) {
    let tick = world.tick;
    let torches: Vec<Cell> = world.map.spawns_of("torch").collect();
    let braziers: Vec<Cell> = world.map.spawns_of("brazier").collect();
    let windows: Vec<Cell> = world.map.spawns_of("lit").collect();
    d.camera(camera);
    d.tiles(&world.map).tag("farm", 0);

    // The way on: a shut gate in the wall till it opens, then a lit road;
    // and the gate the team came in by, shut behind it.
    let open = chapters::way_open(world);
    for cell in chapters::way_cells(world) {
        gate(d, world.map.cell_rect(cell), open, tick);
    }
    for cell in world.map.spawns_of("shut_gate") {
        gate(d, world.map.cell_rect(cell), false, tick);
    }
    // The keep's gates that take turns: each shut now is barred.
    if crate::waves::turning(world) {
        let open = crate::waves::open_runs(world);
        for (index, run) in crate::waves::gate_runs(&world.map).iter().enumerate() {
            if open.contains(&index) {
                continue;
            }
            for cell in run {
                gate(d, world.map.cell_rect(*cell), false, tick);
            }
        }
    }

    // A gate shut at its winch, and what a wave's task marks on the ground.
    if world.objective.is_some() {
        for (index, run) in crate::waves::gate_runs(&world.map).iter().enumerate() {
            if crate::objectives::shut(world, index) {
                for cell in run {
                    gate(d, world.map.cell_rect(*cell), false, tick);
                }
            }
        }
    }
    crate::objectives::ground(d, world);

    // Shadows on the ground: a step darker along each ramp.
    let shadow = Color::BLACK;
    for (index, slot) in world.in_play() {
        let feet = slot.wizard.feet();
        d.ellipse(feet - vec2(0.0, 1.0), 4.0, 2.0, shadow)
            .blend(Blend::Darker)
            .tag("shadow", index as u32);
    }
    for zombie in &world.zombies {
        let w = zombie.kind.width();
        d.ellipse(zombie.feet() - vec2(0.0, 1.0), w as f32 * 0.66, 2.0, shadow)
            .blend(Blend::Darker)
            .tag("shadow", zombie.id);
    }
    for orb in &world.orbs {
        d.ellipse(orb.ground(), 2.0, 1.0, shadow)
            .blend(Blend::Darker)
            .tag("shadow", orb.id);
    }
    for bile in &world.biles {
        d.ellipse(bile.ground(), 2.0, 1.0, shadow)
            .blend(Blend::Darker)
            .tag("shadow", bile.id);
    }
    // A thunderhead's cloud darkens the ground it hangs over.
    for cloud in world
        .patches
        .iter()
        .filter(|patch| patch.spell == Spell::Thunder)
    {
        let size = (cloud.left().min(0.15) / 0.15).max(0.4);
        d.ellipse(cloud.pos, 10.0 * size, 3.5 * size, shadow)
            .blend(Blend::Darker)
            .tag("shadow", cloud.id);
    }

    fx::heaps(d, world);

    // The figures, the farther up the map first.
    let mut figures: Vec<(f32, u32, Figure)> = Vec::new();
    for (index, slot) in world.in_play() {
        figures.push((slot.wizard.feet().y, index as u32, Figure::Wizard(index)));
    }
    for (index, zombie) in world.zombies.iter().enumerate() {
        figures.push((zombie.feet().y, zombie.id + 100, Figure::Zombie(index)));
    }
    for (index, cell) in torches.iter().enumerate() {
        let y = world.map.cell_rect(*cell).bottom();
        figures.push((y, index as u32, Figure::Torch(index)));
    }
    if let Some(cart) = crate::objectives::cart_at(world).filter(|_| crate::objectives::cart_ends(world)) {
        let foot = vec2(cart.x.round(), cart.y.round() + 4.0);
        figures.push((foot.y, 90, Figure::Cart(foot)));
    }
    if let Some(beacon) = crate::objectives::beacon_at(world) {
        let foot = vec2(beacon.x, beacon.y + 4.0);
        figures.push((foot.y, 91, Figure::Beacon(foot)));
    }
    for (index, cell) in braziers.iter().enumerate() {
        let y = world.map.cell_rect(*cell).bottom();
        figures.push((y, 50 + index as u32, Figure::Brazier(index)));
    }
    for spikes in &world.spikes {
        for (index, (along, across)) in spikes.each().enumerate() {
            let Some(frame) = fx::spike_frame(spikes, along) else {
                continue;
            };
            let at = spikes.at(along, across) + vec2(0.0, fx::SPIKE_GROUND);
            let foot = vec2(at.x.round(), at.y.round());
            let lean = fx::wobble(index as u32, spikes.id + 1).is_multiple_of(2);
            let order = spikes.id.wrapping_mul(64).wrapping_add(index as u32);
            figures.push((foot.y, order, Figure::Spike(foot, frame, lean)));
        }
    }
    for patch in world.patches.iter().filter(|p| p.spell == crate::Spell::Quake) {
        for (index, (at, frame, lean)) in fx::quake_spikes(patch).into_iter().enumerate() {
            let foot = vec2(at.x.round(), at.y.round());
            let order = patch.id.wrapping_mul(64).wrapping_add(index as u32);
            figures.push((foot.y, order, Figure::Spike(foot, frame, lean)));
        }
    }
    figures.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (_, _, figure) in &figures {
        match *figure {
            Figure::Wizard(index) => {
                let wizard = &world.seats[index].wizard;
                // A guarded wizard blinks.
                if wizard.guard > 0 && !wizard.down && (wizard.guard / 4) % 2 == 1 {
                    continue;
                }
                // One who is down lies on its side.
                let turn = if wizard.down {
                    std::f32::consts::FRAC_PI_2
                } else {
                    0.0
                };
                // A dash leaves pale ghosts of the wizard behind it.
                if wizard.dash > 0 && !wizard.down && wizard.hop.is_none() {
                    for back in [8.0, 4.0] {
                        let at = wizard.feet() - wizard.dash_way * back;
                        d.sprite(ROBES[index], vec2(at.x.round(), at.y.round()))
                            .frame(wizard_frame(wizard))
                            .flip_x(wizard.facing_left)
                            .blend(Blend::Lighter)
                            .tag("dash_ghost", index as u32);
                    }
                }
                // Over an edge it is drawn in the air, in an arc.
                let lift = wizard.hop.map_or(0.0, |hop| hop.lift().round());
                d.sprite(ROBES[index], wizard.feet() - vec2(0.0, lift))
                    .frame(wizard_frame(wizard))
                    .flip_x(wizard.facing_left)
                    .rotate(turn)
                    .tag("wizard", index as u32);
            }
            Figure::Zombie(index) => {
                let zombie = &world.zombies[index];
                let lunge = zombie.lunging(&world.tuning.zombie.lunge);
                let frame = match (lunge, zombie.pass()) {
                    // Over an edge: a ghoul hand over hand, a walker as it
                    // leaps.
                    _ if zombie.hop.is_some() && zombie.kind == crate::Kind::Ghoul => CLIMBING,
                    _ if zombie.hop.is_some() && zombie.kind == crate::Kind::Walker => LEAP,
                    (Some(Lunge::Windup), _) => CROUCH,
                    (Some(Lunge::Leap), _) => LEAP,
                    // A rider gallops in its own two frames, and wheels with
                    // its lance lowered.
                    (_, Some(crate::rider::Pass::Gallop)) => GALLOP + (tick / 5) % 2,
                    (_, Some(crate::rider::Pass::Wheel)) => LOWERED,
                    _ => (zombie.walk / zombie.kind.shamble()) % 2,
                };
                let sprite = sprite_of(zombie);
                let at = zombie_drawn_at(zombie, lunge)
                    - vec2(0.0, zombie.hop.map_or(0.0, |hop| hop.lift().round()))
                    - vec2(0.0, crate::zombies::caught_lift(zombie, tick));
                // A bog dead rising is ripples in the water, then itself.
                let rise = world.tuning.zombie.witchcraft.rise;
                if zombie.rise > 0 {
                    let t = 1.0 - zombie.rise as f32 / rise.max(1) as f32;
                    let reach = 3.0 + 6.0 * t;
                    d.stroke(&crate::fx::ring(zombie.feet(), reach, reach * 0.5, 14), 1.0, WITCH)
                        .closed()
                        .tag("rising", zombie.id);
                    if zombie.rise * 2 > rise {
                        continue;
                    }
                }
                // A wraith shown is drawn as any other; faded, only its eyes
                // show, faintly, so it can be followed.
                if zombie.kind == crate::Kind::Wraith {
                    let fade = &world.tuning.zombie.fade;
                    if crate::undead::faded(zombie, tick, fade) {
                        for eye in [vec2(-1.0, -9.0), vec2(1.0, -9.0)] {
                            d.rect(Rect::new(at.x + eye.x, at.y + eye.y, 1.0, 1.0), WRAITH_EYES)
                                .blend(Blend::Add)
                                .tag("wraith_eyes", zombie.id);
                        }
                    } else {
                        d.sprite(sprite, at)
                            .frame(frame)
                            .flip_x(zombie.facing_left)
                            .tag("zombie", zombie.id);
                    }
                    continue;
                }
                d.sprite(sprite, at)
                    .frame(frame)
                    .flip_x(zombie.facing_left)
                    .tag("zombie", zombie.id);
                // A hit its armor took glints instead.
                if zombie.flash > 0 && zombie.clink == 0 {
                    d.sprite(sprite, at)
                        .frame(frame)
                        .flip_x(zombie.facing_left)
                        .blend(Blend::Lighter);
                }
                // A rider's eyes burn in its visor, over the dark.
                if zombie.kind == crate::Kind::Rider {
                    for eye in rider_eyes(zombie, frame) {
                        d.rect(Rect::new(eye.x, eye.y, 1.0, 1.0), crate::fx::RIDER_EYES)
                            .blend(Blend::Add)
                            .tag("rider_eyes", zombie.id);
                    }
                }
                // Crouched to lunge, its eyes flare: the tell to get away.
                if lunge == Some(Lunge::Windup) {
                    for eye in lunge_eyes(zombie) {
                        d.rect(Rect::new(eye.x, eye.y, 1.0, 1.0), LUNGE_EYES)
                            .tag("lunge_eyes", zombie.id);
                    }
                }
            }
            Figure::Cart(foot) => {
                let rolled = world.objective.as_ref().map_or(0.0, |objective| objective.rolled);
                d.sprite("cart", foot).frame((rolled / 2.0) as u32 % 2).tag("cart", 0);
            }
            Figure::Beacon(foot) => {
                // Cold till its task is done; catching as it is held.
                let lit = match &world.objective {
                    Some(objective) if objective.task == crate::objectives::Task::Beacon => {
                        objective.done || crate::objectives::share_done(world) > 0.5
                    }
                    _ => false,
                };
                let frame = if lit { 1 + (tick / 7) % 2 } else { 0 };
                d.sprite("beacon", foot).frame(frame).tag("beacon", 0);
            }
            Figure::Torch(index) => {
                let square = world.map.cell_rect(torches[index]);
                let foot = vec2(square.center().x, square.bottom());
                d.sprite("torch", foot)
                    .frame((tick / 9 + index as u32) % 2)
                    .tag("torch", index as u32);
            }
            Figure::Brazier(index) => {
                let square = world.map.cell_rect(braziers[index]);
                let foot = vec2(square.center().x, square.bottom());
                d.sprite("brazier", foot)
                    .frame((tick / 7 + index as u32) % 2)
                    .tag("brazier", index as u32);
            }
            Figure::Spike(foot, frame, lean) => {
                d.sprite("spike", foot)
                    .frame(frame)
                    .flip_x(lean)
                    .tag("spike", frame);
            }
        }
    }

    fx::ground_bursts(d, world);

    // The bar of a stand-up over a wizard who is down.
    for (index, slot) in world.in_play() {
        let wizard = &slot.wizard;
        if !wizard.down {
            continue;
        }
        let revive_steps = crate::wizards::stand_up_steps(world, wizard.center())
            .unwrap_or(world.tuning.wizard.revive_steps)
            .max(1);
        let top = wizard.feet() - vec2(6.0, 20.0);
        d.rect(Rect::new(top.x, top.y, 12.0, 3.0), INK)
            .tag("revive", index as u32);
        // A wizard alone lying down for a stand-up of their own fills it by
        // the lie's count; else a friend beside them does.
        let done = if world.waves.lone_down > 0 {
            world.waves.lone_down
        } else {
            wizard.revive
        };
        let filled = 12.0 * done.min(revive_steps) as f32 / revive_steps as f32;
        if filled >= 1.0 {
            d.rect(Rect::new(top.x, top.y + 1.0, filled.floor(), 1.0), BONE)
                .tag("revive", index as u32);
        }
    }

    crate::objectives::bars(d, world);

    // Dusk, and what lights it.
    // The engine's most with room (A158): overlapping lights add in full up
    // to `light_max` over the dusk, then only a little more, eased into
    // `light_room`, so a crowd of spells never burns the ground white.
    d.lights_soft(
        chapters::ambient(world),
        world.tuning.light_max,
        world.tuning.light_room,
    );
    for (index, cell) in torches.iter().enumerate() {
        let center = world.map.cell_rect(*cell).center() - vec2(0.0, 3.0);
        let flicker = [0.0, 3.0, 1.0, 4.0][((tick / 7 + index as u32 * 3) % 4) as usize];
        d.light(center, 62.0 + flicker, TORCH_LIGHT)
            .bands(5)
            .dither()
            .shadows(&world.map)
            .soak(HOUSE_SOAK)
            .tag("torch_light", index as u32);
    }
    // A lit window: its light falls out on the street under it, and back up
    // the house's own front.
    for (index, cell) in windows.iter().enumerate() {
        let square = world.map.cell_rect(*cell);
        let sill = vec2(square.center().x, square.bottom() + 1.0);
        let flicker = [0.0, 1.0, 0.0, 2.0][((tick / 11 + index as u32 * 3) % 4) as usize];
        d.light(sill, 26.0 + flicker, WINDOW_LIGHT)
            .bands(4)
            .dither()
            .shadows(&world.map)
            .soak(HOUSE_SOAK)
            .tag("window_light", index as u32);
    }
    // A brazier throws a wider, redder light than a torch.
    for (index, cell) in braziers.iter().enumerate() {
        let center = world.map.cell_rect(*cell).center() - vec2(0.0, 6.0);
        let flicker = [0.0, 4.0, 2.0, 5.0][((tick / 6 + index as u32 * 5) % 4) as usize];
        d.light(center, 84.0 + flicker, BRAZIER_LIGHT)
            .bands(5)
            .dither()
            .shadows(&world.map)
            .soak(KEEP_SOAK)
            .tag("brazier_light", index as u32);
    }
    // The open way glows gold, a beat on the beat of its stripes.
    if chapters::way_open(world) {
        for (index, cell) in chapters::way_cells(world).into_iter().enumerate() {
            let center = world.map.cell_rect(cell).center();
            let beat = ((tick / 8) % 4) as f32 * 2.0;
            d.light(center, 40.0 + beat, Color::hex(0xe0b040))
                .bands(4)
                .dither()
                .tag("way_light", index as u32);
        }
    }
    for (index, slot) in world.in_play() {
        let wizard = &slot.wizard;
        let radius = if wizard.down { 18.0 } else { 34.0 };
        d.light(wizard.hand(), radius, STAFF_LIGHT)
            .bands(5)
            .dither()
            .shadows(&world.map)
            .tag("staff_light", index as u32);
    }
    fx::lights(d, world);
    crate::objectives::lights(d, world);

    // The spells' glow, drawn bright over the dusk.
    d.layer();
    flames(world, &torches, &braziers, d);
    lit_windows(world, &windows, d);
    fx::glow(d, world);
    crate::objectives::glow(d, world);
    d.end_layer().glow(3, 150).tag("glow", 0);
    fx::hex_cores(d, world);
    fx::shockwaves(d, world);
}

/// The flames of the torches and braziers, drawn bright over the dark as a
/// spell's glow is, so a torch reads as a fire on a post and not as one more
/// post of a fence: a hot core in a ring of orange, flickering.
fn flames(world: &World, torches: &[Cell], braziers: &[Cell], d: &mut DrawList) {
    let tick = world.tick;
    let fires = (torches.iter().map(|cell| (*cell, 8.0, 0u32)))
        .chain(braziers.iter().map(|cell| (*cell, 8.0, 1u32)));
    for (index, (cell, rise, brazier)) in fires.enumerate() {
        let square = world.map.cell_rect(cell);
        let foot = vec2(square.center().x, square.bottom());
        let lick = ((tick / 5 + index as u32 * 3) % 3) as f32 - 1.0;
        let flame = foot - vec2(0.0, rise + brazier as f32);
        let (wide, tall) = if brazier == 1 { (5.0, 3.0) } else { (3.0, 3.0) };
        d.rect(Rect::centered(flame, wide, tall), FIRE[1].with_alpha(150))
            .blend(Blend::Add)
            .tag("flame", index as u32);
        d.rect(
            Rect::centered(flame + vec2(lick * 0.5, -1.0), 1.0, 2.0),
            FIRE[3],
        )
        .blend(Blend::Add)
        .tag("flame", index as u32);
    }
}

/// The glass of each lit window, drawn bright over the dark as a flame is: a
/// candle's gold in the pane, a bar across it, dimmer on a beat of its own.
fn lit_windows(world: &World, windows: &[Cell], d: &mut DrawList) {
    for (index, cell) in windows.iter().enumerate() {
        let square = world.map.cell_rect(*cell);
        let low = (world.tick / 11 + index as u32 * 3) % 4 == 3;
        let glass = Rect::new(square.x + 2.0, square.y + 2.0, 4.0, 3.0);
        let alpha = if low { 170 } else { 215 };
        d.rect(glass, WINDOW_GLASS.with_alpha(alpha))
            .tag("lit_window", index as u32);
        d.rect(Rect::new(glass.x, glass.y + 1.0, glass.w, 1.0), FIRE[1])
            .tag("lit_window", index as u32);
    }
}

/// A gate in a cell of the wall: two timber doors with iron bands while it is
/// shut; open, a warm threshold whose light pulses outward.
fn gate(d: &mut DrawList, cell: Rect, open: bool, tick: u32) {
    const TIMBER: Color = Color::hex(0x80553a);
    const TIMBER_DARK: Color = Color::hex(0x553529);
    const IRON: Color = Color::hex(0x24223a);
    if open {
        // The gate swung back: a dark road with gold stripes that run out
        // along it, two at a time.
        let pulse = ((tick / 8) % 4) as f32 * 2.0;
        d.rect(cell, Color::hex(0x2e2030)).tag("way", 1);
        for step in [0.0, 4.0] {
            let at = (pulse + step) % 8.0;
            d.rect(
                Rect::new(cell.x + at, cell.y + 1.0, 1.0, cell.h - 2.0),
                Color::hex(0xe0b040),
            )
            .blend(Blend::Add)
            .tag("way", 1);
            d.rect(
                Rect::new(cell.x + 1.0, cell.y + at, cell.w - 2.0, 1.0),
                Color::hex(0x8a6a2a),
            )
            .blend(Blend::Add)
            .tag("way", 1);
        }
        return;
    }
    d.rect(cell, TIMBER).tag("gate", 0);
    for x in [cell.x + 2.0, cell.x + 5.0] {
        d.rect(Rect::new(x, cell.y, 1.0, cell.h), TIMBER_DARK)
            .tag("gate", 0);
    }
    for y in [cell.y + 1.0, cell.y + 6.0] {
        d.rect(Rect::new(cell.x, y, cell.w, 1.0), IRON)
            .tag("gate", 0);
    }
}

/// While the way is open and off the screen, an arrow at the screen's edge
/// that points to it.
fn way_arrow(world: &World, seat: usize, d: &mut DrawList) {
    let way = chapters::way_cells(world);
    if way.is_empty() {
        return;
    }
    let mut middle = Vec2::ZERO;
    for cell in &way {
        middle += world.map.cell_rect(*cell).center();
    }
    let on = middle / way.len() as f32 - camera_of(world, seat);
    edge_arrow(on, Color::hex(0xe0b040), ("way_arrow", 0), arrow_room(world, seat), d);
}

/// For each friend who is down and off the screen, an arrow in their robe's
/// color at the screen's edge that points to them, with a heart at its foot,
/// so whoever is up knows where to go to stand them up.
fn friend_arrows(world: &World, seat: usize, d: &mut DrawList) {
    let camera = camera_of(world, seat);
    for (index, friend) in world.in_play() {
        if index == seat || !friend.wizard.down {
            continue;
        }
        let on = friend.wizard.center() - camera;
        if let Some(foot) = edge_arrow(on, ROBE_COLORS[index], ("friend_arrow", index as u32), arrow_room(world, seat), d) {
            d.rect(Rect::new(foot.x - 1.0, foot.y - 1.0, 3.0, 3.0), HEART)
                .tag("friend_arrow", index as u32);
        }
    }
}

/// The color of the arrow to a boss off the screen: the bosses' violet of
/// the codex, apart from the way's gold, the gates' red and the robes.
pub const BOSS_ARROW: Color = LICH;

/// For each boss up and off the screen, an arrow at the screen's edge that
/// points to it, so the team can find the one that keeps off (playtest,
/// 2026-12-16: the witch doctor was hard to find in the fen's reeds).
fn boss_arrows(world: &World, seat: usize, d: &mut DrawList) {
    if world.waves.phase != Phase::Wave {
        return;
    }
    let camera = camera_of(world, seat);
    for (index, zombie) in world.zombies.iter().enumerate() {
        let rider = zombie.kind == crate::Kind::Rider;
        if !(zombie.kind.boss() || rider) || zombie.health == 0 {
            continue;
        }
        let on = zombie.body.center() - camera;
        if let Some(foot) = edge_arrow(on, BOSS_ARROW, ("boss_arrow", index as u32), arrow_room(world, seat), d) {
            d.rect(Rect::new(foot.x - 1.0, foot.y - 1.0, 3.0, 3.0), BOSS_ARROW)
                .tag("boss_arrow", index as u32);
        }
    }
}

/// An arrow at the screen's edge to the wave's task when it is off the
/// screen: the beacon, the nearest winch of a gate still open, or the cart.
fn task_arrow(world: &World, seat: usize, d: &mut DrawList) {
    if world.waves.phase != Phase::Wave {
        return;
    }
    let from = world.seats[seat].wizard.center();
    if let Some((at, _)) = crate::objectives::place(world, from) {
        let on = at - camera_of(world, seat);
        if let Some(foot) = edge_arrow(on, crate::objectives::GOLD, ("task_arrow", 0), arrow_room(world, seat), d) {
            d.rect(Rect::new(foot.x - 1.0, foot.y - 1.0, 3.0, 3.0), crate::objectives::GOLD)
                .tag("task_arrow", 0);
        }
    }
}

/// Steps before a wave comes in that its gates are marked, and steps into
/// the wave that the marks stay.
pub const WARN_BEFORE: u32 = 300;
pub const WARN_INTO: u32 = 90;
/// The marks' red.
const WARN: Color = Color::hex(0xd8463c);

/// The gates the zombies come in by, each a run of gate cells side by side,
/// as the middle of each run on the map.
pub fn gates(world: &World) -> Vec<Vec2> {
    let runs = crate::waves::gate_runs(&world.map);
    runs.iter()
        .map(|run| {
            let mut sum = Vec2::ZERO;
            for cell in run {
                sum += world.map.cell_rect(*cell).center();
            }
            sum / run.len() as f32
        })
        .collect()
}

/// Whether the gates are marked now: the last seconds before a wave, all
/// the while a breather that has run out waits on a pick, and the wave's
/// first moments. Not before the way on opens, when no wave comes.
pub fn warning(world: &World) -> bool {
    let waves = &world.waves;
    // The lich's wave when none comes with it (`[zombie.cast] wave_share`):
    // its share of the next wave rounds to none.
    let share = crate::lich::wave_share(world);
    let wizards = world.in_play().count() as u32;
    let whole = crate::waves::size_of(&world.tuning.waves, waves.wave + 1, wizards);
    let lich_alone = (whole as f32 * share).round() < 1.0;
    match waves.phase {
        Phase::Lead => waves.timer <= WARN_BEFORE,
        Phase::Breather => {
            waves.timer <= WARN_BEFORE
                && !chapters::done(world)
                && !(lich_alone && crate::lich::due(world))
        }
        Phase::Wave => {
            (waves.in_phase < WARN_INTO && waves.size > 0)
                || surge_coming(world)
                || crate::waves::opening(world).is_some()
        }
        _ => false,
    }
}

/// Whether a boss's wave has a surge coming within the warning's last two
/// seconds, or one that came in within `WARN_INTO` steps.
fn surge_coming(world: &World) -> bool {
    let waves = &world.waves;
    let every = world.tuning.waves.surge.every;
    waves.boss
        && every > 0
        && (waves.surge_in <= SURGE_WARN || waves.surge_in + WARN_INTO > every)
}

/// Steps before a boss's surge that the gates are marked.
pub const SURGE_WARN: u32 = 120;

/// Before a wave, where it will come in: a red ring that pulses round each
/// gate on the screen, and a red arrow at the screen's edge to each gate off
/// it, so the team can stand where it means to meet them.
fn gate_warnings(world: &World, seat: usize, d: &mut DrawList) {
    if !warning(world) {
        return;
    }
    let camera = camera_of(world, seat);
    let pulse = (world.tick / 10) % 3;
    // Where the gates turn, only those the dead will come in by: the one
    // about to open while its horn has sounded, else those open.
    let marked = match crate::waves::opening(world) {
        Some((gate, _)) => vec![gate],
        None => crate::waves::open_runs(world),
    };
    for (index, gate) in gates(world).into_iter().enumerate() {
        if !marked.contains(&index) {
            continue;
        }
        let on = gate - camera;
        let tag = ("gate_warn", index as u32);
        if edge_arrow(on, WARN, tag, arrow_room(world, seat), d).is_none() {
            let reach = 8.0 + pulse as f32 * 3.0;
            let points = fx::ring(on, reach, reach * 0.55, 20);
            d.stroke(&points, 1.0, WARN.with_alpha(230 - 60 * pulse as u8))
                .closed()
                .tag(tag.0, tag.1);
        }
    }
}

/// Steps between two beats of a last heart, and how long a beat shows.
pub const BEAT_EVERY: u32 = 40;
pub const BEAT_SHOWS: u32 = 8;

/// A wizard on its last heart: that heart beats, bigger and brighter, and
/// the edge of the map's part of the screen flushes red with it, so the
/// player feels it without looking up.
fn last_heart(world: &World, own: &crate::wizards::Seat, d: &mut DrawList) {
    if own.wizard.down || own.wizard.hearts != 1 || world.tick % BEAT_EVERY >= BEAT_SHOWS {
        return;
    }
    let max = own.hearts_most(&world.tuning, world.chapter);
    let x = CANVAS_W - 4.0 - max as f32 * 6.0;
    d.sprite("heart_beat", vec2(x - 1.0, 3.0))
        .tag("last_heart", 0);
    let edge = HEART.with_alpha(110);
    let screen = MAP_SCREEN;
    for line in [
        Rect::new(screen.x, screen.y, screen.w, 1.0),
        Rect::new(screen.x, screen.bottom() - 1.0, screen.w, 1.0),
        Rect::new(screen.x, screen.y, 1.0, screen.h),
        Rect::new(screen.right() - 1.0, screen.y, 1.0, screen.h),
    ] {
        d.rect(line, edge).tag("last_heart", 1);
    }
}

/// The part of the canvas between the bars, where the map shows.
const MAP_SCREEN: Rect = Rect::new(0.0, 11.0, CANVAS_W, 158.0);

/// How near the bars an arrow at the screen's edge may come: under a boss's
/// health at the top, and at the bottom over the slots on the left and the
/// words in the corner on the right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrowRoom {
    top: f32,
    left: (f32, f32),
    right: f32,
}

/// The left of the words in the corner.
const CORNER_X: f32 = 214.0;

/// The right of the spells' squares and their buttons, as many as `own` has,
/// and an arrow's half beyond.
fn slots_right(own: &crate::wizards::Seat) -> f32 {
    let last = if own.ultimate.is_some() {
        ULTIMATE_SQUARE
    } else {
        picks::SLOT_SQUARES[own.open() - 1]
    };
    last.right() + KEY_GAP + 16.0 + 10.0
}

/// The room for `seat`'s arrows, by what its HUD shows now.
pub fn arrow_room(world: &World, seat: usize) -> ArrowRoom {
    let seat = seat.min(SEATS - 1);
    let own = &world.seats[seat];
    let boss = world.zombies.iter().any(|zombie| zombie.kind.boss());
    ArrowRoom {
        top: if boss { 30.0 } else { 19.0 },
        // As wide as the line on how to swap, and longer with a slot taken up.
        left: if picks::may_swap(world, seat) {
            let line = if own.swap_from.is_some() { 184.0 } else { 152.0 };
            (slots_right(own).max(line), 129.0)
        } else {
            (slots_right(own), 141.0)
        },
        right: if waves::may_ready(world, seat) {
            124.0
        } else if codex_offered(world, own) {
            136.0
        } else {
            161.0
        },
    }
}

/// An arrow at the screen's edge pointing to `on`, a point on the canvas,
/// when it is off the map's part of the screen: a solid dart edged in ink, so
/// it reads over any ground, kept in `room`. Gives the arrow's foot.
fn edge_arrow(
    on: Vec2,
    color: Color,
    tag: (&'static str, u32),
    room: ArrowRoom,
    d: &mut DrawList,
) -> Option<Vec2> {
    let screen = MAP_SCREEN;
    if screen.contains(on) {
        return None;
    }
    let center = screen.center();
    let to = (on - center).normalized();
    let x = (center.x + to.x * 150.0).clamp(8.0, CANVAS_W - 8.0);
    let low = if x > CORNER_X {
        room.right
    } else if x < room.left.0 {
        room.left.1
    } else {
        161.0
    };
    let edge = vec2(x, (center.y + to.y * 150.0).clamp(room.top, low));
    let side = vec2(-to.y, to.x);
    let (kind, index) = tag;
    let tip = edge + to * 5.0;
    let foot = edge - to * 5.0;
    d.triangle(
        tip + to * 2.5,
        foot - to * 1.5 + side * 7.0,
        foot - to * 1.5 - side * 7.0,
        INK,
    )
    .tag(kind, index);
    d.triangle(tip, foot + side * 4.5, foot - side * 4.5, color)
        .tag(kind, index);
    // The notch in its back makes it a dart and not a wedge.
    d.triangle(edge - to * 2.0, foot + side * 2.0, foot - side * 2.0, INK)
        .tag(kind, index);
    Some(edge - to * 9.0)
}

/// Text in the middle of the canvas across, its top at `y`.
fn centered(d: &mut DrawList, y: f32, text: String, scale: u32, color: Color) {
    // A button's mark is as wide as the name it shows.
    let width = 8.0 * scale as f32 * crate::controls::shown_len(&text) as f32;
    let x = ((CANVAS_W - width) / 2.0).floor();
    let band = Rect::new(x - 4.0, y - 3.0, width + 8.0, 8.0 * scale as f32 + 6.0);
    d.rect(band, INK.with_alpha(170)).tag("banner", 2);
    // Ink a pixel down and right, so it reads over the grass.
    d.text_scaled(vec2(x + 1.0, y + 1.0), text.clone(), scale, INK)
        .tag("banner", 1);
    d.text_scaled(vec2(x, y), text, scale, color)
        .tag("banner", 0);
}

/// The top line in `width` pixels: whole where it fits, or with teammates'
/// hearts beside it, only its second half, which is what changes.
fn fitted(line: String, width: f32) -> String {
    if 8.0 * line.len() as f32 <= width {
        return line;
    }
    match line.split_once("  ") {
        Some((_, rest)) => rest.to_string(),
        None => line,
    }
}

/// A wizard's hat and face, five pixels by seven, in seat `index`'s robe: who
/// a count of hearts or of zombies is of.
fn wizard_head(d: &mut DrawList, at: Vec2, tag: (&'static str, u32), index: usize) {
    let robe = ROBE_COLORS[index];
    for (x, y, w, h, color) in [
        (2.0, 0.0, 1.0, 1.0, robe),
        (1.0, 1.0, 2.0, 1.0, robe),
        (1.0, 2.0, 3.0, 1.0, robe),
        (0.0, 3.0, 5.0, 1.0, robe),
        (1.0, 4.0, 3.0, 2.0, BONE),
    ] {
        d.rect(Rect::new(at.x + x, at.y + y, w, h), color)
            .tag(tag.0, tag.1);
    }
}

/// A boss's name and its health under the top line, on a band of ink so both
/// read over any ground: the bar lit along its top, with a notch at each
/// quarter. `more` is the room to its right for what else is told of it.
fn boss_bar(d: &mut DrawList, name: &str, color: Color, health: u32, most: u32, more: f32) {
    let bar = BOSS_BAR;
    let left = bar.x - 8.0 * name.len() as f32 - 8.0;
    let band = Rect::new(left - 3.0, 11.0, bar.right() + 3.0 + more - left + 3.0, 11.0);
    d.rect(band, INK.with_alpha(200)).tag("boss_bar", 1);
    d.text(vec2(left, 13.0), name.to_string(), color)
        .tag("boss_bar", 0);
    let around = Rect::new(bar.x - 1.0, bar.y - 1.0, bar.w + 2.0, bar.h + 2.0);
    d.rect(around, icons::mix(INK, color, 0.45)).tag("boss_bar", 1);
    d.rect(bar, INK).tag("boss_bar", 1);
    let most = most.max(1);
    let full = (bar.w * health.min(most) as f32 / most as f32).ceil();
    if full >= 1.0 {
        d.rect(Rect::new(bar.x, bar.y, full, bar.h), color)
            .tag("boss_bar", 2);
        d.rect(Rect::new(bar.x, bar.y, full, 1.0), icons::mix(color, BONE, 0.5))
            .tag("boss_bar", 3);
        let foot = Rect::new(bar.x, bar.bottom() - 1.0, full, 1.0);
        d.rect(foot, icons::mix(color, INK, 0.4)).tag("boss_bar", 3);
    }
    for quarter in 1..4 {
        let x = bar.x + (bar.w * quarter as f32 / 4.0).floor();
        d.rect(Rect::new(x, bar.y, 1.0, bar.h), INK.with_alpha(150))
            .tag("boss_bar", 4);
    }
}

/// Where a boss's health is shown.
pub const BOSS_BAR: Rect = Rect::new(96.0, 14.0, 128.0, 5.0);

fn hud(world: &World, seat: usize, d: &mut DrawList) {
    let waves = &world.waves;
    let own = &world.seats[seat.min(SEATS - 1)];

    // The top line: the wave, and what is left of it or of the wait.
    d.rect(Rect::new(0.0, 0.0, CANVAS_W, 11.0), INK)
        .tag("hud", 1);
    let seconds = |steps: u32| steps.div_ceil(60);
    let line = match waves.phase {
        Phase::Lead if chapters::choosing(world) => {
            let left = world.tuning.chapters.choose.saturating_sub(waves.in_phase);
            format!("A NEW RUN  VOTES IN {}", seconds(left))
        }
        Phase::Lead => format!(
            "{}  WAVE {} IN {}",
            chapters::chapter(world).name,
            waves.wave + 1,
            seconds(waves.timer)
        ),
        Phase::Wave if crate::objectives::line(world).is_some() => {
            crate::objectives::line(world).unwrap_or_default()
        }
        Phase::Wave if world.objective.is_some() => {
            let left = waves.to_come as usize + world.zombies.len();
            format!("WAVE {}  {} LEFT", waves.wave, left)
        }
        Phase::Wave if waves.last && world.chapter == chapters::BARROW => {
            format!("WAVE {}  BARROW KING", waves.wave)
        }
        Phase::Wave if waves.last && crate::jailer::jailer(world).is_some() => {
            format!("WAVE {}  THE JAILER", waves.wave)
        }
        Phase::Wave if waves.last => format!("WAVE {}  THE LICH", waves.wave),
        Phase::Wave if crate::rider::riders_wave(world) && crate::rider::riding(world) => {
            let riders = waves.riders + crate::rider::on_horse(world);
            let name = if riders == 1 { "RIDER" } else { "RIDERS" };
            format!("WAVE {}  {riders} {name}", waves.wave)
        }
        Phase::Wave if waves.boss && world.chapter == chapters::FEN => {
            format!("WAVE {}  WITCH DOCTOR", waves.wave)
        }
        Phase::Wave if waves.boss && crate::regent::regent(world).is_some() => {
            format!("WAVE {}  THE MAD REGENT", waves.wave)
        }
        Phase::Wave if waves.boss => format!("WAVE {}  THE BUTCHER", waves.wave),
        Phase::Wave => {
            let left = waves.to_come as usize + world.zombies.len();
            format!("WAVE {}  {} LEFT", waves.wave, left)
        }
        // While anyone picks, no count: the breather waits for them, and
        // only its last seconds before its most are counted.
        Phase::Breather if waves::held_for_a_pick(world) => {
            let left = world.tuning.picks.hold.saturating_sub(waves.in_phase);
            if left <= PICK_COUNTED {
                format!("WAVE {} HELD  PICK IN {}", waves.wave, seconds(left))
            } else {
                format!("WAVE {} HELD  PICKING", waves.wave)
            }
        }
        Phase::Breather => format!("WAVE {} HELD  NEXT IN {}", waves.wave, seconds(waves.timer)),
        Phase::Fallen => format!("FALLEN AT WAVE {}", waves.wave),
        Phase::Way if waves.gathering > 0 => {
            let left = world.tuning.chapters.gather.saturating_sub(waves.gathering);
            format!("TO THE GATE  ALL GO IN {}", seconds(left))
        }
        Phase::Way => format!("{} IS OPEN", chapters::chapter(world).way),
        Phase::Dawn => format!("THE DAWN  {} WAVES HELD", waves.wave),
    };
    // In the menu's codex no clock runs.
    let line = if own.codex.paused { "PAUSED".to_string() } else { line };
    // Own hearts on the right; each teammate's beside them, in its robe.
    let max = own.hearts_most(&world.tuning, world.chapter);
    if own.in_play() {
        for heart in 0..max {
            let gone = u32::from(heart >= own.wizard.hearts);
            let x = CANVAS_W - 4.0 - (max - heart) as f32 * 6.0;
            d.sprite("heart", vec2(x, 3.0)).frame(gone).tag("heart", heart);
        }
        last_heart(world, own, d);
    }
    let mut x = CANVAS_W - 8.0 - max as f32 * 6.0;
    for (index, slot) in world.seats.iter().enumerate().rev() {
        if index == seat || !slot.here {
            continue;
        }
        let text = if slot.watching {
            "..".to_string()
        } else if slot.wizard.down {
            "X".to_string()
        } else if picks::card_up(world, index) {
            format!("{}..", slot.wizard.hearts)
        } else {
            slot.wizard.hearts.to_string()
        };
        x -= 8.0 * text.len() as f32 + 10.0;
        wizard_head(d, vec2(x, 2.0), ("teammate", index as u32), index);
        d.text(vec2(x + 7.0, 2.0), text, ROBE_COLORS[index])
            .tag("teammate", index as u32);
    }
    d.text(vec2(4.0, 2.0), fitted(line, x - 8.0), BONE)
        .tag("wave", waves.wave);

    // The codex lies over all the rest but the bar of keys, which says how
    // to read it.
    if codex::open(world, seat.min(SEATS - 1)) {
        codex::draw(world, seat.min(SEATS - 1), d);
        BAR.draw(&BAR.fit(codex::hints()), d);
        return;
    }

    // A boss's health, under the top line while it stands.
    let mut below = 12.0;
    let bosses = [
        (
            crate::lich::lich(world),
            "LICH",
            LICH,
            Some(crate::lich::health_for(world)),
        ),
        (
            crate::butcher::butcher(world),
            "BUTCHER",
            BUTCHER,
            Some(crate::butcher::health_for(world)),
        ),
        (crate::witch::witch(world), "WITCH", WITCH, None),
        (crate::king::king(world), "KING", KING, None),
        (crate::regent::regent(world), "REGENT", REGENT, None),
        (crate::jailer::jailer(world), "JAILER", JAILER, None),
    ];
    for (boss, name, color, most) in bosses {
        let Some(boss) = boss else {
            continue;
        };
        let king = boss.kind == crate::Kind::King;
        let stones = if king { world.stones.len() } else { 0 };
        let more = 5.0 * stones as f32;
        boss_bar(d, name, color, boss.health, most.unwrap_or(boss.full), more);
        // The king's stones, a pip each, lit till broken.
        for (index, stone) in world.stones.iter().enumerate().take(stones) {
            let x = BOSS_BAR.right() + 4.0 + 5.0 * index as f32;
            let pip = Rect::new(x, BOSS_BAR.y, 3.0, BOSS_BAR.h);
            let lit = if stone.broken { HEART_GONE } else { STONE_LIT };
            d.rect(pip, lit).tag("stone_pip", index as u32);
        }
        below = 23.0;
    }

    // What a teammate took off its card, for a few seconds: the newest.
    let newest = (world.seats.iter().enumerate())
        .filter(|(index, slot)| *index != seat && slot.here)
        .filter_map(|(index, slot)| slot.took.map(|took| (index, took)))
        .filter(|(_, took)| world.tick.saturating_sub(took.tick) < picks::TOOK_SHOWS)
        .max_by_key(|(index, took)| (took.tick, *index));
    if let Some((index, took)) = newest {
        let line = format!("{} TOOK {}", NAMES[index], took.choice.name());
        let x = ((CANVAS_W - 8.0 * line.len() as f32) / 2.0).floor();
        let band = Rect::new(x - 4.0, below, 8.0 * line.len() as f32 + 8.0, 11.0);
        d.rect(band, INK.with_alpha(170)).tag("took", index as u32);
        d.text(vec2(x + 1.0, below + 3.0), line.clone(), INK)
            .tag("took", index as u32);
        d.text(vec2(x, below + 2.0), line, ROBE_COLORS[index])
            .tag("took", index as u32);
    }

    // The spell of each slot over the bar of keys, in its glow, each filling as
    // it comes back.
    if own.in_play() {
        for slot in 0..own.open() {
            let spell = own.slots[slot].spell;
            let glow = fx::colors_of(spell);
            let wait = own.slots[slot].wait_of(&world.tuning);
            let square = picks::SLOT_SQUARES[slot];
            let at = vec2(square.x, square.y);
            // A breath of fire shows the breath it has left, draining.
            let breathed = own.wizard.breath[slot];
            let left = if breathed > 0 {
                breathed as f32 / world.tuning.spells.breath.steps.max(1) as f32
            } else {
                own.wizard.waits[slot] as f32 / wait.max(1) as f32
            };
            let ready = (icons::SIDE * (1.0 - left)).floor().max(0.0) as u32;
            let icon = icons::of_spell(spell);
            icons::tile(d, icon, square, &glow, ready, ("slot", slot as u32));
            // The square taken up to swap is ringed in bone, blinking.
            if own.swap_from == Some(slot as u8) && (world.tick / 15).is_multiple_of(2) {
                let ring = Rect::new(at.x - 1.0, at.y - 1.0, 14.0, 14.0);
                d.rect_outline(ring, BONE).tag("swap_from", slot as u32);
            }
            slot_ranks(d, at, &own.slots[slot], glow[1], slot as u32);
            slot_key(own, slot, d);
        }
        // Between waves, how to swap the spells of two buttons.
        if picks::may_swap(world, seat.min(SEATS - 1)) {
            let line = if own.swap_from.is_some() {
                "CLICK ANOTHER TO SWAP"
            } else {
                "CLICK TWO TO SWAP"
            };
            let width = 8.0 * line.len() as f32;
            d.rect(Rect::new(1.0, 138.0, width + 6.0, 11.0), INK.with_alpha(170))
                .tag("swap_word", 1);
            d.text(vec2(4.0, 140.0), line, SOFT).tag("swap_word", 0);
        }
        if let Some(spell) = own.ultimate {
            ultimate_square(world, own, spell, d);
        }
        dash_bar(world, own, d);
    }

    // Under the arrows at the screen's edge, so none is hidden by it.
    if codex_offered(world, own) {
        corner_word(d, crate::controls::CODEX_MARK, "CODEX", 157.0, "codex_word");
        // The bar of keys has no room for Shift beside three spells: the
        // dash is named here, between waves, with the codex.
        // Not under the boxes a new spell's slot is chosen from.
        let choosing = own.card.as_ref().is_some_and(|card| card.chosen_spell().is_some());
        if own.in_play() && !choosing {
            corner_word(d, buttons::SHIFT, "DASH", 145.0, "dash_word");
        }
    }
    // Ready up between waves: the button till the seat has, then who it
    // waits on.
    let me = seat.min(SEATS - 1);
    if !own.codex.open && waves::may_ready(world, me) {
        if !waves.ready[me] {
            corner_word(d, crate::controls::READY_MARK, "READY", 133.0, "ready_word");
        } else {
            let waiting = waves::not_ready(world);
            if waiting > 0 {
                corner_text(d, &format!("WAITING ON {waiting}"), 133.0, "ready_word");
            } else if picks::anyone_owes(world) {
                corner_text(d, "WAITING ON PICKS", 133.0, "ready_word");
            }
        }
    }
    gate_warnings(world, seat, d);
    friend_arrows(world, seat, d);
    boss_arrows(world, seat, d);
    task_arrow(world, seat, d);

    // A word in the middle when the run changes.
    if own.watching {
        centered(d, 60.0, "YOU JOIN WHEN".to_string(), 1, BONE);
        centered(d, 72.0, "THIS WAVE ENDS".to_string(), 1, BONE);
    } else {
        match waves.phase {
            // A wave with a task says what it is.
            Phase::Wave if world.objective.is_some() && waves.in_phase < 180 => {
                if let Some(objective) = &world.objective {
                    centered(d, 52.0, objective.task.name().to_string(), 2, DAWN);
                    centered(d, 76.0, objective.task.says().to_string(), 1, BONE);
                }
            }
            Phase::Wave
                if waves.last && world.chapter == chapters::BARROW && waves.in_phase < 150 =>
            {
                centered(d, 52.0, "THE BARROW KING".to_string(), 2, KING);
                centered(d, 76.0, "BREAK ITS STONES WHEN IT RISES".to_string(), 1, BONE);
            }
            Phase::Wave
                if waves.last
                    && world.chapter == chapters::DUNGEON
                    && world.tuning.zombie.jail.on
                    && waves.in_phase < 150 =>
            {
                centered(d, 52.0, "THE JAILER".to_string(), 2, JAILER);
                centered(d, 76.0, "STEP OFF THE LINE OF ITS CHAIN".to_string(), 1, BONE);
            }
            Phase::Wave if waves.last && waves.in_phase < 150 => {
                centered(d, 52.0, "THE LICH RISES".to_string(), 2, LICH);
                centered(
                    d,
                    76.0,
                    "STRIKE IT DOWN AND THE DEAD FALL".to_string(),
                    1,
                    BONE,
                );
            }
            Phase::Wave
                if waves.boss && world.chapter == chapters::FEN && waves.in_phase < 150 =>
            {
                centered(d, 52.0, "THE WITCH DOCTOR".to_string(), 2, WITCH);
                centered(d, 76.0, "BREAK ITS TOTEMS".to_string(), 1, BONE);
            }
            Phase::Wave
                if waves.boss
                    && world.chapter == chapters::PALACE
                    && world.tuning.zombie.regency.on
                    && waves.in_phase < 150 =>
            {
                centered(d, 52.0, "THE MAD REGENT".to_string(), 2, REGENT);
                centered(d, 76.0, "STAND CLEAR OF ITS DECREES".to_string(), 1, BONE);
            }
            Phase::Wave if crate::rider::riders_wave(world) && waves.in_phase < 150 => {
                centered(d, 52.0, "THE HOLLOW RIDERS".to_string(), 2, BUTCHER);
                centered(d, 76.0, "DASH ACROSS THEIR GALLOP".to_string(), 1, BONE);
            }
            Phase::Wave if waves.boss && waves.in_phase < 150 => {
                centered(d, 52.0, "THE BUTCHER".to_string(), 2, BUTCHER);
                centered(d, 76.0, "DASH OUT OF ITS CHARGE".to_string(), 1, BONE);
            }
            Phase::Wave if waves.in_phase < 100 => {
                centered(d, 52.0, format!("WAVE {}", waves.wave), 2, BONE);
            }
            Phase::Breather if picks::card_up(world, seat) => {}
            Phase::Breather if waves.in_phase < 100 => {
                centered(d, 52.0, "HELD".to_string(), 2, BONE);
            }
            Phase::Lead if chapters::choosing(world) => {}
            // Chapter III begins at the crossing: no gate shut behind.
            Phase::Lead
                if world.chapter == chapters::CROSSING
                    && waves.wave == 0
                    && waves.in_phase < 150 =>
            {
                centered(d, 40.0, chapters::CAMPAIGNS[2].0.to_string(), 1, DAWN);
                centered(d, 52.0, chapters::chapter(world).name.to_string(), 2, BONE);
                centered(d, 76.0, "TAKE THE HIGH GROUND".to_string(), 1, BONE);
            }
            // Chapter II begins on the square: no gate shut behind.
            Phase::Lead
                if world.chapter == chapters::SQUARE
                    && waves.wave == 0
                    && waves.in_phase < 150 =>
            {
                centered(d, 40.0, chapters::CAMPAIGNS[1].0.to_string(), 1, DAWN);
                centered(d, 52.0, chapters::chapter(world).name.to_string(), 2, BONE);
                centered(d, 76.0, "HOLD THE FOUNTAIN".to_string(), 1, BONE);
            }
            Phase::Lead if world.chapter > 0 && waves.in_phase < 150 => {
                centered(d, 52.0, chapters::chapter(world).name.to_string(), 2, BONE);
                centered(d, 76.0, "THE GATE SHUTS BEHIND YOU".to_string(), 1, BONE);
            }
            Phase::Way => {
                if waves.in_phase < 150 {
                    centered(d, 52.0, "THE WAY IS OPEN".to_string(), 2, BONE);
                }
                way_arrow(world, seat, d);
            }
            Phase::Fallen => {
                centered(
                    d,
                    52.0,
                    format!("{} FELL", chapters::chapter(world).name),
                    2,
                    HEART,
                );
                let again = waves.timer.div_ceil(60);
                centered(d, 76.0, format!("AGAIN IN {again}"), 1, BONE);
                tallies(world, 96.0, d);
            }
            // The lich's dawn is the run's middle when it has a second act.
            Phase::Dawn if world.chapter == chapters::CRYPT && chapters::act_two(world) => {
                centered(d, 40.0, "THE DAWN".to_string(), 2, DAWN);
                centered(d, 64.0, "THE LICH IS DOWN".to_string(), 1, BONE);
                if waves.in_phase > 120 {
                    centered(d, 80.0, "BUT THE DEAD STILL WALK".to_string(), 1, HEART);
                }
                let on = waves.timer.div_ceil(60);
                centered(d, 100.0, format!("ON TO THE FEN IN {on}"), 1, BONE);
                tallies(world, 120.0, d);
            }
            // Chapter III's end, for now: the lich down on the bridge.
            Phase::Dawn if world.chapter == chapters::CROSSING => {
                centered(d, 40.0, "THE DAWN".to_string(), 2, DAWN);
                let how = if world.objective.is_some() {
                    "THE CART IS OVER THE RIVER"
                } else {
                    "THE LICH IS DOWN"
                };
                centered(d, 64.0, how.to_string(), 1, BONE);
                centered(d, 76.0, format!("CHAPTER III DONE  {} WAVES HELD", waves.wave), 1, BONE);
                let again = waves.timer.div_ceil(60);
                centered(d, 100.0, format!("A NEW RUN IN {again}"), 1, BONE);
                tallies(world, 120.0, d);
            }
            // Chapter II's end: the dungeon's last boss down.
            Phase::Dawn if world.chapter == chapters::DUNGEON => {
                centered(d, 40.0, "THE DAWN".to_string(), 2, DAWN);
                let down = if world.tuning.zombie.jail.on {
                    "THE JAILER IS DOWN"
                } else {
                    "THE DUNGEON IS CLEARED"
                };
                centered(d, 64.0, down.to_string(), 1, BONE);
                centered(d, 76.0, format!("CHAPTER II DONE  {} WAVES HELD", waves.wave), 1, BONE);
                let again = waves.timer.div_ceil(60);
                centered(d, 100.0, format!("A NEW RUN IN {again}"), 1, BONE);
                tallies(world, 120.0, d);
            }
            Phase::Dawn if world.chapter == chapters::BARROW => {
                centered(d, 40.0, "THE TRUE DAWN".to_string(), 2, DAWN);
                centered(d, 64.0, "THE BARROW KING IS DOWN".to_string(), 1, BONE);
                centered(d, 76.0, format!("{} WAVES HELD", waves.wave), 1, BONE);
                let again = waves.timer.div_ceil(60);
                centered(d, 100.0, format!("A NEW RUN IN {again}"), 1, BONE);
                tallies(world, 120.0, d);
            }
            Phase::Dawn => {
                centered(d, 40.0, "THE DAWN".to_string(), 2, DAWN);
                centered(d, 64.0, "THE LICH IS DOWN".to_string(), 1, BONE);
                centered(d, 76.0, format!("{} WAVES HELD", waves.wave), 1, BONE);
                let again = waves.timer.div_ceil(60);
                centered(d, 100.0, format!("A NEW RUN IN {again}"), 1, BONE);
                tallies(world, 120.0, d);
            }
            _ => {}
        }
        if own.in_play() && own.wizard.down && waves.phase != Phase::Fallen {
            centered(d, 120.0, "YOU ARE DOWN".to_string(), 1, HEART);
            // Alone and lying down for a stand-up of their own.
            let line = if world.waves.lone_down > 0 {
                "YOU WILL STAND UP"
            } else {
                "A FRIEND CAN STAND YOU UP"
            };
            centered(d, 132.0, line.to_string(), 1, BONE);
        }
    }

    if chapters::choosing(world) && own.in_play() {
        campaign_card(world, seat, d);
    } else if picks::card_up(world, seat) {
        card(world, seat, d);
    }

    // In a wave the map has the bar's room: each spell has its button beside
    // its square.
    if !bar_shows(world) {
        return;
    }
    // Each button is named for the spell in its slot.
    let mut hints = vec![Hint::key("WASD", "walk"), Hint::key(buttons::SHIFT, "dash")];
    for (button, slot) in BUTTONS.into_iter().zip(&own.slots[..own.open()]) {
        hints.push(Hint::key(button, slot.spell.word()));
    }
    BAR.draw(&with_ultimate(hints, own.ultimate), d);
}

/// Whether the bar of keys shows under the map: between waves.
pub fn bar_shows(world: &World) -> bool {
    matches!(world.waves.phase, Phase::Lead | Phase::Breather | Phase::Way)
}

/// The bar's hints with the ultimate's after them, by its word or `ult`,
/// only as it fits beside every slot's button: the bar drops the hint before
/// the last when it runs short, and a slot's button is worth more than the
/// ultimate's word, which its square on the HUD says.
pub fn with_ultimate(hints: Vec<Hint>, ultimate: Option<crate::Spell>) -> Vec<Hint> {
    let Some(spell) = ultimate else {
        return BAR.fit(hints);
    };
    // Every slot's button the hints name, three or, in the second act, four.
    let named: Vec<&str> = BUTTONS
        .into_iter()
        .filter(|button| hints.iter().any(|hint| hint.key == Some(*button)))
        .collect();
    let keeps_slots = |fitted: &[Hint]| {
        named
            .iter()
            .all(|button| fitted.iter().any(|hint| hint.key == Some(*button)))
    };
    for word in [spell.word(), "ult"] {
        let mut more = hints.clone();
        more.push(Hint::key(ULTIMATE_KEY, word));
        let fitted = BAR.fit(more);
        if keeps_slots(&fitted) {
            return fitted;
        }
    }
    BAR.fit(hints)
}

/// Under the three slots, while a dash comes back: a line that fills.
pub const DASH_BAR: Rect = Rect::new(4.0, 167.0, 88.0, 1.0);

/// The dash's line under the slots: drawn only while the dash is not ready, so
/// none is ready.
fn dash_bar(world: &World, own: &crate::wizards::Seat, d: &mut DrawList) {
    let wizard = &own.wizard;
    let dash = &world.tuning.wizard.dash;
    if wizard.down || (wizard.dash == 0 && wizard.dash_wait == 0) {
        return;
    }
    d.rect(DASH_BAR, INK).tag("dash", 0);
    let left = if wizard.dash > 0 {
        1.0
    } else {
        wizard.dash_wait as f32 / dash.wait.max(1) as f32
    };
    let fill = (DASH_BAR.w * (1.0 - left)).floor();
    if fill >= 1.0 {
        d.rect(Rect::new(DASH_BAR.x, DASH_BAR.y, fill, DASH_BAR.h), DIM)
            .tag("dash", 1);
    }
}

/// The ultimate's button in the bar of keys, as a mark: `Q` or `RB`.
pub const ULTIMATE_KEY: &str = crate::controls::ULT_MARK;

/// Where the ultimate's square stands: apart from the three, larger.
pub const ULTIMATE_SQUARE: Rect = Rect::new(146.0, 152.0, 14.0, 14.0);

/// The seat's ultimate: a square in its glow that fills as it comes back,
/// and once ready, a ring round it that pulses.
fn ultimate_square(world: &World, own: &crate::wizards::Seat, spell: crate::Spell, d: &mut DrawList) {
    let glow = fx::colors_of(spell);
    let square = ULTIMATE_SQUARE;
    let wait = world.tuning.spells.wait_of(spell).max(1);
    let left = own.wizard.ultimate_wait as f32 / wait as f32;
    let ready = own.wizard.ultimate_wait == 0;
    let rows = (icons::SIDE * (1.0 - left)).floor().max(0.0) as u32;
    icons::tile(d, icons::of_spell(spell), square, &glow, rows, ("ultimate", 0));
    if ready {
        let pulse = ((world.tick / 8) % 4) as f32;
        let ring = Rect::new(
            square.x - 1.0 - pulse * 0.5,
            square.y - 1.0 - pulse * 0.5,
            square.w + 2.0 + pulse,
            square.h + 2.0 + pulse,
        );
        d.rect_outline(ring, glow[2].with_alpha(200 - 40 * pulse as u8))
            .tag("ultimate_ready", 0);
    }
    key_beside(d, square, ULTIMATE_KEY, ("ultimate", 4));
}

/// The gap between a spell's square and its button.
const KEY_GAP: f32 = 3.0;

/// The button of slot `slot` beside its square: the mouse with that button
/// lit while the seat casts it by the mouse, or else its name.
fn slot_key(own: &crate::wizards::Seat, slot: usize, d: &mut DrawList) {
    let square = picks::SLOT_SQUARES[slot];
    let mouse = own.stick.is_none() && own.by_mouse.get(slot).is_some_and(|by| *by);
    if mouse {
        let at = vec2(square.right() + KEY_GAP, square.y + 1.0);
        mouse_icon(d, at, slot == 1, ("slot_key", slot as u32));
    } else {
        key_beside(d, square, BUTTONS[slot], ("slot_key", slot as u32));
    }
}

/// A button's name beside `square`, edged below in ink to read over the map.
fn key_beside(d: &mut DrawList, square: Rect, key: &'static str, tag: (&'static str, u32)) {
    let at = vec2(square.right() + KEY_GAP, square.bottom() - 10.0);
    d.text(at + vec2(1.0, 1.0), key, INK).tag(tag.0, tag.1);
    d.text(at, key, BONE).tag(tag.0, tag.1);
}

/// A mouse nine pixels by eleven, its left or its right button lit.
fn mouse_icon(d: &mut DrawList, at: Vec2, right: bool, tag: (&'static str, u32)) {
    let mut part = |x: f32, y: f32, w: f32, h: f32, color: Color| {
        d.rect(Rect::new(at.x + x, at.y + y, w, h), color).tag(tag.0, tag.1);
    };
    // The ink edge, its corners cut, then the body and the two buttons.
    part(1.0, 0.0, 7.0, 11.0, INK);
    part(0.0, 1.0, 9.0, 9.0, INK);
    part(1.0, 5.0, 7.0, 4.0, BONE);
    part(2.0, 9.0, 5.0, 1.0, BONE);
    for (x, lit) in [(1.0, !right), (5.0, right)] {
        part(x, 1.0, 3.0, 3.0, if lit { BAR.key_color } else { HEART_GONE });
    }
}

/// Whether the corner says how to open the codex: whenever no wave is on, and
/// all the while for one who watches, the times there is a moment to read.
/// Not while it is open, when the bar of keys says how to shut it.
pub fn codex_offered(world: &World, own: &crate::wizards::Seat) -> bool {
    own.here && !own.codex.open && (world.waves.phase != Phase::Wave || own.watching)
}

/// A button and its word in the corner over the bar of keys, on a band whose
/// top is `top`: the codex's, and over it the dash's.
fn corner_word(d: &mut DrawList, key: &'static str, word: &str, top: f32, tag: &'static str) {
    let keys = crate::controls::shown_len(key) as f32;
    let width = 8.0 * (keys + 1.0 + word.len() as f32);
    let x = CANVAS_W - 4.0 - width;
    let band = Rect::new(x - 3.0, top, width + 6.0, 11.0);
    d.rect(band, INK.with_alpha(170)).tag(tag, 1);
    d.text(vec2(x, top + 2.0), key, BAR.key_color).tag(tag, 0);
    d.text(vec2(x + 8.0 * (keys + 1.0), top + 2.0), word, BONE)
        .tag(tag, 0);
}

/// A line of text in the corner over the bar of keys, as `corner_word` has
/// its band.
fn corner_text(d: &mut DrawList, text: &str, top: f32, tag: &'static str) {
    let width = 8.0 * text.len() as f32;
    let x = CANVAS_W - 4.0 - width;
    d.rect(Rect::new(x - 3.0, top, width + 6.0, 11.0), INK.with_alpha(170))
        .tag(tag, 1);
    d.text(vec2(x, top + 2.0), text.to_string(), SOFT).tag(tag, 0);
}

/// The ranks a slot holds, as pips over its square: six to a row of pips,
/// each six more lighting the row again in a brighter color, so a slot's
/// growth shows at a glance through a run.
fn slot_ranks(d: &mut DrawList, at: Vec2, slot: &crate::Slot, glow: Color, index: u32) {
    let ranks: u32 = slot.ranks.iter().map(|rank| u32::from(*rank)).sum();
    if ranks == 0 {
        return;
    }
    d.rect(Rect::new(at.x, at.y - 4.0, 12.0, 4.0), INK)
        .tag("slot_ranks", index);
    let tiers = [BONE, glow, Color::hex(0xffffff)];
    for rank in 0..ranks.min(6 * tiers.len() as u32) {
        let x = at.x + 1.0 + 2.0 * (rank % 6) as f32;
        let color = tiers[(rank / 6) as usize];
        d.rect(Rect::new(x, at.y - 3.0, 1.0, 2.0), color)
            .tag("slot_ranks", index);
    }
}

/// Each seat that played this run and the zombies it struck down, in its
/// robe, in a row across the middle, its top at `y`.
fn tallies(world: &World, y: f32, d: &mut DrawList) {
    // Each seat's count of zombies down, and of friends it stood up if any,
    // after a heart.
    let seats: Vec<(usize, String, Option<String>)> = (world.seats.iter().enumerate())
        .filter(|(_, seat)| seat.in_play() || seat.downed > 0 || seat.stood_up > 0)
        .map(|(index, seat)| {
            let stood = (seat.stood_up > 0).then(|| seat.stood_up.to_string());
            (index, seat.downed.to_string(), stood)
        })
        .collect();
    if seats.is_empty() {
        return;
    }
    let width = |text: &String, stood: &Option<String>| {
        7.0 + 8.0 * text.len() as f32
            + stood
                .as_ref()
                .map_or(0.0, |stood| 10.0 + 8.0 * stood.len() as f32)
    };
    let gap = 12.0;
    let whole: f32 = seats
        .iter()
        .map(|(_, text, stood)| width(text, stood))
        .sum::<f32>()
        + gap * (seats.len() - 1) as f32;
    let mut x = ((CANVAS_W - whole) / 2.0).floor();
    let band = Rect::new(x - 4.0, y - 3.0, whole + 8.0, 14.0);
    d.rect(band, INK.with_alpha(170)).tag("tally", SEATS as u32);
    for (index, text, stood) in seats {
        wizard_head(d, vec2(x, y), ("tally", index as u32), index);
        d.text(vec2(x + 7.0, y), text.clone(), ROBE_COLORS[index])
            .tag("tally", index as u32);
        if let Some(stood) = &stood {
            let at = x + 7.0 + 8.0 * text.len() as f32 + 3.0;
            heart_shape(d, vec2(at, y + 1.0), ("tally_stood_up", index as u32));
            d.text(vec2(at + 7.0, y), stood.clone(), BONE)
                .tag("tally_stood_up", index as u32);
        }
        x += width(&text, &stood) + gap;
    }
}

/// A small heart, five pixels wide and four high, its top left at `at`.
fn heart_shape(d: &mut DrawList, at: Vec2, tag: (&'static str, u32)) {
    for (x, y, w) in [
        (0.0, 0.0, 2.0),
        (3.0, 0.0, 2.0),
        (0.0, 1.0, 5.0),
        (1.0, 2.0, 3.0),
        (2.0, 3.0, 1.0),
    ] {
        d.rect(Rect::new(at.x + x, at.y + y, w, 1.0), HEART)
            .tag(tag.0, tag.1);
    }
}

/// A panel's icon on its tile, at the top of its middle.
fn card_icon(d: &mut DrawList, panel: Rect, icon: &icons::Icon, glow: &[Color; 4], index: u32) {
    let square = Rect::new(panel.center().x - 7.0, panel.y + 4.0, 14.0, 14.0);
    icons::tile(d, icon, square, glow, icons::SIDE as u32, ("card_icon", index));
}

/// Text across the middle of `panel`, its top at `y` within it.
fn panel_line(d: &mut DrawList, panel: Rect, y: f32, text: &str, color: Color, index: u32) {
    let width = 8.0 * text.len() as f32;
    let x = (panel.x + (panel.w - width) / 2.0).floor();
    d.text(vec2(x, panel.y + y), text.to_string(), color)
        .tag("card_text", index);
}

/// A new run's card of the campaigns: a panel each, its name, what it is
/// called and its chapters, and a pip in each voter's robe; over it, who is
/// still to vote. A campaign the tuning does not offer is not drawn.
fn campaign_card(world: &World, seat: usize, d: &mut DrawList) {
    let waves = &world.waves;
    let voted = waves.votes[seat].is_some();
    let waiting = world
        .in_play()
        .filter(|(index, _)| waves.votes[*index].is_none())
        .count();
    let title = if !voted {
        "CHOOSE A CHAPTER".to_string()
    } else if waiting > 0 {
        format!("WAITING ON {waiting} TO CHOOSE")
    } else {
        "CHOSEN".to_string()
    };
    centered(d, 26.0, title, 1, BONE);
    for (index, ((name, called, holds), panel)) in chapters::CAMPAIGNS
        .iter()
        .zip(chapters::CARD)
        .enumerate()
    {
        if !chapters::offers(world, index) {
            continue;
        }
        let index = index as u32;
        let mine = waves.votes[seat] == Some(index as u8);
        let glow = match index {
            0 => EARTH,
            1 => ARCANE,
            _ => FROST,
        };
        d.rect(panel, INK.with_alpha(235)).tag("panel", index);
        d.rect_outline(panel, if mine { glow[2] } else { glow[0] })
            .tag("panel", index);
        card_icon(d, panel, icons::of_campaign(index as usize), &glow, index);
        panel_line(d, panel, 21.0, name, BONE, index);
        panel_line(d, panel, 33.0, called, glow[2], index);
        panel_line(d, panel, 45.0, holds[0], SOFT, index);
        panel_line(d, panel, 55.0, holds[1], SOFT, index);
        // A pip in the robe of each seat that voted for it.
        let voters: Vec<usize> = (0..SEATS)
            .filter(|voter| waves.votes[*voter] == Some(index as u8))
            .collect();
        let width = voters.len() as f32 * 7.0 - 2.0;
        let left = (panel.x + (panel.w - width) / 2.0).floor();
        for (place, voter) in voters.into_iter().enumerate() {
            let at = Rect::new(left + place as f32 * 7.0, panel.y + 67.0, 5.0, 4.0);
            d.rect(at, ROBE_COLORS[voter]).tag("pip", index);
        }
    }
}

/// The seat's card: a word over it, and a panel for each choice, with its
/// icon in its spell's glow, its name, what a rank does, the slot it goes in
/// and its ranks as pips.
fn card(world: &World, seat: usize, d: &mut DrawList) {
    let own = &world.seats[seat];
    let Some(card) = &own.card else {
        return;
    };
    let owed = picks::owed(world, seat);
    let chosen = card.chosen_spell();
    let title = if chosen.is_some() {
        "PRESS OR CLICK THE SLOT FOR IT".to_string()
    } else if card.of_ultimates() {
        "THE FARM IS HELD: AN ULTIMATE".to_string()
    } else if card.of_masteries() {
        if world.chapter == chapters::PALACE && world.tuning.zombie.regency.on {
            "THE REGENT IS DOWN: MASTER IT".to_string()
        } else {
            "THE BUTCHER IS DOWN: MASTER IT".to_string()
        }
    } else if card.fourth {
        format!("A FOURTH SLOT: ITS SPELL, ON {}", BUTTONS[SLOTS - 1])
    } else if owed > 1 {
        format!("PICK ONE  ({owed} TO PICK)")
    } else {
        "PICK ONE".to_string()
    };
    centered(d, 26.0, title, 1, BONE);
    for (index, (choice, panel)) in card.choices.iter().zip(PANELS).enumerate() {
        let index = index as u32;
        // What the panel says: an upgrade goes on a slot's spell and takes its
        // glow; a boon is the wizard's, in bone and heart.
        let (says, glow, key, on, rank, most) = match *choice {
            Choice::Upgrade { slot, upgrade } => {
                let held = own.slots[slot as usize % SLOTS];
                let most = world.tuning.upgrades.of(upgrade).most;
                (
                    upgrade.says(),
                    fx::colors_of(held.spell),
                    Some(BUTTONS[slot as usize % SLOTS]),
                    held.spell.name(),
                    held.rank(upgrade),
                    most,
                )
            }
            Choice::Boon { boon } => (
                boon.says(),
                [HEART_GONE, HEART, BONE, BONE],
                None,
                "YOUR WIZARD",
                own.boons[boon.index()],
                world.tuning.upgrades.of_boon(boon).most,
            ),
            Choice::Spell { spell } => {
                (spell.says(), fx::colors_of(spell), None, "NEW SPELL", 0, 0)
            }
            Choice::Ultimate { spell } => (
                spell.says(),
                fx::colors_of(spell),
                Some(ULTIMATE_KEY),
                "ULTIMATE",
                0,
                0,
            ),
            Choice::Mastery { mastery } => (
                mastery.says(),
                fx::colors_of(mastery.ultimate()),
                Some(ULTIMATE_KEY),
                mastery.ultimate().name(),
                0,
                0,
            ),
        };
        let is_chosen = card.chosen == Some(index as u8);
        d.rect(panel, INK.with_alpha(235)).tag("panel", index);
        d.rect_outline(panel, if is_chosen { glow[2] } else { glow[0] })
            .tag("panel", index);

        // The icon of what it gives, in the glow it takes.
        card_icon(d, panel, icons::of_choice(*choice), &glow, index);

        panel_line(d, panel, 21.0, choice.name(), BONE, index);
        panel_line(d, panel, 33.0, says[0], SOFT, index);
        panel_line(d, panel, 43.0, says[1], SOFT, index);
        // The spell it goes on, in its glow, and that slot's button in the corner.
        panel_line(d, panel, 55.0, on, glow[2], index);
        if let Some(key) = key {
            d.text(vec2(panel.x + 3.0, panel.y + 3.0), key, SOFT)
                .tag("card_text", index);
        }

        // A pip for each rank it may reach: those held, the one it gives, the rest.
        let (most, rank) = (u32::from(most), u32::from(rank));
        let width = most as f32 * 7.0 - 2.0;
        let left = (panel.x + (panel.w - width) / 2.0).floor();
        for pip in 0..most {
            let at = Rect::new(left + pip as f32 * 7.0, panel.y + 67.0, 5.0, 4.0);
            let color = if pip < rank {
                glow[2]
            } else if pip == rank {
                BONE
            } else {
                HEART_GONE
            };
            d.rect(at, color).tag("pip", index);
        }
    }
    if let Some(spell) = chosen {
        slot_boxes(world, seat, spell, d);
    }
}

/// While a new spell waits for a slot: the three slots under the card, each
/// with its button, the spell it holds, and the ranks that would stay.
fn slot_boxes(world: &World, seat: usize, spell: crate::Spell, d: &mut DrawList) {
    let own = &world.seats[seat];
    let open = own.open();
    for (index, (slot, at)) in own.slots[..open]
        .iter()
        .zip(picks::slot_boxes(open).iter().copied())
        .enumerate()
    {
        let index = index as u32;
        let glow = fx::colors_of(slot.spell);
        d.rect(at, INK.with_alpha(235)).tag("slot_box", index);
        d.rect_outline(at, glow[0]).tag("slot_box", index);
        d.text(
            vec2(at.x + 3.0, at.y + 3.0),
            BUTTONS[index as usize % SLOTS],
            SOFT,
        )
        .tag("card_text", index);
        let corner = vec2(at.right() - icons::SIDE - 2.0, at.y + 2.0);
        let icon = icons::of_spell(slot.spell);
        icons::draw(d, icon, corner, &glow, icons::SIDE as u32, ("card_icon", index));
        // Four boxes are narrow: a name too long for one gives way to its word.
        let name = slot.spell.name();
        let name = if 8.0 * name.len() as f32 > at.w - 4.0 {
            slot.spell.word().to_uppercase()
        } else {
            name.to_string()
        };
        panel_line(d, at, 12.0, &name, glow[2], index);
        let ranks: u32 = slot.ranks.iter().map(|rank| u32::from(*rank)).sum();
        let kept: u32 = Upgrade::ALL
            .iter()
            .filter(|upgrade| upgrade.fits(spell))
            .map(|upgrade| u32::from(slot.rank(*upgrade)))
            .sum();
        let line = if ranks == 0 {
            String::new()
        } else if kept == ranks {
            format!("KEEPS {kept} RANKS")
        } else {
            format!("KEEPS {kept} OF {ranks}")
        };
        panel_line(d, at, 22.0, &line, SOFT, index);
    }
}

/// Crosshairs where the mouse is, in the seat's robe, and the panel of the
/// seat's card under it lit, from the mouse as it is so the light never
/// trails the hand.
pub fn cursor(world: &World, seat: usize, pointer: Option<(i32, i32)>, d: &mut DrawList) {
    let Some((x, y)) = pointer else {
        return;
    };
    if codex::open(world, seat.min(SEATS - 1)) {
        if let Some(under) = codex::lit(world, seat.min(SEATS - 1), pointer) {
            d.rect_outline(under, BONE).tag("codex_lit", 0);
        }
    } else if chapters::choosing(world) && picks::card_ready(world) {
        if let Some(index) = chapters::panel_at(pointer).filter(|&index| chapters::offers(world, index)) {
            let panel = chapters::CARD[index];
            d.rect_outline(panel, BONE).tag("panel_lit", index as u32);
            let inner = Rect::new(panel.x + 1.0, panel.y + 1.0, panel.w - 2.0, panel.h - 2.0);
            d.rect_outline(inner, BONE.with_alpha(140))
                .tag("panel_lit", index as u32);
        }
    } else if picks::card_up(world, seat) && picks::card_ready(world) {
        let count = world.seats[seat]
            .card
            .as_ref()
            .map_or(0, |card| card.choices.len());
        let chosen = world.seats[seat]
            .card
            .as_ref()
            .and_then(|card| card.chosen_spell());
        let lit = match picks::panel_at(pointer, count) {
            Some(index) => Some((PANELS[index], index)),
            None if chosen.is_some() => {
                {
                let open = world.seats[seat].open();
                picks::slot_box_at(pointer, open).map(|index| (picks::slot_boxes(open)[index], index))
            }
            }
            None => None,
        };
        if let Some((panel, index)) = lit {
            d.rect_outline(panel, BONE).tag("panel_lit", index as u32);
            let inner = Rect::new(panel.x + 1.0, panel.y + 1.0, panel.w - 2.0, panel.h - 2.0);
            d.rect_outline(inner, BONE.with_alpha(140))
                .tag("panel_lit", index as u32);
        }
    }
    let at = vec2(x as f32, y as f32);
    let seat = seat.min(SEATS - 1);
    let reticle = world.seats[seat].reticle;
    reticle.draw(d, at, ROBE_COLORS[seat], ("cursor", seat as u32));
}
