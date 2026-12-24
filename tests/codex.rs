//! The codex: `start` opens and shuts it on a seat's own picture, the seat
//! that reads stands and casts nothing while the match goes on, a hit shuts
//! it, and its pages hold every spell, upgrade, boon and kind of undead with
//! the tuning's numbers, each line within its room. The spells' page has a
//! stage, where the chosen spell is cast by the game's own steps.

use wizards::controls;
use engine::prelude::*;
use wizards::codex::{self, BESIDE_COLS, DETAIL_COLS, KINDS, Page, STAGE};
use wizards::picks::PANELS;
use wizards::spells::Slot;
use wizards::{Boon, Event, Kind, Phase, SEATS, Spell, Tuning, Upgrade, World, zombies};

/// The tuning these tests were written for, before the playtest of
/// 2026-12-16: each seat's first spells fixed, firebolt, frost orb and nova;
/// a card that takes a click as soon as it is up, and no wait kept after the
/// last pick; the witch doctor drumming only at a half and a quarter. Each
/// of those has its own tests in `picks.rs` and `act_two.rs`.
fn as_before() -> Tuning {
    let mut tuning = Tuning::default().chapter_one();
    tuning.picks.kit.clear();
    tuning.picks.guard = 0;
    tuning.picks.ready = 0;
    tuning.zombie.witchcraft.drum_every = 0;
    tuning
}

fn inputs(seats: usize, input: Input) -> [Input; SEATS] {
    let input = if input == Input::NONE { wizards::controls::IDLE } else { input };
    std::array::from_fn(|seat| if seat < seats { input } else { Input::AWAY })
}

fn run(world: &mut World, steps: u32, held: [Input; SEATS]) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..steps {
        world.step_players(&held, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("step {}: {problem}", world.tick);
        }
    }
    events
}

/// A world of `start` whose first wave waits for as long as a test needs.
fn world_of(start: &str) -> World {
    let mut tuning = Tuning {
        start: start.into(),
        ..as_before()
    };
    tuning.waves.first = 100_000;
    World::new(1, tuning)
}

fn quiet() -> World {
    world_of("farm")
}

/// Seat `seat` of `seats` presses `button` for a step, then lets go.
fn press(world: &mut World, seat: usize, seats: usize, button: Input) -> Vec<Event> {
    let mut held = inputs(seats, Input::NONE);
    held[seat] = button;
    let mut events = run(world, 1, held);
    events.extend(run(world, 1, inputs(seats, Input::NONE)));
    events
}

const START: Input = Input {
    start: true,
    ..Input::NONE
};
const LEFT: Input = Input {
    left: true,
    ..Input::NONE
};
const RIGHT: Input = Input {
    right: true,
    ..Input::NONE
};
const UP: Input = Input {
    up: true,
    ..Input::NONE
};
const DOWN: Input = Input {
    down: true,
    ..Input::NONE
};

/// A press of the left button at `at`, after a step with it up.
fn click(world: &mut World, seat: usize, seats: usize, at: Vec2) -> Vec<Event> {
    let mut held = inputs(seats, Input::NONE);
    held[seat].pointer = Some((at.x as i32, at.y as i32));
    let mut events = run(world, 1, held);
    controls::set(&mut held[seat], controls::SLOT_1, true);
    events.extend(run(world, 1, held));
    controls::set(&mut held[seat], controls::SLOT_1, false);
    events.extend(run(world, 1, held));
    events
}

/// The kinds of the tagged commands of `world`'s frame for `seat`.
fn drawn(world: &World, seat: u32) -> Vec<&'static str> {
    let mut list = DrawList::new();
    world.draw_seat(seat, &mut list);
    (list.commands().iter())
        .filter_map(|command| command.tag.map(|tag| tag.kind))
        .collect()
}

/// Every text of `world`'s frame for `seat`, in the order drawn.
/// The words drawn for `seat`, each button's mark named as the keyboard has
/// it, as the window and `sim` show them.
fn texts(world: &World, seat: u32) -> Vec<String> {
    let mut list = DrawList::new();
    world.draw_seat(seat, &mut list);
    list.name_marks(&buttons::Names::begin(controls::ACTIONS, buttons::Device::Keyboard));
    (list.commands().iter())
        .filter_map(|command| match &command.op {
            engine::Op::Text { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

/// The lines of a page's detail, each button's mark named as the keyboard
/// has it.
fn lines(world: &World, seat: usize, page: Page, row: usize) -> Vec<String> {
    let names = buttons::Names::begin(controls::ACTIONS, buttons::Device::Keyboard);
    (codex::detail(world, seat, page, row).iter())
        .map(|line| names.named(&line.text()).into_owned())
        .collect()
}

#[test]
fn start_opens_the_codex_and_start_shuts_it() {
    let mut world = quiet();
    run(&mut world, 2, inputs(1, Input::NONE));
    assert!(!world.seats[0].codex.open);
    assert!(!drawn(&world, 0).contains(&"codex"));

    // A press opens it, and holding the button does not shut it again.
    run(&mut world, 30, inputs(1, START));
    assert!(world.seats[0].codex.open);
    assert!(drawn(&world, 0).contains(&"codex"));
    assert!(texts(&world, 0).contains(&"SPELLS".to_string()));

    run(&mut world, 1, inputs(1, Input::NONE));
    assert!(world.seats[0].codex.open);
    press(&mut world, 0, 1, START);
    assert!(!world.seats[0].codex.open);
    assert!(!drawn(&world, 0).contains(&"codex"));
}

#[test]
fn a_seat_s_codex_is_on_its_own_picture_and_the_match_goes_on() {
    let mut world = quiet();
    run(&mut world, 2, inputs(2, Input::NONE));
    press(&mut world, 0, 2, START);
    assert!(world.seats[0].codex.open && !world.seats[1].codex.open);
    assert!(drawn(&world, 0).contains(&"codex"));
    assert!(!drawn(&world, 1).contains(&"codex"));

    // The other seat walks and casts as ever, and the wave's clock runs.
    let before = world.seats[1].wizard.body;
    let timer = world.waves.timer;
    let mut held = inputs(2, Input::NONE);
    held[1] = Input {
        right: true,
        actions: controls::on(controls::SLOT_1, true),
        pointer: Some((300, 90)),
        ..Input::NONE
    };
    let events = run(&mut world, 30, held);
    assert!(world.seats[1].wizard.body.x > before.x);
    assert!(events.contains(&Event::Cast {
        by: 1,
        spell: Spell::Firebolt
    }));
    assert_eq!(world.waves.timer, timer - 30);
}

#[test]
fn one_who_reads_stands_where_it_is_and_casts_nothing() {
    let mut world = quiet();
    run(&mut world, 2, inputs(1, Input::NONE));
    press(&mut world, 0, 1, START);
    let wizard = world.seats[0].wizard.clone();
    let busy = Input {
        right: true,
        down: true,
        actions: controls::on(controls::SLOT_1, true) | controls::on(controls::SLOT_2, true),
        a: true,
        pointer: Some((300, 20)),
        ..Input::NONE
    };
    let events = run(&mut world, 60, inputs(1, busy));
    assert!(events.is_empty(), "{events:?}");
    assert!(world.bolts.is_empty() && world.orbs.is_empty());
    assert_eq!(world.seats[0].wizard.body, wizard.body);
    assert_eq!(world.seats[0].wizard.aim_at, wizard.aim_at);
    assert_eq!(world.seats[0].wizard.walk, 0);

    // It shuts with the buttons still held: the wizard walks at once, and
    // casts only what is pressed anew.
    let shut = Input {
        start: true,
        ..busy
    };
    let events = run(&mut world, 1, inputs(1, shut));
    assert!(!world.seats[0].codex.open);
    assert!(events.is_empty(), "{events:?}");
    let events = run(&mut world, 20, inputs(1, busy));
    assert!(events.is_empty(), "{events:?}");
    assert!(world.seats[0].wizard.body.x > wizard.body.x);
    run(&mut world, 1, inputs(1, Input::NONE));
    let events = run(&mut world, 1, inputs(1, busy));
    assert!(events.contains(&Event::Cast {
        by: 0,
        spell: Spell::Firebolt
    }));
}

#[test]
fn a_diagonal_held_as_the_codex_shuts_steps_both_axes_together() {
    let mut world = quiet();
    run(&mut world, 2, inputs(1, Input::NONE));
    // Swift feet's walk leaves a fraction of a pixel, here on one axis only.
    world.seats[0].boons[Boon::SwiftFeet.index()] = 1;
    run(&mut world, 7, inputs(1, RIGHT));
    assert!(world.seats[0].wizard.body.rem.x != 0.0);
    press(&mut world, 0, 1, START);
    let diagonal = Input {
        right: true,
        down: true,
        ..Input::NONE
    };
    run(&mut world, 10, inputs(1, diagonal));
    let shut = Input {
        start: true,
        ..diagonal
    };
    let mut steps = vec![shut];
    steps.resize(40, diagonal);
    for held in steps {
        let before = world.seats[0].wizard.body;
        run(&mut world, 1, inputs(1, held));
        let after = world.seats[0].wizard.body;
        assert!(!world.seats[0].codex.open);
        assert_eq!(
            after.x - before.x,
            after.y - before.y,
            "one axis stepped without the other at step {}",
            world.tick
        );
    }
    assert!(world.seats[0].wizard.body.y > 0);
}

#[test]
fn left_and_right_turn_the_page_and_up_and_down_choose_a_row() {
    let mut world = quiet();
    run(&mut world, 2, inputs(1, Input::NONE));
    // Shut, the arrows are the wizard's.
    press(&mut world, 0, 1, DOWN);
    assert_eq!(world.seats[0].codex.row, 0);

    press(&mut world, 0, 1, START);
    assert_eq!(world.seats[0].codex.page, Page::Spells);
    press(&mut world, 0, 1, DOWN);
    press(&mut world, 0, 1, DOWN);
    assert_eq!(world.seats[0].codex.row, 2);
    press(&mut world, 0, 1, UP);
    assert_eq!(world.seats[0].codex.row, 1);
    // A held arrow moves once.
    run(&mut world, 20, inputs(1, DOWN));
    assert_eq!(world.seats[0].codex.row, 2);
    run(&mut world, 1, inputs(1, Input::NONE));

    // A new page starts at its top, and the pages and rows go round.
    press(&mut world, 0, 1, RIGHT);
    assert_eq!(world.seats[0].codex.page, Page::Ultimates);
    assert_eq!(world.seats[0].codex.row, 0);
    press(&mut world, 0, 1, RIGHT);
    assert_eq!(world.seats[0].codex.page, Page::Upgrades);
    assert_eq!(world.seats[0].codex.row, 0);
    press(&mut world, 0, 1, UP);
    assert_eq!(
        usize::from(world.seats[0].codex.row),
        Upgrade::ALL.len() - 1
    );
    press(&mut world, 0, 1, DOWN);
    assert_eq!(world.seats[0].codex.row, 0);
    press(&mut world, 0, 1, LEFT);
    press(&mut world, 0, 1, LEFT);
    press(&mut world, 0, 1, LEFT);
    assert_eq!(world.seats[0].codex.page, Page::Aim);
    press(&mut world, 0, 1, LEFT);
    assert_eq!(world.seats[0].codex.page, Page::Undead);
    press(&mut world, 0, 1, RIGHT);
    press(&mut world, 0, 1, RIGHT);
    assert_eq!(world.seats[0].codex.page, Page::Spells);

    // Shut and opened again, it is where it was left.
    press(&mut world, 0, 1, RIGHT);
    press(&mut world, 0, 1, RIGHT);
    press(&mut world, 0, 1, DOWN);
    press(&mut world, 0, 1, START);
    press(&mut world, 0, 1, START);
    assert_eq!(world.seats[0].codex.page, Page::Upgrades);
    assert_eq!(world.seats[0].codex.row, 1);
}

#[test]
fn a_click_on_a_tab_or_a_row_goes_there() {
    let mut world = quiet();
    run(&mut world, 2, inputs(1, Input::NONE));
    // Shut, a click there is a cast.
    let events = click(&mut world, 0, 1, codex::tab_rect(Page::Undead).center());
    assert_eq!(world.seats[0].codex.page, Page::Spells);
    assert!(!events.is_empty());

    press(&mut world, 0, 1, START);
    click(&mut world, 0, 1, codex::tab_rect(Page::Undead).center());
    assert_eq!(world.seats[0].codex.page, Page::Undead);
    click(&mut world, 0, 1, codex::row_rect(Page::Undead, 3).center());
    assert_eq!(world.seats[0].codex.row, 3);
    // No row lies under a click below the list.
    click(&mut world, 0, 1, codex::row_rect(Page::Undead, KINDS.len()).center());
    assert_eq!(world.seats[0].codex.row, 3);
    click(&mut world, 0, 1, codex::tab_rect(Page::Boons).center());
    assert_eq!(world.seats[0].codex.page, Page::Boons);
    assert_eq!(world.seats[0].codex.row, 0);

    // The tabs lie side by side on the canvas and never over one another,
    // and every row of the longest list is in the panel.
    for (index, page) in Page::ALL.into_iter().enumerate() {
        let tab = codex::tab_rect(page);
        assert!(codex::PANEL.contains_rect(tab), "{page:?} {tab:?}");
        for other in &Page::ALL[..index] {
            assert!(!tab.overlaps(codex::tab_rect(*other)));
        }
        let last = codex::row_rect(page, page.rows() - 1);
        assert!(codex::PANEL.contains_rect(last), "{page:?} {last:?}");
        assert!(!last.overlaps(tab));
    }
}

#[test]
fn the_codex_over_a_card_keeps_the_click_from_it() {
    let mut world = world_of("picks");
    run(&mut world, 2, inputs(4, Input::NONE));
    assert!(world.seats[0].card.is_some());
    let picked = world.seats[0].picked;
    // A point that is a panel of the card and a row of the codex's list.
    let at = codex::row_rect(Page::Spells, 4).center();
    assert!(PANELS[0].contains(at));

    press(&mut world, 0, 4, START);
    let events = click(&mut world, 0, 4, at);
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(world.seats[0].picked, picked);
    assert!(world.seats[0].card.is_some());
    assert_eq!(world.seats[0].codex.row, 4);

    // Shut, the same click takes the panel.
    press(&mut world, 0, 4, START);
    let events = click(&mut world, 0, 4, at);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Picked { by: 0, .. }))
            || world.seats[0]
                .card
                .as_ref()
                .is_some_and(|card| card.chosen.is_some()),
        "{events:?}"
    );
}

#[test]
fn a_hit_shuts_the_codex() {
    let mut world = quiet();
    run(&mut world, 2, inputs(2, Input::NONE));
    press(&mut world, 0, 2, START);
    press(&mut world, 1, 2, START);
    let mut events = Vec::new();
    zombies::wound(&mut world, 0, Vec2::ZERO, &mut events);
    assert!(!world.seats[0].codex.open);
    // Not the codex of the one beside it.
    assert!(world.seats[1].codex.open);
    assert!(events.contains(&Event::Hurt { on: 0, hearts: 4 }));
}

#[test]
fn a_seat_that_leaves_shuts_its_codex_for_whoever_comes() {
    let mut world = quiet();
    run(&mut world, 2, inputs(2, Input::NONE));
    press(&mut world, 1, 2, START);
    press(&mut world, 1, 2, RIGHT);
    assert!(world.seats[1].codex.open);

    run(&mut world, 5, inputs(1, Input::NONE));
    assert_eq!(world.seats[1].codex, codex::Codex::default());
    // One who comes in holding the button did not press it.
    let mut held = inputs(2, Input::NONE);
    held[1] = START;
    run(&mut world, 5, held);
    assert!(world.seats[1].here && !world.seats[1].codex.open);
}

#[test]
fn one_who_watches_a_wave_may_read() {
    let mut world = quiet();
    run(&mut world, 2, inputs(1, Input::NONE));
    world.waves.phase = Phase::Wave;
    world.waves.to_come = 100;
    run(&mut world, 2, inputs(2, Input::NONE));
    assert!(world.seats[1].watching);
    press(&mut world, 1, 2, START);
    assert!(world.seats[1].codex.open);
    assert!(drawn(&world, 1).contains(&"codex"));
}

/// Every seat of every start worth reading from: a new run, the picks, and
/// the starts whose seats hold every spell at its most ranks.
fn worlds() -> Vec<World> {
    ["farm", "picks", "ranked", "every_spell", "keep", "lich"]
        .into_iter()
        .map(|start| {
            let mut world = world_of(start);
            run(&mut world, 2, inputs(4, Input::NONE));
            world
        })
        .collect()
}

#[test]
fn every_spell_upgrade_boon_and_kind_has_its_row() {
    let world = quiet();
    let names = |page: Page| -> Vec<&'static str> {
        (0..page.rows())
            .map(|row| codex::entry(&world, 0, page, row).0)
            .collect()
    };
    let spells: Vec<&str> = Spell::ALL.into_iter().map(Spell::name).collect();
    assert_eq!(names(Page::Spells), spells);
    let upgrades: Vec<&str> = Upgrade::ALL.into_iter().map(Upgrade::name).collect();
    assert_eq!(names(Page::Upgrades), upgrades);
    let boons: Vec<&str> = Boon::ALL.into_iter().map(Boon::name).collect();
    assert_eq!(names(Page::Boons), boons);
    let ultimates: Vec<&str> = Spell::ULTIMATES.into_iter().map(Spell::name).collect();
    assert_eq!(names(Page::Ultimates), ultimates);
    // Every kind that comes in at a gate, and the lich.
    for kind in Kind::ALL.into_iter().chain([Kind::Lich]) {
        assert!(KINDS.contains(&kind), "{kind:?} has no row");
    }
    assert_eq!(names(Page::Undead).len(), KINDS.len());
    // Each row's first line is its name, but a spell's, whose stage is first.
    for page in Page::ALL {
        for (row, name) in names(page).into_iter().enumerate() {
            assert!(
                page.spell(row).is_some() || lines(&world, 0, page, row)[0].starts_with(name),
                "{page:?} {row}"
            );
            assert!(name.len() <= 12, "{name}");
        }
    }
}

#[test]
fn every_page_fits_its_room_whatever_a_seat_holds() {
    for world in worlds() {
        for seat in 0..SEATS {
            for page in Page::ALL {
                for row in 0..page.rows() {
                    let detail = codex::detail(&world, seat, page, row);
                    let at = format!("{} seat {seat} {page:?} {row}", world.tuning.start);
                    let rows = codex::detail_rows(page);
                    assert!(detail.len() <= rows, "{at}: {} lines", detail.len());
                    // The last line ends over the bar of keys.
                    let bottom = codex::detail_at(page).y + codex::ROW_H * rows as f32;
                    assert!(bottom <= codex::PANEL.bottom() + 1.0, "{page:?}: {bottom}");
                    for (index, line) in detail.iter().enumerate() {
                        // The first two stand beside the figure.
                        let beside = page == Page::Undead && index < 2;
                        let cols = if beside { BESIDE_COLS } else { DETAIL_COLS };
                        // As the window shows it, a button's mark named.
                        let text = buttons::Names::begin(controls::ACTIONS, buttons::Device::Keyboard)
                            .named(&line.text())
                            .into_owned();
                        assert!(line.width() <= cols, "{at}: {text:?}");
                        assert_eq!(line.width(), text.len(), "{at}: {text:?}");
                        assert!(!text.is_empty(), "{at}: an empty line");
                        // The font is ASCII, and braces are a button's mark.
                        assert!(
                            text.chars()
                                .all(|c| (' '..='~').contains(&c) && c != '{' && c != '}'),
                            "{at}: {text:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn every_page_draws_for_every_seat_and_every_draw_is_the_same() {
    for mut world in worlds() {
        for seat in 0..SEATS {
            world.seats[seat].codex.open = true;
            for page in Page::ALL {
                for row in 0..page.rows() {
                    world.seats[seat].codex.page = page;
                    world.seats[seat].codex.row = row as u8;
                    let (mut first, mut again) = (DrawList::new(), DrawList::new());
                    world.draw_seat(seat as u32, &mut first);
                    world.draw_seat(seat as u32, &mut again);
                    assert_eq!(first.commands(), again.commands());
                    let name = codex::entry(&world, seat, page, row).0;
                    assert!(first.tagged("codex_line").count() >= 3, "{name}");
                    assert_eq!(first.tagged("codex_row").count(), page.rows() + 1);
                    // The row under the mouse is lit, and nothing off the list.
                    let over = codex::row_rect(page, row).center();
                    let pointer = Some((over.x as i32, over.y as i32));
                    world.draw_cursor(seat as u32, pointer, &mut first);
                    assert_eq!(first.tagged("codex_lit").count(), 1);
                    world.draw_cursor(seat as u32, Some((200, 100)), &mut first);
                    assert_eq!(first.tagged("codex_lit").count(), 1);
                }
            }
        }
    }
}

#[test]
fn the_pages_read_the_tuning_as_it_is() {
    let mut world = quiet();
    let row = |spell: Spell| Spell::ALL.iter().position(|s| *s == spell).unwrap();
    let firebolt = lines(&world, 0, Page::Spells, row(Spell::Firebolt));
    assert!(
        firebolt.contains(&"DAMAGE 20  WAIT 0.3S".to_string()),
        "{firebolt:?}"
    );
    assert_eq!(
        codex::stage_caption(&world, 0, Spell::Firebolt).0,
        "FIRED, FIRE"
    );
    let power = lines(&world, 0, Page::Upgrades, Upgrade::Power.index());
    assert!(
        power.contains(&"+25% DAMAGE A RANK".to_string()),
        "{power:?}"
    );
    assert!(power.contains(&"UP TO 4 RANKS A SPELL".to_string()));
    let quick = lines(&world, 0, Page::Upgrades, Upgrade::QuickHands.index());
    assert!(
        quick.contains(&"-12.5% WAIT A RANK".to_string()),
        "{quick:?}"
    );
    let runner = lines(&world, 0, Page::Undead, 1);
    assert!(runner.contains(&"FROM WAVE 5".to_string()), "{runner:?}");
    // A runner's health in the wave it first comes in: half a walker's then.
    assert!(
        runner.contains(&"HEALTH 30 IN WAVE 5".to_string()),
        "{runner:?}"
    );
    let lich = lines(&world, 0, Page::Undead, 13);
    assert!(
        lich.iter().any(|line| line.ends_with("IN WAVE 15")),
        "{lich:?}"
    );
    // The Hollow Rider comes in the keep's last wave but one, and its
    // gallop is the tuning's.
    let rider = lines(&world, 0, Page::Undead, 12);
    assert_eq!(rider[0], "HOLLOW RIDER");
    assert!(rider.iter().any(|line| line.ends_with("IN WAVE 10")), "{rider:?}");
    assert!(rider.contains(&"GALLOPS 118, WITHIN 140".to_string()), "{rider:?}");
    // The butcher comes in the town's last wave.
    let butcher = lines(&world, 0, Page::Undead, 11);
    assert_eq!(butcher[0], "THE BUTCHER");
    assert!(
        butcher.iter().any(|line| line.ends_with("IN WAVE 7")),
        "{butcher:?}"
    );

    // `play` applies an edit to the tuning as it is saved: so does the page.
    let mut tuning = world.tuning.clone();
    tuning.spells.firebolt.damage = 77;
    tuning.spells.firebolt.wait = 90;
    tuning.upgrades.power.each = 0.5;
    tuning.upgrades.power.most = 2;
    tuning.zombie.runner.from = 7;
    tuning.chapters.crypt = 5;
    world.set_tuning(tuning);
    let firebolt = lines(&world, 0, Page::Spells, row(Spell::Firebolt));
    assert!(
        firebolt.contains(&"DAMAGE 77  WAIT 1.5S".to_string()),
        "{firebolt:?}"
    );
    let power = lines(&world, 0, Page::Upgrades, Upgrade::Power.index());
    assert!(
        power.contains(&"+50% DAMAGE A RANK".to_string()),
        "{power:?}"
    );
    assert!(power.contains(&"UP TO 2 RANKS A SPELL".to_string()));
    let runner = lines(&world, 0, Page::Undead, 1);
    assert!(runner.contains(&"FROM WAVE 7".to_string()), "{runner:?}");
    let lich = lines(&world, 0, Page::Undead, 13);
    assert!(
        lich.iter().any(|line| line.ends_with("IN WAVE 17")),
        "{lich:?}"
    );

    // Every number of a spell's page is one of its tuning's.
    for spell in Spell::ALL {
        let numbers = codex::spell_numbers(&world.tuning, spell);
        let wait = codex::seconds(world.tuning.spells.wait_of(spell));
        assert!(numbers.contains(&format!("WAIT {wait}")), "{numbers:?}");
    }
}

#[test]
fn what_a_seat_holds_is_marked() {
    let world = quiet();
    let row = |spell: Spell| Spell::ALL.iter().position(|s| *s == spell).unwrap();
    assert!(codex::entry(&world, 0, Page::Spells, row(Spell::Firebolt)).2);
    assert!(!codex::entry(&world, 0, Page::Spells, row(Spell::Spark)).2);
    assert!(!codex::entry(&world, 0, Page::Upgrades, Upgrade::Power.index()).2);
    assert!(!codex::entry(&world, 0, Page::Boons, Boon::Heart.index()).2);
    // Over a spell's stage, the button the seat holds it on.
    // Each a mark the window names for the device in hand.
    let keys = buttons::Names::begin(controls::ACTIONS, buttons::Device::Keyboard);
    let pad = buttons::Names::begin(controls::ACTIONS, buttons::Device::Pad);
    let on = |spell: Spell| codex::stage_caption(&world, 0, spell).1;
    let named = |spell: Spell, names: &buttons::Names| on(spell).map(|text| names.named(&text).into_owned());
    assert_eq!(named(Spell::Firebolt, &keys).as_deref(), Some("ON LMB"));
    assert_eq!(named(Spell::Firebolt, &pad).as_deref(), Some("ON RT "));
    assert_eq!(named(Spell::Frost, &keys).as_deref(), Some("ON RMB"));
    assert_eq!(named(Spell::Frost, &pad).as_deref(), Some("ON LT "));
    assert_eq!(named(Spell::Nova, &keys).as_deref(), Some("ON Z"));
    assert_eq!(named(Spell::Nova, &pad).as_deref(), Some("ON A"));
    assert_eq!(on(Spell::Spark), None);
    let power = lines(&world, 0, Page::Upgrades, Upgrade::Power.index());
    assert!(power.contains(&"LMB FIREBOLT 0/4".to_string()), "{power:?}");
    let arc = lines(&world, 0, Page::Upgrades, Upgrade::Arc.index());
    assert!(
        arc.contains(&"NONE OF YOURS TAKE IT".to_string()),
        "{arc:?}"
    );

    // With ranks and boons, each shows where it is held.
    let mut world = world_of("ranked");
    world.seats[0].boons[Boon::Heart.index()] = 2;
    world.seats[0].boons[Boon::SteadyHands.index()] = 1;
    assert!(codex::entry(&world, 0, Page::Upgrades, Upgrade::Power.index()).2);
    assert!(!codex::entry(&world, 0, Page::Upgrades, Upgrade::Arc.index()).2);
    assert!(codex::entry(&world, 0, Page::Boons, Boon::Heart.index()).2);
    assert!(!codex::entry(&world, 0, Page::Boons, Boon::SwiftFeet.index()).2);
    let power = lines(&world, 0, Page::Upgrades, Upgrade::Power.index());
    assert!(power.contains(&"LMB FIREBOLT 4/4".to_string()), "{power:?}");
    assert!(
        power.contains(&"Z ARCANE NOVA 4/4".to_string()),
        "{power:?}"
    );
    let firebolt = lines(&world, 0, Page::Spells, row(Spell::Firebolt)).join(" ");
    assert!(firebolt.contains("POWER 4, QUICK HANDS 4"), "{firebolt}");
    assert!(firebolt.contains("BURST 2"), "{firebolt}");
    let heart = lines(&world, 0, Page::Boons, Boon::Heart.index());
    assert!(heart.contains(&"YOU HOLD 2 OF 3".to_string()), "{heart:?}");
    assert!(heart.contains(&"YOUR HEARTS: 7".to_string()), "{heart:?}");
    let steady = lines(&world, 0, Page::Boons, Boon::SteadyHands.index());
    assert!(
        steady.contains(&"YOU STAND ONE UP IN 1.0S".to_string()),
        "{steady:?}"
    );
}

#[test]
fn what_an_upgrade_fits_is_said_as_its_rule_has_it() {
    let says = |upgrade: Upgrade| codex::fits_says(upgrade);
    assert_eq!(says(Upgrade::Power), "EVERY SPELL BUT HASTE");
    assert_eq!(says(Upgrade::QuickHands), "EVERY SPELL");
    assert_eq!(says(Upgrade::Reach), "LOBBED, BLAST AND SWEEP SPELLS");
    assert_eq!(says(Upgrade::Twin), "FIRED AND LOBBED SPELLS");
    assert_eq!(says(Upgrade::Pierce), "FIRED SPELLS");
    assert_eq!(says(Upgrade::Burning), "FIRE SPELLS");
    assert_eq!(says(Upgrade::DeepChill), "FROST SPELLS");
    // Haste strikes nothing: Arc fits the storm spells but it.
    assert_eq!(says(Upgrade::Arc), "CHAIN SPARK, THUNDERHEAD");
    assert_eq!(says(Upgrade::Force), "ARCANE SPELLS");
    assert_eq!(says(Upgrade::Burst), "FIREBOLT ONLY");
    assert_eq!(says(Upgrade::Rime), "FROST ORB ONLY");
    assert_eq!(says(Upgrade::Pull), "ARCANE NOVA ONLY");
    // Stone spikes and chains: the rule is by glow.
    assert_eq!(says(Upgrade::Tremor), "EARTH SPELLS");
    // A spell's page lists the upgrades that fit it, and no other.
    let world = quiet();
    for (row, spell) in Spell::ALL.into_iter().enumerate() {
        let page = lines(&world, 0, Page::Spells, row);
        let from = page.iter().position(|line| line.starts_with("FITS "));
        let listed = page[from.expect("the heading")..].join(" ");
        let listed: Vec<&str> = listed["FITS ".len()..].split(", ").collect();
        let fits: Vec<&str> = (Upgrade::ALL.into_iter())
            .filter(|upgrade| upgrade.fits(spell))
            .map(Upgrade::name)
            .collect();
        assert_eq!(listed, fits, "{spell:?}");
    }
}

#[test]
fn seconds_percents_and_lines_are_written_plainly() {
    assert_eq!(codex::seconds(18), "0.3S");
    assert_eq!(codex::seconds(60), "1.0S");
    assert_eq!(codex::seconds(90), "1.5S");
    assert_eq!(codex::seconds(600), "10.0S");
    assert_eq!(codex::percent(0.25), "25%");
    assert_eq!(codex::percent(0.125), "12.5%");
    assert_eq!(codex::percent(1.1), "110%");
    assert_eq!(
        codex::wrap("ITS BILE LANDS WHERE YOU STOOD: KEEP MOVING", 25),
        ["ITS BILE LANDS WHERE YOU", "STOOD: KEEP MOVING"]
    );
    assert_eq!(codex::wrap("ONE", 25), ["ONE"]);
}

#[test]
fn the_corner_offers_the_codex_when_there_is_a_moment_to_read() {
    let mut world = quiet();
    run(&mut world, 2, inputs(1, Input::NONE));
    assert!(drawn(&world, 0).contains(&"codex_word"));
    assert!(texts(&world, 0).contains(&"CODEX".to_string()));
    // Open, the bar says how to read it and the corner is under the page.
    press(&mut world, 0, 1, START);
    assert!(!drawn(&world, 0).contains(&"codex_word"));
    let bar = texts(&world, 0).join(" ");
    assert!(bar.contains("close") && bar.contains("browse"), "{bar}");
    assert!(!bar.contains("walk"), "{bar}");
    press(&mut world, 0, 1, START);

    // Not in a wave, but for one who watches it.
    world.waves.phase = Phase::Wave;
    world.waves.to_come = 100;
    run(&mut world, 2, inputs(2, Input::NONE));
    assert!(!drawn(&world, 0).contains(&"codex_word"));
    assert!(drawn(&world, 1).contains(&"codex_word"));
}

#[test]
fn a_run_with_the_codex_read_is_the_same_twice_and_from_a_snapshot() {
    let tuning = Tuning {
        start: "crowd".into(),
        ..as_before()
    };
    let busy = Input {
        right: true,
        actions: controls::on(controls::SLOT_1, true),
        pointer: Some((40, 60)),
        ..Input::NONE
    };
    let mut script = Script::new();
    for turn in 0..12 {
        script = script
            .then(busy, 20)
            .then(
                Input {
                    start: true,
                    ..busy
                },
                2,
            )
            .then(if turn % 2 == 0 { RIGHT } else { DOWN }, 3)
            .then(busy, 15)
            .then(START, 2);
    }
    script
        .check_input::<World>()
        .expect("every input is one a player could give");
    let run = Run::<World>::new(3, tuning, script);
    check_determinism(&run).expect("the same run twice");
    check_restore(&run).expect("the same run from a snapshot");
}

#[test]
fn the_start_codex_opens_on_the_codex_with_time_to_read() {
    let tuning = Tuning {
        start: "codex".into(),
        ..as_before()
    };
    let mut world = World::new(1, tuning);
    assert!(world.seats[0].codex.open);
    assert!(drawn(&world, 0).contains(&"codex"));
    // A minute on, no wave has come to shut it.
    run(&mut world, 3600, inputs(1, Input::NONE));
    assert!(world.seats[0].codex.open);
    assert_eq!(world.waves.phase, Phase::Lead);
    assert!(world.zombies.is_empty());
    // It shuts as any does, and the run is the farm's from wave 1.
    press(&mut world, 0, 1, START);
    assert!(!world.seats[0].codex.open);
    assert_eq!(world.waves.wave, 0);
}

/// The stage of `spell` with no ranks, in seat 0's robe, `steps` steps in.
fn stage_of(spell: Spell, steps: u32) -> World {
    codex::stage(&as_before(), 0, Slot::of(spell), steps)
}

/// The health the zombies of a stage have between them.
fn health(stage: &World) -> u32 {
    stage.zombies.iter().map(|zombie| zombie.health).sum()
}

/// The tuning a player has: with the card of the campaigns at a new run's
/// start, which stops the casting of the match under the codex and must not
/// stop the stage's.
#[test]
fn every_spell_is_cast_on_the_stage_of_the_game_as_it_is_played() {
    for spell in Spell::ALL {
        let cast_at = codex::show_of(spell).cast_at;
        let stage = codex::stage(&Tuning::default(), 0, Slot::of(spell), cast_at + 1);
        assert_eq!(stage.seats[0].wizard.cast_spell, spell);
        assert!(stage.seats[0].wizard.waits[0] > 0, "{spell:?} was not cast");
    }
}

#[test]
fn every_spell_is_cast_on_its_stage_and_hurts_the_dead() {
    for spell in Spell::ALL {
        let show = codex::show_of(spell);
        let before = stage_of(spell, 0);
        assert_eq!(before.zombies.len(), show.zombies.len(), "{spell:?}");
        assert!(before.zombies.len() >= 2, "{spell:?}");
        assert_eq!(before.tick, 0);
        // Nothing is cast before the step the show says, and it is cast then.
        let wizard = |stage: &World| stage.seats[0].wizard.clone();
        assert_eq!(wizard(&stage_of(spell, show.cast_at)).waits, [0; 4]);
        let cast = stage_of(spell, show.cast_at + 1);
        assert!(wizard(&cast).waits[0] > 0, "{spell:?} was not cast");
        assert_eq!(wizard(&cast).cast_spell, spell);
        // By its end the dead have been hurt, and no wizard has.
        let end = stage_of(spell, show.steps);
        assert_eq!(end.tick, show.steps);
        // A spell that hurts has hurt the dead; haste has quickened its
        // wizard and the friend beside it.
        if spell.hurts() {
            assert!(
                health(&end) < health(&before),
                "{spell:?} hurt nothing in its show"
            );
        } else {
            let hasted = cast.seats.iter().filter(|seat| seat.here && seat.wizard.haste > 0);
            assert_eq!(hasted.count(), 2, "{spell:?} quickened its wizard and the friend");
        }
        for seat in &end.seats {
            assert!(
                !seat.here || seat.wizard.hearts == before.tuning.wizard.hearts,
                "{spell:?}: a wizard was hurt"
            );
        }
        // It is a show of some seconds, and asking for more steps gives its end.
        assert!((150..=360).contains(&show.steps), "{spell:?}");
        assert_eq!(stage_of(spell, show.steps + 500), end);
    }
}

#[test]
fn a_stage_keeps_all_it_shows_within_its_window() {
    let map = stage_of(Spell::Firebolt, 0).bounds();
    assert_eq!((map.w, map.h), (STAGE.w, STAGE.h));
    assert_eq!((map.x, map.y), (0.0, 0.0));
    for spell in Spell::ALL {
        let show = codex::show_of(spell);
        for steps in (0..=show.steps).step_by(7) {
            let stage = stage_of(spell, steps);
            let at = format!("{spell:?} at step {steps}");
            for seat in stage.seats.iter().filter(|seat| seat.here) {
                let body = seat.wizard.body.rect();
                assert!(map.contains(body.center()), "{at}: a wizard is off it");
                // A wizard's head is under the words over the stage.
                assert!(
                    seat.wizard.feet().y >= 24.0,
                    "{at}: a wizard under the words"
                );
            }
            for zombie in &stage.zombies {
                let center = zombie.body.rect().center();
                assert!(map.contains(center), "{at}: a zombie is off it");
            }
            // What lands on the ground lands on the stage.
            for patch in &stage.patches {
                assert!(map.contains(patch.pos), "{at}: a patch is off it");
            }
        }
    }
}

#[test]
fn each_show_is_its_spell_s_own() {
    // A bolt flies from the hand down the track.
    let bolts = stage_of(Spell::Firebolt, 30);
    assert!(!bolts.bolts.is_empty());
    assert!(bolts.bolts.iter().all(|bolt| bolt.vel.x > 0.0));
    // A lobbed spell is in the air, then on the ground.
    assert!(!stage_of(Spell::Frost, 30).orbs.is_empty());
    let fire = stage_of(Spell::Pot, 120);
    assert!(!fire.patches.is_empty(), "the pot's fire burns on");
    assert!(!stage_of(Spell::Thunder, 150).patches.is_empty());
    assert!(!stage_of(Spell::Holy, 100).patches.is_empty());
    // The lance goes through more than one in a line.
    let lance = stage_of(Spell::Lance, 100);
    let full = lance.tuning.zombie.health;
    let hurt = |stage: &World| {
        let all = codex::show_of(stage.seats[0].slots[0].spell).zombies.len();
        let left = (stage.zombies.iter())
            .filter(|zombie| zombie.health == full)
            .count();
        all - left
    };
    assert!(hurt(&lance) >= 2, "the lance hurt {}", hurt(&lance));
    // The spark jumps to more than the one it hit.
    let spark = stage_of(Spell::Spark, 60);
    assert!(hurt(&spark) >= 2, "the spark hurt {}", hurt(&spark));
    // The nova throws back those all round it.
    assert!(hurt(&stage_of(Spell::Nova, 60)) >= 4);
    // A blink leaps the wizard to the knot of them.
    let show = codex::show_of(Spell::Blink);
    let before = stage_of(Spell::Blink, show.cast_at).seats[0].wizard.feet();
    let after = stage_of(Spell::Blink, show.cast_at + 1).seats[0]
        .wizard
        .feet();
    assert!(after.x - before.x > 40.0, "{before:?} to {after:?}");
    // A ward is on the caster and the friend beside it, and a bite breaks
    // one without a heart lost.
    let show = codex::show_of(Spell::Ward);
    let warded = stage_of(Spell::Ward, show.cast_at + 1);
    let here: Vec<_> = warded.seats.iter().filter(|seat| seat.here).collect();
    assert_eq!(here.len(), 2);
    assert!(here.iter().all(|seat| seat.wizard.ward.is_some()));
    let broken = (show.cast_at..show.steps).any(|steps| {
        let stage = stage_of(Spell::Ward, steps);
        stage.seats[0].wizard.ward.is_none() && stage.seats[0].wizard.waits[0] > 0
    });
    assert!(broken, "no bite broke the ward");
}

#[test]
fn the_stage_shows_the_ranks_a_seat_holds_in_the_seat_s_robe() {
    let world = world_of("ranked");
    let slot = codex::shown_slot(&world, 0, Spell::Firebolt);
    assert!(slot.rank(Upgrade::Twin) > 0, "seat 0 holds twin firebolts");
    // A spell the seat does not hold is shown with no rank.
    assert_eq!(
        codex::shown_slot(&world, 0, Spell::Spark),
        Slot::of(Spell::Spark)
    );
    let bolts = |slot: Slot| {
        let cast_at = codex::show_of(Spell::Firebolt).cast_at;
        let stage = codex::stage(&world.tuning, 2, slot, cast_at + 1);
        assert!(
            stage.seats[2].here && !stage.seats[0].here,
            "the seat's own"
        );
        stage.bolts.len()
    };
    assert_eq!(bolts(Slot::of(Spell::Firebolt)), 1);
    assert!(bolts(slot) > 1, "twin fires more than one");
    // The stage is the tuning's, as the page's numbers are.
    let mut tuning = world.tuning.clone();
    tuning.spells.firebolt.damage = 1;
    let weak = codex::stage(&tuning, 0, Slot::of(Spell::Firebolt), 200);
    assert!(health(&weak) > health(&stage_of(Spell::Firebolt, 200)));
}

#[test]
fn the_show_starts_when_a_spell_is_chosen_and_goes_round() {
    let mut world = quiet();
    run(&mut world, 30, inputs(1, Input::NONE));
    assert!(codex::staged(&world, 0).is_none(), "shut: no stage");
    press(&mut world, 0, 1, START);
    let opened = world.tick - 1;
    assert_eq!(world.seats[0].codex.since, opened);
    let stage = codex::staged(&world, 0).expect("a stage");
    assert_eq!(stage.tick, 1);
    assert_eq!(stage.seats[0].slots[0].spell, Spell::Firebolt);
    // It is the stage of that many steps in, and the match's world is not it.
    assert_eq!(stage, codex::stage(&world.tuning, 0, Slot::START[0], 1));
    assert!(world.zombies.is_empty() && world.bolts.is_empty());
    run(&mut world, 60, inputs(1, Input::NONE));
    assert_eq!(codex::staged(&world, 0).unwrap().tick, 61);
    // Another row starts its own show from the first step.
    press(&mut world, 0, 1, DOWN);
    let stage = codex::staged(&world, 0).unwrap();
    assert_eq!(stage.seats[0].slots[0].spell, Spell::Frost);
    assert_eq!(stage.tick, 1);
    // At its end it starts again.
    let steps = codex::show_of(Spell::Frost).steps;
    run(&mut world, steps - 1, inputs(1, Input::NONE));
    assert_eq!(codex::staged(&world, 0).unwrap().tick, 0);
    run(&mut world, 5, inputs(1, Input::NONE));
    assert_eq!(codex::staged(&world, 0).unwrap().tick, 5);
    // No stage on the pages but those of spells, and a new show on coming
    // back.
    press(&mut world, 0, 1, LEFT);
    assert!(codex::staged(&world, 0).is_none());
    press(&mut world, 0, 1, RIGHT);
    assert_eq!(codex::staged(&world, 0).unwrap().tick, 1);
    // Another seat's stage is its own, in its own robe.
    let mut world = quiet();
    run(&mut world, 3, inputs(2, Input::NONE));
    assert!(world.seats[1].here);
    press(&mut world, 1, 2, START);
    assert!(codex::staged(&world, 0).is_none());
    let stage = codex::staged(&world, 1).unwrap();
    assert!(stage.seats[1].here && !stage.seats[0].here);
}

#[test]
fn the_stage_is_drawn_in_its_window_and_the_match_under_the_pages_is_not() {
    let mut world = world_of("crowd");
    run(&mut world, 5, inputs(1, Input::NONE));
    let count =
        |world: &World, kind: &str| (drawn(world, 0).iter()).filter(|tag| **tag == kind).count();
    assert!(
        count(&world, "zombie") > 10,
        "the crowd, with the codex shut"
    );
    press(&mut world, 0, 1, START);
    assert!(world.zombies.len() > 10);
    // On the spells' page: the stage's wizard and its few zombies.
    let show = codex::show_of(Spell::Firebolt);
    assert_eq!(count(&world, "zombie"), show.zombies.len());
    assert_eq!(count(&world, "wizard"), 1);
    assert!(count(&world, "codex_stage") >= 2);
    let words = texts(&world, 0);
    assert!(words.contains(&"FIRED, FIRE".to_string()), "{words:?}");
    assert!(words.contains(&"ON LMB".to_string()), "{words:?}");
    // The panel is drawn round the window, never over it.
    let mut list = DrawList::new();
    world.draw_seat(0, &mut list);
    let panels: Vec<Rect> = (list.tagged("codex"))
        .filter_map(|command| match &command.op {
            engine::Op::Rect { rect, .. } => Some(*rect),
            _ => None,
        })
        .collect();
    assert!(panels.len() >= 4);
    let inside = Rect::new(STAGE.x + 1.0, STAGE.y + 1.0, STAGE.w - 2.0, STAGE.h - 2.0);
    for panel in &panels {
        assert!(!panel.overlaps(inside), "{panel:?} is over the stage");
    }
    // The spell's lines start under it.
    assert!(codex::detail_at(Page::Spells).y >= STAGE.bottom());
    // On another page there is no stage, and nothing of the match shows.
    press(&mut world, 0, 1, LEFT);
    for kind in ["zombie", "wizard", "codex_stage"] {
        assert_eq!(count(&world, kind), 0, "{kind}");
    }
    // Shut, the match is back.
    press(&mut world, 0, 1, START);
    assert!(count(&world, "zombie") > 10);
    assert_eq!(count(&world, "codex_stage"), 0);
}

#[test]
fn numbers_stand_two_to_a_line_where_two_fit() {
    let numbers = |list: &[&str]| -> Vec<String> { list.iter().map(|s| s.to_string()).collect() };
    assert_eq!(
        codex::packed(&numbers(&["DAMAGE 20", "WAIT 0.3S"])),
        ["DAMAGE 20  WAIT 0.3S"]
    );
    assert_eq!(
        codex::packed(&numbers(&["A 1", "B 2", "C 3"])),
        ["A 1  B 2", "C 3"]
    );
    let long = "SLOWS TO 45% FOR 2.0S";
    assert_eq!(
        codex::packed(&numbers(&["DAMAGE 20", long, "WAIT 1.0S"])),
        ["DAMAGE 20", long, "WAIT 1.0S"]
    );
    // No number of a spell is too long for a line of its own.
    for spell in Spell::ALL {
        for number in codex::spell_numbers(&as_before(), spell) {
            assert!(number.len() <= DETAIL_COLS, "{spell:?}: {number}");
        }
    }
}

#[test]
fn the_aim_page_chooses_the_seat_s_own_reticle() {
    use wizards::codex::Reticle;
    let mut world = quiet();
    run(&mut world, 2, inputs(2, Input::NONE));
    assert_eq!(world.seats[0].reticle, Reticle::Cross);
    press(&mut world, 0, 2, START);
    click(&mut world, 0, 2, codex::tab_rect(Page::Aim).center());
    assert_eq!(world.seats[0].codex.page, Page::Aim);
    // The page opens on the reticle held; a row chosen is the reticle.
    assert_eq!(world.seats[0].codex.row, 0);
    click(&mut world, 0, 2, codex::row_rect(Page::Aim, 2).center());
    assert_eq!(world.seats[0].reticle, Reticle::Ring);
    press(&mut world, 0, 2, UP);
    assert_eq!(world.seats[0].reticle, Reticle::Dot);
    // The seat's alone.
    assert_eq!(world.seats[1].reticle, Reticle::Cross);
    // Shut, it aims with it: a different mark under the mouse than seat 1's.
    press(&mut world, 0, 2, START);
    let mut dot = DrawList::new();
    wizards::view::cursor(&world, 0, Some((100, 80)), &mut dot);
    let mut cross = DrawList::new();
    wizards::view::cursor(&world, 1, Some((100, 80)), &mut cross);
    assert!(dot.tagged("cursor").count() > 0 && cross.tagged("cursor").count() > 0);
    assert_ne!(dot.tagged("cursor").count(), cross.tagged("cursor").count());
    // Opened again on the aim page, the row is the reticle held.
    world.seats[0].codex.page = Page::Spells;
    press(&mut world, 0, 2, START);
    click(&mut world, 0, 2, codex::tab_rect(Page::Aim).center());
    assert_eq!(world.seats[0].codex.row, 1);
}

/// The menu's `Codex` (the engine's A201): the same pages, read on a copy of
/// a world in the middle of a wave, which stands as it was.
#[test]
fn the_menus_codex_is_read_while_the_wave_stands_still() {
    let world = world_of("crowd");
    let before = world.clone();
    let mut page = OpenPage::new(&world, 0, World::PAGES[0]);
    let mut turn = |input: Input| {
        let step = page.step(input);
        page.step(Input::NONE);
        (step, page.state().clone())
    };
    // The stage plays: its step goes on, and no zombie of the wave moves.
    for _ in 0..300 {
        let (step, copy) = turn(Input::NONE);
        assert_eq!(step, PageStep::Stay);
        assert!(copy.seats[0].codex.open);
    }
    let (_, copy) = turn(Input::NONE);
    assert_eq!(copy.zombies, world.zombies);
    assert!(copy.tick > world.tick + 600);

    // Down a row, and every page but the aim's, round to the first.
    let (_, copy) = turn(Input { down: true, ..Input::NONE });
    assert_eq!(copy.seats[0].codex.row, 1);
    let mut read = Vec::new();
    for _ in 0..5 {
        read.push(turn(Input { right: true, ..Input::NONE }).1.seats[0].codex.page);
    }
    assert_eq!(read, [Page::Ultimates, Page::Upgrades, Page::Boons, Page::Undead, Page::Spells]);
    let (_, copy) = turn(Input { left: true, ..Input::NONE });
    assert_eq!(copy.seats[0].codex.page, Page::Undead);
    let aim = codex::tab_rect(Page::Aim).center();
    let mut click = Input { pointer: Some((aim.x as i32, aim.y as i32)), ..Input::NONE };
    controls::set(&mut click, controls::SLOT_1, true);
    assert_eq!(turn(click).1.seats[0].codex.page, Page::Undead);

    // The top line counts nothing down while the game is paused.
    let mut d = DrawList::new();
    page.draw(&mut d);
    let drawn = state_json(&d);
    assert!(drawn.contains(r#""text":"PAUSED""#) && !drawn.contains(" LEFT"), "{drawn}");
    let mut turn = |input: Input| (page.step(input), page.step(Input::NONE)).0;

    // Its own key closes it, and the world is as it was.
    let mut key = Input::NONE;
    controls::set(&mut key, controls::CODEX, true);
    assert_eq!(turn(key), PageStep::Close);
    assert_eq!(world, before);
}
