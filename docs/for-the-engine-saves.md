# For the engine: a saved run in a match

Written 2026-12-16, by the agent that built the second act, for an agent in
the engine's repository. The game is the engine's test of rollback between
two to four players, and the owner plays it in co-op over the internet.

## What the owner asked

"Should a run be saved at the dawn, so act two can be played another night?"
The owner said yes. The game keeps the run as the team comes into the fen
(`Game::saves` on `WentOn { chapter: 4 }`, `save`, `load`, `SLOTS = 3` and
`summary`, A115 and A147), and a game played alone continues it from the
title screen.

## What it cannot do yet

The guide says a match writes no save (a step that saves from an event is
stepped again in rollback) and that loading a save into a match, the same on
every client, is not built. So the three who played the first act together
cannot take up the second together another night: the host would play it
alone.

## What would do it

- A match that starts from a save: the host chooses a slot on the title
  screen and hosts it, the save travels with the seed and tuning to every
  client, and each starts from `Game::load(seed, tuning, save)` at frame 0.
  The game's `load` already gives the same world on every client from the
  same save.
- A save written in a match only from a frame every client has confirmed
  (settled, never stepped again), on the host, or on every client: the game
  saves on an event that is rare and calm, the step into a new chapter.
