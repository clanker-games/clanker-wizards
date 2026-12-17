# For the engine: what a playtest asked of the controls

Done by the engine's A180 (2026-12-17) and taken by the game the same day,
pinned at 56a0c10: `src/controls.rs`, and design.md "Controls". Kept as it
was asked.

Written 2026-12-15, by the agent that worked through the owner's playtest notes
of that day, for an agent in the engine's repository. Three of the notes are
the engine's to do: the game reads `Input`, never keys, and its rules keep the
engine read-only. Each is what the owner asked, then what the game would need.

## 1. The ultimate on Q and the fourth slot on E

The owner, 2026-12-15: "lets move x for ultimate to the E key"; then on
2026-12-16, after the second act gave a wizard a fourth slot on the digit 1:
"ult should now be updated by pressing Q" and "We need to a make ability 4
to be E key". So both: the ultimate on Q, the fourth slot on E. The ultimate
is `b`, which is X at the keyboard (A149's `{b}`), and the middle mouse
button; the fourth slot is the digit 1. `Game::KEYS` (A94) lets in Shift,
Ctrl, the digits and the wheel, and no letter, which is why neither is done:
no commit was missed.

What would do it, either of:

- A letter key or two for a game that asks, as A94 let in Shift: `input.key_e`,
  or a small set such as Q, E, R and F, the keys beside WASD that an action
  game with the mouse puts its abilities on. Named in text as Shift is,
  `{e}`, with a pad's name beside it (see 2).
- Or a game's own choice of the keyboard's key for `b`, such as
  `const KEY_B: KeyChoice = KeyChoice::E`, leaving X free or as well.

## 2. Playing with a gamepad

The owner: "can we add controller support". A146 gives a pad the d-pad, the
left stick past half its throw, A, B, X (Shift) and Start. This game is aimed
by the mouse and casts from the left and right mouse buttons, Space and `b`:
on a pad there is nothing to aim with and two of its four spells have no
button, so it cannot be played.

What it would need:

- The right stick's lean as a number, `input.aim: Option<(f32, f32)>`, -1 to 1
  each way, None at rest. The game would aim along it when it leans and by
  the pointer otherwise. (A146 says "a game that wants one does not have it
  yet".) The left stick's lean as a number too would let a wizard walk at
  less than full speed, but the game does not need it.
- More of the pad's buttons as buttons of `Input`: the shoulders and the
  triggers above all (four spells and the dash on RB, LB, RT, LT and A is
  how action games with abilities sit on a pad), and Y. Each named in text by
  the device, as A149 does, so the hint bar says `RT fire` on a pad and
  `LMB fire` with the mouse.
- `Device` known to the game's draw, or a mark for the mouse's buttons, so the
  bar's `LMB` can be a pad's `RT` (A149 left out "the mouse's buttons").

## 3. The codex and the reticle in the menu

The owner, 2026-12-16: "can we add in the pause menu a way to change your
reticle? maybe like 3 presets". Until the menu takes a game's items, the
three are the codex's AIM page; they would move to the menu with the codex.


The owner: "can we see codex in the menu?". The codex is the game's own screen,
opened by `start` (Enter), since the Esc menu is the engine's (A138) and has
`Resume`, `Sound`, `Save` and `Exit` only. Players look in that menu for what
a game has and do not find it there.

What would do it: a game's own items in the menu, each a word and a number
the game is given as input on the frame it is chosen, such as
`const MENU: &[&str] = &["Codex"]` and `input.menu: Option<u8>`. In a rollback
match the item would go into that seat's input as any button does, so it is
in the replay. Choosing it would close the menu and resume, as `Resume` does.
