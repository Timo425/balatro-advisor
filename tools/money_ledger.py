#!/usr/bin/env python3
"""Where a run's money came from and went: a ledger read from its saved states, the bot's beside
the owner's. No game and no analysis; the saves are read in place.

    tools/money_ledger.py --bench bench-gold-412d099             # the owner's runs against a batch, by ante
    tools/money_ledger.py --bench bench-gold-56b00e3 --against bench-gold-56b00e3-noskip   # two batches
    tools/money_ledger.py BAVANG15 --bot <a run's folder>        # one seed, round by round, side by side
    tools/money_ledger.py --run <a run's folder>                 # one run, round by round

How it adds up. The game saves the money a shop was entered with (`previous_round.dollars`) and what
the cash-out before it paid (`current_round.dollars`; button_callbacks.lua `cash_out`), so between
two shops every dollar is placed:
- cash-out: the blind's reward, unspent hands ($1 each), interest, jokers that pay then, the
  Investment Tag (state_events.lua `evaluate_round`);
- the blind: rent ($3 a rental at the round's end, card.lua `calculate_rental`), and all the rest as
  one net sum, `in the blind` (jokers and seals that pay, gold cards, sales there, a boss' toll). The
  bot keeps no state in a blind, so neither side's is split further;
- skip tags that pay at once (tag.lua: Economy, Handy, Garbage, Skip);
- the shop, by what changed between two states next to each other: jokers, packs, cards, vouchers,
  rerolls, sales, cards that pay (The Hermit, Temperance, Immolate) or cost money (Wraith).
What nothing explains is its own line, `not placed`, never spread over the others: a state is saved
when the page saw it (the owner's) or before each analysis (the bot's), so two actions between two
states can hide each other. Read the rest with its size in mind.

`--bench` reads each side's money on entering its first shop of Antes 2-4 (--to), over the runs that got
there. The gap between the two means is exactly the sum of the gaps in what each kind brought in
since the run's start; `±` is 1.96 standard errors of the difference between runs. Mind when
reading it: the two sides play different seeds; a later ante's runs are the ones still alive (the owner
also restarts weak starts at Ante 1); and a run that bought Hieroglyph plays an ante over, so more
rounds' money, in and out, comes before its next ante's first shop."""
import argparse
import collections
import concurrent.futures
import json
import pathlib
import re
import statistics
import sys
import zlib

DATA = pathlib.Path.home() / ".local/share/balatro-advisor"
SHOWDOWN_EVERY = 8  # blind.lua, common_events.lua get_new_boss: a showdown boss each 8th ante
SHOP, BLIND_SELECT, ROUND_EVAL = 5, 7, 8
PACKS = (9, 10, 15, 17, 18)  # game.lua G.STATES: the open packs
SKIP_PAY = {"tag_economy", "tag_handy", "tag_garbage", "tag_skip"}
START = 4  # the money a run starts with (game.lua starting_params)

IN = ["blind reward", "unspent hands", "interest", "jokers at cash-out", "investment tag", "skip tags",
      "in the blind", "jokers sold", "cards sold", "money cards"]
OUT = ["jokers", "buffoon packs", "arcana packs", "celestial packs", "spectral packs", "standard packs",
       "tarots", "planets", "spectrals", "playing cards", "vouchers", "rerolls", "boss rerolls", "rent"]
REST = ["not placed"]
KINDS = IN + OUT + REST
RESOLD = "bought, sold again"  # read beside the kinds, not one: what jokers bought in a shop lost when sold
GROUPS = {
    "cash-out": ["blind reward", "unspent hands", "interest", "jokers at cash-out"],
    "tags": ["investment tag", "skip tags"],
    "in the blind": ["in the blind"],
    "sales, money cards": ["jokers sold", "cards sold", "money cards"],
    "jokers, buffoon packs": ["jokers", "buffoon packs"],
    "other packs, cards": ["arcana packs", "celestial packs", "spectral packs", "standard packs", "tarots",
                           "planets", "spectrals", "playing cards"],
    "vouchers": ["vouchers"],
    "rerolls": ["rerolls", "boss rerolls"],
    "rent": ["rent"],
    "not placed": ["not placed"],
}

TOKEN = re.compile(r'"(?:[^"\\]|\\.)*"|\[("(?:[^"\\]|\\.)*"|-?\d+(?:\.\d+)?)\]=|,\}|-?\b(?:nan|inf)\b', re.S)


def _token(m):
    t = m.group(0)
    if t[0] == "[":
        k = m.group(1)
        return (k if k[0] == '"' else f'"{k}"') + ":"
    if t == ",}":
        return "}"
    if t[0] == '"':
        return t.replace("\\\n", "\\n").replace("\\'", "'")
    return "null"


def parse(text):
    """The game's packed table (`return {["a"]=1,...}`, misc_functions.lua STR_PACK) as dicts."""
    return json.loads(TOKEN.sub(_token, text[text.index("return") + 6:].strip()), strict=False)


def cards(raw, area):
    c = ((raw.get("cardAreas") or {}).get(area) or {}).get("cards") or {}
    return [c[k] for k in sorted(c, key=int)] if isinstance(c, dict) else []


def item(c):
    a = c.get("ability") or {}
    return {"key": (c.get("save_fields") or {}).get("center"), "set": a.get("set"), "cost": c.get("cost") or 0,
            "sell": c.get("sell_cost") or 0, "made": a.get("hands_played_at_create"), "name": a.get("name"),
            "rental": bool(a.get("rental")), "debuff": bool(c.get("debuff")), "extra": a.get("extra"),
            "nines": a.get("nine_tally") or 0, "front": (c.get("save_fields") or {}).get("card"),
            "edition": (c.get("edition") or {}).get("type")}


def boil(raw, name=""):
    """What the ledger reads of one saved state."""
    g = raw["GAME"]
    cur, res = g["current_round"], g["round_resets"]
    st = raw.get("STATE")
    usage = g.get("consumeable_usage") or {}
    return {
        "name": name, "state": st, "ante": res["ante"], "round": g["round"], "dollars": g["dollars"],
        # `after`: this round's cash-out is paid and the next blind not begun (a shop, a pack, a blind select)
        "after": (st in (SHOP, BLIND_SELECT) or st in PACKS) and "Current" not in (res.get("blind_states") or {}).values(),
        "entered": (g.get("previous_round") or {}).get("dollars"), "paid": cur.get("dollars") or 0,
        "hands_left": cur.get("hands_left") or 0, "hands_played": cur.get("hands_played") or 0,
        "discards_used": cur.get("discards_used") or 0,
        "hands": res["hands"], "discards": res["discards"],
        "reroll_cost": cur.get("reroll_cost") or 0,
        "rerolls": g["round_scores"]["times_rerolled"]["amt"], "bought": g["round_scores"]["cards_purchased"]["amt"],
        "interest": g.get("interest_amount", 1), "cap": g.get("interest_cap", 25),
        "no_small": bool(((g.get("modifiers") or {}).get("no_blind_reward") or {}).get("Small")),
        "blinds": dict(res.get("blind_states") or {}), "offered_tags": dict(res.get("blind_tags") or {}),
        "boss": (res.get("blind_choices") or {}).get("Boss"), "on_deck": g.get("blind_on_deck"),
        "skips": g.get("skips") or 0, "hands_total": g.get("hands_played") or 0,
        "unused_discards": g.get("unused_discards") or 0,
        "tags": [t.get("key") for t in (raw.get("tags") or {}).values() if isinstance(t, dict)],
        "vouchers": sorted(g.get("used_vouchers") or {}), "rental": g.get("rental_rate", 3),
        "planets_used": sum(1 for u in usage.values() if isinstance(u, dict) and u.get("set") == "Planet"),
        "usage": {k: u["count"] for k, u in usage.items() if isinstance(u, dict) and "count" in u},
        "jokers": [item(c) for c in cards(raw, "jokers")], "held": [item(c) for c in cards(raw, "consumeables")],
        "shop": [item(c) for c in cards(raw, "shop_jokers")], "boosters": [item(c) for c in cards(raw, "shop_booster")],
        "shop_vouchers": [item(c) for c in cards(raw, "shop_vouchers")],
        "pack": [item(c) for c in cards(raw, "pack_cards")],
        "seed": (g.get("pseudorandom") or {}).get("seed"), "won": bool(g.get("won")),
    }


def read(path):
    return boil(parse(zlib.decompress(pathlib.Path(path).read_bytes(), -15).decode("utf-8", "replace")), pathlib.Path(path).name)


def in_order(path):
    """The owner's saves are named by time, the bot's by number (`a<ante>-r<round>-<n>-<screen>`)."""
    m = re.match(r"(\d+)-|a\d+-r\d+-(\d+)-", path.name)
    return int(m.group(1) or m.group(2)) if m else -1


def read_run(folder):
    """A run's states in order, and the names of the saves that couldn't be read."""
    states, bad = [], []
    for f in sorted(pathlib.Path(folder).glob("*.jkr"), key=in_order):
        try:
            states.append(read(f))
        except (OSError, zlib.error, ValueError, KeyError, TypeError) as e:
            bad.append(f"{f.name}: {type(e).__name__} {e}")
    return states, bad


def gone(before, after, what=lambda i: (i["key"], i["made"], i["front"])):
    """The items of `before` no longer in `after`, a repeat counted."""
    left = collections.Counter(what(i) for i in after)
    out = []
    for i in before:
        if left[what(i)]:
            left[what(i)] -= 1
        else:
            out.append(i)
    return out


def bought_kind(i):
    return {"Joker": "jokers", "Tarot": "tarots", "Planet": "planets", "Spectral": "spectrals"}.get(i["set"], "playing cards")


def pack_kind(i):
    m = re.match(r"p_(buffoon|arcana|celestial|spectral|standard)", i["key"] or "")
    return f"{m.group(1)} packs" if m else "standard packs"


def taken(p, s):
    """The tag taken by skipping between p, the blind select it was skipped at, and s, and how many
    times: each Double Tag held takes it once more. (None, 0) without a skip."""
    if s["skips"] <= p["skips"] or p["state"] != BLIND_SELECT:
        return None, 0
    slot = p["on_deck"] or next((b for b in ("Small", "Big") if p["blinds"].get(b) in ("Select", "Upcoming")), None)
    return p["offered_tags"].get(slot), 1 + p["tags"].count("tag_double")


def tag_pay(p, s):
    """What the skip tags still to pay in p, and the one a skip between p and s took, paid at once
    (tag.lua `immediate`)."""
    tag, copies = taken(p, s)
    money = p["dollars"]
    for key in p["tags"] + [tag] * copies:
        if key == "tag_economy":
            money += min(40, max(0, money))
        elif key in SKIP_PAY:
            money += {"tag_handy": p["hands_total"], "tag_garbage": p["unused_discards"], "tag_skip": 5 * s["skips"]}[key]
    return money - p["dollars"]


def beaten(s):
    """The blind whose cash-out led to s: a beaten boss starts the ante's three anew."""
    done = [b for b in ("Small", "Big", "Boss") if s["blinds"].get(b) == "Defeated"]
    return done[-1] if done else "Boss"


def cash_out(p, s, q=None):
    """The cash-out before shop state s, by part; p is the last state before it, q the last one before
    the round ended (at the round's end the ante and the tags have moved on already)."""
    q = q or p
    out = collections.Counter()
    before = s["entered"] - s["paid"]
    slot = beaten(s)
    if slot == "Small":
        out["blind reward"] = 0 if s["no_small"] else 3
    elif slot == "Big":
        out["blind reward"] = 4
    else:
        out["blind reward"] = 8 if q["ante"] > 0 and q["ante"] % SHOWDOWN_EVERY == 0 else 5
    if before >= 5:
        out["interest"] = s["interest"] * min(before // 5, s["cap"] // 5)
    for j in s["jokers"]:
        if j["debuff"]:
            continue
        n, x = j["name"], j["extra"]
        if n == "Golden Joker":
            out["jokers at cash-out"] += x
        elif n == "Cloud 9":
            out["jokers at cash-out"] += x * j["nines"]
        elif n == "Rocket":
            out["jokers at cash-out"] += x["dollars"]
        elif n == "Satellite":
            out["jokers at cash-out"] += x * s["planets_used"]
        elif n == "Delayed Gratification" and s["discards_used"] == 0:
            out["jokers at cash-out"] += x * s["discards"]
    if slot == "Boss":
        tag, copies = taken(q, s)
        out["investment tag"] = 25 * (q["tags"].count("tag_investment") + (copies if tag == "tag_investment" else 0))
    if p["state"] == ROUND_EVAL:
        out["unspent hands"] = p["hands_left"]
    else:  # the hands it began with less those played
        jokers = [j["name"] for j in s["jokers"] if not j["debuff"]]
        hands = 1 if slot == "Boss" and p["boss"] == "bl_needle" and "Chicot" not in jokers else p["hands"]
        out["unspent hands"] = max(0, hands + 3 * jokers.count("Burglar") - s["hands_played"])
        # a Blueprint or Brainstorm copies Burglar where it stands beside it, which the shop doesn't show
        for _ in range(jokers.count("Blueprint") + jokers.count("Brainstorm") if "Burglar" in jokers else 0):
            if s["paid"] - sum(out.values()) >= 3:
                out["unspent hands"] += 3
    out["not placed"] = s["paid"] - sum(out.values())
    return out


def shop_step(p, s, paid=None):
    """What moved the money between two states next to each other after one cash-out. `paid`, a run's
    {joker: what it cost}, is kept up to date; `bought, sold again` is what those sales lost."""
    out = collections.Counter()
    d = s["dollars"] - p["dollars"]
    for v in set(s["vouchers"]) - set(p["vouchers"]):
        out["vouchers"] -= next((i["cost"] for i in p["shop_vouchers"] if i["key"] == v), 0)
    same_shop = p["state"] != BLIND_SELECT and s["state"] != BLIND_SELECT
    if same_shop:
        for b in gone(p["boosters"], s["boosters"], lambda i: (i["key"], i["cost"] if s["vouchers"] == p["vouchers"] else 0)):
            out[pack_kind(b)] -= b["cost"]
    n = s["rerolls"] - p["rerolls"]
    if n > 0:
        first = p["reroll_cost"]
        out["rerolls"] -= sum(first + k for k in range(n)) if first else 0
    buys = s["bought"] - p["bought"]
    if buys > 0:
        # an item bought leaves the shop; after a reroll, or on the way out, all of them did
        cand = gone(p["shop"], [] if n or not same_shop else s["shop"])
        if n or not same_shop:  # `cards_purchased` counts vouchers and packs too
            new = gone(s["jokers"] + s["held"], p["jokers"] + p["held"], lambda i: i["key"])
            used = {k for k, c in s["usage"].items() if c > p["usage"].get(k, 0)}
            keys = {i["key"] for i in new} | used
            cand = [i for i in cand if i["key"] in keys][:buys]
        for i in cand:
            out[bought_kind(i)] -= i["cost"]
            if paid is not None and i["set"] == "Joker":
                paid[i["key"], i["made"]] = i["cost"]
    used = {k: c - p["usage"].get(k, 0) for k, c in s["usage"].items() if c > p["usage"].get(k, 0)}
    # Hex and Ankh destroy your other jokers
    destroyed = "c_hex" in used or "c_ankh" in used
    for j in gone(p["jokers"], s["jokers"]):
        if not destroyed:
            out["jokers sold"] += j["sell"]
            if paid is not None:
                out[RESOLD] += j["sell"] - paid.pop((j["key"], j["made"]), j["sell"])
    spent = dict(used)
    for c in gone(p["held"], s["held"]):
        if spent.get(c["key"], 0) > 0:
            spent[c["key"]] -= 1
        else:
            out["cards sold"] += c["sell"]
    if p["state"] == s["state"] == BLIND_SELECT and s["skips"] == p["skips"] and s["boss"] != p["boss"] and s["ante"] == p["ante"]:
        out["boss rerolls"] -= 10
    left = d - sum(v for k, v in out.items() if k != RESOLD)
    if left > 0 and p["state"] == BLIND_SELECT and (taken(p, s)[0] in SKIP_PAY or SKIP_PAY & set(p["tags"])):
        out["skip tags"] += left
    elif left > 0 and any(k in used for k in ("c_hermit", "c_temperance", "c_immolate", "c_fool")):
        out["money cards"] += left
    elif left < 0 and "c_wraith" in used:
        out["money cards"] += left
    else:
        out["not placed"] += left
    return out


def ledger(states):
    """A run's states in order -> its rounds: [{ante, round, slot, entered, flows}], a round being
    what moved the money from the shop before it (the run's start) to its own. `ante` and `entered`
    are the shop's, right after the cash-out. The last one, never cashed out, has `entered` None. A
    round whose own states are missing is `not placed` whole."""
    rounds, flows, paid = [], collections.Counter(), {}
    first = states[0]
    if first["round"] == 0:
        money = START
        flows["not placed"] += first["dollars"] - START
    else:
        money = None  # its start isn't saved
    prev = began = first
    for s in states[1:]:
        if s["after"] and (s["round"] > prev["round"] or not prev["after"]):
            jumped = s["round"] - prev["round"] > (1 if prev["after"] else 0)
            before = s["entered"] - s["paid"]
            if jumped:
                flows["not placed"] += s["entered"] - prev["dollars"]
            else:
                out = cash_out(prev, s, began)
                rent = -s["rental"] * sum(j["rental"] for j in s["jokers"]) if s["dollars"] == s["entered"] else \
                    -prev["rental"] * sum(j["rental"] for j in prev["jokers"])
                if prev["state"] != ROUND_EVAL:  # there it is paid already
                    out["rent"] = rent
                move = before - prev["dollars"]
                if prev["after"]:
                    out["skip tags"] = tag_pay(prev, s)
                out["in the blind"] += move - out["rent"] - out["skip tags"]
                flows = add(flows, out)
            rounds.append({"ante": s["ante"], "round": s["round"], "slot": beaten(s), "entered": s["entered"],
                           "from": money, "flows": flows, "skips": s["skips"],
                           "rentals": sum(j["rental"] for j in s["jokers"])})
            money, flows = s["entered"], collections.Counter()
            if s["dollars"] != s["entered"]:  # the shop's first state was missed
                flows["not placed"] += s["dollars"] - s["entered"]
        elif s["after"] and prev["after"]:
            flows = add(flows, shop_step(prev, s, paid))
        else:
            # into or inside a blind: a skip on the way in, the rest is the blind's
            rent = -s["rental"] * sum(j["rental"] for j in s["jokers"]) if s["state"] == ROUND_EVAL != prev["state"] else 0
            tags = tag_pay(prev, s) if prev["after"] else 0
            flows = add(flows, {"rent": rent, "skip tags": tags, "in the blind": s["dollars"] - prev["dollars"] - rent - tags})
        prev = s
        if s["state"] != ROUND_EVAL:
            began = s
    rounds.append({"ante": prev["ante"], "round": prev["round"], "slot": None, "entered": None, "from": money,
                   "flows": flows, "skips": prev["skips"], "rentals": sum(j["rental"] for j in prev["jokers"])})
    return rounds


def add(a, b):
    """Counter `+` drops what isn't positive; a ledger keeps it."""
    c = collections.Counter(a)
    for k, v in b.items():
        c[k] += v
    return c


def windows(rounds, to):
    """The run's money on entering its first shop of each ante 2..to, and what each kind brought in
    from the start until then: {ante: (money, Counter)}. Only for a run saved from its start."""
    out, total = {}, collections.Counter()
    if rounds[0]["from"] is None:
        return out
    for r in rounds:
        total = add(total, r["flows"])
        if r["entered"] is None:
            break
        for a in range(2, min(r["ante"], to) + 1):
            if a not in out:
                out[a] = (r["entered"], collections.Counter(total), r)
    return out


def bench_folders(label):
    """A batch's runs: {seed: folder}, each seed's last record (tools/status.py reads them so)."""
    last = {}
    for log in [DATA / "bot/runs.jsonl", *sorted(DATA.glob("bot-*/runs.jsonl"))]:
        if not log.is_file():
            continue
        for line in log.read_text(encoding="utf-8").splitlines():
            try:
                r = json.loads(line)
            except ValueError:
                continue  # colab_run.py's probe markers
            if r.get("label") == label and not r.get("void") and (r["seed"] not in last or r["time"] >= last[r["seed"]][0]["time"]):
                last[r["seed"]] = (r, log.parent / "shops" / pathlib.PurePosixPath((r.get("states") or "?").replace("\\", "/")).name)
    return last


def load(folders, records=None):
    """{name: rounds} for the runs that can be read, and what to say of the rest."""
    runs, said = {}, []
    with concurrent.futures.ProcessPoolExecutor() as ex:
        for (name, folder), (states, bad) in zip(folders.items(), ex.map(read_run, folders.values())):
            said += [f"{name}: {b}" for b in bad]
            if len(states) < 2:
                said.append(f"{name}: left out, {len(states)} saves in {folder}")
                continue
            rounds = ledger(states)
            if records:
                logged = [m for _, m in records[name].get("shop_money") or []]
                if logged != [r["entered"] for r in rounds if r["entered"] is not None]:
                    said.append(f"{name}: left out, {folder} isn't this run's (its shops' money isn't the log's)")
                    continue
            runs[name] = rounds
    return runs, said


def mean(xs):
    return sum(xs) / len(xs) if xs else float("nan")


def gap(a, b):
    """The difference of two sides' means and its 1.96 standard errors."""
    se = sum(statistics.variance(x) / len(x) if len(x) > 1 else 0 for x in (a, b)) ** 0.5
    return mean(a) - mean(b), 1.96 * se


def compare(one, two, names, to):
    """The two sides' money at the first shop of each ante, and the gap placed kind by kind."""
    won = [{n: windows(r, to) for n, r in side.items()} for side in (one, two)]
    for a in range(2, to + 1):
        at = [[w[a] for w in side.values() if a in w] for side in won]
        if not all(at):
            continue
        money = [[w[0] for w in side] for side in at]
        d, e = gap(money[0], money[1])
        print(f"\n== Entering Ante {a}'s first shop: {names[0]} ${mean(money[0]):.1f} (median ${statistics.median(money[0]):g}, "
              f"{len(at[0])} runs), {names[1]} ${mean(money[1]):.1f} (median ${statistics.median(money[1]):g}, {len(at[1])} runs), "
              f"gap {d:+.1f} \u00b1{e:.1f}")
        played = [[sum(1 for r in _until(side[n], a) if r["slot"]) for n in side if a in w[n]] for side, w in zip((one, two), won)]
        skips = [[w[2]["skips"] for w in side] for side in at]
        print(f"   blinds played {mean(played[0]):.2f} against {mean(played[1]):.2f}; skipped {mean(skips[0]):.2f} against {mean(skips[1]):.2f}")
        print(f"   {'since the start of the run':28}{names[0]:>10}{names[1]:>10}{'gap':>9}")
        for group, kinds in GROUPS.items():
            rows = [(group, kinds)] + ([(f"  {k}", [k]) for k in kinds] if len(kinds) > 1 else [])
            for name, ks in rows:
                xs = [[sum(w[1][k] for k in ks) for w in side] for side in at]
                if any(any(x) for x in xs):
                    d, e = gap(*xs)
                    print(f"   {name:28}{mean(xs[0]):>10.1f}{mean(xs[1]):>10.1f}{d:>+9.1f} \u00b1{e:.1f}")
        lost = [mean([w[1][RESOLD] for w in side]) for side in at]
        print(f"   ({RESOLD}: {lost[0]:+.1f} against {lost[1]:+.1f}, in the lines above already)")


def _until(rounds, ante):
    """The rounds up to the first shop of an ante."""
    out = []
    for r in rounds:
        out.append(r)
        if r["entered"] is None or r["ante"] >= ante:
            break
    return out


def flow_text(flows):
    return ", ".join(f"{k} {flows[k]:+g}" for k in KINDS if flows[k])


def by_round(sides, to):
    """One run, or two of a seed side by side: a line a round."""
    keys, at = [], []
    for rounds in sides.values():
        mine = {}
        ante = 1
        for r in rounds:
            k = (ante, SLOTS[r["slot"]]) if r["slot"] else (ante, 3)
            mine[k] = r
            ante = r["ante"]
        at.append(mine)
        keys += mine
    for k in sorted(set(keys)):
        if k[0] > to:
            break
        print(f"\n== Ante {k[0]}, " + (f"to the shop after the {list(SLOTS)[k[1]]} Blind" if k[1] < 3 else "the run's last shops and blind"))
        for name, mine in zip(sides, at):
            r = mine.get(k)
            if r is None:
                print(f"  {name}: -")
                continue
            start = "?" if r["from"] is None else f"${r['from']:g}"
            print(f"  {name}: {start} -> " + (f"${r['entered']:g}" if r["entered"] is not None else "the end") + f" | {flow_text(r['flows']) or 'nothing moved'}")


SLOTS = {"Small": 0, "Big": 1, "Boss": 2}


def as_json(runs):
    return {n: [{**r, "flows": dict(r["flows"])} for r in rounds] for n, rounds in runs.items()}


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("seed", nargs="?", help="the owner's run of this seed, round by round")
    ap.add_argument("--bot", help="a bot run's folder, beside the owner's run of the seed")
    ap.add_argument("--run", help="one run's folder, round by round")
    ap.add_argument("--bench", help="a batch's label (runs.jsonl), against the owner's runs")
    ap.add_argument("--against", help="with --bench: another batch in place of the owner's runs")
    ap.add_argument("--to", type=int, default=4, help="the last ante read (4)")
    ap.add_argument("--json", action="store_true", help="every run's rounds, as data")
    a = ap.parse_args()
    if a.bench:
        def batch(label):
            last = bench_folders(label)
            if not last:
                sys.exit(f"money_ledger: no run labelled {label}")
            return load({s: f for s, (_, f) in last.items()}, {s: r for s, (r, _) in last.items()})
        one, said = batch(a.bench)
        if a.against:
            two, more = batch(a.against)
            names = (a.bench.removeprefix("bench-gold-")[:9], a.against.removeprefix("bench-gold-")[-9:])
        else:
            two, more = load({d.name: d for d in sorted((DATA / "history").iterdir()) if d.is_dir()})
            names = ("the bot", "the owner")
        if a.json:
            print(json.dumps({names[0]: as_json(one), names[1]: as_json(two), "said": said + more}))
            return
        compare(one, two, names, a.to)
        late = [f"{n}: left out, its start isn't saved" for side in (one, two) for n, r in side.items() if r[0]["from"] is None]
        for line in said + more + late:
            print(f"!!! {line}")
        return
    folders = {"run": a.run} if a.run else {"owner": DATA / "history" / a.seed} if a.seed else sys.exit("money_ledger: a seed, --run or --bench")
    if a.bot:
        folders["bot"] = a.bot
    runs, said = load(folders)
    if a.json:
        print(json.dumps(as_json(runs)))
    else:
        by_round(runs, a.to)
    for line in said:
        print(f"!!! {line}")


if __name__ == "__main__":
    main()
