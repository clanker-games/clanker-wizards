"""What each spell, upgrade and ultimate adds to a run, in waves.

Reads the lines `what_each_spell_is_worth` in tests/balance.rs writes, one a
run, and fits how far each got by least squares (with a little ridge) on what
the bots held: each number is the waves one bot's holding it adds, against the
middle of its own group, give or take its standard error.

    python scripts/worth.py out/worth.txt [more files]
"""

import sys


def solve(a, b):
    """The inverse of `a` and `a`'s solution of `b`, by elimination."""
    n = len(a)
    rows = [a[i][:] + [float(i == j) for j in range(n)] + [b[i]] for i in range(n)]
    for i in range(n):
        best = max(range(i, n), key=lambda r: abs(rows[r][i]))
        rows[i], rows[best] = rows[best], rows[i]
        over = rows[i][i]
        rows[i] = [x / over for x in rows[i]]
        for r in range(n):
            if r != i and rows[r][i]:
                by = rows[r][i]
                rows[r] = [x - by * y for x, y in zip(rows[r], rows[i])]
    return [row[n:-1] for row in rows], [row[-1] for row in rows]


def main():
    runs = []
    for path in sys.argv[1:] or ["out/worth.txt"]:
        for line in open(path, encoding="utf8"):
            seats, far, *bots = line.split()
            held = {f"seats {seats}": 1.0}
            for bot in bots:
                slots, ultimate, _ = bot.split("/")
                if ultimate != "-":
                    held["ult " + ultimate] = held.get("ult " + ultimate, 0) + 1
                for slot in slots.split(","):
                    spell, *ranks = slot.split("+")
                    held["spell " + spell] = held.get("spell " + spell, 0) + 1
                    for rank in ranks:
                        name, count = rank.split("*")
                        held["up " + name] = held.get("up " + name, 0) + int(count)
            runs.append((held, float(far)))
    names = sorted({name for held, _ in runs for name in held})
    at = {name: i for i, name in enumerate(names)}
    n = len(names)
    xx = [[0.0] * n for _ in range(n)]
    xy = [0.0] * n
    for held, far in runs:
        items = [(at[name], count) for name, count in held.items()]
        for i, x in items:
            xy[i] += x * far
            for j, y in items:
                xx[i][j] += x * y
    for i in range(n):
        xx[i][i] += 0.5
    inverse, fit = solve(xx, xy)
    miss = sum(
        (far - sum(fit[at[name]] * count for name, count in held.items())) ** 2
        for held, far in runs
    ) / max(1, len(runs) - n)
    print(f"{len(runs)} runs, {sum(far for _, far in runs) / len(runs):.2f} waves on average")
    for group in ["spell", "ult", "up"]:
        some = [name for name in names if name.startswith(group + " ")]
        if not some:
            continue
        # Against the group's own middle: only differences mean anything.
        middle = sum(fit[at[name]] for name in some) / len(some)
        print(group)
        for name in sorted(some, key=lambda name: -fit[at[name]]):
            i = at[name]
            # The error of its difference from the group's middle.
            weigh = {at[other]: (other == name) - 1 / len(some) for other in some}
            spread = sum(a * b * inverse[j][k] for j, a in weigh.items() for k, b in weigh.items())
            error = (miss * max(0.0, spread)) ** 0.5
            count = sum(held.get(name, 0) > 0 for held, _ in runs)
            print(f"  {name.split()[1]:12} {fit[i] - middle:+.2f} +-{error:.2f}  in {count}")


main()
