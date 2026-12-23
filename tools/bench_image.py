#!/usr/bin/env python3
"""Draws README's benchmark picture, docs/images/benchmark.svg, from the last full batch.

    tools/bench_image.py            # from the logged runs, as `tools/status.py --bench` reads them
    tools/bench_image.py --print    # the numbers it would draw, nothing written

One chip per run, stacked over the ante it died at, the wins in gold. The latest batch alone: the
older ones are in the owner's vault note. After a new batch, run it and update the picture's alt
text and the benchmark's numbers in README.md: `--print` gives both."""
import argparse
import collections
import datetime
from pathlib import Path

import status

OUT = Path(__file__).resolve().parent.parent / "docs/images/benchmark.svg"
W, H = 840, 340
SURFACE, INK, MUTED, RULE = "#1b2a2f", "#ffffff", "#b4c3c8", "#42555c"
LOST, WON = "#4a86c5", "#f0b429"
FONT = "system-ui, -apple-system, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif"
R, PITCH, COL, X0, BASE = 16, 36, 57, 328, 262


def last_batch():
    """The last benchmark batch with every seed played, as the benchmark is defined (no budget, skips on)."""
    rows = [r for r in status.bench_rows(status.bot_runs()[0])
            if not r["budget"] and not r["never_skip"] and r["seeds"] == len(status.BENCH_SEEDS)]
    return rows[-1]


def chip(x, y, colour):
    return (f'<circle cx="{x}" cy="{y}" r="{R}" fill="{colour}"/>'
            f'<circle cx="{x}" cy="{y}" r="{R - 3}" fill="none" stroke="#fff" stroke-opacity=".75" '
            f'stroke-width="4" stroke-dasharray="5.1 8.51"/>'
            f'<circle cx="{x}" cy="{y}" r="{R - 7}" fill="{colour}"/>')


def text(x, y, size, body, fill=INK, weight=400, anchor="start"):
    return f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" fill="{fill}" text-anchor="{anchor}">{body}</text>'


def draw(row, alt):
    # (a won run ends on Ante 9's door, past every lost one)
    lost = collections.Counter(row["antes"][:len(row["antes"]) - row["wins"]])
    past5 = sum(a > 5 for a in row["antes"])
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}" role="img" font-family="{FONT}">',
           f"<title>{alt}</title>", f'<rect width="{W}" height="{H}" rx="14" fill="{SURFACE}"/>',
           text(36, 58, 19, "The advice, played by a bot", MUTED),
           text(33, 138, 82, str(row["wins"]), weight=700),
           text(33 + 47 * len(str(row["wins"])) + 12, 138, 34, f"of {row['seeds']}", weight=600),
           text(36, 178, 23, "Gold Stake runs won", weight=600),
           text(36, 205, 17, "the game's hardest difficulty", MUTED),
           text(36, 240, 19, f"{past5} of {row['seeds']} got past Ante 5"),
           text(X0 - R, 58, 19, "Where each run ended (one chip, one run)", MUTED),
           f'<line x1="{X0 - R - 6}" x2="{X0 + 8 * COL + R + 6}" y1="{BASE}" y2="{BASE}" stroke="{RULE}"/>']
    for i in range(9):
        x, won = X0 + i * COL, i == 8
        n = row["wins"] if won else lost[i + 1]
        out += [chip(x, BASE - R - 5 - k * PITCH, WON if won else LOST) for k in range(n)]
        out.append(text(x, BASE + 26, 19, "Won" if won else i + 1, INK if won else MUTED, 700 if won else 400, "middle"))
    date = datetime.date.fromisoformat(row["date"])
    out += [text(X0 + 3.5 * COL, BASE + 50, 17, "lost at Ante", MUTED, anchor="middle"),
            text(36, BASE + 50, 17, f"{date.day} {date:%B %Y}", MUTED), "</svg>"]
    return "\n".join(out) + "\n"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--print", action="store_true", help="the numbers and the alt text only")
    args = p.parse_args()
    row = last_batch()
    alt = (f"Benchmark: the bot won {row['wins']} of {row['seeds']} Gold Stake runs and got past Ante 5 in "
           f"{sum(a > 5 for a in row['antes'])}, {row['date']}")
    print(alt, "| antes", *row["antes"], "|", row["commit"])
    if not args.print:
        OUT.write_text(draw(row, alt), encoding="utf-8")
        print(OUT)


if __name__ == "__main__":
    main()
