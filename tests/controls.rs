//! The game's own actions and a gamepad's aim (the engine's A180): the
//! ultimate on Q, the fourth slot on E, the slots and the codex on a pad's
//! buttons, the codex and the reticle in the menu Esc opens, and the right
//! stick aiming as the mouse does, or moving a cursor over a card.

use engine::prelude::*;
use wizards::controls::{self, CODEX, RETICLE, SLOT_1, SLOT_2, SLOT_4, ULT};
use wizards::picks::PANELS;
use wizards::wizards::HAND;
use wizards::{Event, SEATS, Spell, Tuning, World};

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

/// Seat 0 alone on the farm, whose first wave waits.
fn quiet() -> World {
    let mut tuning = Tuning::default().chapter_one();
    tuning.waves.first = 100_000;
    let mut world = World::new(5, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));
    world
}

/// Seat 0 alone in wave 1, whose zombies stand at the gates: the stick
/// aims in a wave.
fn in_a_wave() -> World {
    let mut tuning = Tuning {
        start: "wave".into(),
        ..Tuning::default().chapter_one()
    };
    tuning.zombie.speed = 0.0;
    let mut world = World::new(5, tuning);
    run(&mut world, 2, inputs(1, Input::NONE));
    assert_eq!(world.waves.phase, wizards::Phase::Wave);
    world
}

/// Seat 0 leans its stick toward `target` on its screen till its cursor is
/// within a few pixels of it; the steps that took.
fn cursor_to(world: &mut World, target: Vec2) -> u32 {
    let mut steps = 0;
    loop {
        let hand = world.seats[0].wizard.hand() - wizards::view::camera_of(world, 0);
        let at = controls::stick_pointer(world, 0).map_or(hand, |(x, y)| vec2(x as f32, y as f32));
        if (at - target).length() < 3.0 {
            return steps;
        }
        let way = (target - at).normalized() * 127.0;
        let lean = Input {
            aim: (way.x as i8, way.y as i8),
            ..Input::NONE
        };
        run(world, 1, inputs(1, lean));
        steps += 1;
        assert!(steps < 600, "the cursor never reached {target:?}");
    }
}

/// The action named `name`.
fn action(name: &str) -> Action {
    *(controls::ACTIONS.iter())
        .find(|action| action.name == name)
        .unwrap_or_else(|| panic!("no action {name}"))
}

/// Seat 0 holds `input` for a step, then lets go for one.
fn press(world: &mut World, input: Input) -> Vec<Event> {
    let mut events = run(world, 1, inputs(1, input));
    events.extend(run(world, 1, inputs(1, Input::NONE)));
    events
}

fn casts(events: &[Event], spell: Spell) -> usize {
    (events.iter())
        .filter(|event| **event == Event::Cast { by: 0, spell })
        .count()
}

/// Where seat 0 aims over the ground, from its wizard's middle.
fn aim_from_wizard(world: &World) -> Vec2 {
    let wizard = &world.seats[0].wizard;
    wizard.aim_ground() - wizard.center()
}

#[test]
fn the_actions_begin_on_the_keys_the_owner_asked_for() {
    assert_eq!(World::ACTIONS, controls::ACTIONS);
    check_actions(World::ACTIONS).expect("a list the engine takes");
    // The ultimate on Q, and the middle button as before; the fourth slot
    // on E, and the digit 1 as before.
    let ult = action("ult");
    assert_eq!(ult.keys, [Some(Bind::Q), Some(Bind::MouseMiddle)]);
    assert_eq!(ult.pad, Some(Bind::PadRB));
    let fourth = action("slot_4");
    assert_eq!(fourth.keys, [Some(Bind::E), Some(Bind::Digit1)]);
    assert_eq!(fourth.pad, Some(Bind::PadLB));
    // The first two slots on the mouse and a pad's triggers.
    assert_eq!(action("slot_1").keys[0], Some(Bind::MouseLeft));
    assert_eq!(action("slot_1").pad, Some(Bind::PadRT));
    assert_eq!(action("slot_2").keys[0], Some(Bind::MouseRight));
    assert_eq!(action("slot_2").pad, Some(Bind::PadLT));
    // The reticle is the action the menu lists, and the codex its page.
    let menu: Vec<&str> = (controls::ACTIONS.iter())
        .filter(|action| action.menu)
        .map(|action| action.name)
        .collect();
    assert_eq!(menu, ["reticle"]);
    assert_eq!(World::PAGES.iter().map(|page| page.name).collect::<Vec<_>>(), ["codex"]);
    // WASD walks: no action takes a key of the walk's.
    for action in controls::ACTIONS {
        for bind in action.binds() {
            assert!(
                ![Bind::W, Bind::A, Bind::S, Bind::D, Bind::Space, Bind::Z].contains(&bind),
                "{} takes {bind:?}",
                action.name
            );
        }
    }
}

#[test]
fn a_script_holds_an_action_by_its_name() {
    let script = Script::parse_for::<World>("ult slot_4 slot_1@200,90 codex^127,0").expect("parses");
    let held: Vec<Input> = (0..4).map(|index| script.input_at(index)).collect();
    assert!(held[0].held(ULT));
    assert!(held[1].held(SLOT_4));
    assert!(held[2].held(SLOT_1) && held[2].pointer == Some((200, 90)));
    assert!(held[3].held(CODEX));
    assert_eq!(held[3].aim, (127, 0));
}

#[test]
fn q_casts_the_ultimate_and_x_no_longer_does() {
    let mut world = quiet();
    world.seats[0].ultimate = Some(Spell::Quake);
    let events = press(&mut world, Input { b: true, ..Input::NONE });
    assert_eq!(casts(&events, Spell::Quake), 0, "`b` is X, and casts nothing now");
    let events = press(&mut world, Input::NONE.holding(ULT));
    assert_eq!(casts(&events, Spell::Quake), 1);
}

#[test]
fn e_casts_the_fourth_slot_in_the_second_act() {
    let tuning = Tuning {
        start: "fen_in".into(),
        ..Tuning::default().chapter_one()
    };
    let mut world = World::new(5, tuning);
    run(&mut world, 1, inputs(1, Input::NONE));
    world.seats[0].fourth = true;
    world.seats[0].slots[3] = wizards::Slot::of(Spell::Firebolt);
    let at = Input {
        pointer: Some((260, 90)),
        ..Input::NONE
    };
    let events = press(&mut world, at.holding(SLOT_4));
    assert_eq!(casts(&events, Spell::Firebolt), 1);
    assert!(world.seats[0].wizard.waits[3] > 0, "the fourth slot's own wait");
    assert_eq!(world.seats[0].wizard.waits[0], 0);
}

#[test]
fn the_codex_opens_from_its_action_as_the_menu_holds_it() {
    let mut world = quiet();
    // The menu holds the action for one step, as a key down and up.
    press(&mut world, Input::NONE.holding(CODEX));
    assert!(wizards::codex::open(&world, 0));
    press(&mut world, Input::NONE.holding(CODEX));
    assert!(!wizards::codex::open(&world, 0));
    // A pad's Start still opens it.
    press(&mut world, Input { start: true, ..Input::NONE });
    assert!(wizards::codex::open(&world, 0));
}

#[test]
fn the_reticle_from_the_menu_turns_to_the_next_of_three() {
    use wizards::codex::Reticle;
    let mut world = quiet();
    assert_eq!(world.seats[0].reticle, Reticle::Cross);
    let mut seen = Vec::new();
    for _ in 0..3 {
        press(&mut world, Input::NONE.holding(RETICLE));
        seen.push(world.seats[0].reticle);
    }
    assert_eq!(seen, [Reticle::Dot, Reticle::Ring, Reticle::Cross]);
    // Held, it turns once.
    run(&mut world, 10, inputs(1, Input::NONE.holding(RETICLE)));
    assert_eq!(world.seats[0].reticle, Reticle::Dot);
}

#[test]
fn the_stick_aims_as_far_as_it_leans_and_the_aim_stays_when_let_go() {
    let mut world = in_a_wave();
    let stick = world.tuning.wizard.stick.clone();
    // The whole throw to the right: the aim is `far` to the right.
    run(&mut world, 1, inputs(1, Input { aim: (127, 0), ..Input::NONE }));
    let aim = aim_from_wizard(&world);
    assert!((aim - vec2(stick.far, 0.0)).length() <= 1.0, "{aim:?}");
    // Half a throw down: about half way between `near` and `far`.
    run(&mut world, 1, inputs(1, Input { aim: (0, 64), ..Input::NONE }));
    let aim = aim_from_wizard(&world);
    let half = stick.near + (stick.far - stick.near) * 64.0 / 127.0;
    assert!((aim - vec2(0.0, half)).length() <= 1.5, "{aim:?} against {half}");
    // Let go and walk: the aim goes along with the wizard.
    run(&mut world, 30, inputs(1, Input { right: true, ..Input::NONE }));
    let aim = aim_from_wizard(&world);
    assert!((aim - vec2(0.0, half)).length() <= 1.5, "{aim:?}");
    // A fired spell goes the way the stick leans.
    let events = run(&mut world, 1, inputs(1, Input { aim: (-127, 0), ..Input::NONE }.holding(SLOT_1)));
    assert_eq!(casts(&events, Spell::Firebolt), 1, "{events:?}");
    let bolt = world.bolts.last().expect("a bolt");
    assert!(bolt.vel.x < 0.0 && bolt.vel.y.abs() < 1.0, "{:?}", bolt.vel);
}

#[test]
fn the_mouse_moved_takes_the_aim_back_from_the_stick() {
    let mut world = in_a_wave();
    let resting = Input {
        pointer: Some((40, 40)),
        ..Input::NONE
    };
    run(&mut world, 1, inputs(1, resting));
    // The stick leans while the mouse lies still: the stick aims.
    run(&mut world, 2, inputs(1, Input { aim: (127, 0), ..resting }));
    assert!(world.seats[0].stick.is_some());
    assert!(aim_from_wizard(&world).x > 0.0);
    // The stick let go, the mouse still: the stick's aim stays.
    run(&mut world, 2, inputs(1, resting));
    assert!(world.seats[0].stick.is_some());
    // The mouse moves: it aims again.
    let moved = Input {
        pointer: Some((41, 40)),
        ..Input::NONE
    };
    run(&mut world, 1, inputs(1, moved));
    assert_eq!(world.seats[0].stick, None);
    let camera = wizards::view::camera_of(&world, 0);
    assert_eq!(world.seats[0].wizard.aim_at, camera + vec2(41.0, 40.0));
}

#[test]
fn over_a_card_the_stick_moves_a_cursor_and_its_trigger_takes_a_panel() {
    let tuning = Tuning {
        start: "picks".into(),
        ..Tuning::default().chapter_one()
    };
    let mut world = World::new(3, tuning);
    let guard = world.tuning.picks.guard;
    run(&mut world, guard + 1, inputs(1, Input::NONE));
    assert!(wizards::picks::card_up(&world, 0));
    let steps = cursor_to(&mut world, PANELS[2].center());
    // The cursor moves at its speed, not at a jump.
    assert!(steps > 5, "{steps} steps");
    // The right trigger is the first slot's action: it clicks the panel.
    let events = press(&mut world, Input::NONE.holding(SLOT_1));
    assert!(
        events.iter().any(|event| matches!(event, Event::Picked { by: 0, .. })),
        "{events:?}"
    );
}

#[test]
fn the_bar_names_each_button_for_the_device_in_hand() {
    let mut world = quiet();
    world.seats[0].ultimate = Some(Spell::Meteor);
    world.seats[0].fourth = true;
    let mut list = DrawList::new();
    world.draw(&mut list);
    let texts = |names: &buttons::Names| -> Vec<String> {
        let mut named = list.clone();
        named.name_marks(names);
        (named.commands().iter())
            .filter_map(|command| match &command.op {
                engine::Op::Text { text, .. } => Some(text.to_string()),
                _ => None,
            })
            .collect()
    };
    let keys = texts(&buttons::Names::begin(controls::ACTIONS, buttons::Device::Keyboard)).join(" ");
    let pad = texts(&buttons::Names::begin(controls::ACTIONS, buttons::Device::Pad)).join(" ");
    for name in ["LMB", "RMB", "Z", "E", "Q"] {
        assert!(keys.contains(name), "{name} in {keys}");
    }
    for name in ["RT", "LT", "LB", "RB"] {
        assert!(pad.contains(name), "{name} in {pad}");
    }
    assert!(!keys.contains('{') && !pad.contains('{'), "every mark is named");
    // Each mark is as wide on both, so the bar stands the same.
    assert_eq!(keys.len(), pad.len());
    let _ = SLOT_2;
}

#[test]
fn the_reticle_is_drawn_where_the_stick_points_not_at_a_mouse_lying_by() {
    let mut world = in_a_wave();
    run(&mut world, 1, inputs(1, Input { aim: (127, 0), ..Input::NONE }));
    let at = controls::stick_pointer(&world, 0).expect("the stick aims");
    let mut list = DrawList::new();
    world.draw_cursor(0, Some((10, 10)), &mut list);
    // The cross's middle is a pixel at the point it marks.
    let middles: Vec<(i32, i32)> = (list.tagged("cursor"))
        .filter_map(|command| match command.op {
            engine::Op::Rect { rect, .. } if rect.w == 1.0 && rect.h == 1.0 => {
                Some((rect.x as i32, rect.y as i32))
            }
            _ => None,
        })
        .collect();
    assert_eq!(middles, [at], "a reticle at the stick's point and none at the mouse");
    let hand = world.seats[0].wizard.hand() - wizards::view::camera_of(&world, 0);
    assert!((vec2(at.0 as f32, at.1 as f32) - hand).x > 0.0);
    let _ = HAND;
}

#[test]
fn between_waves_the_stick_moves_a_cursor_that_swaps_two_slots() {
    let mut world = quiet();
    assert!(wizards::picks::may_swap(&world, 0));
    let spells = [world.seats[0].slots[0].spell, world.seats[0].slots[2].spell];
    // Far past where the stick's aim reaches: the slots' squares in the
    // corner.
    for slot in [0, 2] {
        cursor_to(&mut world, wizards::picks::SLOT_SQUARES[slot].center());
        press(&mut world, Input::NONE.holding(SLOT_1));
    }
    assert_eq!(world.seats[0].slots[0].spell, spells[1]);
    assert_eq!(world.seats[0].slots[2].spell, spells[0]);
    // In a wave, the same lean aims instead.
    let mut world = in_a_wave();
    run(&mut world, 200, inputs(1, Input { aim: (0, 127), ..Input::NONE }));
    let far = world.tuning.wizard.stick.far;
    assert!((aim_from_wizard(&world).y - far).abs() <= 1.0);
}

#[test]
fn in_a_wave_each_spell_has_its_button_beside_it_and_the_bar_is_gone() {
    let mut world = quiet();
    world.seats[0].ultimate = Some(Spell::Meteor);
    world.seats[0].fourth = true;
    let texts = |world: &World| -> Vec<String> {
        let mut list = DrawList::new();
        world.draw(&mut list);
        (list.commands().iter())
            .filter_map(|command| match &command.op {
                engine::Op::Text { text, .. } => Some(text.to_string()),
                _ => None,
            })
            .collect()
    };
    let has = |shown: &[String], mark: &str| shown.iter().any(|text| text == mark);
    assert!(has(&texts(&world), controls::MARKS[0]), "the bar names it between waves");
    world.waves.phase = wizards::Phase::Wave;
    world.waves.to_come = 100;
    let shown = texts(&world);
    // The first two are drawn as the mouse, the rest named, and no bar.
    for mark in [controls::MARKS[2], controls::MARKS[3], controls::ULT_MARK] {
        assert!(has(&shown, mark), "{mark} in {shown:?}");
    }
    assert!(!has(&shown, controls::MARKS[0]) && !has(&shown, controls::MARKS[1]));

    // The farm has no fourth slot and no ultimate to step with.
    world.seats[0].fourth = false;
    world.seats[0].ultimate = None;
    // Cast by something other than the mouse, the first slot is named; by a
    // click, it is the mouse again.
    run(&mut world, 1, inputs(1, Input::NONE.holding(controls::SLOT_1)));
    let shown = texts(&world);
    assert!(has(&shown, controls::MARKS[0]) && !has(&shown, controls::MARKS[1]), "{shown:?}");
    run(&mut world, 1, inputs(1, controls::IDLE));
    let click = Input {
        mouse_left: true,
        ..Input::NONE.holding(controls::SLOT_1)
    };
    run(&mut world, 1, inputs(1, click));
    assert!(!has(&texts(&world), controls::MARKS[0]));
}
