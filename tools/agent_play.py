"""An LLM agent over the advisor, for `tools/botrun.py --strategy agent`: the agent decides the moves between
blinds (skip or play, the shop, packs) from the advisor's analysis; the advisor still plays every hand.

One Mistral Vibe conversation lasts the whole run (the vault's skills/fan-out-review/vibe_run.py `Session`:
Vibe's own vibe-acp, sandboxed read-only, under nice -n 19, gated on the Mistral budget), so the agent keeps
its own reasons and plans from move to move. Each decision is one message: the run's state, the advisor's
options as it ranks them with its numbers, and the moves the bot can carry out. The agent can test a plan
with `balatro-advisor whatif` on a copy of the current state. Its answer ends with MOVE / WHY / PLAN lines.

A decision the agent doesn't answer (a timeout, a reply with no valid MOVE after one reminder, Vibe gone)
takes the advisor's pick, counted as a fallback; a session that died starts again with the run's moves
so far. Every decision goes to <bot dir>/agent/<seed>.jsonl: the options, the advisor's pick, the agent's
move, why, its plan, time and tokens. Where to find vibe_run.py: BAV_VIBE_RUN, else the vault's copy.
"""
import json, os, re, shutil, sys, time
from pathlib import Path

VIBE_RUN = Path(os.environ.get("BAV_VIBE_RUN") or "/media/timo/Storage/Proton Drive/Obsidian/Obsidian hoidla/AI/Agentic/skills/fan-out-review/vibe_run.py")
HOME = Path.home()
# What the agent mustn't read: earlier bot runs of the same seeds (their later shops), the owner's notes on
# them, the saved moments in the fixtures. The agent's own state copy is bound back inside the first.
HIDE = [HOME / ".local/share/balatro-advisor",
        Path("/media/timo/Storage/Proton Drive/Obsidian/Obsidian hoidla/Arvutimängud/Balatro"),
        Path(__file__).resolve().parent.parent / "tests/fixtures"]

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
- Its order is advice: any listed move is yours to make.
- Its values project your board to Ante 8, with typical jokers you'd find along the way standing in for \
future shops. That's a model of the future, not a plan: it doesn't know which joker you're saving for or \
which hand you're building toward unless that's on the board already.
- `balatro-advisor whatif --save-dir {state} --profile 1 ...` tests a plan against the blinds ahead on the \
current state, in about a second (e.g. `--add popcorn`, `--sell misprint`, `--jokers a,b,c` for the whole \
list after the plan; `--help` for the rest).

Moves happen only through your answer. End every answer with exactly these three lines:
MOVE: <the move's number in [ ]>
WHY: <one line>
PLAN: <one line: what you're working toward over the next antes; = if unchanged>"""


def pct(x):
    return "?" if x is None else f"{100 * x:.0f}%"


def board(a, gs):
    """The run's state as the agent reads it: money, the jokers, what's held, the hands played, the blinds
    ahead and the advisor's long view."""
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
    rows = []
    for r in a.get("rounds", []):
        rows.append(f"{r.get('label')} ({r.get('blind')}) {r.get('target'):.0f}: win {pct(r.get('p_win'))}, "
                    f"reaches {pct(r.get('reach'))} of the target on average")
    if rows:
        lines.append("Blinds ahead on the board as it is: " + "; ".join(rows))
    o = a.get("outlook") or {}
    if o.get("styles"):
        lines.append(f"Long view (toward the {o.get('target_label')}, {o.get('target'):.0f}; reach now {pct(o.get('now_reach'))}), "
                     "the advisor's styles by how far one more joker of each would take this board:")
        for s in o["styles"][:4]:
            adds = ", ".join(f"{n} (${c})" for n, _, c in (s.get("add") or [])[:3])
            lines.append(f"- {s['name']}{' (yours)' if s.get('current') else ''}: one more {pct(s.get('reach_one'))}"
                         f"{', e.g. ' + adds if adds else ''}")
    for t in a.get("order_tips") or []:
        lines.append(f"Tip: {t}")
    return "\n".join(lines)


def option(o, keep_label):
    """One advisor option with its numbers: this ante, the next, the long run, and against keeping the money."""
    bits = [(o["label"] if o["label"].startswith(o["kind"]) else f"{o['kind']} {o['label']}") + (f" ${o['cost']}" if o.get("cost") else "")]
    if o.get("desc"):
        bits.append(o["desc"].strip())
    nums = f"rest of this ante {pct(o.get('survive'))}, next ante {pct(o.get('survive_next'))}"
    if o.get("long_mult") is not None:
        nums += f", by Ante 8 ×{o['long_mult']:.2f}"
    bits.append(nums)
    vk = o.get("vs_keep")
    if vk and o["label"] != keep_label:
        bits.append(f"against {keep_label}: {vk['gap']:+.2f} (±{max(vk.get('error_down', 0), vk.get('error_up', 0)):.2f})")
    if o.get("note"):
        bits.append(o["note"])
    if o.get("unaffordable"):
        bits.append("unaffordable")
    return " · ".join(bits)


def options(a):
    opts = a.get("options", [])
    keep = next((o["label"] for o in opts if o["kind"] in ("leave", "skip")), "keeping the money")
    tie = (a.get("shop_tie") or {}).get("tie")
    head = "The advisor's options, in its order" + (f" (tie band {tie:.0%} of the top's value)" if tie else "") + ":"
    return "\n".join([head] + [f"- {option(o, keep)}" for o in opts])  # unnumbered: only the moves carry numbers


def blind(a, b):
    s, tag = b["skip"], b.get("skip_tag") or {}
    pv = s.get("play_value", s["play_survive"] * s["play_next"] * s["play_long"])
    sv = s.get("skip_value", s["skip_survive"] * s["skip_next"] * s["skip_long"])
    return (f"{b.get('slot')} blind on deck: {b.get('name')}, target {b.get('target'):.0f}, win {pct(b.get('p_win'))}, "
            f"pays ${b.get('reward')}. Skipping it gives the {tag.get('name')}.\n"
            f"The advisor's skip-or-play: play {pv:.3f} (this ante {pct(s['play_survive'])}, next {pct(s['play_next'])}, "
            f"long run ×{s['play_long']:.3f}) against skip {sv:.3f} (this ante {pct(s['skip_survive'])}, next "
            f"{pct(s['skip_next'])}, long run ×{s['skip_long']:.3f}), ±{s.get('error', 0):.3f}: {s['verdict']}. {s.get('tag', '')}")


class Agent:
    def __init__(self, model, thinking, deck, stake, out_dir, state_file):
        sys.path.insert(0, str(VIBE_RUN.parent))
        from vibe_run import Session, NotStarted  # noqa: E402 (the vault's runner, found at run time)
        self.Session, self.NotStarted = Session, NotStarted
        self.model, self.thinking, self.deck, self.stake = model, thinking, deck, stake
        self.out_dir, self.state_file = Path(out_dir), Path(state_file)
        self.session, self.restarts, self.seed = None, 0, None
        self.moves = []  # (screen, move, why, plan) this run: a new session's memory

    def begin(self, seed):
        """A new run: its own conversation, state copy and log."""
        self.close()
        self.seed, self.moves, self.restarts = seed, [], 0
        self.run_dir = self.out_dir / seed
        self.state_dir = self.run_dir / "state"
        (self.state_dir / "1").mkdir(parents=True, exist_ok=True)
        self.log = self.out_dir / f"{seed}.jsonl"
        self.pending = ""
        self.counts = {"decisions": 0, "overrides": 0, "fallbacks": 0, "tokens": 0, "minutes": 0.0,
                       "budget_used_eur": [self._budget()]}  # the month's Mistral spend at the start and the end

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
        self.session = self.Session(self.model, self.thinking, self.run_dir / f"vibe{self.restarts or ''}",
                                    read=[self.state_dir], hide=HIDE, user_instructions=False).start()
        intro = GUIDE.format(deck=self.deck.title(), stake=self.stake.title(), state=self.state_dir)
        if self.moves:
            intro += "\n\nThe conversation restarted mid-run. Your moves so far, with your reasons and plans:\n" + "\n".join(
                f"- {s}: {m} · {w} · plan: {p}" for s, m, w, p in self.moves)
        return intro

    def choose(self, screen, a, gs, moves, advisor_pick, extra=""):
        """The agent's move: an index into `moves` (labels), or `advisor_pick` on a fallback."""
        shutil.copyfile(self.state_file, self.state_dir / "1" / "save.jkr")
        self.counts["decisions"] += 1
        text = "\n\n".join(x for x in (self.pending, board(a, gs), extra, options(a) if screen != "blind" else "",
                                       "Moves (answer with one of these numbers):\n" + "\n".join(f"[{i}] {m}" for i, m in enumerate(moves))) if x)
        self.pending = ""
        rec = {"time": int(time.time()), "screen": screen, "ante": gs.get("ante_num"), "round": gs.get("round_num"),
               "money": gs.get("money"), "moves": moves, "advisor": advisor_pick, "turns": []}
        pick = why = plan = None
        for attempt in range(2):
            if self.session is None or not self.session.alive():
                try:
                    intro = self._start()
                except self.NotStarted as e:
                    # a run the agent can't take part in isn't this experiment: stop it rather than play the advisor's picks
                    raise SystemExit(f"the agent's Vibe session didn't start: {e}")
                msg = intro + "\n\n---\n\n" + text
            else:
                msg = text if attempt == 0 else "Your answer had no valid MOVE line. End with MOVE: <number>, WHY: and PLAN: lines."
            r = self.session.turn(msg, timeout=10, idle=90)
            cmds = [c.get("rawInput", {}).get("command") for c in r["calls"].values() if c.get("kind") == "execute"]
            rec["turns"].append({"status": r["status"], "minutes": r["minutes"], "tokens": r["tokens"], "commands": cmds,
                                 "reply": r["text"][-1500:]})
            self.counts["minutes"] += r["minutes"]
            self.counts["tokens"] += (r["tokens"] or {}).get("totalTokens", 0)
            m = re.search(r"MOVE:\s*[*\[]*\s*(\d+)", r["text"])  # also "MOVE: [1]", as the moves are listed
            if m and int(m.group(1)) < len(moves):
                pick = int(m.group(1))
                why = (re.search(r"WHY:\s*(.+)", r["text"]) or [None, ""])[1].strip()
                plan = (re.search(r"PLAN:\s*(.+)", r["text"]) or [None, ""])[1].strip()
                break
            if r["status"] in ("timeout", "ended"):
                self.session.close()
                self.restarts += 1
        fallback = pick is None
        if fallback:
            pick, why, plan = advisor_pick, "fallback: the advisor's pick", ""
            self.counts["fallbacks"] += 1
        elif pick != advisor_pick:
            self.counts["overrides"] += 1
        self.moves.append((f"a{gs.get('ante_num')} {screen}", moves[pick], why, plan))
        rec.update(pick=pick, why=why, plan=plan, fallback=fallback, override=not fallback and pick != advisor_pick)
        with open(self.log, "a") as f:
            f.write(json.dumps(rec) + "\n")
        mark = "FALLBACK" if fallback else "override" if pick != advisor_pick else "agrees"
        print(f"  AGENT {screen} a{gs.get('ante_num')} ${gs.get('money')}: {moves[pick]}  [{mark}; advisor: {moves[advisor_pick]}]"
              f"\n    why: {why}\n    plan: {plan}", flush=True)
        return pick

    blind_text = staticmethod(blind)

    def note(self, text):
        """Something the agent should hear in its next message (a move the game refused)."""
        self.pending = text

    def _budget(self):
        try:
            from usage import mistral_budget  # beside vibe_run.py
            return round(mistral_budget()["windows"][0]["used"], 3)
        except Exception:
            return None

    def end(self):
        """The run is over: its conversation closed and the month's spend read again (it lags a few seconds)."""
        self.close()
        time.sleep(15)
        self.counts["budget_used_eur"].append(self._budget())

    def close(self):
        if self.session is not None:
            self.session.close()
            self.session = None
