"""An LLM agent over the advisor, for `tools/botrun.py --strategy agent`: the agent decides the moves between
blinds (skip or play, the shop, packs) from the advisor's analysis; the advisor still plays every hand.

One Mistral Vibe conversation lasts the whole run (the vault's skills/fan-out-review/vibe_run.py `Session`:
Vibe's own vibe-acp, sandboxed read-only, under nice -n 19, gated on the Mistral budget; or, with botrun's
`--agent-cli claude|agy|codex`, that CLI headless through tools/cli_session.py), so the agent keeps
its own reasons and plans from move to move. Each decision is one message: the run's state, the advisor's
options as it ranks them with its numbers, and the moves the bot can carry out. The agent can test a plan
with `balatro-advisor whatif` on a copy of the current state. Its answer ends with MOVE / WHY / PLAN lines.

A decision the agent doesn't answer (a timeout, a reply with no valid MOVE after one reminder, Vibe gone)
takes the advisor's pick, counted as a fallback; FALLBACKS_MAX in a row stop the run, no result (the model is
gone, and the rest would be the bot's play). A move the bot makes between blinds without asking is counted
too (`unasked`). Both are printed with !!! and told by bench_split.py and `status.py --bench`. A session that
died starts again with the run's moves so far. Every decision goes to <bot dir>/agent/<seed>.jsonl: the options, the advisor's pick, the agent's
move, why, its plan, time and tokens. Where to find vibe_run.py: BAV_VIBE_RUN, else the vault's copy.

With `numbers=False` (botrun's `--agent-view game`) the agent sees only what the game shows (the state, the
shop's and packs' items with their texts, the blinds with their effects and tags), its moves in an order
that isn't the advisor's (botrun's `neutral`), and has no advisor to run: the comparison of what the advice's
reading adds to an agent that is given only its list of moves. The advisor still plays the hands.
"""
import json, os, re, shutil, sys, time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cli_session  # noqa: E402

VIBE_RUN = Path(os.environ.get("BAV_VIBE_RUN") or "/media/timo/Storage/Proton Drive/Obsidian/Obsidian hoidla/AI/Agentic/skills/fan-out-review/vibe_run.py")
HOME = Path.home()
# What the agent mustn't read: earlier bot runs of the same seeds (their later shops), the owner's notes on
# them, this repo (its docs, its fixtures). The agent's own state copy is bound back inside the first.
REPO = Path(__file__).resolve().parent.parent
HIDE = [HOME / ".local/share/balatro-advisor",
        Path("/media/timo/Storage/Proton Drive/Obsidian/Obsidian hoidla/Arvutimängud/Balatro"),
        REPO]
# The same data under its other paths, those this machine has (vibe_run's bwrap stops on a missing one): the
# main PC's mirror (tools/push-data.sh), claim.py's clone, find_saves.py's index, and a cloud session's
# clones (tools/cloud-setup.sh `find_clone`; the fixtures there are a link to one, which hiding the link's
# folder doesn't hide). Folders only: vibe_run can't hide a file. Not here: a clone only `find_clone`'s
# search of the disk finds, and the WSL laptop's read-only copy (tools/pull-fixtures.sh).
HIDE += [p for p in dict.fromkeys(
    [HOME / ".local/share/balatro-advisor-mirror", HOME / ".cache/balatro-advisor-find-saves",
     Path(os.environ.get("BAV_CLAIMS_DIR") or HOME / ".cache/balatro-advisor-claims"),
     (REPO / "tests/fixtures/private").resolve()]
    + [d / n for d in (REPO.parent, HOME, Path("/workspace"), Path("/home/user"))
       for n in ("balatro-advisor-fixtures", "balatro-advisor-data")]) if p.is_dir()]
# This repo itself and its other checkouts: the docs and tools name what happened on the benchmark's seeds (5 Flash
# found its way into a worktree in its first run, 2026-12-18). The advisor the agent runs is bound back (`_start`).
# With them what else names those seeds: the tools' caches and Colab's logs, Vibe's own, the vault's second copy.
HIDE += [p for d in (REPO.parent, HOME / ".t3/worktrees", HOME / ".cache") for p in sorted(d.glob("balatro-*")) if p.is_dir() and p not in HIDE]
HIDE += [p for p in (HOME / ".config/colab-cli", HOME / ".vibe/logs", REPO.parent / "obsidian-vault") if p.is_dir()]
# The other CLIs get only this list, so every new copy of the data has to be named in it: the main PC's mirror of
# the data in its Drive folder was open to any agent until 2026-12-24.
HIDE += [p for p in (Path("/media/timo/Storage/Proton Drive/Backups"),) if p.is_dir()]
# Vibe needs so little of this machine that all of it is closed instead, and what it needs bound back (`_start`).
CLOSED = [p for p in (HOME, Path("/media"), Path("/mnt")) if p.is_dir()]
# The game view also has no advisor to run: the installed one and every build of it in the repos.
HIDE_ADVISOR = [HOME / ".cargo/bin", REPO.parent]

GUIDE = """You're playing one run of Balatro ({deck}, {stake} Stake) together with an advisor program. You decide \
the moves between blinds: whether to play or skip a blind, what to buy, sell, reroll or use in the shop, and \
what to take from packs. The advisor plays the hands inside each blind on its own.

Each message is one decision: the run's state, the advisor's options in its order with its numbers, and the \
numbered moves the bot can carry out. This conversation lasts the whole run, so your earlier reasons and plans \
are here.

About the advisor:
- It simulates the game. Its odds and values are estimates from simulated rounds, not certainties: the \
differences between options say more than their absolute values, options within its tie band are about equal \
to it, and a low chance is a warning, not proof a blind is lost.
- An option's "win chance", and skip-or-play's, counts what the shops ahead can still buy: "rest of this ante" is \
getting through the blinds left in it, "next ante" beating just its boss, once you reach that boss. A blind's "win" \
is your current board with no further buys. That "win" and skip-or-play leave out Mr. Bones' save. What a board \
"averages" or "scores" of a target, or its "reach", is a share of the points, not a chance.
- Its order is advice: any listed move is yours to make.
- Its values project your board to Ante 8, with typical jokers you'd find along the way standing in for \
future shops. That's a model of the future, not a plan: it doesn't know which joker you're saving for or \
which hand you're building toward unless that's on the board already.
- `balatro-advisor whatif --save-dir {state} --profile 1 ...` tests a plan against the blinds ahead on the \
current state, with no further buys, its win chance at the next ante's boss included, in about a second (e.g. \
`--add popcorn`, `--sell misprint`, `--jokers a,b,c` for the whole list after the plan; `--help` for the rest).

Moves happen only through your answer. End every answer with exactly these three lines:
MOVE: <the move's number in [ ]>
WHY: <one line>
PLAN: <one line: what you're working toward over the next antes; = if unchanged>"""

GUIDE_GAME = """You're playing one run of Balatro ({deck}, {stake} Stake) together with a program that plays the hands. \
You decide the moves between blinds: whether to play or skip a blind, what to buy, sell, reroll or use in the \
shop, and what to take from packs. The program plays the hands inside each blind on its own, as well as it \
can with the jokers and cards you give it.

Each message is one decision: the run's state as the game shows it, and the numbered moves the bot can carry \
out, in no particular order. This conversation lasts the whole run, so your earlier reasons and plans are here.

Moves happen only through your answer. End every answer with exactly these three lines:
MOVE: <the move's number in [ ]>
WHY: <one line>
PLAN: <one line: what you're working toward over the next antes; = if unchanged>"""

SUITS = {"S": "♠", "H": "♥", "C": "♣", "D": "♦"}


def item(c):
    """A card as the game shows it: its name, edition and stickers, its text and price."""
    m = c.get("modifier") or {}
    tags = [str(v).lower() for k, v in m.items() if k == "edition"] + [k for k in ("eternal", "rental", "perishable") if m.get(k)]
    if m.get("enhancement") and c.get("set") in ("DEFAULT", "ENHANCED"):
        tags.append(str(m["enhancement"]).lower())
    if m.get("seal"):
        tags.append(f"{str(m['seal']).lower()} seal")
    v = c.get("value") or {}
    name = (f"{v['rank']}{SUITS.get(v.get('suit'), v.get('suit'))}" if c.get("set") in ("DEFAULT", "ENHANCED") and v.get("rank")
            else c.get("label"))
    if str(m.get("enhancement") or "").lower() == "stone":  # the game shows no rank or suit on one
        name = "Stone Card"
        tags = [t for t in tags if t != "stone"]
    return f"{name}{' (' + ', '.join(tags) + ')' if tags else ''}: {v.get('effect', '')}".rstrip(": ")


def game_view(gs):
    """The run's state from the game alone: money, jokers, held cards, vouchers, hand levels, the deck, the
    blinds of this ante and what's on offer."""
    cs = lambda k: (gs.get(k) or {}).get("cards") or []
    j = gs.get("jokers") or {}
    lines = [f"Ante {gs.get('ante_num')}, round {gs.get('round_num')}, ${gs.get('money')}. Jokers {j.get('count', 0)}/{j.get('limit')}:"]
    lines += [f"- {item(c)} (sells for ${(c.get('cost') or {}).get('sell')})" for c in cs("jokers")]
    c = gs.get("consumables") or {}
    lines.append(f"Consumables {c.get('count', 0)}/{c.get('limit')}" + (": " + "; ".join(item(x) for x in cs("consumables")) if cs("consumables") else "."))
    if gs.get("used_vouchers"):
        lines.append("Vouchers redeemed: " + ", ".join(k.removeprefix("v_").replace("_", " ") for k in gs["used_vouchers"]))
    hands = sorted((gs.get("hands") or {}).items(), key=lambda h: h[1].get("order", 99))
    lines.append("Poker hands (level, chips x mult, times played): " + "; ".join(
        f"{n} {h.get('level')}, {h.get('chips')}x{h.get('mult')}, {h.get('played')}" for n, h in hands
        if h.get("level", 1) > 1 or h.get("played")))
    deck = cs("cards")
    suits = {}
    extras = {}
    for d in deck:
        m = d.get("modifier") or {}
        if str(m.get("enhancement") or "").lower() != "stone":  # the game's deck view counts none in a suit
            s = SUITS.get((d.get("value") or {}).get("suit"), "?")
            suits[s] = suits.get(s, 0) + 1
        for k in ("enhancement", "edition", "seal"):
            if m.get(k):
                extras[str(m[k]).lower()] = extras.get(str(m[k]).lower(), 0) + 1
    lines.append(f"Deck: {len(deck)} cards, " + " ".join(f"{s}{n}" for s, n in sorted(suits.items()))
                 + (", with " + ", ".join(f"{k} {n}" for k, n in sorted(extras.items())) if extras else ""))
    if cs("hand"):
        lines.append("Cards in hand: " + "; ".join(item(x) for x in cs("hand")))
    r = gs.get("round") or {}
    lines.append(f"Hand size {(gs.get('hand') or {}).get('limit')}; reroll costs ${r.get('reroll_cost')}.")
    bl = gs.get("blinds") or {}
    rows = []
    for k in ("small", "big", "boss"):
        b = bl.get(k) or {}
        if b:
            rows.append(f"{b.get('name')} ({str(b.get('status', '')).lower()}), score {b.get('score')}"
                        + (f", {b['effect']}" if b.get("effect") else "")
                        + (f"; skipping it gives the {b['tag_name']}: {b.get('tag_effect')}" if b.get("tag_name") else ""))
    if rows:
        lines.append("This ante's blinds:\n" + "\n".join(f"- {x}" for x in rows))
    for k, head in (("shop", "In the shop"), ("vouchers", "Voucher on offer"), ("packs", "Packs on offer"), ("pack", "In the open pack")):
        if cs(k):
            lines.append(f"{head}:\n" + "\n".join(f"- {item(x)} (${(x.get('cost') or {}).get('buy')})" if k != "pack" else f"- {item(x)}"
                                                for x in cs(k)))
    return "\n".join(lines)


def pct(x):
    return "?" if x is None else f"{100 * x:.0f}%"


def board(a, gs):
    """The run's state as the agent reads it: money, the jokers, what's held, the hands played, the next
    blind and the boss, how far the board reaches at the next ante's boss, and the advisor's long view."""
    lines = [f"Ante {gs.get('ante_num')}, round {gs.get('round_num')}, ${gs.get('money')}. "
             f"Jokers {len(a.get('jokers', []))}/{a.get('joker_slots')}."]
    for j in a.get("jokers", []):
        tags = [t for t in (j.get("edition"),) if t] + [s for s in ("eternal", "rental", "perishable", "debuff") if j.get(s)]
        lines.append(f"- {j['name']}{' (' + ', '.join(tags) + ')' if tags else ''}: {j.get('desc', '').strip()} "
                     f"[{pct(j.get('score_share'))} of the score]")
    held = [c.get("label") for c in ((gs.get("consumables") or {}).get("cards") or [])]
    if held:
        lines.append("Held: " + ", ".join(held))
    mix = a.get("hand_mix") or []
    if mix:
        lines.append("Hands played in its simulations: " + ", ".join(f"{h['hand']} {pct(h.get('played'))}" for h in mix[:4]))
    rows, later = [], []
    for r in a.get("rounds", []):
        target, share = f"{r.get('target'):,.0f} target", f"averages {pct(r.get('reach'))} of target"
        if r.get("horizon"):  # no win chance: beside this ante's it read as a forecast, and the one that counts
            # the shops ahead is each option's and skip-or-play's (`chances`)
            n = re.search(r"\d+", r.get("blind") or "")
            later.append(f"{r.get('label')} boss ({n[0] + ' possible' if n else r.get('blind')}, {target}) — "
                         f"current board (no further buys) {share}")
        else:
            rows.append(f"{r.get('blind')} ({target}) — win {pct(r.get('p_win'))}, {share}")
    if rows:
        # (`rounds` has the next blind and the boss: a Big Blind behind the Small isn't in it)
        lines.append(("Next blind and this ante's boss" if len(rows) > 1 else "This ante's boss")
                     + ", current board (no further buys): " + "; ".join(rows))
    lines += later
    o = a.get("outlook") or {}
    if o.get("styles"):
        lines.append(f"Long view (toward the {o.get('target_label')}, {o.get('target'):,.0f}; reach now {pct(o.get('now_reach'))}), "
                     "the advisor's styles by how far one more joker of each would take this board:")
        for s in o["styles"][:4]:
            adds = ", ".join(f"{n} (${c})" for n, _, c in (s.get("add") or [])[:3])
            lines.append(f"- {s['name']}{' (yours)' if s.get('current') else ''}: one more {pct(s.get('reach_one'))}"
                         f"{', e.g. ' + adds if adds else ''}")
    for t in a.get("order_tips") or []:
        lines.append(f"Tip: {t}")
    return "\n".join(lines)


def chances(this, later):
    """An option's or skip-or-play's chances, named as such where they stand: next to a board's shares of a
    target, "next ante 31%" was read as one. `later` None: the run ends with this ante's boss."""
    return f"win chance: rest of this ante {pct(this)}" + (f", next ante {pct(later)}" if later is not None else "")


def option(o, keep_label):
    """One advisor option with its numbers: this ante, the next, the long run, and against keeping the money."""
    bits = [(o["label"] if o["label"].startswith(o["kind"]) else f"{o['kind']} {o['label']}") + (f" ${o['cost']}" if o.get("cost") else "")]
    if o.get("desc"):
        bits.append(o["desc"].strip())
    bits.append(chances(o.get("survive"), o.get("survive_next")))
    if o.get("long_mult") is not None:
        bits.append(f"by Ante 8 ×{o['long_mult']:.2f}")
    vk = o.get("vs_keep")
    if vk and o["label"] != keep_label:
        bits.append(f"against {keep_label}: {vk['gap']:+.2f} (±{max(vk.get('error_down', 0), vk.get('error_up', 0)):.2f})")
    if o.get("note"):
        bits.append(o["note"])
    if o.get("unaffordable"):
        bits.append("unaffordable")
    return " · ".join(bits)


def takes_the_pack(o):
    """Whether an option takes a card of the open pack or skips it (advise.rs `takes_the_pack`)."""
    return o["kind"] == "skip" or o["label"].startswith("pick ")


def options(a):
    opts = a.get("options", [])
    keep = next((o["label"] for o in opts if o["kind"] in ("leave", "skip")), "keeping the money")
    tie = (a.get("shop_tie") or {}).get("tie")
    head = "The advisor's options, in its order" + (f" (tie band {tie:.0%} of the top's value)" if tie else "") + ":"
    # with a pack open, what you do beside its pick is ranked apart: the cards you hold against
    # holding them, the shop against leaving it (advise.rs `rank_on_screen`); unnumbered: only
    # the moves carry numbers
    pack = [o for o in opts if takes_the_pack(o)]
    rest = [o for o in opts if not takes_the_pack(o)]
    held = [o for o in rest if o["kind"] == "hold" or o["label"].endswith("(you have it)")]
    # (a card you hold is told from holding it on the shop's own list too)
    hold = next((o["label"] for o in held if o["kind"] == "hold"), keep)
    lines = [f"- {option(o, hold if o in held else keep)}" for o in pack or rest]
    shop = [o for o in rest if o not in held]
    for what, of in (("The cards you hold", held), ("The shop once the pack closes", shop)):
        if pack and of:
            lines.append(f"{what}, beside the pack's pick, on your board without it:")
            keep = next((o["label"] for o in of if o["kind"] in ("hold", "leave")), "keeping the money")
            lines += [f"- {option(o, keep)}" for o in of]
    return "\n".join([head] + lines)


def blind(a, b):
    s, tag = b["skip"], b.get("skip_tag") or {}
    pv = s.get("play_value", s["play_survive"] * s["play_next"] * s["play_long"])
    sv = s.get("skip_value", s["skip_survive"] * s["skip_next"] * s["skip_long"])
    # (with no next ante the advice gives 1 for it on both sides)
    ahead = any(r.get("horizon") for r in a.get("rounds", []))
    # ("nearly lost either way" only with the tag counted: a Boss Tag would replace the boss that loses it;
    # play with skipping's value ahead: skipping has no chance of its own, advise.rs `skip_verdict`)
    why = (" (the ante is nearly lost either way)" if s.get("lost") and s.get("valued") else
           " (skipping hardly ever gets through this ante)" if s["verdict"] == "play" and sv > pv else "")
    side = lambda k: f"{chances(s[k + '_survive'], s[k + '_next'] if ahead else None)}; long run ×{s[k + '_long']:.3f}"
    return (f"{b.get('slot')} blind on deck: {b.get('name')}, target {b.get('target'):,.0f}, win {pct(b.get('p_win'))}, "
            f"pays ${b.get('reward')}. Skipping it gives the {tag.get('name')}.\n"
            f"The advisor's skip-or-play: play {pv:.3f} ({side('play')}) against skip {sv:.3f} ({side('skip')}), "
            f"±{s.get('error', 0):.3f}: {s['verdict']}{why}. {s.get('tag', '')}{'. ' + s['held'] if s.get('held') else ''}")


FALLBACKS_MAX = 3
GONE = 75  # botrun's exit code when the model can't be reached (its allowance, the network, its sign-in): not the run's fault


WAIT_MAX_S = 6 * 3600  # a limit that opens later than this (a weekly one) ends the run
LIMITED_MAX = 4  # refusals in a row, each waited out, before the model counts as gone


class ModelGone(SystemExit):
    def __init__(self, why):
        super().__init__(GONE)
        print(why, flush=True)


def not_its_own(counts):
    """What in a run between its blinds wasn't the model's choice, in words; "" when all of it was."""
    said = [f"{counts['fallbacks']} of {counts['decisions']} decisions the ADVICE'S, not the model's"] if counts.get("fallbacks") else []
    return "; ".join(said + ([f"{len(counts['unasked'])} moves made WITHOUT ASKING it ({', '.join(sorted(set(counts['unasked'])))})"] if counts.get("unasked") else []))


def bench_label(commit, model, thinking, view="advisor", cli="vibe"):
    """The label of a benchmark batch an LLM plays (`botrun --bench --strategy agent`): not the bot's
    `bench-gold-`, so nothing that reads the bot's batches takes one for the bot's."""
    return f"llm-gold-{commit}-{model}-{thinking}" + (f"-{cli}" if cli != "vibe" else "") + ("-game" if view == "game" else "")


class Agent:
    def __init__(self, model, thinking, deck, stake, out_dir, state_file, numbers=True, cli="vibe"):
        if cli == "vibe":
            sys.path.insert(0, str(VIBE_RUN.parent))
            from vibe_run import Session, NotStarted  # noqa: E402 (the vault's runner, found at run time)
        else:  # another vendor's CLI (tools/cli_session.py), the same sandbox and contract
            import functools
            Session, NotStarted = functools.partial(cli_session.Session, cli), cli_session.NotStarted
        self.Session, self.NotStarted, self.cli = Session, NotStarted, cli
        self.model, self.thinking, self.deck, self.stake, self.numbers = model, thinking, deck, stake, numbers
        self.out_dir, self.state_file = Path(out_dir), Path(state_file)
        self.session, self.restarts, self.seed, self.lost = None, 0, None, 0  # lost: fallbacks in a row
        self.moves = []  # (screen, move, why, plan) this run: a new session's memory

    def begin(self, seed):
        """A new run: its own conversation, state copy and log."""
        self.close()
        self.seed, self.moves, self.restarts, self.lost = seed, [], 0, 0
        self.run_dir = self.out_dir / seed
        self.state_dir = self.run_dir / "state"
        (self.state_dir / "1").mkdir(parents=True, exist_ok=True)
        self.log = self.out_dir / f"{seed}.jsonl"
        self.pending = ""
        self.counts = {"decisions": 0, "overrides": 0, "fallbacks": 0, "unasked": [], "tokens": 0, "minutes": 0.0,
                       "budget_used_eur": [self._budget()]}  # the month's Mistral spend at the start and the end
        if self.cli != "vibe":  # what the CLI reports a turn cost (Claude Code's notional USD; none from the others)
            self.counts["usd"] = 0.0
        if self.cli == "claude":  # minutes waited for its plan's limit, and what the plan's windows stood at, first and last
            self.counts.update(waited=0.0, limits=[])

    def resume(self, name, state):
        """Goes on with run `name` after the game crashed: its earlier moves, from its log, open the new
        conversation, and its counts carry on (the spend from here only)."""
        self.begin(name)
        self.resumed_from = state
        for l in self.log.read_text().splitlines():
            r = json.loads(l)
            self.moves.append((f"a{r.get('ante')} {r['screen']}", r["moves"][r["pick"]], r.get("why", ""), r.get("plan", "")))
            self.counts["decisions"] += 1
            self.counts["overrides"] += bool(r.get("override"))
            self.counts["fallbacks"] += bool(r.get("fallback"))
            for t in r["turns"]:
                self.counts["minutes"] += t["minutes"]
                self.counts["tokens"] += (t["tokens"] or {}).get("totalTokens", 0)
        self.restarts = 1
        self.pending = "The game crashed after your last move and was reloaded at this point."

    def _start(self):
        (HOME / ".cache/balatro-advisor-find-saves.json").unlink(missing_ok=True)  # find_saves' index before its folder
        read = [self.state_dir]
        if self.numbers and (advisor := shutil.which("balatro-advisor")):  # in a hidden checkout when a batch plays its own build
            read.append(Path(advisor).resolve().parent)
        # the owner's notes and every earlier chat: cli_session hides them itself, from the same list
        chats = [p for p in cli_session.HIDE_ALL if p.is_dir() and cli_session.VAULT not in p.resolve().parents] if self.cli == "vibe" else []
        hide = HIDE + chats + ([] if self.numbers else HIDE_ADVISOR)
        if self.cli == "vibe":
            hide = CLOSED + [p for p in hide if not any(c in p.resolve().parents for c in CLOSED)]
            read += [p for p in (HOME / ".t3/tools/mistral-vibe", HOME / ".vibe/.env") if p.exists()]
        self.session = self.Session(self.model, self.thinking, self.run_dir / f"{self.cli}{self.restarts or ''}",
                                    read=read, hide=hide, **({"closed": CLOSED} if self.cli == "claude" else {}),
                                    user_instructions=False).start()
        intro = (GUIDE if self.numbers else GUIDE_GAME).format(deck=self.deck.title(), stake=self.stake.title(), state=self.state_dir)
        if self.moves:
            intro += "\n\nThe conversation restarted mid-run. Your moves so far, with your reasons and plans:\n" + "\n".join(
                f"- {s}: {m} · {w} · plan: {p}" for s, m, w, p in self.moves)
        return intro

    def _wait(self, why, until):
        """The run stands still until the plan's limit opens: its game is kept, and no move is the advice's."""
        if until - time.time() > WAIT_MAX_S:
            self.close()
            raise ModelGone(f"without an answer from {self.model}: {why}, open again {time.strftime('%m-%d %H:%M', time.localtime(until))}")
        why = " ".join(str(why).split())  # one line, as the dashboard reads it
        start = time.monotonic()  # as the run's minutes: a suspend of the PC is in neither
        while time.time() < until:
            print(f"  AGENT WAITS: {why}, until {time.strftime('%H:%M', time.localtime(until))}", flush=True)  # each time, so bench_split sees it live
            time.sleep(min(600, max(1, until - time.time())))
        self.counts["waited"] = round(self.counts.get("waited", 0) + (time.monotonic() - start) / 60, 1)

    def _limits(self):
        """What the plan's limits stand at, noted in the run's counts; waits while one is nearly used up."""
        info = getattr(self.session, "limits", None)
        now = {k: w.get("utilization") for k, w in ((info or {}).get("unifiedWindows") or {}).items()}
        if now:
            self.counts["limits"] = self.counts["limits"][:1] + [{"time": int(time.time()), **now}]
        if over := cli_session.full(info):
            self._wait(f"{over[0].replace('_', ' ')} limit {over[1]:.0%} used", over[2] + 60)

    def choose(self, screen, a, gs, moves, advisor_pick, extra=""):
        """The agent's move: an index into `moves` (labels), or `advisor_pick` on a fallback."""
        shutil.copyfile(self.state_file, self.state_dir / "1" / "save.jkr")
        self.counts["decisions"] += 1
        view = (board(a, gs), extra, options(a) if screen != "blind" else "") if self.numbers else (game_view(gs), extra)
        text = "\n\n".join(x for x in (self.pending, *view,
                                       "Moves (answer with one of these numbers):\n" + "\n".join(f"[{i}] {m}" for i, m in enumerate(moves))) if x)
        self.pending = ""
        rec = {"time": int(time.time()), "screen": screen, "ante": gs.get("ante_num"), "round": gs.get("round_num"),
               "money": gs.get("money"), "moves": moves, "advisor": advisor_pick, "turns": []}
        pick = why = plan = None
        attempt, limited, unheard = 0, 0, None  # unheard: a message a limit refused, sent again as it was
        while attempt < 2:
            if self.cli == "claude" and self.session is not None:
                self._limits()
            if self.session is None or not self.session.alive():
                try:
                    try:
                        intro = self._start()
                    except (self.NotStarted, OSError) as e:  # Vibe hung once as it set its mode (2026-12-24), the next start fine
                        print(f"  the agent's session didn't start ({e}): once more", flush=True)
                        intro = self._start()
                except (self.NotStarted, OSError) as e:  # OSError: the sandbox ended before Vibe answered
                    # a run the agent can't take part in isn't this experiment: stop it rather than play the advisor's picks
                    raise ModelGone(f"the agent's {self.cli} session didn't start: {e}")
                msg = intro + "\n\n---\n\n" + text
            else:
                msg = unheard or text if attempt == 0 or unheard else "Your answer had no valid MOVE line. End with MOVE: <number>, WHY: and PLAN: lines."
            try:
                r = self.session.turn(msg, timeout=10, idle=90)
            except OSError as e:  # its process died as we wrote to it; botrun would take this for the game's crash
                r = {"status": "ended", "text": "", "minutes": 0, "tokens": None, "calls": {}, "error": str(e)}
            cmds = [(c.get("rawInput") or {}).get("command") for c in r["calls"].values() if c.get("kind") == "execute"]
            # every other tool it used: a web look-up of this public repo must show here
            tools = [f"{c.get('kind')}: {c.get('title')} {json.dumps(c.get('rawInput'))}"[:400] for c in r["calls"].values() if c.get("kind") != "execute"]
            rec["turns"].append({"status": r["status"], "minutes": r["minutes"], "tokens": r["tokens"], "commands": cmds,
                                 "tools": tools, "reply": r["text"][-1500:]})
            self.counts["minutes"] += r["minutes"]
            self.counts["tokens"] += (r["tokens"] or {}).get("totalTokens", 0)
            if r.get("usd") is not None and "usd" in self.counts:
                self.counts["usd"] = round(self.counts["usd"] + r["usd"], 4)
            # its last word: a reply can weigh "MOVE: 0" and end on "MOVE: 1" (BAVANG02-7, 2026-12-19)
            last = lambda pattern: (re.findall(pattern, r["text"]) or [""])[-1].strip()
            m = last(r"MOVE:\s*[*\[]*\s*(\d+)")  # also "MOVE: [1]", as the moves are listed
            if m and int(m) < len(moves):
                pick, why, plan = int(m), last(r"WHY:\s*(.+)"), last(r"PLAN:\s*(.+)")
                break
            if r["status"] == "limited":
                limited, unheard = limited + 1, msg
                if limited >= LIMITED_MAX:
                    self.close()
                    raise ModelGone(f"without an answer from {self.model}: refused by a limit {limited} times in a row ({r['text'][:120]})")
                over = cli_session.full(self.session.limits)
                self._wait(r["text"][:120] or "a limit", over[2] + 60 if over else time.time() + 900)
                continue
            unheard = None
            attempt += 1
            if r["status"] in ("timeout", "ended"):
                self.session.close()
                self.restarts += 1
        fallback = pick is None
        if fallback:
            pick, why, plan = advisor_pick, "fallback: the advisor's pick", ""
            self.counts["fallbacks"] += 1
            self.lost += 1
        elif pick != advisor_pick:
            self.counts["overrides"] += 1
        self.lost = self.lost if fallback else 0
        self.moves.append((f"a{gs.get('ante_num')} {screen}", moves[pick], why, plan))
        rec.update(pick=pick, why=why, plan=plan, fallback=fallback, override=not fallback and pick != advisor_pick)
        with open(self.log, "a") as f:
            f.write(json.dumps(rec) + "\n")
        mark = "!!! FALLBACK, not the model's choice" if fallback else "override" if pick != advisor_pick else "agrees"
        print(f"  AGENT {screen} a{gs.get('ante_num')} ${gs.get('money')}: {moves[pick]}  [{mark}; advisor: {moves[advisor_pick]}]"
              f"\n    why: {why}\n    plan: {plan}", flush=True)
        if self.lost >= FALLBACKS_MAX:
            self.close()
            raise ModelGone(f"!!! {self.lost} decisions in a row without an answer from {self.model}: the run is stopped, no result")
        return pick

    def blind_text(self, a, b):
        """The blind on deck: with the advisor's skip-or-play, or in the game view only which one it is (its
        effect and tag are in the state)."""
        return blind(a, b) if self.numbers else f"The {b.get('slot')} blind is on deck: {b.get('name')}."

    def unasked(self, what):
        """The bot makes a move between blinds that the agent wasn't asked about."""
        self.counts["unasked"].append(what)
        print(f"  !!! AGENT NOT ASKED: {what}", flush=True)

    def note(self, text):
        """Something the agent should hear in its next message (a move the game refused)."""
        self.pending = text

    def _budget(self):
        if self.cli != "vibe":
            return None
        try:
            from usage import mistral_budget  # beside vibe_run.py
            return round(mistral_budget()["windows"][0]["used"], 3)
        except Exception:
            return None

    def end(self):
        """The run is over: its conversation closed and the month's spend read again (it lags a few seconds)."""
        if self.cli == "claude" and self.session is not None and (w := ((self.session.limits or {}).get("unifiedWindows") or {})):
            self.counts["limits"] = self.counts["limits"][:1] + [{"time": int(time.time()), **{k: v.get("utilization") for k, v in w.items()}}]
        self.close()
        time.sleep(15)
        self.counts["budget_used_eur"].append(self._budget())

    def close(self):
        if self.session is not None:
            self.session.close()
            self.session = None
