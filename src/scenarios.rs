//! Starts other than the farm's own, for tests, screenshots and tuning:
//! `start = "crowd"` in the tuning, or `--set start=crowd` to `sim`.

use engine::prelude::*;

use crate::{Kind, Phase, World, Zombie, picks, waves, wizards};

/// Every start, the farm's own first.
pub const STARTS: &[&str] = &[
    "farm",
    "wave",
    "crowd",
    "breather",
    "picks",
    "storm",
    "every_spell",
    "ranked",
    "new_spells",
    "horde",
    "keep",
    "last_spells",
    "sweeps",
    "winds",
    "ultimate_card",
    "meteor",
    "blizzard",
    "tempest",
    "rift",
    "quake",
    "way",
    "at_way",
    "town",
    "keep_in",
    "crypt_in",
    "butcher",
    "keep_gates",
    "riders",
    "new_undead",
    "lich",
    "dawn",
    "fen_in",
    "fourth_card",
    "witch",
    "abbey_in",
    "barrow_in",
    "chapter_two",
    "square_held",
    "palace_in",
    "palace_boss",
    "dungeon_in",
    "warden",
    "chapter_three",
    "crossing_in",
    "high_ground",
    "crossing_lich",
    "beacon",
    "winches",
    "cart",
    "king",
    "king_risen",
    "codex",
];

/// Steps before wave 1 in the start `codex`: two minutes to read in.
pub const CODEX_LEAD: u32 = 60 * 120;

/// Sets `world`, new at the farm, to the start `name`.
pub fn build(world: &mut World, name: &str) {
    // A start other than the farm's own has no card of the two campaigns.
    world.waves.chosen = true;
    match name {
        // Wave 1 comes in on the first step.
        "wave" => world.waves.timer = 1,
        // A new run with seat 0's codex open and two minutes before wave 1:
        // to read it in `cargo play` with no bite to shut it, and for
        // screenshots of its pages.
        "codex" => {
            world.waves.timer = CODEX_LEAD;
            world.seats[0].codex.open = true;
        }
        // Wave 3 on the map: a crowd all round the wizard, more to come.
        "crowd" => crowd(world, 36, 10),
        // Wave 1 held, the breather begun.
        "breather" => {
            world.waves.wave = 1;
            world.waves.held = 1;
            world.waves.phase = Phase::Breather;
            world.waves.timer = world.tuning.waves.breather;
        }
        // Wave 2 held, every seat here dealt its card: the picks, for
        // screenshots. Seat 1 is one pick behind, as a seat that missed one.
        "picks" => {
            for seat in 1..crate::SEATS {
                wizards::bring_in(world, seat);
            }
            world.waves.wave = 2;
            world.waves.held = 2;
            world.waves.level = 2;
            world.seats[0].picked = 1;
            world.seats[2].picked = 1;
            world.seats[3].picked = 1;
            world.waves.phase = Phase::Breather;
            world.waves.timer = world.tuning.waves.breather;
            picks::deal(world);
        }
        // All four wizards in, wave 3 with a hundred zombies round them: the
        // stress test's start, with as many spells in the air as the rules let.
        "storm" => {
            for seat in 1..crate::SEATS {
                wizards::bring_in(world, seat);
            }
            crowd(world, 100, 40);
        }
        // The storm, the four wizards holding every spell among them, each at
        // the most of every upgrade that fits it, the starting spells' own
        // included: for the rollback test of every spell at once.
        "every_spell" => {
            build(world, "storm");
            use crate::Spell::*;
            let hands = [
                [Firebolt, Frost, Nova],
                [Spark, Pot, Holy],
                [Lance, Thunder, Blink],
                [Ward, Spikes, Breath],
            ];
            for (seat, hand) in hands.iter().enumerate() {
                let [a, b, c] = hand.map(crate::Slot::of);
                world.seats[seat].slots = [a, b, c, crate::Slot::START[3]];
            }
            let ultimates = [Meteor, Tempest, Rift, Quake];
            for (seat, ultimate) in ultimates.into_iter().enumerate() {
                world.seats[seat].ultimate = Some(ultimate);
            }
            rank_up(world);
        }
        // The crowd, with every wizard's spells at the most of every upgrade
        // that fits them: for screenshots of the upgrades, and the stress
        // test's worst case.
        "ranked" => {
            crowd(world, 36, 10);
            rank_up(world);
        }
        // The crowd, with seat 0 holding the chain spark, the fire pot and
        // holy ground: for screenshots of the spells a breather brings.
        "new_spells" => {
            crowd(world, 36, 10);
            world.seats[0].slots = [
                crate::Slot::of(crate::Spell::Spark),
                crate::Slot::of(crate::Spell::Pot),
                crate::Slot::of(crate::Spell::Holy),
                crate::Slot::START[3],
            ];
        }
        // The crowd in wave 8, mixed of walkers, runners and brutes as wave 8
        // mixes them: for screenshots of the three kinds and their balance.
        "horde" => {
            crowd(world, 36, 10);
            set_kinds(world, 8, mixed);
        }
        // Two wizards in the keep's yard in wave 12, the crowd of walkers,
        // spitters and bone knights as the keep brings them: for
        // screenshots of bile and armor.
        "keep" => {
            in_chapter(world, 2);
            wizards::bring_in(world, 1);
            crowd(world, 36, 10);
            set_kinds(world, 12, |index| match index % 5 {
                1 => Kind::Spitter,
                3 => Kind::Knight,
                _ => Kind::Walker,
            });
        }
        // The keep's crowd, with seat 0 holding blink, ward and the
        // thunderhead: for screenshots of the spells M3 adds.
        "last_spells" => {
            build(world, "keep");
            world.seats[0].slots = [
                crate::Slot::of(crate::Spell::Blink),
                crate::Slot::of(crate::Spell::Ward),
                crate::Slot::of(crate::Spell::Thunder),
                crate::Slot::START[3],
            ];
        }
        // The keep's crowd, with seat 0 holding stone spikes, fire breath and
        // the nova: for screenshots of the sweeps, and of spikes stunning
        // brutes' kin, the knights.
        "sweeps" => {
            build(world, "keep");
            world.seats[0].slots = [
                crate::Slot::of(crate::Spell::Spikes),
                crate::Slot::of(crate::Spell::Breath),
                crate::Slot::of(crate::Spell::Nova),
                crate::Slot::START[3],
            ];
        }
        // The keep's crowd, with seat 0 holding the gust, the tornado and the
        // nova: for screenshots of the wind spells.
        "winds" => {
            build(world, "keep");
            world.seats[0].slots = [
                crate::Slot::of(crate::Spell::Gust),
                crate::Slot::of(crate::Spell::Tornado),
                crate::Slot::of(crate::Spell::Nova),
                crate::Slot::START[3],
            ];
        }
        // Two wizards in the breather after the farm's last wave, each dealt
        // its card of ultimates: for screenshots of the card.
        "ultimate_card" => {
            wizards::bring_in(world, 1);
            held_farm(world);
            world.seats[0].picked -= 1;
            world.seats[1].picked -= 1;
            world.waves.phase = Phase::Breather;
            world.waves.timer = world.tuning.waves.breather;
            picks::deal(world);
        }
        // The keep's crowd, with seat 0 holding that ultimate and seat 1
        // another: for screenshots of each.
        name if crate::Spell::ULTIMATES
            .iter()
            .any(|spell| spell.word() == name) =>
        {
            build(world, "keep");
            let named = |word: &str| {
                crate::Spell::ULTIMATES
                    .into_iter()
                    .find(|spell| spell.word() == word)
            };
            world.seats[0].ultimate = named(name);
            world.seats[1].ultimate = named(if name == "blizzard" { "quake" } else { "blizzard" });
        }
        // Two wizards, the farm's waves held and the way to town open: for
        // screenshots of the open gate and the arrow that points to it.
        "way" => {
            wizards::bring_in(world, 1);
            held_farm(world);
            crate::chapters::open(world, &mut Vec::new());
        }
        // As `way`, with both wizards two cells short of the way's first cell
        // on its left, so walking right takes them in.
        "at_way" => {
            build(world, "way");
            let way = crate::chapters::way_cells(world);
            let short = Cell::new(way[0].col - 2, way[0].row);
            let square = world.map.cell_rect(short);
            let feet = vec2(square.center().x, square.bottom() - 2.0);
            for seat in 0..2 {
                let hearts = world.seats[seat].wizard.hearts;
                world.seats[seat].wizard = crate::Wizard::new(feet, hearts);
            }
        }
        // Two wizards just come into the town, its first wave on the way.
        "town" => {
            wizards::bring_in(world, 1);
            held_farm(world);
            crate::chapters::go_on(world, &mut Vec::new());
        }
        // Two wizards just come up into the keep from the town, its first
        // wave on the way: for screenshots of the keep and its two ways in.
        "keep_in" => just_in(world, 2),
        // Two wizards just come down into the crypt from the keep.
        "crypt_in" => just_in(world, 3),
        // Two wizards in the crypt with its waves held, and the lich just
        // risen at its slab: the run's last wave.
        // Two wizards in the town with its waves held but the last, holding
        // the meteor and the blizzard, and the butcher just come.
        "butcher" => butcher_wave(world),
        // Two wizards in the keep's first wave, just begun: for its gates
        // taking turns.
        "keep_gates" => {
            just_in(world, crate::chapters::KEEP);
            world.waves.enter(Phase::Lead, 1);
        }
        // Two wizards in the keep, its waves held but the last, every pick
        // taken and an ultimate each, and the Hollow Riders' wave begun.
        "riders" => riders_wave(world),
        // Two wizards in the keep's yard in wave 12, among four each of the
        // bloater, the bone archer and the wraith.
        "new_undead" => {
            just_in(world, 2);
            let middle = world.seats[0].wizard.center();
            let kinds = [Kind::Bloater, Kind::Archer, Kind::Wraith];
            let open: Vec<Cell> = (0..world.map.height())
                .flat_map(|row| (0..world.map.width()).map(move |col| Cell::new(col, row)))
                .filter(|cell| !world.map.is_solid(*cell))
                .filter(|cell| {
                    let distance = world.map.cell_rect(*cell).center().distance(middle);
                    (50.0..120.0).contains(&distance)
                })
                .collect();
            world.waves.phase = Phase::Wave;
            world.waves.wave = 12;
            world.waves.in_phase = 200;
            for index in 0..12 {
                let kind = kinds[index % kinds.len()];
                let cell = open[world.rng.index(open.len())];
                let id = world.ids.next_id();
                let health = waves::health_of(&world.tuning, 12, kind);
                world
                    .zombies
                    .push(Zombie::of(kind, &world.map, cell, id, health, 0));
            }
            world.waves.size = 12;
        }
        "lich" => lich_wave(world),
        // The lich's wave, the lich all but down and burning: it falls in
        // half a second and the dawn comes, for screenshots of the end.
        "dawn" => {
            lich_wave(world);
            let lich = world.zombies.iter_mut().find(|z| z.kind == Kind::Lich);
            let lich = lich.expect("the lich rose");
            lich.health = 1;
            // Burning ticks every 30 steps of the burn left: from 60 the
            // first tick, the one that downs it, is at step 30.
            lich.burn = 60;
        }
        // Two wizards just come out into the fen, the second act, with the
        // kit of a team that beat the lich.
        "fen_in" => {
            just_in(world, crate::chapters::FEN);
            act_two_kit(world, false);
        }
        // The fen's first breather, each seat's card of spells for its
        // fourth slot up.
        "fourth_card" => {
            just_in(world, crate::chapters::FEN);
            act_two_kit(world, false);
            world.waves.wave += 1;
            world.waves.held += 1;
            world.waves.enter(Phase::Breather, world.tuning.waves.breather);
        }
        // The fen's last wave, the witch doctor just risen on its island.
        "witch" => {
            just_in(world, crate::chapters::FEN);
            act_two_kit(world, true);
            held_but_last(world, world.tuning.chapters.fen);
            crate::witch::start(world, &mut Vec::new());
        }
        "abbey_in" => {
            just_in(world, crate::chapters::ABBEY);
            act_two_kit(world, true);
        }
        "barrow_in" => {
            just_in(world, crate::chapters::BARROW);
            act_two_kit(world, true);
        }
        // The barrow's waves held and the king just risen on its throne;
        // and the same with it risen, its stones lit.
        "king" | "king_risen" => {
            just_in(world, crate::chapters::BARROW);
            act_two_kit(world, true);
            held_but_last(world, world.tuning.chapters.barrow + 1);
            crate::king::start(world, &mut Vec::new());
            if name == "king_risen" {
                let king = world.zombies.iter_mut().find(|z| z.kind == Kind::King);
                let king = king.expect("the king rose");
                king.health = king.full * 3 / 5;
            }
        }
        // Chapter II (2026-12-19). A new run on the square, as the card
        // sends it when the team votes for Chapter II.
        "chapter_two" => {
            crate::chapters::go_to(world, crate::chapters::SQUARE);
        }
        // Two wizards with the square's waves held, its way to the palace
        // open: the breather after its last deals the ultimates first.
        "square_held" => {
            just_in(world, crate::chapters::SQUARE);
            held_but_last(world, world.tuning.chapters.square + 1);
            crate::chapters::open(world, &mut Vec::new());
        }
        // Two wizards just come into the palace with an ultimate each.
        "palace_in" => {
            just_in(world, crate::chapters::PALACE);
            city_kit(world, false);
        }
        // The palace's last wave, its boss (the butcher for now) just risen
        // in the hall.
        "palace_boss" => {
            just_in(world, crate::chapters::PALACE);
            city_kit(world, false);
            held_but_last(world, world.tuning.chapters.palace);
            if world.tuning.zombie.regency.on {
                crate::regent::start(world, &mut Vec::new());
            } else {
                crate::butcher::start(world, &mut Vec::new());
            }
        }
        // Two wizards just come down into the dungeon, the palace's boss
        // down and its masteries taken.
        "dungeon_in" => {
            just_in(world, crate::chapters::DUNGEON);
            city_kit(world, true);
        }
        // The dungeon's waves held and its last boss, the Jailer (the lich
        // with `[zombie.jail] on` false), just risen in the warden's hall.
        "warden" => {
            just_in(world, crate::chapters::DUNGEON);
            city_kit(world, true);
            held_but_last(world, world.tuning.chapters.dungeon + 1);
            if world.tuning.zombie.jail.on {
                crate::jailer::start(world, &mut Vec::new());
            } else {
                waves::start_last(world, &mut Vec::new());
            }
        }
        // Chapter III (2026-12-20). A new run at the crossing, as the card
        // sends it when the team votes for Chapter III.
        "chapter_three" => {
            crate::chapters::go_to(world, crate::chapters::CROSSING);
        }
        // Two wizards just come to the crossing with an ultimate each.
        "crossing_in" => {
            just_in(world, crate::chapters::CROSSING);
            city_kit(world, false);
        }
        // The crossing in its second wave: seat 0 up on the hill and seat 1
        // below its cliff, walkers on the ground and on the hill, and a
        // spitter on the bridge.
        "high_ground" => {
            just_in(world, crate::chapters::CROSSING);
            city_kit(world, false);
            high_ground(world);
        }
        // The crossing's waves held and the lich just risen on the bridge.
        "crossing_lich" => {
            just_in(world, crate::chapters::CROSSING);
            city_kit(world, false);
            held_but_last(world, world.tuning.chapters.crossing + 1);
            waves::start_last(world, &mut Vec::new());
        }
        // Chapter III's objectives (2026-12-21): the crossing with the wave
        // of the beacon, of the gates' winches or of the cart just begun.
        "beacon" | "winches" | "cart" => {
            just_in(world, crate::chapters::CROSSING);
            city_kit(world, false);
            let tuning = &world.tuning.objectives;
            let (wave, task) = match name {
                "beacon" => (tuning.beacon_wave, crate::objectives::Task::Beacon),
                "winches" => (tuning.gates_wave, crate::objectives::Task::Gates),
                _ => (world.tuning.chapters.crossing + 1, crate::objectives::Task::Cart),
            };
            held_but_last(world, wave);
            crate::objectives::start(world, task, &mut Vec::new());
        }
        _ => panic!("no start {name:?}: the starts are {}", STARTS.join(", ")),
    }
}

/// The team moved straight to chapter `chapter`, its map loaded and seat 0
/// at its start, the waves of the chapters before it counted as held.
fn in_chapter(world: &mut World, chapter: u32) {
    world.chapter = chapter;
    crate::chapters::load(world);
    // The second act's waves count the lich's too; Chapter II's count from
    // its own first chapter.
    let first = crate::chapters::first_of(chapter);
    let lich = u32::from(first == crate::chapters::FARM && chapter > crate::chapters::CRYPT);
    world.waves.chapter_from = (first..chapter)
        .map(|c| world.tuning.chapters.waves_of(c))
        .sum::<u32>()
        + lich;
    wizards::bring_in(world, 0);
}

/// Two wizards just come into chapter `chapter`, every wave before it held
/// and every pick of them taken, its first wave on the way.
fn just_in(world: &mut World, chapter: u32) {
    in_chapter(world, chapter);
    wizards::bring_in(world, 1);
    let from = world.waves.chapter_from;
    world.waves.wave = from;
    world.waves.held = from;
    world.waves.level = from;
    for seat in 0..crate::SEATS {
        world.seats[seat].picked = from;
    }
    let lead = world.tuning.chapters.lead;
    world.waves.enter(Phase::Lead, lead);
}

/// The waves of the chapter the team is in held but its last of `waves`,
/// every pick taken.
fn held_but_last(world: &mut World, waves: u32) {
    let held = world.waves.chapter_from + waves.max(1) - 1;
    world.waves.wave = held;
    world.waves.held = held;
    world.waves.level = held;
    for seat in 0..crate::SEATS {
        world.seats[seat].picked = held;
    }
}

/// What a team that beat the lich holds: seat 0 the meteor and its great
/// meteor, seat 1 the blizzard and its whiteout, the butcher down, and with
/// `fourth`, a fourth spell each.
fn act_two_kit(world: &mut World, fourth: bool) {
    use crate::picks::Mastery;
    world.waves.butcher_down = true;
    world.seats[0].ultimate = Some(crate::Spell::Meteor);
    world.seats[0].mastery = Some(Mastery::GreatMeteor);
    world.seats[1].ultimate = Some(crate::Spell::Blizzard);
    world.seats[1].mastery = Some(Mastery::Whiteout);
    if fourth {
        for (seat, spell) in [(0, crate::Spell::Lance), (1, crate::Spell::Spikes)] {
            world.seats[seat].fourth = true;
            world.seats[seat].slots[crate::SLOTS - 1] = crate::Slot::of(spell);
        }
    }
}

/// What a team in Chapter II's palace holds: seat 0 the meteor, seat 1 the
/// blizzard, and with `mastered`, the palace's boss down and a mastery each.
fn city_kit(world: &mut World, mastered: bool) {
    use crate::picks::Mastery;
    world.seats[0].ultimate = Some(crate::Spell::Meteor);
    world.seats[1].ultimate = Some(crate::Spell::Blizzard);
    if mastered {
        world.waves.butcher_down = true;
        world.seats[0].mastery = Some(Mastery::GreatMeteor);
        world.seats[1].mastery = Some(Mastery::Whiteout);
    }
}

/// Two wizards in the crypt, its waves held and every pick taken, and the
/// lich's wave begun.
fn lich_wave(world: &mut World) {
    just_in(world, 3);
    let held = world.waves.chapter_from + world.tuning.chapters.crypt.max(1);
    world.waves.wave = held;
    world.waves.held = held;
    world.waves.level = held;
    for seat in 0..crate::SEATS {
        world.seats[seat].picked = held;
    }
    waves::start_last(world, &mut Vec::new());
}

/// Two wizards in the town, its waves held but the last, every pick taken
/// and an ultimate each, and the butcher's wave begun.
fn butcher_wave(world: &mut World) {
    just_in(world, crate::butcher::TOWN);
    let held = world.waves.chapter_from + world.tuning.chapters.town.max(1) - 1;
    world.waves.wave = held;
    world.waves.held = held;
    world.waves.level = held;
    for seat in 0..crate::SEATS {
        world.seats[seat].picked = held;
    }
    world.seats[0].ultimate = Some(crate::Spell::Meteor);
    world.seats[1].ultimate = Some(crate::Spell::Blizzard);
    crate::butcher::start(world, &mut Vec::new());
}

/// Two wizards in the keep, its waves held but the last, every pick taken
/// and an ultimate each, and the riders' wave begun.
fn riders_wave(world: &mut World) {
    just_in(world, crate::chapters::KEEP);
    let held = world.waves.chapter_from + world.tuning.chapters.keep.max(1) - 1;
    world.waves.wave = held;
    world.waves.held = held;
    world.waves.level = held;
    for seat in 0..crate::SEATS {
        world.seats[seat].picked = held;
    }
    world.waves.butcher_down = true;
    world.seats[0].ultimate = Some(crate::Spell::Meteor);
    world.seats[1].ultimate = Some(crate::Spell::Blizzard);
    crate::rider::start(world, &mut Vec::new());
}

/// The farm's waves held, every seat with the picks they brought.
fn held_farm(world: &mut World) {
    let farm = world.tuning.chapters.farm.max(1);
    world.waves.wave = farm;
    world.waves.held = farm;
    world.waves.level = farm;
    for seat in 0..crate::SEATS {
        world.seats[seat].picked = farm;
    }
}

/// Every seat's spells at the most of every upgrade that fits them.
pub fn rank_up(world: &mut World) {
    for seat in 0..crate::SEATS {
        for slot in 0..crate::SLOTS {
            let spell = world.seats[seat].slots[slot].spell;
            for upgrade in picks::Upgrade::ALL {
                if upgrade.fits(spell) {
                    let most = world.tuning.upgrades.of(upgrade).most;
                    world.seats[seat].slots[slot].ranks[upgrade.index()] = most;
                }
            }
        }
    }
}

/// The crowd in wave `wave`, each zombie of the kind `kind_of` its index
/// with that wave's health.
fn set_kinds(world: &mut World, wave: u32, kind_of: fn(usize) -> Kind) {
    world.waves.wave = wave;
    world.waves.held = wave - 1;
    world.waves.level = wave - 1;
    for index in 0..world.zombies.len() {
        let kind = kind_of(index);
        let health = waves::health_of(&world.tuning, wave, kind);
        let zombie = &mut world.zombies[index];
        let (w, h) = kind.size();
        zombie.kind = kind;
        zombie.health = health;
        zombie.body.w = w;
        zombie.body.h = h;
    }
}

/// The kind of the horde's zombie `index`: every sixth a brute, every third
/// of the rest a runner, so a screenshot always has each.
fn mixed(index: usize) -> Kind {
    if index % 6 == 5 {
        Kind::Brute
    } else if index % 3 == 1 {
        Kind::Runner
    } else {
        Kind::Walker
    }
}

/// Wave 3, with `here` zombies on open ground 40 to 110 pixels from seat 1's
/// wizard and `to_come` still at the gates.
fn crowd(world: &mut World, here: u32, to_come: u32) {
    world.waves.phase = Phase::Wave;
    world.waves.wave = 3;
    world.waves.held = 2;
    world.waves.in_phase = 200;
    world.waves.size = here + to_come;
    world.waves.to_come = to_come;
    world.waves.next_in = world.tuning.waves.every;
    let middle = world.seats[0].wizard.center();
    let open: Vec<Cell> = (0..world.map.height())
        .flat_map(|row| (0..world.map.width()).map(move |col| Cell::new(col, row)))
        .filter(|cell| !world.map.is_solid(*cell))
        .filter(|cell| {
            let distance = world.map.cell_rect(*cell).center().distance(middle);
            (40.0..110.0).contains(&distance)
        })
        .collect();
    for _ in 0..here {
        let cell = open[world.rng.index(open.len())];
        let nudge = world.rng.index(5) as i32 - 2;
        let id = world.ids.next_id();
        let zombie = Zombie::at(&world.map, cell, id, world.tuning.zombie.health, nudge);
        world.zombies.push(zombie);
    }
    let _ = waves::size_of;
}

/// The middle of cell (`col`, `row`), at a body's feet there.
fn cell_feet(world: &World, col: u32, row: u32) -> Vec2 {
    let rect = world.map.cell_rect(engine::Cell::new(col, row));
    vec2(rect.x + rect.w / 2.0, rect.y + rect.h - 1.0)
}

/// Seat `seat`'s wizard with its feet at `feet`.
pub fn stand_at(world: &mut World, seat: usize, feet: Vec2) {
    let body = &mut world.seats[seat].wizard.body;
    body.x = feet.x as i32 - body.w / 2;
    body.y = feet.y as i32 + 1 - body.h;
}

/// A zombie of `kind` with its feet at `feet`, of the wave on now.
pub fn zombie_at(world: &mut World, kind: Kind, feet: Vec2) -> usize {
    let health = waves::health_of(&world.tuning, world.waves.wave.max(1), kind);
    let id = world.ids.next_id();
    let cell = world.map.cell_at(feet).expect("on the map");
    let mut zombie = crate::zombies::Zombie::of(kind, &world.map, cell, id, health, 0);
    let (w, h) = kind.size();
    zombie.body.x = feet.x as i32 - w / 2;
    zombie.body.y = feet.y as i32 - h;
    world.zombies.push(zombie);
    world.zombies.len() - 1
}

/// The crossing's second wave with seat 0 on the hill's top, seat 1 on the
/// ground below its cliff, walkers on both, and a spitter on the bridge.
fn high_ground(world: &mut World) {
    world.waves.wave = world.waves.chapter_from + 1;
    world.waves.enter(Phase::Wave, 0);
    world.waves.to_come = 0;
    let hill = cell_feet(world, 38, 23);
    let below = cell_feet(world, 38, 29);
    stand_at(world, 0, hill);
    stand_at(world, 1, below);
    for (col, row) in [(40, 21), (37, 20), (36, 30), (41, 30), (32, 28)] {
        let feet = cell_feet(world, col, row);
        zombie_at(world, Kind::Walker, feet);
    }
    let deck = cell_feet(world, 28, 17);
    zombie_at(world, Kind::Spitter, deck);
}
