#!/usr/bin/env python3
"""Puts the benchmark in README.md: the picture (docs/images/benchmark.png), its alt text and the table.

    tools/bench_image.py            # after any full batch, the bot's or an LLM's; then commit both files
    tools/bench_image.py --print    # the table and the alt text, nothing written

The advice alone is the big picture: a stack of chips per ante, one chip for each run still alive
there, and the wins in gold, so a better batch is a taller row. Under it the mean ante of every full
batch of the bot's by its date, a line for each set of seeds and none between two sets, which don't
compare. Then each model that played a whole benchmark choosing over the advice has a row, best first,
under that benchmark's name; an older benchmark's table has the advice alone as its first row. All of it
from the full batches as `tools/status.py --bench` reads them: a new batch or model gets in by itself, and
`status.py` says when README lacks one. What a reader must know about one batch goes in NOTES and leaves
with that batch; a batch played with a known bot fault goes in FAULTS, and is drawn hollow. The look is Balatro's (its interface colours, pixels, the turning red and blue behind
its menu), all of it drawn here: nothing is taken from the game's files. Needs Pillow."""
import argparse
import datetime
import math
import random
import re
import statistics
from pathlib import Path

try:
    from PIL import Image, ImageDraw
except ImportError:  # only the drawing needs it: `missing` and --print work without
    Image = None

import status

ROOT = Path(__file__).resolve().parent.parent
TITLES = {"15 decks": "All 15 decks"}  # a benchmark's name here, where it isn't its own
OUT, README = ROOT / "docs/images/benchmark.png", ROOT / "README.md"
NOTES = {  # by the batch's label
    "bench-gold-412d099": "The advice-only batch lost three runs to a since-fixed bot bug, and one of its runs was replayed after a time-out.",
}
FAULTS = {  # by the batch's label: a fault of the bot's, not the advice's, that the vault's benchmark note says it was played with
    "6dd28fa owner-vs-bot": "money short", "reroll-caps-after": "money short", "bench-gold-0e95d7f": "money short",
    # the hand's cards played out of order: every batch before 89a30d6, its cost counted in the last only
    "bench-gold-8faf446": "card order", "bench-gold-56b00e3": "card order", "bench-gold-412d099": "card order",
}
W, SCALE = 420, 4  # drawn small, each pixel then SCALE wide; README shows it 840 wide
WHITE, GOLD, RED, BLUE = (255, 255, 255), (243, 185, 88), (254, 95, 85), (0, 157, 255)
PANEL, INSET, SHADOW, GREY = (55, 66, 68), (30, 39, 41), (20, 27, 29), (191, 199, 213)
FONT = {  # 5 x 7, a row per string
    "A": "01110 10001 10001 11111 10001 10001 10001", "B": "11110 10001 10001 11110 10001 10001 11110",
    "C": "01110 10001 10000 10000 10000 10001 01110", "D": "11110 10001 10001 10001 10001 10001 11110",
    "E": "11111 10000 10000 11110 10000 10000 11111", "F": "11111 10000 10000 11110 10000 10000 10000",
    "G": "01110 10001 10000 10111 10001 10001 01110", "H": "10001 10001 10001 11111 10001 10001 10001",
    "I": "111 010 010 010 010 010 111", "J": "00111 00010 00010 00010 00010 10010 01100",
    "K": "10001 10010 10100 11000 10100 10010 10001", "L": "10000 10000 10000 10000 10000 10000 11111",
    "M": "10001 11011 10101 10101 10001 10001 10001", "N": "10001 11001 10101 10011 10001 10001 10001",
    "O": "01110 10001 10001 10001 10001 10001 01110", "P": "11110 10001 10001 11110 10000 10000 10000",
    "Q": "01110 10001 10001 10001 10101 10010 01101", "R": "11110 10001 10001 11110 10100 10010 10001",
    "S": "01111 10000 10000 01110 00001 00001 11110", "T": "11111 00100 00100 00100 00100 00100 00100",
    "U": "10001 10001 10001 10001 10001 10001 01110", "V": "10001 10001 10001 10001 10001 01010 00100",
    "W": "10001 10001 10001 10101 10101 11011 10001", "X": "10001 10001 01010 00100 01010 10001 10001",
    "Y": "10001 10001 01010 00100 00100 00100 00100", "Z": "11111 00001 00010 00100 01000 10000 11111",
    "0": "01110 10001 10011 10101 11001 10001 01110", "1": "0100 1100 0100 0100 0100 0100 1110",
    "2": "01110 10001 00001 00110 01000 10000 11111", "3": "11110 00001 00001 01110 00001 00001 11110",
    "4": "00010 00110 01010 10010 11111 00010 00010", "5": "11111 10000 11110 00001 00001 10001 01110",
    "6": "01110 10000 10000 11110 10001 10001 01110", "7": "11111 00001 00010 00100 01000 01000 01000",
    "8": "01110 10001 10001 01110 10001 10001 01110", "9": "01110 10001 10001 01111 00001 00001 01110",
    ".": "0 0 0 0 0 0 1", ",": "00 00 00 00 00 01 10", "-": "000 000 000 111 000 000 000",
    "+": "00000 00100 00100 11111 00100 00100 00000",
    "/": "00001 00001 00010 00100 01000 10000 10000", "%": "11001 11010 00010 00100 01000 01011 10011", " ": "000 000 000 000 000 000 000",
}


def whole(rows, bench):
    """The benchmark's full batches as it is defined (no budget, skips on), oldest first."""
    return [r for r in rows if r["bench"] == bench and not r["budget"] and not r["never_skip"] and r["seeds"] == r["of"]]


def players(rows, bench):
    """Each player's latest batch with every seed played: the advice alone, then the models, the best first."""
    latest = {r["agent"]: r for r in whole(rows, bench)}
    return sorted(latest.values(), key=lambda r: (r["agent"] != "", -r["wins"], -r["mean_ante"]))


def shows(rows):
    """What README shows: each benchmark's players, the newest benchmark the advice alone has played first (an older one only
    where a model played it too), and every full batch of the advice alone, oldest first."""
    sets = [players(rows, bench) for bench in status.bench_data.BENCHES]  # newest benchmark first
    sets = [s for s in sets if s and not s[0]["agent"]]
    return sets[:1] + [s for s in sets[1:] if len(s) > 1], [r for r in rows if not r["agent"] and r in whole(rows, r["bench"])]


def title(row):
    return TITLES.get(row["bench"], row["bench"])


def likely(row):
    """The mean ante's 95% range, from how far the batch's own runs lie apart."""
    off = 1.96 * statistics.stdev(row["antes"]) / math.sqrt(row["seeds"])
    return row["mean_ante"] - off, row["mean_ante"] + off


def name(row):
    """(who chose, how): "mistral-5-0-nano high" is ("Mistral 5 Nano", "high")."""
    if not row["agent"]:
        return "Advice only", ""
    model, _, how = row["agent"].partition(" ")
    model = re.sub(r"-20\d{6}$", "", model.split("/")[-1])
    model = re.sub(r"(?<=\d)-(?=\d)", ".", model).replace("-", " ")
    words = [re.sub(r"\.0$", "", w) for w in model.split()]
    return " ".join(w.upper() if w in ("gpt", "glm") else w[:1].upper() + w[1:] for w in words), how


def width(body, size=1):
    return sum(len(FONT.get(c, FONT[" "]).split()[0]) + 1 for c in body) * size - size


def text(d, x, y, body, fill=WHITE, size=1, anchor="left", shadow=SHADOW):
    body = "".join(c if c in FONT else " " for c in body)
    x -= {"left": 0, "middle": width(body, size) // 2, "right": width(body, size)}[anchor]
    for c in body:
        rows = FONT[c].split()
        for colour, by in ((shadow, max(1, size // 2)), (fill, 0)):
            for j, bits in enumerate(rows) if colour else ():
                for i, bit in enumerate(bits):
                    if bit == "1":
                        d.rectangle([x + i * size, y + j * size + by, x + (i + 1) * size - 1, y + (j + 1) * size - 1 + by], fill=colour)
        x += (len(rows[0]) + 1) * size


def swirl(img):
    """Paint turned round the middle, red and blue in flat steps."""
    W, H = img.size
    shades = [(164, 54, 53), (136, 44, 48), (70, 38, 54), (28, 41, 57), (0, 76, 124), (0, 98, 158)]
    px = img.load()
    for y in range(H):
        for x in range(W):
            u, v = (x - W * .45) / H, (y - H / 2) / H
            r = math.hypot(u, v)
            a = math.atan2(v, u) + 3.2 * r
            u, v = r * math.cos(a) * 3, r * math.sin(a) * 3
            for k in range(1, 4):
                u, v = u + .55 * math.sin(1.7 * v + k), v + .55 * math.cos(1.5 * u - 1.3 * k)
            px[x, y] = shades[min(len(shades) - 1, int((math.sin(u + .6 * v) + 1) / 2 * len(shades)))]


def panel(d, box, fill=PANEL):
    x0, y0, x1, y1 = box
    d.rounded_rectangle([x0, y0 + 3, x1, y1 + 3], 5, fill=SHADOW)
    d.rounded_rectangle(box, 5, fill=fill)


# how far a chip's near edge hangs below its sides, by the distance from its middle: seen a little
# from above, the chips under the top one curve as its face does
DIP = [2] * 8 + [1, 1, 0]


def chip(d, x, y, colours, top, rnd, high):
    """One chip, its sides' lower ends at y: `high` pixels high in the stack."""
    body, dark, mark = colours
    shift = rnd.choice((-1, 0, 0, 1))
    for i in range(-10, 11):
        low = y + DIP[abs(i)]
        side = mark if min(abs(i - shift - 6), abs(i - shift + 6)) <= 1 else body
        d.line([x + i, low - high + 1, x + i, low - 1], fill=side)
        d.point([x + i, low], fill=dark)
    if top:
        face = y - high - 1
        for i in range(-10, 11):
            near = DIP[abs(i)]
            d.line([x + i, face - near - 1, x + i, face + near], fill=body)
            d.point([x + i, face + near + 1], fill=dark)
        for v, half in ((-1, 4), (0, 5), (1, 4)):  # the middle
            d.line([x - half, face + v, x + half, face + v], fill=dark)
        for i in (-9, 8):
            d.rectangle([x + i, face - 1, x + i + 1, face], fill=mark)
        for i in (-4, 3):
            for v in (-3, 2):
                d.line([x + i, face + v, x + i + 1, face + v], fill=mark)


def alive(row):
    """How many runs reached each ante, 1 to 8, then how many won (a won run ends past Ante 8)."""
    return [sum(a >= ante for a in row["antes"]) for ante in range(1, 9)] + [row["wins"]]


def over_time(d, y, rows):
    """Every full batch of the advice alone: its mean ante by date, the range luck leaves it, its wins in gold."""
    top, low = y + 14, y + 94
    panel(d, [10, y, 410, y + 134])
    text(d, 210, y + 3, "MEAN ANTE OVER TIME", anchor="middle")
    d.rounded_rectangle([16, top, 404, low], 4, fill=INSET)
    days = [datetime.date.fromisoformat(r["date"]) for r in rows]
    first, span = days[0], max(1, (days[-1] - days[0]).days)
    at = [46 + round((day - first).days / span * 340) for day in days]
    lo, hi = math.floor(min(likely(r)[0] for r in rows)), math.ceil(max(likely(r)[1] for r in rows))

    def up(ante):
        return round(low - 5 - (ante - lo) / max(1, hi - lo) * (low - top - 18))
    for ante in range(lo, hi + 1):
        d.line([36, up(ante), 398, up(ante)], fill=(48, 59, 62))
        text(d, 27, up(ante) - 3, str(ante), GREY, anchor="middle")
    # the first and the last day, and between them each month that has room
    taken = []
    months = sorted({(x.year, x.month) for x in (first + datetime.timedelta(n) for n in range(1, span + 1)) if x.day == 1})
    for day in [first, days[-1]] + [datetime.date(*m, 1) for m in months]:
        edge = day in (first, days[-1])
        body = f"{day.day} {day:%b}".upper() if edge else f"{day:%b}".upper()
        x = min(46 + round((day - first).days / span * 340), 404 - width(body) // 2)
        if all(abs(x - x1) > (width(body) + w1) // 2 + 6 for x1, w1 in taken):
            taken.append((x, width(body)))
            if not edge:
                d.line([x, low - 3, x, low], fill=GREY)
            text(d, x, low + 4, body, GREY, anchor="middle")
    benches = list(dict.fromkeys(r["bench"] for r in rows))
    hue = {bench: BLUE if bench == benches[-1] else (150, 160, 172) for bench in benches}
    for bench in benches:
        line = [(x, up(r["mean_ante"])) for x, r in zip(at, rows) if r["bench"] == bench]
        if len(line) > 1:
            d.line(line, fill=hue[bench])
    for x, r in zip(at, rows):
        a, b = (up(v) for v in likely(r))
        d.line([x, b, x, a], fill=hue[r["bench"]])
        for end in (a, b):
            d.line([x - 2, end, x + 2, end], fill=hue[r["bench"]])
        mark(d, x, up(r["mean_ante"]), hue[r["bench"]], r["label"] in FAULTS)
        text(d, x + 1, b - 10, str(r["wins"]), GOLD, anchor="middle")
    x = 24
    for bench in benches:
        mark(d, x, low + 19, hue[bench])
        body = f"{TITLES.get(bench, bench)}, {len(status.bench_data.BENCHES[bench])} runs".upper()
        text(d, x + 6, low + 16, body, GREY if bench != benches[-1] else WHITE)
        x += width(body) + 20
    text(d, 22, low + 28, "RUNS WON", GOLD)
    x = 22 + width("RUNS WON") + 16
    d.line([x, low + 28, x, low + 34], fill=GREY)
    for end in (low + 28, low + 34):
        d.line([x - 2, end, x + 2, end], fill=GREY)
    text(d, x + 6, low + 28, "95% RANGE", GREY)
    if any(r["label"] in FAULTS for r in rows):
        x += 6 + width("95% RANGE") + 16
        mark(d, x, low + 31, GREY, True)
        text(d, x + 6, low + 28, "PLAYED WITH A BOT BUG", GREY)
    return y + 134


def mark(d, x, y, fill, hollow=False):
    d.rectangle([x - 2, y - 2, x + 2, y + 2], fill=fill)
    if hollow:
        d.rectangle([x - 1, y - 1, x + 1, y + 1], fill=INSET)


def table(d, y, rows, heading):
    """The players' rows, on the columns of the stacks above."""
    high, several = 24, [name(r)[0] for r in rows]
    end = y + 18 + high * len(rows)
    panel(d, [10, y, 410, end + 2])
    text(d, 24, y + 6, heading, GOLD)
    for i in range(9):
        text(d, 164 + 28 * i + (2 if i == 8 else 0), y + 6, "WON" if i == 8 else str(i + 1), GOLD if i == 8 else GREY, anchor="middle")
    for k, row in enumerate(rows):
        at = y + 18 + high * k
        d.rounded_rectangle([16, at, 404, at + high - 4], 4, fill=INSET)
        d.rounded_rectangle([375, at, 404, at + high - 4], 4, fill=(88, 70, 30))
        who, how = name(row)
        # a model has the advice in front of it; how hard it thought only where the name alone doesn't tell two rows apart
        more = "+ ADVICE" + (", GAME VIEW" if "game view" in how else f", {how.upper()}" if several.count(who) > 1 else "") if row["agent"] else ""
        who = who.upper()
        while width(who) > 130 and " " in who:
            who = who.split(" ", 1)[1]
        text(d, 24, at + (2 if more else 7), who)
        if more:
            text(d, 24, at + 11, more, GREY)
        for i, n in enumerate(alive(row)):
            won = i == 8  # the wins stand out, the antes are for comparing down a column
            text(d, 164 + 28 * i + 2 * won, at + (3 if won else 7), str(n), GOLD if won else GREY, 1 + won, anchor="middle")
    return end + 2


def draw(sets, history):
    """The newest benchmark's advice alone on top, every batch over time under it, then the tables of who chose what."""
    bot = sets[0][0]
    tables = [(f"{title(s[0])}, {s[0]['seeds']} runs".upper(), s[1:] if k == 0 else s) for k, s in enumerate(sets) if len(s) > 1]
    H = 322 + sum(18 + 24 * len(rows) + 16 for _, rows in tables)
    img, rnd = Image.new("RGB", (W, H)), random.Random(8)
    swirl(img)
    d = ImageDraw.Draw(img)
    # the result, in the game's side panel
    panel(d, [10, 10, 134, 162])
    d.rounded_rectangle([16, 16, 128, 42], 4, fill=INSET)
    text(d, 72, 20, title(bot).upper(), anchor="middle")
    text(d, 72, 31, "GOLD STAKE", GOLD, anchor="middle")
    d.rounded_rectangle([16, 48, 128, 140], 4, fill=INSET)
    wins, of = str(bot["wins"]), f"/{bot['seeds']}"
    big = 8 if len(wins) == 1 else 6
    x = 72 - (width(wins, big) + 5 + width(of, 3)) // 2
    for by, colour in ((-2, RED), (2, BLUE)):
        text(d, x + by, 112 - 7 * big, wins, colour, big, shadow=None)
    text(d, x, 112 - 7 * big, wins, WHITE, big, shadow=None)
    text(d, x + width(wins, big) + 5, 91, of, GREY, 3)
    text(d, 72, 120, "RUNS WON", GOLD, 2, anchor="middle")
    text(d, 72, 148, "PLAYED BY THE BOT", GREY, anchor="middle")
    # a stack an ante
    high = min(4, 104 // bot["seeds"])
    panel(d, [142, 10, 410, 162])
    d.rounded_rectangle([148, 23, 404, 147], 4, fill=INSET)
    text(d, 276, 13, "SURVIVAL BY ANTE", anchor="middle")
    d.rounded_rectangle([375, 23, 404, 147], 4, fill=(88, 70, 30))
    for i, n in enumerate(alive(bot)):
        x, won = 163 + 28 * i + (2 if i == 8 else 0), i == 8
        colours = ((255, 200, 80), (176, 118, 30), WHITE) if won else ((0, 128, 208), (0, 88, 150), (150, 205, 240))
        for k in range(n):
            chip(d, x, 141 - k * high, colours, k == n - 1, rnd, high)
        text(d, x + 1, 143 - n * high - 16 + (0 if n else 8), str(n), GOLD if won else WHITE, anchor="middle")
        text(d, x + 1, 151, "WON" if won else str(i + 1), GOLD if won else GREY, anchor="middle")
    y = over_time(d, 174, history) + 14
    for heading, rows in tables:
        y = table(d, y, rows, heading) + 14
    return img.resize((W * SCALE, H * SCALE), Image.NEAREST).quantize(64, dither=Image.Dither.NONE)


def played(row):
    d = datetime.date.fromisoformat(row["date"])
    return f"{d.day} {d:%B %Y}"


def full_name(row):
    who, how = name(row)
    return f"{who}, {how.replace(' game view', '')} thinking{', game view' if 'game view' in how else ''}" if how else who


def blocks(sets, history):
    """README's two parts, by their markers."""
    rows = [r for s in sets for r in s]
    alt = "Benchmark at Gold Stake, runs won and runs that reached Ante 8. " + ". ".join(
        f"{title(s[0])}: " + "; ".join(f"{full_name(r)} {r['wins']} and {alive(r)[7]} of {r['seeds']}" for r in s) for s in sets)
    alt += ". Mean ante of the advice only, batch by batch: " + "; ".join(
        f"{title(rs[0])} " + ", ".join(f"{r['mean_ante']:.2f} ({played(r)})" for r in rs)
        for rs in ([r for r in history if r["bench"] == bench] for bench in dict.fromkeys(r["bench"] for r in history)))
    lines = ["| Deck | Who chooses | Won | Reached Ante 8 | Mean ante | Played |", "|---|---|---|---|---|---|"]
    lines += [f"| {title(r)} | {full_name(r)} | {r['wins']} of {r['seeds']} | {alive(r)[7]} of {r['seeds']} | {r['mean_ante']:.2f} | {played(r)}, `{r['commit']}` |" for r in rows]
    notes = [NOTES[r["label"]] for r in rows if r["label"] in NOTES]
    return {"picture": f"[![{alt}](docs/images/benchmark.png)](#benchmark)",
            "table": "\n".join(lines + (["", " ".join(notes)] if notes else []))}


def labels(sets, history):
    """Every batch the picture or the table is made from: this machine needs the runs of them all."""
    return list(dict.fromkeys(r["label"].replace(" ", "_") for r in [r for s in sets for r in s] + history))


def marked(part):
    return re.compile(rf"(<!-- benchmark {part}[^\n]*-->\n)(.*?)(\n<!-- /benchmark {part} -->)", re.S)


def shown():
    """The labels of the batches README shows."""
    m = re.search(r"<!-- benchmark table: (.*?) -->", README.read_text(encoding="utf-8"))
    return m[1].split() if m else []


def missing():
    """Whether README isn't what the runs here give: a batch it lacks, or a seed played again.
    Never on a machine without the runs README shows."""
    every = status.bench_rows(status.bot_runs()[0])
    if not shown() or set(shown()) - {r["label"].replace(" ", "_") for r in every}:
        return False
    body, parts = README.read_text(encoding="utf-8"), blocks(*shows(every))
    return any(marked(part).search(body)[2] != new for part, new in parts.items())


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--print", action="store_true", help="the table and the alt text only")
    args = p.parse_args()
    every = status.bench_rows(status.bot_runs()[0])
    sets, history = shows(every)
    parts = blocks(sets, history)
    print(*parts.values(), sep="\n\n")
    if args.print:
        return
    gone = set(shown()) - {r["label"].replace(" ", "_") for r in every}
    if gone:
        raise SystemExit(f"README shows batches whose runs aren't on this machine ({', '.join(sorted(gone))}): run it on the main PC")
    if not Image:
        raise SystemExit("needs Pillow (the python3-pil package)")
    body = README.read_text(encoding="utf-8")
    for part, new in parts.items():
        body, n = marked(part).subn(lambda m: m[1] + new + m[3], body)
        if n != 1:
            raise SystemExit(f"README's `<!-- benchmark {part} -->` markers aren't there once")
    body = re.sub(r"<!-- benchmark table: .*? -->", f"<!-- benchmark table: {' '.join(labels(sets, history))} -->", body)
    draw(sets, history).save(OUT, optimize=True)
    README.write_text(body, encoding="utf-8")
    print(f"\nwritten: {OUT.relative_to(ROOT)} ({OUT.stat().st_size // 1024} KB) and README.md")


if __name__ == "__main__":
    main()
