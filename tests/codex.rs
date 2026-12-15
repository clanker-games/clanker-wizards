//! The codex: `start` opens and shuts it on a seat's own picture, the seat
//! that reads stands and casts nothing while the match goes on, a hit shuts
//! it, and its pages hold every spell, upgrade, boon and kind of undead with
//! the tuning's numbers, each line within its room.

use engine::prelude::*;
use wizards::codex::{self, BESIDE_COLS, DETAIL_COLS, DETAIL_ROWS, KINDS, Page};
use wizards::picks::PANELS;
use wizards::{Boon, Event, Kind, Phase, SEATS, Spell, Tuning, Upgrade, World, zombies};

fn inputs(seats: usize, input: Input) -> [Input; SEATS] {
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
        ..Tuning::default()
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
    held[seat].mouse_left = true;
    events.extend(run(world, 1, held));
    held[seat].mouse_left = false;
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
fn texts(world: &World, seat: u32) -> Vec<String> {
    let mut list = DrawList::new();
    world.draw_seat(seat, &mut list);
    (list.commands().iter())
        .filter_map(|command| match &command.op {
            engine::Op::Text { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

fn lines(world: &World, seat: usize, page: Page, row: usize) -> Vec<String> {
    (codex::detail(world, seat, page, row).iter())
        .map(|line| line.text())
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
        mouse_left: true,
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
        mouse_left: true,
        mouse_right: true,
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
    assert_eq!(world.seats[0].codex.page, Page::Undead);
    press(&mut world, 0, 1, RIGHT);
    assert_eq!(world.seats[0].codex.page, Page::Spells);

    // Shut and opened again, it is where it was left.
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
    click(&mut world, 0, 1, codex::row_rect(3).center());
    assert_eq!(world.seats[0].codex.row, 3);
    // No row lies under a click below the list.
    click(&mut world, 0, 1, codex::row_rect(KINDS.len()).center());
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
        let last = codex::row_rect(page.rows() - 1);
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
    let at = codex::row_rect(4).center();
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
    // Every kind that comes in at a gate, and the lich.
    for kind in Kind::ALL.into_iter().chain([Kind::Lich]) {
        assert!(KINDS.contains(&kind), "{kind:?} has no row");
    }
    assert_eq!(names(Page::Undead).len(), KINDS.len());
    // Each row's first line is its name.
    for page in Page::ALL {
        for (row, name) in names(page).into_iter().enumerate() {
            assert!(
                lines(&world, 0, page, row)[0].starts_with(name),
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
                    assert!(detail.len() <= DETAIL_ROWS, "{at}: {} lines", detail.len());
                    for (index, line) in detail.iter().enumerate() {
                        // The first two stand beside the orb or the figure.
                        let beside = matches!(page, Page::Spells | Page::Undead) && index < 2;
                        let cols = if beside { BESIDE_COLS } else { DETAIL_COLS };
                        let text = line.text();
                        assert!(line.width() <= cols, "{at}: {text:?}");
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
                    let over = codex::row_rect(row).center();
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
    assert!(firebolt.contains(&"DAMAGE 20".to_string()), "{firebolt:?}");
    assert!(firebolt.contains(&"WAIT 0.3S".to_string()), "{firebolt:?}");
    assert!(
        firebolt.contains(&"FIRED, FIRE".to_string()),
        "{firebolt:?}"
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
    let lich = lines(&world, 0, Page::Undead, 5);
    assert!(
        lich.iter().any(|line| line.ends_with("IN WAVE 15")),
        "{lich:?}"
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
    assert!(firebolt.contains(&"DAMAGE 77".to_string()), "{firebolt:?}");
    assert!(firebolt.contains(&"WAIT 1.5S".to_string()), "{firebolt:?}");
    let power = lines(&world, 0, Page::Upgrades, Upgrade::Power.index());
    assert!(
        power.contains(&"+50% DAMAGE A RANK".to_string()),
        "{power:?}"
    );
    assert!(power.contains(&"UP TO 2 RANKS A SPELL".to_string()));
    let runner = lines(&world, 0, Page::Undead, 1);
    assert!(runner.contains(&"FROM WAVE 7".to_string()), "{runner:?}");
    let lich = lines(&world, 0, Page::Undead, 5);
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
    let firebolt = lines(&world, 0, Page::Spells, row(Spell::Firebolt));
    assert_eq!(firebolt[0], "FIREBOLT  ON LMB");
    let nova = lines(&world, 0, Page::Spells, row(Spell::Nova));
    assert_eq!(nova[0], "ARCANE NOVA  ON SPACE");
    let spark = lines(&world, 0, Page::Spells, row(Spell::Spark));
    assert_eq!(spark[0], "CHAIN SPARK");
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
        power.contains(&"SPACE ARCANE NOVA 4/4".to_string()),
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
    assert_eq!(says(Upgrade::Power), "EVERY SPELL");
    assert_eq!(says(Upgrade::QuickHands), "EVERY SPELL");
    assert_eq!(says(Upgrade::Reach), "LOBBED AND BLAST SPELLS");
    assert_eq!(says(Upgrade::Twin), "FIRED AND LOBBED SPELLS");
    assert_eq!(says(Upgrade::Pierce), "FIRED SPELLS");
    assert_eq!(says(Upgrade::Burning), "FIRE SPELLS");
    assert_eq!(says(Upgrade::DeepChill), "FROST SPELLS");
    assert_eq!(says(Upgrade::Arc), "STORM SPELLS");
    assert_eq!(says(Upgrade::Force), "ARCANE SPELLS");
    assert_eq!(says(Upgrade::Burst), "FIREBOLT ONLY");
    assert_eq!(says(Upgrade::Rime), "FROST ORB ONLY");
    assert_eq!(says(Upgrade::Pull), "ARCANE NOVA ONLY");
    // A spell's page lists the upgrades that fit it, and no other.
    let world = quiet();
    for (row, spell) in Spell::ALL.into_iter().enumerate() {
        let page = lines(&world, 0, Page::Spells, row);
        let from = page.iter().position(|line| line == "UPGRADES THAT FIT");
        let listed = page[from.expect("the heading") + 1..].join(" ");
        let listed: Vec<&str> = listed.split(", ").collect();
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
        ..Tuning::default()
    };
    let busy = Input {
        right: true,
        mouse_left: true,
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
