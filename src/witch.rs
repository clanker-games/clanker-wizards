//! The witch doctor, the fen's boss (design.md, The second act): it rises on
//! its far island in the fen's last wave, with a share of a wave, and the
//! surges come as the lich's do till it falls. It keeps off: within
//! `keep_off` of a wizard it walks away, within `range` it stands. It plants
//! a totem every while, a post the spells can break, round which the undead
//! heal; it throws a hex doll at a wizard that pins them where it lands
//! unless they are out of its reach, or dashing, by then; and at a half and
//! a quarter of its health it drums, standing, and the fen gives up a ring
//! of bog dead round it. When it falls each wizard masters its ultimate's
//! other way too.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Kind, World, Zombie, waves, zombies};

/// Its numbers: `[zombie.witchcraft]`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WitchcraftTuning {
    /// Whether the fen's last wave is its. Off, it is a wave as any other.
    pub on: bool,
    /// The share of a wave that comes in with it, before its surges.
    pub wave_share: f32,
    /// Within this of a wizard it walks away; within `range` it stands.
    pub keep_off: f32,
    pub range: f32,
    /// Steps between two totems, the most standing at once, how far from it
    /// one is planted, how far round a totem the undead heal, and what of a
    /// walker's health of the wave they heal each `heal_every` steps.
    pub totem_every: u32,
    pub totems_most: u32,
    pub totem_far: f32,
    pub totem_reach: f32,
    pub heal_share: f32,
    pub heal_every: u32,
    /// Steps between two dolls, the steps one flies, how far from where it
    /// lands it pins, and the steps it pins.
    pub doll_every: u32,
    pub doll_flight: u32,
    pub doll_reach: f32,
    pub pin: u32,
    /// Steps it drums before the ring rises, the bog dead in the ring, how
    /// far from it they rise, and the steps they take to rise.
    pub drum: u32,
    pub ring: u32,
    pub ring_reach: f32,
    pub rise: u32,
    /// Steps between two drums it does on its own, as well as those at a
    /// half and a quarter of its health (0: only those). Playtest,
    /// 2026-12-16: more of its wave is the dead it raises, fewer come in at
    /// the gates.
    #[serde(default)]
    pub drum_every: u32,
    /// The share of `[waves.surge] share` each surge of its wave brings in
    /// at the gates (1 as the lich's; 0 none).
    #[serde(default = "whole")]
    pub surge_share: f32,
    /// What share of a stun holds it.
    pub stun_share: f32,
}

fn whole() -> f32 {
    1.0
}

/// The chapter it ends.
pub const FEN: u32 = crate::chapters::FEN;

/// The most dolls in the air: one at each seat's wizard.
pub const MOST_DOLLS: usize = crate::SEATS;

/// A hex doll thrown at a wizard, to land where they stood.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Doll {
    pub id: u32,
    pub on: u32,
    pub from: Vec2,
    pub to: Vec2,
    pub age: u32,
    pub flight: u32,
}

/// How high a doll arcs at its middle, for show.
pub const DOLL_ARC: f32 = 18.0;

impl Doll {
    /// How far along its flight it is, 0 to 1.
    pub fn t(&self) -> f32 {
        (self.age as f32 / self.flight.max(1) as f32).min(1.0)
    }

    /// Where it is in the air, as drawn.
    pub fn pos(&self) -> Vec2 {
        let t = self.t();
        let ground = self.from + (self.to - self.from) * t;
        ground - vec2(0.0, 4.0 * DOLL_ARC * t * (1.0 - t))
    }
}

/// Bog water thrown up as one rises, and the witch's fall.
pub const SPLASH: Emitter = Emitter {
    count: 14,
    life: 26,
    speed: 30.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 1.8,
    gravity: 80.0,
    size: 1.0,
    color: Color::hex(0x3c5e3a),
    fade: false,
};

pub const FALL: Emitter = Emitter {
    count: 40,
    life: 50,
    speed: 40.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 3.1,
    gravity: 30.0,
    size: 1.0,
    color: Color::hex(0xb4c86a),
    fade: true,
};

/// The witch doctor, if it is up.
pub fn witch(world: &World) -> Option<&Zombie> {
    world
        .zombies
        .iter()
        .find(|zombie| zombie.kind == Kind::Witch && zombie.health > 0)
}

/// Whether the fen's last wave, its, is due: the fen's waves are all held
/// but that one, and it has not come.
pub fn due(world: &World) -> bool {
    let waves = world.tuning.chapters.waves_of(world.chapter);
    world.tuning.zombie.witchcraft.on
        && world.chapter == FEN
        && waves > 0
        && !world.waves.boss
        && world.waves.wave.saturating_sub(world.waves.chapter_from) + 1 == waves
}

/// Its wave: the push that comes with it, then surges, and it rises.
pub fn start(world: &mut World, events: &mut Vec<Event>) {
    let share = world.tuning.zombie.witchcraft.wave_share.clamp(0.0, 1.0);
    waves::start_wave(world, share, events);
    waves::start_surges(world);
    rise(world, events);
}

/// It rises at the map's `witch` cell, or its first gate on a map with none.
pub fn rise(world: &mut World, events: &mut Vec<Event>) {
    let cell = world
        .map
        .spawns_of("witch")
        .next()
        .or_else(|| world.map.spawns_of("gate").next())
        .expect("a map with a witch's cell or a gate");
    let id = world.ids.next_id();
    let health = crate::butcher::boss_health(world, Kind::Witch, world.waves.wave);
    let tuning = &world.tuning.zombie.witchcraft;
    let mut witch = Zombie::of(Kind::Witch, &world.map, cell, id, health, 0);
    witch.totem_wait = tuning.totem_every / 3;
    witch.doll_wait = tuning.doll_every / 2;
    witch.drum_wait = tuning.drum_every / 2;
    let feet = witch.feet();
    world.zombies.push(witch);
    let tick = world.tick;
    world.bursts.push(Burst::new(SPLASH, feet, tick, id));
    events.push(Event::WitchRose);
}

/// The velocity it moves at this step in place of its walk: still while it
/// drums. A bog dead rising stands too.
pub fn moving(zombie: &Zombie) -> Option<Vec2> {
    if zombie.rise > 0 || (zombie.kind == Kind::Witch && zombie.drum > 0) {
        return Some(Vec2::ZERO);
    }
    None
}

/// A step of the witch's, before the crowd walks: its totems, its dolls and
/// its drum; the dolls in the air; the bog dead rising; and the healing
/// round each totem.
pub fn step(world: &mut World, events: &mut Vec<Event>) {
    for zombie in &mut world.zombies {
        zombie.rise = zombie.rise.saturating_sub(1);
    }
    fly_dolls(world, events);
    heal(world);
    let Some(index) = world
        .zombies
        .iter()
        .position(|zombie| zombie.kind == Kind::Witch && zombie.health > 0)
    else {
        return;
    };
    let tuning = world.tuning.zombie.witchcraft.clone();
    drum(world, index, &tuning, events);
    if world.zombies[index].drum > 0 || world.zombies[index].stun > 0 {
        return;
    }
    plant(world, index, &tuning, events);
    throw(world, index, &tuning, events);
}

/// At a half and at a quarter of its health it drums for `drum` steps,
/// standing, and then a ring of bog dead rises round it; and every
/// `drum_every` steps besides.
fn drum(world: &mut World, index: usize, tuning: &WitchcraftTuning, events: &mut Vec<Event>) {
    let witch = &mut world.zombies[index];
    let full = witch.full.max(1);
    let passed = u32::from(witch.health * 2 <= full) + u32::from(witch.health * 4 <= full);
    if witch.drum == 0 {
        witch.drum_wait = witch.drum_wait.saturating_sub(1);
        let timed = tuning.drum_every > 0 && witch.drum_wait == 0;
        if passed > witch.drums || timed {
            witch.drum = 1;
            events.push(Event::Drumming);
        }
        return;
    }
    witch.drum += 1;
    if witch.drum <= tuning.drum {
        return;
    }
    witch.drum = 0;
    if passed > witch.drums {
        witch.drums += 1;
    }
    witch.drum_wait = tuning.drum_every;
    let center = witch.body.center();
    let wave = world.waves.wave;
    let health = waves::health_of(&world.tuning, wave, Kind::Bog);
    let ring = tuning.ring.max(1);
    let mut risen = 0;
    for at in 0..ring {
        let angle = at as f32 * std::f32::consts::TAU / ring as f32;
        let (sin, cos) = trig::sin_cos(angle);
        let spot = center + vec2(cos, sin) * tuning.ring_reach;
        let Some(cell) = world.map.cell_at(spot).filter(|cell| !world.map.is_solid(*cell)) else {
            continue;
        };
        let id = world.ids.next_id();
        let mut dead = Zombie::of(Kind::Bog, &world.map, cell, id, health, 0);
        dead.rise = tuning.rise;
        let feet = dead.feet();
        world.zombies.push(dead);
        let tick = world.tick;
        world.bursts.push(Burst::new(SPLASH, feet, tick, id));
        risen += 1;
    }
    world.waves.size += risen;
    events.push(Event::Drummed { dead: risen });
}

/// Every `totem_every` steps, while fewer than the most stand, it plants a
/// totem on open ground out of the water, `totem_far` from itself or nearer.
fn plant(world: &mut World, index: usize, tuning: &WitchcraftTuning, events: &mut Vec<Event>) {
    let witch = &mut world.zombies[index];
    witch.totem_wait = witch.totem_wait.saturating_sub(1);
    if witch.totem_wait > 0 {
        return;
    }
    witch.totem_wait = tuning.totem_every.max(1);
    let center = witch.body.center();
    let standing = world.zombies.iter().filter(|z| z.kind == Kind::Totem).count();
    if standing >= tuning.totems_most as usize {
        return;
    }
    let ground: Vec<Cell> = cells_near(world, center, tuning.totem_far)
        .into_iter()
        .filter(|cell| world.map.kind(*cell) != Some("water"))
        .filter(|cell| {
            let at = world.map.cell_rect(*cell).center();
            at.distance(center) > 12.0
                && !world.zombies.iter().any(|z| z.body.center().distance(at) < 8.0)
        })
        .collect();
    if ground.is_empty() {
        return;
    }
    let cell = ground[world.rng.index(ground.len())];
    let id = world.ids.next_id();
    let health = waves::health_of(&world.tuning, world.waves.wave, Kind::Totem);
    let totem = Zombie::of(Kind::Totem, &world.map, cell, id, health, 0);
    let feet = totem.feet();
    world.zombies.push(totem);
    let tick = world.tick;
    world.bursts.push(Burst::new(zombies::DUST, feet, tick, id));
    events.push(Event::Planted);
}

/// The open cells with their middles within `reach` of `center`.
fn cells_near(world: &World, center: Vec2, reach: f32) -> Vec<Cell> {
    let Some(middle) = world.map.cell_at(center) else {
        return Vec::new();
    };
    let (w, _) = world.map.cell_size();
    let cells = (reach / w as f32).ceil() as i32;
    let mut near = Vec::new();
    for row in -cells..=cells {
        for col in -cells..=cells {
            let (c, r) = (middle.col as i32 + col, middle.row as i32 + row);
            if c < 0 || r < 0 || c >= world.map.width() as i32 || r >= world.map.height() as i32 {
                continue;
            }
            let cell = Cell::new(c as u32, r as u32);
            if !world.map.is_solid(cell)
                && world.map.cell_rect(cell).center().distance(center) <= reach
            {
                near.push(cell);
            }
        }
    }
    near
}

/// Every `doll_every` steps it throws a doll at the nearest wizard up within
/// its range and half again, to land where they stand.
fn throw(world: &mut World, index: usize, tuning: &WitchcraftTuning, events: &mut Vec<Event>) {
    let witch = &mut world.zombies[index];
    witch.doll_wait = witch.doll_wait.saturating_sub(1);
    if witch.doll_wait > 0 || world.dolls.len() >= MOST_DOLLS {
        return;
    }
    let from = witch.body.center();
    let target = world
        .up()
        .filter(|(seat, _)| !world.dolls.iter().any(|doll| doll.on == *seat as u32))
        .map(|(seat, wizard)| (seat, wizard.center()))
        .filter(|(_, at)| at.distance(from) <= tuning.range * 1.5)
        .min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from)));
    let Some((seat, to)) = target else {
        return;
    };
    world.zombies[index].doll_wait = tuning.doll_every.max(1);
    let id = world.ids.next_id();
    world.dolls.push(Doll {
        id,
        on: seat as u32,
        from,
        to,
        age: 0,
        flight: tuning.doll_flight.max(1),
    });
    events.push(Event::DollThrown { on: seat as u32 });
}

/// Each doll flies on; where it lands it pins every wizard up within its
/// reach that no dash or guard keeps.
fn fly_dolls(world: &mut World, events: &mut Vec<Event>) {
    let tuning = world.tuning.zombie.witchcraft.clone();
    let mut index = 0;
    while index < world.dolls.len() {
        world.dolls[index].age += 1;
        let doll = &world.dolls[index];
        if doll.age < doll.flight {
            index += 1;
            continue;
        }
        let (to, id) = (doll.to, doll.id);
        let pinned: Vec<usize> = world
            .up()
            .filter(|(_, wizard)| {
                !wizard.guarded() && wizard.center().distance(to) <= tuning.doll_reach
            })
            .map(|(seat, _)| seat)
            .collect();
        for seat in pinned {
            let wizard = &mut world.seats[seat].wizard;
            wizard.pinned = wizard.pinned.max(tuning.pin);
            events.push(Event::Pinned { on: seat as u32 });
        }
        let tick = world.tick;
        world.bursts.push(Burst::new(HEX_DUST, to, tick, id));
        world.dolls.remove(index);
    }
}

/// The straw and dark of a doll landing.
pub const HEX_DUST: Emitter = Emitter {
    count: 12,
    life: 24,
    speed: 26.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 3.1,
    gravity: 40.0,
    size: 1.0,
    color: Color::hex(0xc8a860),
    fade: true,
};

/// Every `heal_every` steps each undead within a totem's reach, the witch
/// too, heals a share of a walker's health of the wave, up to its own full.
fn heal(world: &mut World) {
    let tuning = &world.tuning.zombie.witchcraft;
    let every = tuning.heal_every.max(1);
    if !world.tick.is_multiple_of(every) {
        return;
    }
    let totems: Vec<Vec2> = world
        .zombies
        .iter()
        .filter(|zombie| zombie.kind == Kind::Totem && zombie.health > 0)
        .map(|zombie| zombie.body.center())
        .collect();
    if totems.is_empty() {
        return;
    }
    let walker = waves::health_in(&world.tuning, world.waves.wave) as f32;
    let heal = (walker * tuning.heal_share).round() as u32;
    let reach = tuning.totem_reach;
    for zombie in &mut world.zombies {
        if zombie.kind == Kind::Totem || zombie.health == 0 {
            continue;
        }
        let center = zombie.body.center();
        if totems.iter().any(|totem| totem.distance(center) <= reach) {
            zombie.health = (zombie.health + heal).min(zombie.full.max(zombie.health));
        }
    }
}

/// It is down: every other zombie goes down with it, its totems and the
/// dolls in the air too, and each wizard masters its ultimate's other way.
pub fn fall(world: &mut World, events: &mut Vec<Event>) {
    let tick = world.tick;
    let struck = (world.zombies.iter())
        .find(|zombie| zombie.kind == Kind::Witch)
        .map(|witch| (witch.last_by, witch.id));
    if let Some((by, zombie)) = struck {
        if let Some(seat) = world.seats.get_mut(by as usize) {
            seat.downed += 1;
        }
        events.push(Event::ZombieDown { by, zombie });
    }
    for zombie in &world.zombies {
        let fall = if zombie.kind == Kind::Witch {
            FALL
        } else {
            zombies::DUST
        };
        world.bursts.push(Burst::new(fall, zombie.feet(), tick, zombie.id));
    }
    world.waves.downed += world.zombies.len() as u32;
    world.zombies.clear();
    world.biles.clear();
    world.gases.clear();
    world.arrows.clear();
    world.dolls.clear();
    world.waves.witch_down = true;
    events.push(Event::WitchDown);
}
