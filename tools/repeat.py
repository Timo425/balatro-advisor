#!/usr/bin/env python3
"""The same build many times at once on one save: is the answer the same every time? (docs/workflow.md step 4)

An analysis that remembers something (`known.rs`, `engine/floors.rs`) answers wrongly when what one
decision left is taken for another's. Which thread meets what first then settles the answer, so it
changes from run to run, and a snapshot run once can miss it: one such fault moved 7 of 24 runs of one
shop, and none of 65 snapshot files (docs/design-history.md H136).

    tools/repeat.py --bin target/release/balatro-advisor <save.jkr> ...
    ... --runs 20 --at-once 4          how many runs a save, and how many beside each other (the load is
                                       the point: with one at a time the same fault may not show)
    ... --args="--quick --budget 57000"     for `analyze` (with the =)

Prints each outcome (the work count and the answer's hash) and how many runs had it. Exit status: 0
every save had one outcome, 1 a save had more, or a run failed. A heavy job: one at a time per PC.
"""
import argparse
import collections
import concurrent.futures
import hashlib
import json
import os
import shlex
import subprocess
import sys

# how long things took and when, which no two runs share
TIMES = {"steps_ms", "elapsed_ms", "took_secs", "save_age_secs"}


def answer(x):
    """`x` without what says how long it took"""
    if isinstance(x, dict):
        return {k: answer(v) for k, v in x.items() if k not in TIMES}
    return [answer(v) for v in x] if isinstance(x, list) else x


def outcome(cmd):
    """One run's work count and the hash of its answer, or how it failed"""
    p = subprocess.run(cmd, capture_output=True)
    try:
        # (an answer printed before it fell over is no answer)
        j = answer(json.loads(p.stdout if p.returncode == 0 else b""))
    except ValueError:
        return f"failed ({p.returncode}): {p.stderr.decode(errors='replace').strip()[-200:]}"
    return f"work {j.pop('work', None)} answer {hashlib.sha256(json.dumps(j, sort_keys=True).encode()).hexdigest()[:10]}"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("saves", nargs="+")
    ap.add_argument("--bin", default="target/release/balatro-advisor")
    ap.add_argument("--runs", type=int, default=20)
    ap.add_argument("--at-once", type=int, default=4)
    ap.add_argument("--args", default="", help='more for `analyze`, as one text: --args="--quick"')
    a = ap.parse_args()
    bad = 0
    for save in a.saves:
        cmd = ["nice", "-n", "19", os.path.abspath(a.bin), "analyze", "--file", save, "--json", *shlex.split(a.args)]
        with concurrent.futures.ThreadPoolExecutor(a.at_once) as pool:
            seen = collections.Counter(pool.map(outcome, [cmd] * a.runs))
        ok = len(seen) == 1 and not next(iter(seen)).startswith("failed")
        bad += not ok
        print(f"{'same' if ok else 'DIFFERENT'}  {save}", flush=True)
        for o, n in seen.most_common():
            print(f"  {n:4} {o}", flush=True)
    sys.exit(bad > 0)


if __name__ == "__main__":
    main()
