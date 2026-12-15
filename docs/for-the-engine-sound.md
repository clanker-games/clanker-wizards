# For the engine: what redoing this game's sounds found

Written 2026-12-15, by the agent that redid Clanker Wizards' sounds, for an
agent in the engine's repository. It is what the work wanted of the engine and
did not have. Nothing here was changed in the engine: this game's rules keep it
read-only.

The work: the owner heard this game's 28 sfxr presets as "a little more retro
space arcadey" than wanted. Each was rewritten as layers by
`docs/sound-design.md`, "Redoing a game's sounds", in commit 22dfdae:
`assets/sounds.toml` is the result, and its head says how the levels were set.
The owner heard them the same day: "those are all much better". That was said
of all of them together, not sound by sound.

Four things, the most useful first, then two small ones.

## 1. A loudness, beside the energy

`sound-design.md` says to keep each sound's `energy` when it is redone, "so the
game's mix stays as it was balanced". Here that would not have kept the mix.
Energy is the sum of the squared samples, so it counts a long quiet tail and
60 Hz as much as a short burst at 3 kHz, and the ear does not.

What I measured instead, by a script of my own (at the end): the sound's
loudest 200 ms, found by its raw energy, A-weighted, in dB. Call it `loud`.

The presets, as they were. The gap between the two numbers runs from +1 to
-10 dB:

| Sound | energy | loud |
|---|---|---|
| `wave_held`, a square at 2.3 kHz, 0.12 s | -26.0 | -25.0 |
| `firebolt`, a sine from 2.9 kHz down, 0.17 s | -30.8 | -30.9 |
| `way_open`, 1.04 s | -19.1 | -27.2 |
| `zombie_down`, the `thud` preset | -28.0 | -36.1 |
| `lich_rose`, the `bell` at 0.3 of its pitch, 2.6 s | -21.0 | -30.7 |
| `went_on`, half under 127 Hz | -19.7 | -30.1 |

The new sounds, every one rendered at an energy of -30 dB, after their layers
were balanced: `loud` ran from -29.1 (`lance`) to -43.3 (`dawn`, 3.5 s of organ
pipes), 14 dB apart at one energy.

Had each kept its preset's energy:

- `dawn`, at -21.0, would have been 6 dB quieter than the preset by `loud`. It
  holds the preset's loudness at an energy of -13.7.
- `holy` at -35.1 would have been 2 dB quieter, and `firebolt` at -30.8 2 dB
  quieter.
- `frost_throw` at -18.4 and `went_on` at -19.7 do not load: a breath of
  filtered noise and a door's slam cannot hold what 0.35 s of a square wave
  held.

What would help:

- `cargo sim sound` prints `loud` on a sound's first line, beside the energy.
- A sound may be set by it: `loud = -27` in place of `energy = -24.9`.
- `mix.txt` gives it for a second of a sound, where it gives the energy now.
- "Redoing a game's sounds" says to keep the loudness, not the energy.
- A peak to hold under. `energy` is an error only when the peak would pass 1.
  A sound set to its loudness can sit at a peak of 0.99 with no word said, and
  several at once then load the limiter. I held every peak under 0.75 by hand,
  which left the sharpest sounds 1 to 3 dB under what they were meant to have.

The measure rests on nothing but A-weighting and a window I chose. It is not a
loudness model, and one listener has heard one set of sounds levelled by it.
The owner had asked for the firebolt "40%" quieter, twice: each time that was
taken as 7.4 dB, by 10 dB for a halving, and the owner has not said the second
was too much or too little.

## 2. A layer's `level` is not what is heard of it

A `thump` and a `modes` layer are sines. A `noise` layer is white noise through
a filter, and a narrow filter passes little of it. So at the same `level` the
sine carries far more: by my estimate a band at 700 Hz with a `q` of 0.9 passes
about 3.5% of the noise's power, an RMS near 0.11, where a thump at a `level`
of 0.3 has an RMS of 0.21.

I wrote the first pass with thumps at 0.3 to 0.9 under noise at 1.0, meaning
them as the weight under a sound. Eight of 28 sounds came back `reads as low`,
half their energy under 71 to 149 Hz: the firebolt, the nova, the wizard hit
and down, the fire pot's burst, the dead raised, the lightning's strike and the
thunderhead. A whoomp of flame read `half under 140 Hz`. With the thumps at
0.05 to 0.2, and what else was changed after, the same sounds read from 205 to
1,090 Hz. The engine's own presets have it right, `knock`'s thump at 0.12 and
`thud`'s at 0.2 beside its noise at 1.2, but nothing says why.

What would help, either of:

- A line in `sound-design.md`, under "What each part says": a sine layer at a
  `level` of 0.1 is about as much as a band of noise at 1.0, and the presets'
  levels are the ones to start from.
- `cargo sim sound` prints each layer's share of the sound's energy under its
  makeup: `layers  flame 48%  weight 6%  crackle 3%  wind 43%`. The makeup
  line said the sound was low. It could not say which layer made it so.

## 3. Presets for things that are not struck

The nine presets named for a thing are wood struck and broken, a bell and a
gunshot. A game of spells needed none of them for most of its sounds. These are
in `assets/sounds.toml` at 22dfdae, each a few layers with its comment, and the
owner has heard them:

| What | The sound it is in | Its parts |
|---|---|---|
| A whoosh of something thrown | `pot_throw`, `frost_throw`, `thunder_throw` | A band of noise that swells with `rise` and moves, low for an arm, high and thin for cold. |
| Air drawn in | `pull`, `blink` | The same with `glide = "gather"` and a decay of 0.02 or less, so it stops short. |
| A flame catching | `firebolt`, `pot_burst` | Low-passed noise that falls, in the firebolt from 1,400 to 450 Hz with a `rise` of 0.03 and not an attack, a little weight, a few grains. |
| Wind after something that flies off | `firebolt` | A band falling from 900 to 300 Hz over 0.4 s, in a line, with a `rise`, a `hold` and a decay of 0.18, and two echoes. |
| Glass ringing | `ward` | Five modes from 660 Hz, at 1, 1.503, 2.01, 2.76 and 4.1: near a chord and a little out of tune. |
| Glass breaking | `ward_break` | A blow, a short pane of modes, and grains from 3 to 9 kHz with a `q` of 6, which ring as pieces. |
| A plucked string | `revived`, `picked` | Modes at 1, 2, 3 and 4, each shorter than the last, with `notes`. |
| An organ pipe, held | `holy`, `dawn` | The same modes, longer, with an `attack` of 0.06 to 0.25; in `dawn` with `hold` and `release`, a note entering every 0.3 s. |
| A hand bell, two notes | `joined`, `left` | The modes `things.toml` gives in its comment on `bell`. |
| A hinge creaking | `way_open` | Grains with `pace = [38, 14]`, slowing, in a band with a `q` of 6. |
| Thunder | `thunder_burst`, `strike` | A boom, low-passed noise that falls, low grains for the roll; for a strike a crack and grains first. |
| Something wet | `spit`, `splat` | A band or a low-pass that falls fast, and grains with a `q` of 4 to 5 for drops. |
| A blow on a body | `hurt`, `downed` | Bands of noise at 420 and 900 Hz, two short modes, a little weight. |

The ear's `--names` put "a gunshot" nearest three of the firebolt's first four
versions. It went when the wind was made louder and longer, with two echoes,
before the flame's attack of 0.006 s became a `rise` of 0.03.

## 4. A way to try versions from a game's folder

`sound-design.md` says to make three to six versions of a sound and ask the
ear, by `cargo run -q -p engine --example sounds -- FILE.toml out/DIR`. That
runs in the engine's folder and builds there, and a game's agent is told the
engine is read-only.

I put eight more versions of the firebolt, `firebolt_b` to `firebolt_i`, at the
end of the game's own `sounds.toml`, ran `cargo sim sound`, and took them out
again. While they were there the game's tests failed, since a test holds that
every sound in the file is made by an event.

What would help: `cargo sim sound --file scratch.toml --out out/sound-try`,
which reads a file of sounds that is not the game's.

## Two small ones

- **The guide's paths.** `guide.md` and `sound-design.md` give
  `C:\coding\clanker-engine\scripts\sound_ear.py` and `sound_pick.py`. On this
  machine the engine is at `C:\coding\clanker-games\clanker-engine`, and a game
  reaches it as `../clanker-engine`.
- **A volley has no ceiling.** Several events of one step that name one sound
  play once at the square root of their count. One step of
  `--set start=every_spell` put 41 zombies down: `zombie_down`, at a peak of
  0.49, played at 6.4 times that. Over 15 seconds of that run the mix
  peaked at 4.33 and the limiter worked for 1.85 s, with `zombie_down` the
  `most`, and it was the same before the sounds were redone (3.47 and 1.90 s).
  A most for a volley, or a volley that grows slower past a few, would take it
  down. This game could also turn `zombie_down` down, which it has not.

## What the ear said

For A123's record. Nine versions of the firebolt and the preset, by "a wizard
casting a fireball that whooshes away" and "a burst of flame and a gust of
wind":

- Every version with wind came over the preset (0.096 to 0.211 against 0.017),
  and over a version with the wind taken out (0.005).
- It could not tell the versions with wind apart in any way I would trust: a
  soft onset against a hard one, 0.180 against 0.211.
- `--names` gave "a laser gun in a space game" as the nearest name of every
  version, the one the owner then called much better among them. As
  `sound-design.md` says, a name alone is not to be trusted.

## The measure

Python with no packages. It reads WAV files of one channel and 16 bits, as
`cargo sim sound` writes them.

```python
import cmath, math, struct, sys, wave, os

def read(path):
    with wave.open(path, "rb") as w:
        n, rate = w.getnframes(), w.getframerate()
        raw = w.readframes(n)
    return [s / 32768.0 for s in struct.unpack("<%dh" % n, raw)], rate

def fft(a):
    n = len(a)
    if n == 1:
        return a
    even, odd = fft(a[0::2]), fft(a[1::2])
    out = [0j] * n
    for k in range(n // 2):
        t = cmath.exp(-2j * cmath.pi * k / n) * odd[k]
        out[k], out[k + n // 2] = even[k] + t, even[k] - t
    return out

def a_weight(f):  # the A curve as a gain of power, 1 at 1 kHz
    if f < 10:
        return 0.0
    f2 = f * f
    ra = (12194.0**2 * f2 * f2) / ((f2 + 20.6**2)
        * math.sqrt((f2 + 107.7**2) * (f2 + 737.9**2)) * (f2 + 12194.0**2))
    return (ra * 1.2589) ** 2

def loud(samples, rate):
    win = int(0.2 * rate)
    samples = samples + [0.0] * max(0, win - len(samples))
    sq = [s * s for s in samples]
    run = sum(sq[:win]); best, at = run, 0
    for i in range(win, len(sq)):          # the loudest 200 ms
        run += sq[i] - sq[i - win]
        if run > best:
            best, at = run, i - win + 1
    chunk = samples[at:at + win]
    n = 16384
    spec = fft([complex(x) for x in chunk] + [0j] * (n - len(chunk)))
    total = sum(a_weight(k * rate / n) * abs(spec[k]) ** 2 for k in range(1, n // 2))
    return 10 * math.log10(2 * total / n / rate + 1e-12)   # on the energy's scale

for path in sys.argv[1:]:
    s, rate = read(path)
    energy = 10 * math.log10(sum(x * x for x in s) / rate + 1e-12)
    print("%-22s energy %6.1f  loud %6.1f" % (os.path.basename(path)[:-4], energy, loud(s, rate)))
```

A sound was then set by one step: render it at any energy, read its `loud`, and
move the energy by the target less that. The two move together, dB for dB.
