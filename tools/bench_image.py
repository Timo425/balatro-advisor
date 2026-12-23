#!/usr/bin/env python3
"""Draws README's benchmark picture, docs/images/benchmark.png, from the last full batch.

    tools/bench_image.py            # from the logged runs, as `tools/status.py --bench` reads them
    tools/bench_image.py --print    # the numbers it would draw, nothing written

A stack of chips per ante, one chip for each run still alive there, and the wins in gold: the
stacks shrink as runs die, so a better batch is a taller row. The latest batch alone: the older
ones are in the owner's vault note. After a new batch, run it and update the picture's alt text
and the benchmark's numbers in README.md: `--print` gives both. The look is Balatro's (its
interface colours, pixels, the turning red and blue behind its menu), all of it drawn here:
nothing is taken from the game's files. Needs Pillow."""
import argparse
import math
import random
from pathlib import Path

from PIL import Image, ImageDraw

import status

OUT = Path(__file__).resolve().parent.parent / "docs/images/benchmark.png"
W, H, SCALE = 420, 176, 4  # drawn small, each pixel then SCALE wide; README shows it 840 wide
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
    "/": "00001 00001 00010 00100 01000 10000 10000", " ": "000 000 000 000 000 000 000",
}


def last_batch():
    """The last benchmark batch with every seed played, as the benchmark is defined (no budget, skips on)."""
    rows = [r for r in status.bench_rows(status.bot_runs()[0])
            if not r["budget"] and not r["never_skip"] and not r["agent"] and r["seeds"] == len(status.BENCH_SEEDS)]
    return rows[-1]


def width(body, size=1):
    return sum(len(FONT[c].split()[0]) + 1 for c in body) * size - size


def text(d, x, y, body, fill=WHITE, size=1, anchor="left", shadow=SHADOW):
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


def chip(d, x, y, colours, top, rnd):
    """One chip from the side, its lower edge at y: CHIP pixels high in the stack."""
    body, dark, mark = colours
    d.rectangle([x - 10, y - 3, x + 10, y], fill=body)
    d.line([x - 10, y, x + 10, y], fill=dark)
    shift = rnd.choice((-1, 0, 0, 1))
    for s in (-6, 6):
        d.rectangle([x + s + shift - 1, y - 3, x + s + shift + 1, y - 1], fill=mark)
    if top:
        d.ellipse([x - 10, y - 9, x + 10, y - 2], fill=dark)
        d.ellipse([x - 10, y - 10, x + 10, y - 3], fill=body)
        for s in (-9, 8):
            d.rectangle([x + s, y - 7, x + s + 1, y - 6], fill=mark)
        for s in (-4, 3):
            d.rectangle([x + s, y - 10, x + s + 1, y - 9], fill=mark)
            d.rectangle([x + s, y - 4, x + s + 1, y - 3], fill=mark)
        d.ellipse([x - 5, y - 8, x + 5, y - 5], fill=dark)


CHIP = 4


def alive(row):
    """How many runs reached each ante, 1 to 8, then how many won (a won run ends past Ante 8)."""
    return [sum(a >= ante for a in row["antes"]) for ante in range(1, 9)] + [row["wins"]]


def draw(row):
    img, rnd = Image.new("RGB", (W, H)), random.Random(8)
    swirl(img)
    d = ImageDraw.Draw(img)
    # the result, in the game's side panel
    panel(d, [10, 10, 134, 162])
    d.rounded_rectangle([16, 16, 128, 42], 4, fill=INSET)
    text(d, 72, 20, "ANAGLYPH DECK", anchor="middle")
    text(d, 72, 31, "GOLD STAKE", GOLD, anchor="middle")
    d.rounded_rectangle([16, 48, 128, 140], 4, fill=INSET)
    wins, of = str(row["wins"]), f"/{row['seeds']}"
    x = 72 - (width(wins, 8) + 5 + width(of, 3)) // 2
    for by, colour in ((-2, RED), (2, BLUE)):  # the deck's red and blue glasses
        text(d, x + by, 56, wins, colour, 8, shadow=None)
    text(d, x, 56, wins, WHITE, 8, shadow=None)
    text(d, x + width(wins, 8) + 5, 91, of, GREY, 3)
    text(d, 72, 120, "RUNS WON", GOLD, 2, anchor="middle")
    text(d, 72, 148, "PLAYED BY THE BOT", GREY, anchor="middle")
    # a stack an ante
    panel(d, [142, 10, 410, 162])
    d.rounded_rectangle([148, 23, 404, 147], 4, fill=INSET)
    text(d, 276, 13, "RUNS STILL ALIVE AT EACH ANTE", anchor="middle")
    d.rounded_rectangle([375, 23, 404, 147], 4, fill=(88, 70, 30))
    for i, n in enumerate(alive(row)):
        x, won = 163 + 28 * i + (2 if i == 8 else 0), i == 8
        colours = ((255, 200, 80), (176, 118, 30), WHITE) if won else ((0, 128, 208), (0, 88, 150), (150, 205, 240))
        for k in range(n):
            chip(d, x, 143 - k * CHIP, colours, k == n - 1, rnd)
        text(d, x + 1, 143 - n * CHIP - 16 + (0 if n else 8), str(n), GOLD if won else WHITE, anchor="middle")
        text(d, x + 1, 151, "WON" if won else str(i + 1), GOLD if won else GREY, anchor="middle")
    return img.resize((W * SCALE, H * SCALE), Image.NEAREST).quantize(64, dither=Image.Dither.NONE)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--print", action="store_true", help="the numbers and the alt text only")
    args = p.parse_args()
    row = last_batch()
    n = alive(row)
    print(f"alt text: Benchmark, {row['date']}: played by the bot, the advice won {row['wins']} of {row['seeds']} runs on "
          f"Anaglyph Deck at Gold Stake, and {n[7]} of {row['seeds']} reached Ante 8")
    print("alive at Antes 1-8, won:", *n, "|", row["commit"])
    if not args.print:
        draw(row).save(OUT, optimize=True)
        print(OUT, f"{OUT.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
