#!/usr/bin/env python3
"""Claims on the work queue's cards (docs/queue.md), for every chat on every machine and in the cloud.

A claim is one file, `claims/<slug>.md`, in the private fixtures repo (Timo425/balatro-advisor-fixtures),
which every machine and cloud session can push to. The slug comes from the card's title, so two
chats taking one card meet at one file and the second is refused. This tool works in a clone of its
own (~/.cache/balatro-advisor-claims, or $BAV_CLAIMS_DIR), never in tests/fixtures/private, so no
chat's uncommitted fixtures are stashed or rebased; it syncs to origin/main before each step and
pushes one small commit per change. A card stays in docs/queue.md while claimed: a claim file means
taken, the card gone from origin/main's queue (cut in the commit that finishes it) means done.

  claim.py list                         oldest claim first: card, age, changes, heavy jobs, state
  claim.py take "<card title>" <file|-> claim a card on origin/main's queue (its exact title)
  claim.py take --name <slug> <file|->  a claim that is no queue card (fixes to a commit, say)
  claim.py update <slug> <state>        your claim's one-line state, at milestones
  claim.py update <slug> "paused: why"  keep the reservation without stale reminders until resumed
  claim.py take ... --replace           your claim's text changed (widened)
  claim.py release <slug>               drop your claim (finished, or stopped with the card amended)

Only the main PC can take, update or release direction-check. Other machines keep picking cards.
There `list` says when one is due: DIRECTION_DUE titles finished since the last, and nobody on it.
`take` also asks the chat to rename itself to its card.
`take` refuses a card claimed already, and when another chat pushed first it reports what changed
and stops: read the claims again and take a card that overlaps none of them (no blind retry).
The claim's text (the tool writes the Card line):

  # Claim: <machine>, <card title>
  - Card: <written by the tool>
  - Machine: <machine>, <date>
  - Changes: <code (functions), docs/design.md sections, fixtures>
  - Heavy jobs: <where they run>
  - State: <one line, updated at milestones>
"""
import os
import pathlib
import re
import subprocess
import sys
import time

REPO = pathlib.Path(__file__).resolve().parent.parent
FIXTURES = REPO / "tests/fixtures/private"
CLONE = pathlib.Path(os.environ.get("BAV_CLAIMS_DIR") or pathlib.Path.home() / ".cache/balatro-advisor-claims")
STALE_H = 24
DIRECTION_DUE = 5  # finished titles that call for a direction check (docs/direction-check.md)


def git(*args, check=True, cwd=CLONE):
    r = subprocess.run(["git", "-C", str(cwd), *args], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if check and r.returncode:
        sys.exit(f"claim: git {' '.join(args)} failed: {r.stderr.strip()}")
    return r


def slug(title):
    words = re.findall(r"[a-z0-9]+", title.lower())
    return "-".join(words)[:80].rstrip("-")


def queue_titles():
    """The card titles on origin/main's docs/queue.md, freshly fetched; None when it can't be read."""
    git("fetch", "-q", "origin", "main", check=False, cwd=REPO)
    r = git("show", "origin/main:docs/queue.md", check=False, cwd=REPO)
    if r.returncode:
        return None
    return [m.group(1).strip() for m in re.finditer(r"^## (.+)$", r.stdout, re.M)]


class Lock:
    """One claim step at a time per clone (chats on one machine share it); mkdir works on every OS."""
    def __enter__(self):
        self.d = CLONE.parent / (CLONE.name + ".lock")
        self.d.parent.mkdir(parents=True, exist_ok=True)
        for _ in range(120):
            try:
                self.d.mkdir()
                return self
            except FileExistsError:
                try:
                    if time.time() - self.d.stat().st_mtime > 300:   # left by a killed step
                        self.d.rmdir()
                except FileNotFoundError:
                    pass
                time.sleep(1)
        sys.exit(f"claim: {self.d} held for 2 minutes; remove it if no claim step runs")

    def __exit__(self, *a):
        self.d.rmdir()


def sync():
    """The clone at origin/main, detached; False when offline (the clone stays as last synced)."""
    if not (CLONE / ".git").exists():
        url = git("remote", "get-url", "origin", check=False, cwd=FIXTURES).stdout.strip() \
            or "https://github.com/Timo425/balatro-advisor-fixtures.git"
        r = subprocess.run(["git", "clone", "-q", url, str(CLONE)], capture_output=True, text=True)
        if r.returncode:
            # A cloud session whose proxy lets only its own clone through: a worktree of that clone
            if (FIXTURES / ".git").exists() and git("worktree", "add", "-q", "--detach", str(CLONE), "origin/main",
                                                    check=False, cwd=FIXTURES).returncode == 0:
                pass
            else:
                sys.exit(f"claim: can't clone the fixtures repo: {r.stderr.strip()}")
    ok = git("fetch", "-q", "origin", "main", check=False).returncode == 0
    git("rebase", "--abort", check=False)
    git("checkout", "-q", "--detach", "origin/main")
    git("reset", "-q", "--hard", "origin/main")
    git("clean", "-qfd", "--", "claims")
    return ok


def claims():
    d = CLONE / "claims"
    out = []
    # A milestone changes the displayed age, never priority. Use the most recent
    # addition of each path, since released names (e.g. direction-check) recur.
    added = git("log", "--diff-filter=A", "--name-only", "--format=", "--", "claims/").stdout.splitlines()
    order = {path: i for i, path in enumerate(reversed(added))}
    for f in sorted(d.glob("*.md"), key=lambda f: order.get(f"claims/{f.name}", -1)):
        text = f.read_text(encoding="utf-8")
        ts = git("log", "-1", "--format=%ct", "--", f"claims/{f.name}", check=False).stdout.strip()
        age = (time.time() - int(ts)) / 3600 if ts else None
        def line(key):
            match = re.search(rf"^- {key}:(.*(?:\n[ \t]+.*)*)", text, re.M)
            return (match.group(1).strip() if match else "") or "?"
        out.append((f.stem, line("Card"), age, line("Changes"), line("Heavy jobs"), line("State")))
    return out


def claim_flag(state, hours):
    """Only an explicit pause keeps an old claim quiet. Older claims include a step number."""
    if re.match(r"^(?:step [0-9]+ )?paused:", state, re.I):
        return "PAUSED: still reserved, skip without asking"
    if hours is not None and hours > STALE_H:
        return "STALE: no change for over a day; ask the owner in one line whether its chat still runs, never take it over silently"
    return ""


def show(rows, titles=None):
    if not rows:
        print("No claims: every card in docs/queue.md is free.")
    else:
        print("Oldest claim first. If two new claims overlap, the later chat releases and picks again.")
    for name, card, age, changes, jobs, state in rows:
        a = "?" if age is None else (f"{age:.0f} h" if age < 48 else f"{age / 24:.1f} days")
        flag = claim_flag(state, age)
        flags = [flag] if flag else []
        if titles is not None and not card.startswith("none:") and card not in titles:
            flags.append("its card is gone from origin/main's queue: finished, the claim not released")
        print(f"- {name} ({a} since its last change)\n    card: {card}"
              f"\n    changes: {changes}\n    heavy jobs: {jobs}\n    state: {state}"
              + "".join(f"\n    {x}" for x in flags))


def push(msg, retries):
    """Commit the claims folder and push; on a rejection, rebase and retry (only for your own file)."""
    # (releasing the last claim leaves no folder and nothing under it in the index, which `add`'s
    # pathspec would refuse; `release`'s `git rm` staged it already)
    if (CLONE / "claims").is_dir():
        git("add", "-A", "--", "claims")
    git("commit", "-q", "-m", msg)
    for attempt in range(retries + 1):
        result = git("push", "--porcelain", "origin", "HEAD:main", check=False)
        if result.returncode == 0:
            # Two fresh takes can create the same commit in the same second. '=' means
            # already up to date: only the session that advanced main owns the claim.
            return not any(line.startswith("=\t") for line in result.stdout.splitlines())
        if attempt == retries:
            break
        git("fetch", "-q", "origin", "main")
        if git("rebase", "-q", "origin/main", check=False).returncode:
            git("rebase", "--abort", check=False)
            break
    return False


def main_pc():
    """Whether this machine has the quick and full timing budgets the direction check reads."""
    if __package__:
        from .timing import read_states
    else:
        from timing import read_states
    _, budgets = read_states(REPO / "tools/timing-states.txt")
    return {"quick", "full"} <= budgets.keys()


def check_name(name):
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]*", name):
        sys.exit("claim: a name is lowercase letters, digits and dashes")
    if name == "direction-check" and not main_pc():
        sys.exit("claim: direction checks run only on the main PC. Take the next eligible card in queue order.")


def direction_due(claimed):
    """The line that hands a picking chat the direction check, None when it isn't due, is taken or isn't this machine's.
    Reads origin/main as last fetched (`queue_titles` fetches)."""
    r = git("show", "origin/main:docs/direction-check.md", check=False, cwd=REPO)
    n = len(re.findall(r"^- ", r.stdout.partition("\n## Finished since the last direction check")[2], re.M))
    if n < DIRECTION_DUE or "direction-check" in claimed or not main_pc():
        return None
    return (f"DIRECTION CHECK DUE: {n} cards finished since the last one. Told only to pick the next card? "
            "It is this, before any other: docs/direction-check.md")


def take(rest):
    replace = "--replace" in rest
    rest = [x for x in rest if x != "--replace"]
    if rest and rest[0] == "--name":
        if len(rest) < 3:
            sys.exit("claim: take --name <slug> <file|->")
        name, card, src = rest[1], None, rest[2]
    else:
        if len(rest) < 2:
            sys.exit('claim: take "<card title>" <file|->')
        card, src = rest[0].removeprefix("## ").strip(), rest[1]
        titles = queue_titles()
        if titles is None:
            sys.exit("claim: can't read origin/main's docs/queue.md (offline?): nothing claimed")
        if card not in titles:
            sys.exit(f"claim: no card titled exactly {card!r} on origin/main's queue (finished, renamed, or a typo)")
        name = slug(card)
    check_name(name)
    text = sys.stdin.read() if src == "-" else pathlib.Path(src).read_text(encoding="utf-8")
    if not re.search(r"^- State:", text, re.M):
        sys.exit("claim: the text needs a '- State:' line (claim.py --help)")
    cardline = f"- Card: {card}" if card else f"- Card: none: {name}"
    text = re.sub(r"^- Card:.*\n?", "", text, flags=re.M)
    lines = text.rstrip().split("\n")
    at = 1 if lines and lines[0].startswith("#") else 0
    text = "\n".join(lines[:at] + [cardline] + lines[at:]) + "\n"
    f = CLONE / "claims" / f"{name}.md"
    if f.exists() and not replace:
        sys.exit(f"claim: {name} is claimed already. Refresh the queue and claim.py list, "
                 f"then pick the next eligible non-overlapping card.\n{f.read_text(encoding='utf-8')}")
    if replace and not f.exists():
        sys.exit(f"claim: no claim {name} to replace")
    before = {r[0] for r in claims()}
    f.parent.mkdir(exist_ok=True)
    f.write_text(text, encoding="utf-8")
    if push(f"claim{' widened' if replace else ''}: {name}", retries=3 if replace else 0):
        print(f"Claimed: {name} (pushed {git('rev-parse', '--short', 'HEAD').stdout.strip()}).")
        if not replace:
            title = card or name.replace("-", " ").capitalize()
            print(f'Before your next step, rename this chat to "{title}", so the owner sees which card it runs: '
                  "in a cloud session call mcp__claude-code-remote__set_session_title (get_session only reads the "
                  "title), in T3 t3_thread_update (action rename). Not in your tool list? Load it with ToolSearch "
                  "first; go on without only if that finds none.")
        return
    sync()
    new = [r for r in claims() if r[0] not in before]
    print("claim: not claimed, another chat pushed first. Claims new since you read them:")
    show(new) if new else print("  (none new: a claim changed or was released)")
    sys.exit("claim: read the claims again (claim.py list) and take a card that overlaps none of them")


def main():
    a = sys.argv[1:]
    if not a or a[0] in ("-h", "--help"):
        print(__doc__)
        return
    cmd, rest = a[0], a[1:]
    if cmd == "slug":
        print(slug(" ".join(rest)))
        return
    with Lock():
        online = sync()
        if cmd == "list":
            if not online:
                print("claim: offline, the claims below are as last synced")
            rows = claims()
            show(rows, queue_titles())
            due = direction_due({row[0] for row in rows})
            if due:
                print(due)
            return
        if not online:
            sys.exit("claim: offline: nothing can be claimed or changed until the fixtures repo is reachable")
        if cmd == "take":
            return take(rest)
        if not rest:
            sys.exit(f"claim: {cmd} needs the claim's slug (claim.py list)")
        name = rest[0].removesuffix(".md")
        check_name(name)
        f = CLONE / "claims" / f"{name}.md"
        if not f.exists():
            sys.exit(f"claim: no claim {name} (claim.py list)")
        if cmd == "update":
            state = " ".join(rest[1:]).strip()
            if not state:
                sys.exit("claim: update needs the new state")
            text = re.sub(r"^- State:.*$", lambda m: f"- State: {state}", f.read_text(encoding="utf-8"), count=1, flags=re.M)
            f.write_text(text, encoding="utf-8")
            ok = push(f"claim: {name}: {state[:60]}", retries=3)
        elif cmd == "release":
            git("rm", "-q", "--", f"claims/{name}.md")
            ok = push(f"claim released: {name}", retries=3)
        else:
            sys.exit(f"claim: unknown command {cmd} (claim.py --help)")
        if not ok:
            sys.exit("claim: push failed; run it again")
        print(f"{cmd}: {name} (pushed {git('rev-parse', '--short', 'HEAD').stdout.strip()}).")
        if cmd == "release" and name != "direction-check" and not name.startswith("review-"):
            print("If the work changed the advice, a judge or check, or a verdict later cards rely on, and the other model "
                  "families haven't reviewed it: leave a soon- or later- file in tests/fixtures/private/reviews/owed/ "
                  "(its README, after a pull) and push it. The owner needs no review prompt.")


if __name__ == "__main__":
    main()
