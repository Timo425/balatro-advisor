#!/usr/bin/env python3
"""Read-only benchmark data for the dashboard.

The canonical result series is ``bot/runs.jsonl`` plus ``bot-*/runs.jsonl``.  A
split's ``state.json`` and per-attempt files describe work still in flight.
Structured ``progress`` records are preferred; old ``-v`` stdout is an explicitly
labelled fallback.  Nothing here creates a directory or writes a batch file.
"""
import collections
import copy
import json
import math
import os
import pathlib
import re
import time

HOME = pathlib.Path.home()
DATA = pathlib.Path(os.environ.get("XDG_DATA_HOME") or HOME / ".local/share") / "balatro-advisor"
# The benchmarks, each its seeds and the deck every seed is played on (BalatroBot's names). The first is today's:
# three seeds a deck, in the game's deck order (BAVALL01-03 Red Deck). BAVANG01-25 on Anaglyph Deck was the one
# before it (to 412d099); a batch belongs to one of them, and their rows never mix.
DECKS = ("RED", "BLUE", "YELLOW", "GREEN", "BLACK", "MAGIC", "NEBULA", "GHOST", "ABANDONED", "CHECKERED", "ZODIAC",
         "PAINTED", "ANAGLYPH", "PLASMA", "ERRATIC")
BENCHES = {"15 decks": {f"BAVALL{i + 1:02d}": DECKS[i // 3] for i in range(45)},
           "Anaglyph Deck": {f"BAVANG{i:02d}": "ANAGLYPH" for i in range(1, 26)}}
BENCH_PREFIXES = ("bench-gold-", "llm-gold-")
MAX_ANTE = 8
PROGRESS_VERSION = 1
SLOTS = {"small": 0, "big": 1, "boss": 2}
_COMPARISON_BREAKS = ((None, "2026-11-01"), ("4a06dd3", "2026-11-02"), ("1c91aa0", "2026-12-07"))
_CACHE = {}


def bench_of(seeds):
    """The name of the benchmark these seeds are from (the first that is in one), None when none is."""
    return next((name for seed in seeds for name, bench in BENCHES.items() if seed in bench), None)


def bench_seeds(seeds=()):
    """{seed: deck} of the whole benchmark these seeds are from; today's when they are from none."""
    return BENCHES[bench_of(seeds) or next(iter(BENCHES))]


def bench_error(seeds):
    """Why these seeds are no benchmark batch, None when they are: all of one benchmark."""
    if set(seeds) <= set(bench_seeds(seeds)):
        return None
    return "only seeds of one benchmark: " + " or ".join(f"{min(b)}-{max(b)[-2:]} ({name})" for name, b in BENCHES.items())


def _read_jsonl(path):
    """(records, problems), cached by file identity; a partial tail is tolerated."""
    path = pathlib.Path(path)
    try:
        stat = path.stat()
    except OSError:
        return [], []
    key = (str(path.resolve()), stat.st_mtime_ns, stat.st_size)
    if key in _CACHE:
        return _CACHE[key]
    records, problems = [], []
    try:
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    except OSError as e:
        return [], [{"path": str(path), "error": str(e)}]
    for number, line in enumerate(lines, 1):
        text = line.strip()
        if not text or re.fullmatch(r"probe-\d+", text):
            continue
        try:
            record = json.loads(text)
            if not isinstance(record, dict):
                raise ValueError("not an object")
            records.append(record)
        except (ValueError, TypeError) as e:
            problems.append({"path": str(path), "line": number, "error": str(e),
                             "tail": number == len(lines)})
    # Bound the cache: a long-lived dashboard must not retain every old file version.
    if len(_CACHE) > 256:
        _CACHE.pop(next(iter(_CACHE)))
    _CACHE[key] = (records, problems)
    return records, problems


def read_jsonl(path):
    return _read_jsonl(path)[0]


def read_problems(path):
    return _read_jsonl(path)[1]


def read_json(path):
    try:
        value = json.loads(pathlib.Path(path).read_text(encoding="utf-8", errors="replace"))
        return value if isinstance(value, dict) else None
    except (OSError, ValueError, TypeError):
        return None


def _local_record(record, source):
    source = pathlib.Path(source)
    raw = record.get("states")
    name = pathlib.PurePosixPath(str(raw or "none")).name
    local = source.parent / "shops" / name if raw else None
    return {**record, "_source": str(source), "_machine": "pc" if source.parent.name == "bot" else source.parent.name.removeprefix("bot-"),
            "_folder": str(local) if local else None}


def machine_records(data_dir=DATA, directory=None):
    """Canonical records with their kept folder resolved on this machine."""
    data_dir = pathlib.Path(data_dir)
    paths = [pathlib.Path(directory) / "runs.jsonl"] if directory else [
        data_dir / "bot/runs.jsonl", *sorted(data_dir.glob("bot-*/runs.jsonl"))]
    records = [_local_record(record, path) for path in paths if path.is_file() for record in read_jsonl(path)]
    if directory:
        for record in records:
            record["_machine"] = "pc"
    return records


def select_series(records, label, seeds=None):
    """The latest non-void record per seed under one exact label."""
    chosen = {}
    order = {seed: i for i, seed in enumerate(seeds or [])}
    for index, record in enumerate(records):
        if record.get("label") != label or record.get("void") or not record.get("seed"):
            continue
        seed = record["seed"]
        if seeds is not None and seed not in order:
            continue
        candidate = (record.get("time") or 0, index)
        if seed not in chosen or candidate >= chosen[seed][0]:
            chosen[seed] = (candidate, record)
    return {seed: record for seed, (_, record) in chosen.items()}


def batch_handoff(label, data_dir=DATA):
    """Both runners report on the whole label, even when this invocation played only its last seed."""
    state = read_json(pathlib.Path(data_dir) / "split" / label / "state.json") or {}
    records = [r for r in machine_records(data_dir) if r.get("label") == label]
    seeds = bench_seeds([t["seed"] for t in state.get("tasks", [])] + [r.get("seed") for r in records])
    records = [r for r in records if r.get("seed") in seeds]
    chosen = select_series(records, label, seeds)
    # A lost attempt may have no result. A local replay may have no split task.
    attempts = collections.Counter(r["seed"] for r in records)
    retries = {s for s, n in attempts.items() if n > 1}
    for task in state.get("tasks", []):
        seed, tries = task["seed"], task.get("tries", 0)
        if tries > 1 or (tries and task.get("state") != "done" and seed in chosen):
            retries.add(seed)
    if retries:
        yield "check retries against the latest non-void results: " + ", ".join(sorted(retries))

    issues = []
    for seed in seeds:
        run = chosen.get(seed)
        if not run:
            issues.append(f"{seed} missing")
        elif run.get("deck") != seeds[seed]:
            issues.append(f"{seed} played on {run.get('deck')}, not {seeds[seed]}")
        elif run.get("ended") not in ("won", "game over"):
            issues.append(f"{seed} {run.get('ended') or 'unfinished'}")
        elif any("analysis timed out" in line for line in run.get("log") or []):
            issues.append(f"{seed} timed out")
    if issues:
        yield f"{label} incomplete: " + ", ".join(issues)
        return
    yield f"{label}: {len(chosen)} canonical results, {sum(r['ended'] == 'won' for r in chosen.values())} won"
    yield "then: after checking retries, update README (tools/bench_image.py) and the vault row (tools/status.py --bench)"
    yield ('then: start one fresh analysis thread for this batch if none exists '
           '(docs/development.md, "What a full batch teaches"). Keep leads out of its prompt.')


def series_labels(records):
    labels = collections.defaultdict(list)
    for record in records:
        label = record.get("label") or ""
        if label.startswith(BENCH_PREFIXES) and not record.get("void"):
            labels[label].append(record)
    return labels


def _settings(records, state=None):
    first = next((r for r in records if not r.get("void")), {})
    args = (state or {}).get("args") or []
    def arg(name, default=None):
        for i, value in enumerate(args):
            if value == name and i + 1 < len(args):
                return args[i + 1]
            if value.startswith(name + "="):
                return value.split("=", 1)[1]
        return default
    agent = first.get("agent") or {}
    if not agent and arg("--agent-model"):  # a batch whose first seed is still being played
        agent = {"model": arg("--agent-model"), "thinking": arg("--agent-thinking"), "cli": arg("--agent-cli", "vibe")}
    bench = bench_of([r.get("seed") for r in records] + [t.get("seed") for t in (state or {}).get("tasks") or []])
    several = bench and len(set(BENCHES[bench].values())) > 1  # its deck goes by the seed
    return {
        "deck": bench if several else first.get("deck") or arg("--deck", "ANAGLYPH" if "--bench" in args else "RED"),
        "stake": first.get("stake") or arg("--stake", "GOLD" if "--bench" in args else "WHITE"),
        "sims": first.get("sims") or int(arg("--sims", 100) or 100),
        "advisor_seed": first.get("advisor_seed", int(arg("--advisor-seed", 42) or 42)),
        "budget": first.get("budget") or arg("--budget"),
        "never_skip": bool(first.get("never_skip") or "--never-skip" in args),
        "deadline_s": first.get("deadline_s") if first.get("deadline_s") is not None else (float(arg("--deadline")) if arg("--deadline") else None),
        "model": agent.get("model"), "thinking": agent.get("thinking"),
        "cli": agent.get("cli", "vibe" if agent else None), "view": agent.get("view"),
    }


def _public_description(label, records, state=None):
    settings = _settings(records, state)
    kind = "llm" if label.startswith("llm-gold-") or any(r.get("strategy") == "agent" or r.get("agent") for r in records) else "bot"
    commits = sorted({str(r.get("commit") or "") for r in records if r.get("commit")})
    return {
        "label": label, "kind": kind,
        "commit": (state or {}).get("commit") or (commits[-1] if commits else None),
        "model": settings["model"], "thinking": settings["thinking"],
        "cli": settings["cli"], "view": settings["view"],
        "deck": settings["deck"], "stake": settings["stake"],
        "seeds": sorted({r["seed"] for r in records if r.get("seed")}),
        "max_ante": MAX_ANTE,
    }


def compatibility(current, baseline, current_state=None, baseline_state=None):
    """Reasons two series should not be compared apples-to-apples."""
    a = _settings(current, current_state)
    b = _settings(baseline, baseline_state)
    reasons = []
    for key, label in (("deck", "deck"), ("stake", "stake"), ("sims", "simulations"),
                       ("advisor_seed", "advisor seed"), ("budget", "budget"),
                       ("never_skip", "never-skip"), ("deadline_s", "deadline")):
        if a.get(key) != b.get(key):
            reasons.append(f"{label}: {a.get(key)!r} vs {b.get(key)!r}")
    for record in baseline:
        commit = str(record.get("commit") or "")
        timestamp = record.get("time")
        for prefix, date in _COMPARISON_BREAKS:
            try:
                broken_before = time.mktime(time.strptime(date, "%Y-%m-%d"))
            except (ValueError, OverflowError):
                continue
            old_record = isinstance(timestamp, (int, float)) and not isinstance(timestamp, bool) and 0 < timestamp < broken_before
            if old_record or (prefix and commit.startswith(prefix)):
                reasons.append(f"{commit or 'a record'} predates the {date} comparison break")
    return list(dict.fromkeys(reasons))


# Words of a model id that name its maker or its thinking level rather than the model itself.
_MAKERS = {"claude", "mistral", "gemini", "gpt", "openai", "deepseek", "zai", "google", "anthropic"}
_LEVELS = {"none", "low", "medium", "high", "xhigh", "max"}


def _version(model):
    return ".".join(re.findall(r"(?<![a-z\d])v?(\d{1,2})(?!\d)", str(model or "").lower()))


def short_name(model):
    """What a player would call the model: "Nano" for mistral-5-0-nano, "Sonnet" for claude-sonnet-5-5."""
    words = [w for w in re.split(r"[^a-z0-9.]+", str(model or "").lower()) if w]
    core = [w for w in words if w not in _MAKERS and w not in _LEVELS and not re.fullmatch(r"v?[\d.]+", w)]
    if not core:
        core = [w for w in words if w in _MAKERS][:1] + ([_version(model)] if _version(model) else [])
    return " ".join(w.upper() if w in ("glm", "gpt") else w.capitalize() for w in core) or "LLM"


def _run_identity(label, rows, state=None):
    """What tells one saved run from another, beyond its short name."""
    about = _public_description(label, rows, state)
    model = str(about["model"] or "")
    maker = next((w for w in re.split(r"[^a-z]+", model.lower()) if w in _MAKERS), None)
    latest = max(rows, key=lambda r: r.get("time") or 0, default={})
    commit = str(latest.get("commit") or about["commit"] or "")[:7]
    return {"label": label, "kind": about["kind"], "model": about["model"], "thinking": about["thinking"],
            "view": about["view"], "cli": about["cli"], "commit": commit or None,
            "maker": maker.capitalize() if maker else None, "version": _version(model) or None,
            "name": short_name(model) if about["kind"] == "llm" else "Bot"}


def _tell_apart(runs, current):
    """Two runs with one short name each say what they differ in; the batch on show keeps its own."""
    for field in ("maker", "version", "thinking", "view", "cli", "commit"):
        groups = collections.defaultdict(list)
        for run in runs:
            groups[run["name"]].append(run)
        for name, group in groups.items():
            values = [run[field] for run in group] + ([current[field]] if current["name"] == name else [])
            if len(values) > 1 and len(set(values)) > 1:
                for run in group:
                    run["name"] = f"{name} {run[field]}" if run[field] else name


def completed_runs(current_records, all_records, current_label, seeds, explicit=None, state=None):
    """(runs, warnings): the finished runs this batch can be compared with, the one shown first in front.

    One run a kind of player, the newest that finished the whole bench under the same settings: the bot, and
    each model at each setting. An explicit label always counts and comes first."""
    if (explicit and explicit.lower() == "none") or not seeds:
        return [], []
    warnings, newest, whole = [], {}, set(bench_seeds(seeds)) | set(seeds)
    for label in series_labels(all_records):
        selected = select_series(all_records, label, seeds)
        rows = list(selected.values())
        # a batch that has played few seeds yet, or a pilot, is no reason to call another part-played run finished
        if (label in (current_label, explicit) or not whole <= set(select_series(all_records, label))
                or compatibility(current_records, rows, state)):
            continue
        # a setting this batch has too makes a run no standard one: it is compared only when named
        if any(r.get("budget") or r.get("never_skip") or r.get("deadline_s") for r in rows):
            continue
        run = {**_run_identity(label, rows), "records": selected}
        rank = max(r.get("time") or 0 for r in rows), label
        player = run["kind"], run["model"], run["thinking"], run["view"], run["cli"]
        if player not in newest or rank > newest[player][0]:
            newest[player] = rank, run
    ordered = sorted(newest.values(), key=lambda item: (item[1]["kind"] == "bot", item[0]), reverse=True)
    runs = [run for _, run in ordered]
    if explicit:
        selected = select_series(all_records, explicit, seeds)
        if selected:
            rows = list(selected.values())
            runs.insert(0, {**_run_identity(explicit, rows), "records": selected})
            warnings = [f"{explicit}: {reason}" for reason in compatibility(current_records, rows, state)]
            if set(selected) != set(seeds):
                warnings.append(f"{explicit} is incomplete: {len(selected)} of these {len(seeds)} seeds")
        else:
            warnings.append(f"{explicit}: no saved runs of these seeds")
    if not runs and not warnings:
        warnings.append("no finished run on disk to compare with")
    current = _run_identity(current_label, current_records, state)
    if current["kind"] == "bot":
        current["name"] = "New"
    _tell_apart(runs, current)
    return runs, warnings


def _number(value):
    return value if isinstance(value, (int, float)) and not isinstance(value, bool) else None


def _mtime(path):
    if not path:
        return None
    try:
        return pathlib.Path(path).stat().st_mtime
    except OSError:
        return None


def _first_timestamp(*values):
    for value in values:
        number = _number(value)
        if number is not None and number > 0:
            return float(number)
    return None


def _event_time(timestamp):
    return time.strftime("%m-%d %H:%M", time.localtime(timestamp))


def _win(value):
    number = _number(value)
    if number is not None:
        return max(0.0, min(1.0, float(number)))
    if isinstance(value, str):
        try:
            return max(0.0, min(1.0, float(value.strip().rstrip("%")) / (100 if value.strip().endswith("%") else 1)))
        except ValueError:
            pass
    return None


def blind_slot(record):
    raw = record.get("slot")
    if isinstance(raw, int) and not isinstance(raw, bool):
        return raw if 0 <= raw <= 2 else None
    if "slot" in record and raw is None:
        return None
    text = str(raw or record.get("blind") or "").lower()
    for name, index in SLOTS.items():
        if name in text:
            return index
    round_number = record.get("round") or record.get("round_num")
    return (int(round_number) - 1) % 3 if isinstance(round_number, int) and round_number > 0 else 0


def normalize_progress(records):
    """Versioned points on a fixed 24-blind scale, with an honest metric name."""
    clean, unpositioned = [], 0
    for action_index, record in enumerate(records or []):
        if not isinstance(record, dict):
            continue
        try:
            ante = int(record.get("ante") or record.get("ante_num"))
        except (TypeError, ValueError):
            continue
        if not 1 <= ante <= MAX_ANTE:
            continue
        slot = blind_slot(record)
        if slot is None:
            unpositioned += 1
            continue
        score, target = _number(record.get("score")), _number(record.get("target"))
        win = _win(record.get("win", record.get("p_win")))
        ratio = score / target if score is not None and target and target > 0 else None
        clean.append({**record, "ante": ante, "slot": slot, "blind_index": (ante - 1) * 3 + slot,
                      "action_index": record.get("action_index", action_index),
                      "score": score, "target": target, "win": win, "ratio": ratio})
    groups = collections.defaultdict(list)
    for point in clean:
        groups[point["blind_index"]].append(point)
    out = []
    for index, points in groups.items():
        for i, point in enumerate(points):
            fraction = (i + 0.5) / len(points)
            out.append({**point, "fraction": fraction, "x": index + fraction})
    out.sort(key=lambda p: (p["x"], p.get("time") or 0))
    metric = "advisor win chance" if any(p["win"] is not None for p in out) else "projected score / target" if any(p["ratio"] is not None for p in out) else None
    for point in out:
        point["value"] = point["win"] if metric == "advisor win chance" else point["ratio"] if metric else None
    return {"points": out, "metric": metric, "covered": sum(p["value"] is not None for p in out),
            "unpositioned": unpositioned}


_VERBOSE = re.compile(
    r"^\s*ante\s+(\d+)\s+(.+?):\s*([\d.]+)/([\d.]+)\s+·\s+hands\s+(\d+)\s+discards\s+(\d+)\s+·\s+"
    r"(.*?)\s+\((.*?)\s+([\d.]+),\s+win\s+([^)]+)\)\s*$")
_RUN_LINE = re.compile(
    r"^\s*run\s+\d+:\s+(?:ante\s+(?P<ante>\d+)(?P<won>\s+WON)?|restarted after Ante 1)"
    r"\s+·\s+(?P<minutes>[\d.]+)\s+min\s+·\s*(?P<jokers>.*)$")
_CASH_LINE = re.compile(r"^\s*cash out\s+\$(?P<money>-?\d+)")
_WAIT_LINE = re.compile(r"^\s*AGENT WAITS: (?P<why>.*), until (?P<until>\d\d:\d\d)\s*$")
_WAIT_EVERY_MIN = 10  # agent_play._wait says so again this often
# A seed on this PC with nothing new in its files for this long is reported. The longest normal silence between
# two decisions was 15 minutes over 2,186 (to 2026-12-25). An analysis says nothing until it ends, and a rare one
# takes longer (botrun allows 90 minutes), so it is a warning; bench_split itself gives a run up after 100.
QUIET_S = 20 * 60
_LEGACY_CACHE = {}


def _legacy_slot(blind):
    """Verbose logs name Small/Big explicitly; every other blind name is a boss."""
    text = str(blind or "").lower()
    if "small" in text:
        return 0
    if "big" in text:
        return 1
    return 2


def _empty_legacy_status():
    return {"ante": None, "blind": None, "slot": None, "phase": "starting", "money": None,
            "score": None, "target": None, "hands": None, "discards": None, "jokers": [],
            "minutes": None, "won": None}


def _empty_legacy_parse():
    normalized = {"points": [], "metric": None, "covered": 0, "unpositioned": 0,
                  "source": "legacy-verbose", "lines": 0}
    return normalized, [], {"status": _empty_legacy_status(), "decisions": [], "points": [], "pauses": []}


def _parse_legacy(path):
    """Parse old verbose stdout once, including status and log-ordered decisions."""
    path = pathlib.Path(path)
    try:
        stat = path.stat()
    except OSError:
        return _empty_legacy_parse()
    key = (str(path.resolve()), stat.st_mtime_ns, stat.st_size)
    if key in _LEGACY_CACHE:
        return _LEGACY_CACHE[key]
    try:
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    except OSError:
        return _empty_legacy_parse()
    records, decisions, anomalies, pauses = [], [], [], []
    status = _empty_legacy_status()
    for line_number, line in enumerate(lines, 1):
        wait = _WAIT_LINE.match(line)
        if wait:
            last = pauses[-1] if pauses else None
            if last and last["open"] and (last["why"], last["until"]) == wait.groups():
                last["lines"] += 1
            else:
                pauses.append({**wait.groupdict(), "lines": 1, "open": True})
            continue
        if pauses and line.strip():
            pauses[-1]["open"] = False  # the run went on
        match = _VERBOSE.match(line)
        if match:
            ante, blind, chips, target, hands, discards, move, hand, score, win = match.groups()
            ante_number, slot = int(ante), _legacy_slot(blind)
            action = re.search(r"\b(play|discard)\b", move)
            point = {"v": 1, "ante": ante_number, "blind": blind, "slot": slot,
                     "chips": float(chips), "target": float(target), "hands": int(hands),
                     "discards": int(discards), "action": action.group(1) if action else "move",
                     "hand": hand, "score": float(score), "win": _win(win),
                     "line": line_number, "action_index": len(records)}
            records.append(point)
            status.update(ante=ante_number, blind=blind, slot=slot, phase="blind",
                          score=float(chips), target=float(target), hands=int(hands), discards=int(discards))
        else:
            decision = parse_agent_line(line)
            if decision:
                decision.update(line=line_number, index=len(decisions))
                decisions.append(decision)
                status.update(ante=decision["ante"], money=decision["money"],
                              phase="blind select" if decision["screen"] == "blind" else decision["screen"])
            else:
                cash = _CASH_LINE.match(line)
                ending = _RUN_LINE.match(line)
                if cash:
                    status.update(money=int(cash.group("money")), phase="cash out")
                elif ending:
                    ante = ending.group("ante")
                    status.update(minutes=float(ending.group("minutes")), phase="ended",
                                  jokers=[joker.strip() for joker in ending.group("jokers").split(",") if joker.strip()],
                                  won=bool(ending.group("won")) if ante else None)
                    if ante:
                        status["ante"] = int(ante)
        if re.search(r"error|timed out|!!!|session didn't start|not followed", line, re.I):
            anomalies.append(line.strip()[:400])
    normalized = normalize_progress(records)
    normalized.update(source="legacy-verbose", lines=len(lines))
    for earlier in pauses[:-1]:
        earlier["open"] = False
    result = normalized, anomalies, {"status": status, "decisions": decisions, "points": records, "pauses": pauses}
    if len(_LEGACY_CACHE) > 128:
        _LEGACY_CACHE.pop(next(iter(_LEGACY_CACHE)))
    _LEGACY_CACHE[key] = result
    return result


def parse_legacy_log(path):
    """The old print-only win line; action logs are deliberately not accepted."""
    normalized, anomalies, _ = _parse_legacy(path)
    return copy.deepcopy(normalized), copy.deepcopy(anomalies)


def legacy_details(path):
    """Status and decision positions from the same legacy parse, without private agent turns."""
    return copy.deepcopy(_parse_legacy(path)[2])


def _clock_near(clock, moment, ahead):
    """The time "HH:MM" stands for: its first occurrence from `moment` on, or its last one up to it."""
    hour, minute = map(int, clock.split(":"))
    day = time.localtime(moment)
    found = [time.mktime((day.tm_year, day.tm_mon, day.tm_mday + shift, hour, minute, 0, 0, 0, -1)) for shift in (-1, 0, 1)]
    # a minute's leeway: the log's "until" leaves the seconds out
    return min(t for t in found if t >= moment - 60) if ahead else max(t for t in found if t <= moment + 60)


def pauses_for(record, now):
    """The waits for the plan's limit in this attempt's log, oldest first, with when each ends or ended.

    `waiting`: it is waiting now, its last word fresh; `cut`: that word was a wait it never came back from. A rented
    machine's clock may run in another time zone, so its waits have a length but no time (`ends` None)."""
    moment = _mtime(record.get("_log"))
    if moment is None:
        return []
    out = []
    here = (record.get("_worker") or "pc") == "pc"
    for pause in reversed(_parse_legacy(record["_log"])[2]["pauses"]):
        if not here:
            out.append({"why": pause["why"], "until": None, "ends": None, "waiting": False, "cut": pause["open"],
                        "minutes": _WAIT_EVERY_MIN * pause["lines"] - _WAIT_EVERY_MIN // 2, "began": None})
            continue
        ends = _clock_near(pause["until"], moment, pause["open"])
        waiting = bool(pause["open"] and record.get("_live") and now < ends and now - moment <= QUIET_S)
        cut = pause["open"] and not waiting and (now < ends or not record.get("_live"))
        if cut:
            ends = moment
        about = _WAIT_EVERY_MIN * pause["lines"] - _WAIT_EVERY_MIN // 2  # one line each ten minutes, so give or take five
        out.append({"why": pause["why"], "until": pause["until"], "ends": ends, "waiting": waiting, "cut": cut, "minutes": about,
                    "began": moment - (pause["lines"] - 1) * _WAIT_EVERY_MIN * 60 if waiting else ends - about * 60})
        moment = ends
    return out[::-1]


def quiet_seconds(record, now, pauses=()):
    """How long a seed played on this PC has written nothing, a wait for the limit left out; None if unknown."""
    folder = pathlib.Path(record["_folder"]) / "progress.jsonl" if record.get("_folder") else None
    times = [t for t in (_mtime(record.get("_log")), _mtime(folder), _mtime(agent_log_path(record))) if t is not None]
    if not times:
        return None
    return max(0.0, now - max(times + [pause["ends"] for pause in pauses if pause["ends"]]))


def progress_for(record):
    """Structured final/sidecar data first, then this attempt's verbose stdout."""
    if isinstance(record.get("progress"), list) and record["progress"]:
        normalized = normalize_progress(record["progress"])
        normalized["source"] = "structured"
        return normalized
    folder = record.get("_folder") or record.get("states_local")
    if folder:
        sidecar = pathlib.Path(folder) / "progress.jsonl"
        if sidecar.is_file():
            normalized = normalize_progress(read_jsonl(sidecar))
            normalized["source"] = "structured-sidecar"
            return normalized
    if record.get("_log"):
        return parse_legacy_log(record["_log"])[0]
    return {"points": [], "metric": None, "covered": 0, "unpositioned": 0, "source": "unavailable"}


def _ghost(progress):
    """One saved run's line, small enough to send several a seed: [x, win chance, score / target] a point.

    Which of the two is drawn depends on the lines shown together, so the page picks it."""
    def short(value):
        return round(value, 4) if value is not None else None
    points = [[short(p["x"]), short(p.get("win")), short(p.get("ratio"))] for p in progress.get("points") or []
              if p.get("win") is not None or p.get("ratio") is not None]
    return {"points": points, "metric": progress.get("metric"), "source": progress.get("source")}


def _same_run_record(left, right):
    """Whether a split summary and a canonical record describe the same attempt."""
    a_time, b_time = _number(left.get("time")), _number(right.get("time"))
    if a_time is not None and b_time is not None:
        return a_time == b_time
    for key in ("ante", "won"):
        if left.get(key) is not None and right.get(key) is not None and left.get(key) != right.get(key):
            return False
    a_minutes, b_minutes = _number(left.get("minutes")), _number(right.get("minutes"))
    return a_minutes is None or b_minutes is None or abs(a_minutes - b_minutes) <= 0.11


def _ending_match(record, status):
    """Match a canonical result to a verbose log's final `run ...` line."""
    if status.get("phase") != "ended":
        return 0
    score = 0
    ante, ending_ante = _number(record.get("ante")), _number(status.get("ante"))
    if ante is not None:
        if ending_ante != ante:
            return 0
        score += 4
    minutes, ending_minutes = _number(record.get("minutes")), _number(status.get("minutes"))
    if minutes is not None and ending_minutes is not None:
        if abs(minutes - ending_minutes) > 0.11:
            return 0
        score += 2
    won = record.get("won")
    if isinstance(won, bool) and isinstance(status.get("won"), bool):
        if won != status["won"]:
            return 0
        score += 1
    return score


def attach_saved_logs(records, data_dir=DATA):
    """Resolve exact-label split logs for saved records, including local retries.

    A split can retain an earlier failed remote attempt in state.json while the
    canonical series' latest record came from a later local replay.  Match the
    final run line instead of assuming the state's first task is the right log.
    """
    records = dict(records or {})
    split_root = pathlib.Path(data_dir) / "split"
    if not split_root.is_dir():
        return records
    splits = []
    for state_path in sorted(split_root.glob("*/state.json")):
        state = read_json(state_path)
        if state:
            splits.append((state_path.parent, state))
    for seed, original in records.items():
        if original.get("_log"):
            continue
        record = dict(original)
        best = None
        for split_dir, state in splits:
            if state.get("label") != record.get("label"):
                continue
            tasks = [task for task in state.get("tasks") or [] if task.get("seed") == seed]
            by_log = {f"{task.get('id')}.log": task for task in tasks if task.get("id")}
            candidates = {split_dir / name for name in by_log}
            candidates.update(path for path in split_dir.glob("*.log")
                              if path.name.startswith(f"{seed}."))
            for path in candidates:
                if not path.is_file():
                    continue
                task = by_log.get(path.name) or {}
                summary = read_json(split_dir / f"{task.get('id', 'none')}.json") if task else None
                if summary and _same_run_record(summary, record):
                    score = 100
                elif task.get("state") == "playing" and record.get("_live"):
                    score = 90
                else:
                    score = _ending_match(record, legacy_details(path)["status"])
                if not score:
                    continue
                try:
                    modified = path.stat().st_mtime
                except OSError:
                    continue
                record_time = _number(record.get("time"))
                proximity = -abs(modified - record_time) if record_time is not None else 0
                rank = (score, proximity, modified)
                if best is None or rank > best[0]:
                    best = rank, path
        if best:
            record["_log"] = str(best[1])
            records[seed] = record
    return records


_AGENT_LINE = re.compile(r"^\s*AGENT\s+(\w+)\s+a(\d+)\s+\$(-?\d+):\s*(.*?)\s{2}\[(.*?); advisor: (.*)\]\s*$")


def parse_agent_line(line):
    match = _AGENT_LINE.match(line)
    if not match:
        return None
    screen, ante, money, pick, mark, advisor = match.groups()
    return {"screen": screen, "ante": int(ante), "money": int(money), "pick": pick,
            "advisor": advisor, "override": mark == "override", "fallback": "FALLBACK" in mark}


def agent_log_path(record):
    """The kept folder's exact basename; never a glob that can select an earlier retry."""
    folder = record.get("_folder") or record.get("states_local")
    if not folder:
        return None
    folder = pathlib.Path(folder)
    return folder.parent.parent / "agent" / f"{folder.name}.jsonl"


def decisions_for(record):
    path = agent_log_path(record)
    records = read_jsonl(path) if path and path.is_file() else []
    if not records and record.get("_log"):
        try:
            lines = pathlib.Path(record["_log"]).read_text(encoding="utf-8", errors="replace").splitlines()
        except OSError:
            lines = []
        records = []
        for line_number, line in enumerate(lines, 1):
            decision = parse_agent_line(line)
            if decision:
                decision.update(line=line_number, index=len(records))
                records.append(decision)
    out, tools = [], []
    fields = ("time", "screen", "ante", "round", "money", "pick", "advisor", "fallback", "override", "line", "index")
    for raw in records:
        for turn in raw.get("turns") or []:
            tools.extend(str(tool)[:400] for tool in turn.get("tools") or [])
        if "moves" in raw:
            moves = raw.get("moves") or []
            pick, advisor = raw.get("pick"), raw.get("advisor")
            if not isinstance(pick, int) or not isinstance(advisor, int) or not (0 <= pick < len(moves) and 0 <= advisor < len(moves)):
                continue
            decision = {key: raw.get(key) for key in fields if key in raw}
            decision.update(pick=moves[pick], advisor=moves[advisor],
                            override=bool(raw.get("override") and not raw.get("fallback")))
        else:
            decision = {key: raw.get(key) for key in fields if key in raw}
        out.append(decision)
    return out, tools


def tool_events_for(record):
    """Tool strings with their own agent-record timestamps, never model replies."""
    path = agent_log_path(record)
    records = read_jsonl(path) if path and path.is_file() else []
    events = []
    for raw in records:
        for turn in raw.get("turns") or []:
            tools = turn.get("tools") or []
            if not isinstance(tools, list):
                continue
            for tool in tools:
                if not isinstance(tool, str):
                    continue
                events.append({"time": _first_timestamp(raw.get("time"), turn.get("time"), _mtime(path)),
                               "tool": tool[:400]})
    return events


def _tool_anomaly(seed, tool):
    text = re.sub(r"\s+", " ", str(tool)[:400]).strip()
    lower = text.lower()
    if "searching the web" in lower or "web_search" in lower or lower.startswith("search:"):
        query = re.search(r"Searching the web:\s*'([^']+)'", text, re.I)
        if not query:
            query = re.search(r'"query"\s*:\s*"([^"]+)"', text)
        if not query:
            query = re.search(r"'query'\s*:\s*'([^']+)'", text)
        detail = re.sub(r"\s+", " ", query.group(1)).strip()[:240] if query else "query not exposed"
        return "search", f"{seed} web search: {detail}"
    return "tool", f"{seed}: tool: {text}"


def _ordered_events(points, decisions):
    """Interleave points and decisions by log line, or by timestamp for structured data."""
    if not points or not decisions:
        return None
    if all(_number(item.get("line")) is not None for item in [*points, *decisions]):
        events = [(float(point["line"]), 0, index, point) for index, point in enumerate(points)]
        events.extend((float(decision["line"]), 1, index, decision) for index, decision in enumerate(decisions))
    elif all(_number(item.get("time")) is not None for item in [*points, *decisions]):
        events = [(float(point["time"]), 0, index, point) for index, point in enumerate(points)]
        events.extend((float(decision["time"]), 1, index, decision) for index, decision in enumerate(decisions))
    else:
        return None
    return sorted(events, key=lambda event: (event[0], event[1], event[2]))


def _decision_contexts(points, decisions):
    """Boundary after each decision and the last point before it, on the 24-blind scale."""
    events = _ordered_events(points, decisions)
    contexts = {}
    if events is None:
        for index, decision in enumerate(decisions):
            try:
                ante = max(1, min(MAX_ANTE, int(decision.get("ante") or 1)))
            except (TypeError, ValueError):
                ante = 1
            raw_slot = decision.get("slot")
            slot = raw_slot if isinstance(raw_slot, int) and not isinstance(raw_slot, bool) and 0 <= raw_slot <= 2 else None
            text = f"{decision.get('pick') or ''} {decision.get('advisor') or ''}".lower()
            if slot is None:
                slot = next((number for name, number in SLOTS.items() if name in text), None)
            if slot is None and decision.get("blind"):
                slot = _legacy_slot(decision["blind"])
            if slot is None:
                contexts[index] = None, None  # a global round counter is not a blind slot
                continue
            boundary = max(0, min(24, (ante - 1) * 3 + slot + 1))
            previous = next((point for point in reversed(points) if point["blind_index"] < boundary), None)
            contexts[index] = boundary, previous
        return contexts
    expected, previous = 0, None
    for _, kind, index, item in events:
        if kind == 0:
            expected = item["blind_index"] + 1
            previous = item
            continue
        decision = item
        try:
            ante = max(1, min(MAX_ANTE, int(decision.get("ante") or 1)))
        except (TypeError, ValueError):
            ante = 1
        ante_start = (ante - 1) * 3
        expected = max(expected, ante_start)
        text = f"{decision.get('pick') or ''} {decision.get('advisor') or ''}".lower()
        if "small blind" in text:
            target = ante_start
        elif "big blind" in text:
            target = ante_start + 1
        elif "boss blind" in text:
            target = ante_start + 2
        else:
            target = expected
        target = max(0, min(23, target))
        if decision.get("screen") == "blind":
            boundary = target
            expected = target + 1 if str(decision.get("pick") or "").lower().startswith("skip") else target
        else:
            boundary = expected
        contexts[index] = max(0, min(24, boundary)), previous
    return contexts


def _override_pins(points, decisions):
    """Whitelisted advisor → choice pins at log-derived blind boundaries."""
    contexts = _decision_contexts(points, decisions)
    pins = []
    fields = ("time", "screen", "ante", "round", "money", "pick", "advisor", "fallback", "override")
    blind_names = ("Small Blind", "Big Blind", "Boss Blind")
    for index, decision in enumerate(decisions):
        if not (decision.get("override") or decision.get("fallback")):
            continue
        boundary, previous = contexts.get(index, (None, None))
        pin = {key: decision.get(key) for key in fields if key in decision}
        if boundary is None:
            pin.update(boundary=None, after_ante=None, after_blind=None)
            pins.append(pin)
            continue
        after_slot = boundary - 1
        if previous and previous.get("blind_index") == after_slot:
            after_ante, after_blind = previous.get("ante"), previous.get("blind")
        elif after_slot >= 0:
            after_ante, after_blind = after_slot // 3 + 1, blind_names[after_slot % 3]
        else:
            after_ante = after_blind = None
        pin.update(boundary=boundary, after_ante=after_ante, after_blind=after_blind)
        pins.append(pin)
    return pins


def _run_status(record, task, progress, decisions, details):
    """The latest logged blind/status, with final summary fields taking precedence."""
    status = copy.deepcopy((details or {}).get("status") or _empty_legacy_status())
    points = (progress or {}).get("points") or []
    if status.get("phase") == "starting" and points:
        last = points[-1]
        chips = _number(last.get("chips"))
        status.update(ante=last.get("ante"), blind=last.get("blind"), slot=last.get("slot"),
                      phase="blind" if record.get("_live") or task.get("state") == "playing" else "ended",
                      score=chips if chips is not None else last.get("score"), target=last.get("target"),
                      hands=last.get("hands"), discards=last.get("discards"), money=last.get("money"))
    agent = record.get("agent") or {}
    status["decisions"] = agent.get("decisions", len(decisions) if decisions else None)
    status["overrides"] = agent.get("overrides", sum(bool(d.get("override")) for d in decisions))
    for key in ("won", "minutes"):
        value = record.get(key)
        if value is None:
            value = task.get(key)
        if value is not None:
            status[key] = value
    if record.get("jokers") or task.get("jokers"):
        status["jokers"] = record.get("jokers") or task.get("jokers")
    history = record.get("shop_money") or []
    if history and isinstance(history[-1], (list, tuple)) and len(history[-1]) >= 2:
        money = _number(history[-1][1])
        if money is not None:
            status["money"] = money
    if status.get("ante") is None:
        status["ante"] = record.get("ante") if record.get("ante") is not None else task.get("ante")
    finished = not record.get("_live") and task.get("state") not in ("playing", "waiting")
    if finished and status.get("phase") == "starting":
        status["phase"] = "ended"
    if status.get("won") is None:
        status["won"] = record.get("won") if record.get("won") is not None else task.get("won")
    return status


def _played_blinds(points):
    played = {}
    for point in points or []:
        played.setdefault(point["blind_index"], point)
    return played


def _blind_progress(points, status, state, ante, won):
    """Small/Big/Boss completion, active blind, and ending blind on the fixed scale."""
    played = _played_blinds(points)
    won = bool(won) or state == "won"
    finished = state in ("won", "lost", "failed")
    blind_names = ("Small Blind", "Big Blind", "Boss Blind")
    if won:
        frontier = 23
    elif finished:
        final_ante, slot = ante or status.get("ante"), status.get("slot")
        if final_ante is not None and slot is not None:
            frontier = (int(final_ante) - 1) * 3 + int(slot)
        else:
            frontier = max(played, default=-1)
    else:
        frontier = max(played, default=-1)
    frontier = max(-1, min(23, frontier))
    slots = {}
    for slot in range(frontier + 1):
        point = played.get(slot)
        blind = point.get("blind") if point else blind_names[slot % 3]
        if won:
            blind_state = "won" if slot == 23 else ("done" if point else "skipped")
        elif finished and slot == frontier:
            blind_state = "died"
        elif state == "live" and slot == frontier and status.get("phase") == "blind":
            blind_state = "active"
        elif point:
            blind_state = "done"
        else:
            blind_state = "skipped"
        slots[str(slot)] = {"state": blind_state, "blind": blind}
    if state == "live" and (frontier < 0 or status.get("phase") != "blind"):
        next_slot = frontier + 1
        if next_slot < 24:
            slots[str(next_slot)] = {"state": "active", "blind": blind_names[next_slot % 3], "next": True}
    return {"slots": slots, "frontier": frontier, "won": won}


def _ending_mark(points, status, ante, won):
    """A saved run's ending-blind tick, using its own log rather than the current run."""
    played = _played_blinds(points)
    blind_names = ("Small Blind", "Big Blind", "Boss Blind")
    if won:
        slot, offset = 23, 1.0
        point = played.get(slot)
        blind = point.get("blind") if point else status.get("blind") or blind_names[slot % 3]
    else:
        offset = 0.5
        final_ante, blind_slot_number = ante or status.get("ante"), status.get("slot")
        blind = status.get("blind")
        if final_ante is not None and blind_slot_number is not None:
            slot = (int(final_ante) - 1) * 3 + int(blind_slot_number)
        elif played:
            slot = max(played)
            blind = played[slot].get("blind")
        else:
            slot = (int(final_ante or 1) - 1) * 3 + 2
            blind = blind_names[slot % 3]
        slot = max(0, min(23, slot))
    return {"slot": slot, "offset": offset, "ante": slot // 3 + 1,
            "blind": blind or blind_names[slot % 3], "won": bool(won)}


def _natural_key(value):
    return tuple((0, int(part)) if part.isdigit() else (1, part)
                 for part in re.split(r"(\d+)", str(value or "")) if part)


def _worker_name(worker, state):
    if worker == "pc":
        return "This PC"
    if worker in (state.get("machines") or {}) or re.fullmatch(r"[A-Za-z]", str(worker)):
        return f"Colab {worker}"
    return f"Worker {worker}"


def _lane_name(worker, state):
    """The worker's name with its machine's kind, as the split's log says it: `Colab a (cpu)`. The machine it has now, else the last it played on."""
    machine = (state.get("machines") or {}).get(worker) or {}
    if machine.get("kind"):
        return f"{_worker_name(worker, state)} ({machine['kind']})"
    played = [t for t in state.get("tasks") or [] if str(t.get("where") or "").startswith(f"Colab {worker} (")]
    return max(played, key=lambda t: t.get("started") or 0)["where"] if played else _worker_name(worker, state)


def _cell_key(task, pilot):
    return f"{task['seed']}@{task.get('on') or task.get('slot') or '?'}" if pilot else task["seed"]


def _task_record(task, split_dir, canonical, records=(), label=None):
    summary = read_json(split_dir / f"{task.get('id', 'none')}.json")
    record = summary
    if record is None and task.get("state") not in ("playing", "waiting", "failed"):
        candidates = [r for r in records if r.get("label") == label and r.get("seed") == task["seed"] and not r.get("void")]
        if task.get("folder"):
            name = pathlib.PurePosixPath(str(task["folder"])).name
            exact = [r for r in candidates if pathlib.PurePosixPath(str(r.get("states") or r.get("_folder") or "")).name == name]
            candidates = exact
        record = max(candidates, key=lambda r: r.get("time") or 0, default=None)
        if record is None and not task.get("folder"):
            record = canonical.get(task["seed"])
    record = dict(record or {"seed": task["seed"]})
    record.update(_task=task, _worker=task.get("on") or task.get("slot") or "?",
                  _folder=task.get("folder") or record.get("_folder"),
                  _log=str(split_dir / f"{task['id']}.log") if task.get("id") and (split_dir / f"{task['id']}.log").is_file() else None,
                  _live=task.get("state") == "playing")
    return record


def load_split(split_dir, data_dir=DATA):
    split_dir = pathlib.Path(split_dir)
    state = read_json(split_dir / "state.json") or {}
    label = state.get("label") or split_dir.name
    records = machine_records(data_dir)
    canonical = select_series(records, label)
    cells = []
    for task in state.get("tasks") or []:
        record = _task_record(task, split_dir, canonical, records, label)
        cells.append((_cell_key(task, bool(state.get("pilot"))), task, record))
    for seed, record in canonical.items():
        if not any(task.get("seed") == seed for _, task, _ in cells):
            task = {"seed": seed, "state": "done", "on": record.get("_machine"), "folder": record.get("_folder")}
            cells.append((seed, task, {**record, "_task": task, "_worker": record.get("_machine"), "_live": False}))
    active = any(t.get("state") in ("waiting", "playing") for t in state.get("tasks") or []) or any(state.get("machines", {}).values())
    return {"label": label, "state": state, "records": list(canonical.values()), "cells": cells,
            "active": active, "pilot": bool(state.get("pilot")), "split_dir": split_dir,
            "usage_dir": split_dir, "all_records": records}


def load_canonical(label, data_dir=DATA, directory=None):
    records = machine_records(data_dir, directory)
    all_records = machine_records(data_dir) if directory else records
    if directory:
        current_sources = {r.get("_source") for r in records}
        all_records = records + [r for r in all_records if r.get("_source") not in current_sources]
    selected = select_series(records, label)
    cells = []
    for seed, record in selected.items():
        task = {"seed": seed, "state": "done", "on": record.get("_machine"), "folder": record.get("_folder")}
        cells.append((seed, task, {**record, "_task": task, "_worker": record.get("_machine"), "_live": False}))
    # A directly running local batch has no split state.  Its new sidecars expose
    # the exact seed and label, so only unfinished kept folders become live cells.
    if directory:
        root = pathlib.Path(directory)
        finished = {pathlib.PurePosixPath(str(r.get("_folder") or "")).name for r in selected.values()}
        live = {}
        for sidecar in root.glob("shops/*/progress.jsonl"):
            points = read_jsonl(sidecar)
            if not points or any(p.get("label") != label for p in points):
                continue
            seed = next((p.get("seed") for p in points if p.get("seed")), None)
            if not seed or sidecar.parent.name in finished:
                continue
            record = {"seed": seed, "label": label, "states": str(sidecar.parent), "_folder": str(sidecar.parent),
                      "_worker": "pc", "_live": True, "_task": {"seed": seed, "state": "playing", "on": "pc"}}
            live[seed] = (seed, record["_task"], record)
        cells.extend(live.values())
    return {"label": label, "state": {}, "records": list(selected.values()), "cells": cells,
            "active": any(record.get("_live") for _, _, record in cells), "pilot": False,
            "split_dir": None, "usage_dir": pathlib.Path(directory) if directory else None,
            "all_records": all_records}


def load_source(source, data_dir=DATA):
    if source.get("type") == "split":
        return load_split(source["path"], data_dir)
    return load_canonical(source["label"], data_dir, source.get("directory"))


def _state(record, task):
    if task.get("state") == "waiting":
        return "queued"
    if task.get("state") == "failed":
        return "failed"
    if record.get("_live") or task.get("state") == "playing":
        return "live"
    if record.get("void"):
        return "failed"
    return "won" if record.get("won") else "lost" if record.get("ante") is not None else "queued"


def _comparison_detail(record, other):
    """Who did better on one seed ("current", "other" or "tie") and in what: a win first, then the deeper Ante."""
    if not other or record.get("won") is None or other.get("won") is None:
        return None, None
    if bool(record.get("won")) != bool(other.get("won")):
        return ("current" if record.get("won") else "other"), "W"
    if record.get("won"):
        return "tie", "tie"
    a, b = record.get("ante"), other.get("ante")
    if (a or 0) > (b or 0):
        return "current", "deeper"
    if (b or 0) > (a or 0):
        return "other", "deeper"
    return "tie", "tie"


def _public_record(record):
    return {key: record.get(key) for key in ("time", "won", "ante", "minutes", "ended", "errors", "jokers", "shop_money", "not_followed", "agent")
            if key in record}


def _colab_usage_records(directory):
    """Valid account samples in append order; missing and corrupt optional data stay quiet."""
    if not directory:
        return []
    records = []
    for raw in read_jsonl(pathlib.Path(directory) / "colab_usage.jsonl"):
        balance = _number(raw.get("balance"))
        if balance is None or not math.isfinite(balance):
            continue
        rate = _number(raw.get("rate_per_hr"))
        if rate is not None and (not math.isfinite(rate) or rate < 0):
            rate = None
        active = _number(raw.get("active_assignments"))
        if active is not None and (not math.isfinite(active) or active < 0 or int(active) != active):
            active = None
        timestamp = _number(raw.get("ts"))
        records.append({"ts": float(timestamp) if timestamp is not None and math.isfinite(timestamp) else None,
                        "balance": float(balance),
                        "rate_per_hr": float(rate) if rate is not None else None,
                        "active_assignments": int(active) if active is not None else None})
    return records


def _colab_usage_card(directory):
    records = _colab_usage_records(directory)
    if not records:
        return None
    first, latest = records[0], records[-1]
    delta = max(0.0, first["balance"] - latest["balance"])
    topped_up = any(later["balance"] > earlier["balance"] for earlier, later in zip(records, records[1:]))
    details = [f"−{delta:.2f} CU session"]
    if topped_up:
        details.append("top-up")
    if latest["rate_per_hr"] is not None:
        details.append(f"{latest['rate_per_hr']:.2f} CU/hr")
    tooltip = (f"Account-wide Colab: first {first['balance']:.2f} CU, latest {latest['balance']:.2f} CU; "
               "session delta is first − latest in this batch folder, clamped at 0")
    if topped_up:
        tooltip += "; top-up detected during the session"
    if latest["active_assignments"] is not None:
        tooltip += f"; active assignments: {latest['active_assignments']}"
    return {"id": "colab", "label": "COLAB", "value": f"{latest['balance']:.2f} CU",
            "detail": " · ".join(details), "tooltip": tooltip}


def _cost(cells):
    """Keep the documented primary metric and any independent secondary spend metric."""
    records = [record for _, _, record in cells]
    usd = [_number((r.get("agent") or {}).get("usd")) for r in records]
    tokens = [_number((r.get("agent") or {}).get("tokens")) for r in records]
    samples = []
    for record in records:
        pair = (record.get("agent") or {}).get("budget_used_eur") or []
        values = [_number(v) for v in pair]
        if len(values) >= 2 and values[0] is not None and values[-1] is not None:
            samples.append((record.get("time") or 0, values[0], values[-1]))
    account = None
    if samples:
        ordered = sorted(samples, key=lambda sample: sample[0])
        delta = ordered[-1][2] - ordered[0][1]
        if delta >= 0:
            account = {"value": round(delta, 3), "unit": "EUR", "approximate": True,
                       "label": "shared account-window delta; overlapping runs are not summed",
                       "open": any(record.get("_live") for _, _, record in cells)}
    result = None
    if any(value is not None for value in usd):
        result = {"value": round(sum(v or 0 for v in usd), 4), "unit": "USD",
                  "label": "notional CLI cost", "approximate": False}
    elif any(value is not None for value in tokens):
        result = {"value": int(sum(v or 0 for v in tokens)), "unit": "tokens",
                  "label": "reported tokens", "approximate": False}
    elif account:
        result = dict(account)
    if result and account and result["unit"] != "EUR":
        result["account_eur"] = account
    if result and result["unit"] != "tokens" and any(value is not None for value in tokens):
        result["tokens"] = int(sum(v or 0 for v in tokens))
    return result


def _compact_count(value, unit):
    number = float(value)
    if unit == "tokens":
        suffixes = {1_000: "k", 1_000_000: "M", 1_000_000_000: "B"}
        for threshold in (1_000_000_000, 1_000_000, 1_000):
            if abs(number) < threshold:
                continue
            if threshold < 1_000_000_000 and abs(round(number / threshold, 1)) >= 1000:
                threshold *= 1000  # 999,999 rounds up to 1M, never 1000k
            scaled = f"{number / threshold:.1f}".rstrip("0").rstrip(".")
            return f"{scaled}{suffixes[threshold]} {unit}"
        return f"{int(number)} {unit}"
    return f"{number:.4f}".rstrip("0").rstrip(".") + f" {unit}"


def _cost_card(cost):
    if cost["unit"] == "EUR":
        value = f"≈€{cost['value']:.2f}{'+' if cost.get('open') else ''}"
    else:
        value = _compact_count(cost["value"], cost["unit"])
    details, tooltip = [], [cost["label"]]
    if cost.get("tokens") is not None:
        details.append(_compact_count(cost["tokens"], "tokens"))
        tooltip.append("reported tokens")
    account = cost.get("account_eur")
    if account:
        details.append(f"≈€{account['value']:.2f}{'+' if account.get('open') else ''} · account window")
        tooltip.append(account["label"])
    elif cost["unit"] == "EUR":
        details.append("shared account window")
    return {"id": "cost", "label": "SPEND", "value": value,
            "detail": " · ".join(details) or cost["label"], "tooltip": "; ".join(dict.fromkeys(tooltip))}


def _mean_ante(records):
    values = [_number(record.get("ante")) for record in records]
    values = [value for value in values if value is not None]
    return sum(values) / len(values) if values else None


def _mean_text(value):
    return f"{value:.2f}" if value is not None else "—"


def _saved_cell(record, saved):
    """A saved run's side of one seed: how it ended, who did better, and its line for the chart."""
    progress = progress_for(saved)
    details = legacy_details(saved["_log"]) if saved.get("_log") else None
    status = _run_status(saved, saved.get("_task") or {"state": "done"}, progress, [], details)
    comparison, kind = _comparison_detail(record, saved)
    return {"won": saved.get("won"), "ante": saved.get("ante"), "minutes": saved.get("minutes"),
            "comparison": comparison, "comparison_kind": kind, "ghost": _ghost(progress),
            "mark": _ending_mark(progress.get("points") or [], status, saved.get("ante"), saved.get("won"))}


def _public_run(run, current_name, done):
    """A finished run as the page lists it, with the two cards that show when it is the one compared with."""
    label, name = run["label"], run["name"]
    full = [r for r in run["records"].values() if r.get("won") is not None or r.get("ante") is not None]
    wins, mean = sum(bool(r.get("won")) for r in full), _mean_ante(full)
    pairs = [(cell, cell["runs"][label]) for cell in done if label in cell["runs"]]
    counts = collections.Counter((other["comparison"], other["comparison_kind"]) for _, other in pairs)
    ahead, behind = ({kind: counts[side, kind] for kind in ("W", "deeper")} for side in ("current", "other"))
    same = (f"Same {len(pairs)} seeds: {current_name} mean Ante {_mean_text(_mean_ante([c for c, _ in pairs]))} vs "
            f"{name} {_mean_text(_mean_ante([o for _, o in pairs]))} "
            f"(W {sum(bool(c['won']) for c, _ in pairs)}–{sum(bool(o['won']) for _, o in pairs)})")
    cards = [{"id": "run", "label": name.upper(), "value": f"{wins}/{len(full)} wins",
              "detail": f"mean Ante {_mean_text(mean)}", "tooltip": f"{label}\n{same}"},
             {"id": "h2h", "label": "HEAD-TO-HEAD",
              "value": f"{current_name} {sum(ahead.values())}–{sum(behind.values())} {name}",
              "detail": f"W {ahead['W']}–{behind['W']} · deeper {ahead['deeper']}–{behind['deeper']} · "
                        f"{counts['tie', 'tie']} ties",
              "tooltip": f"{len(pairs)} paired finished seeds"}]
    return {**{key: run[key] for key in ("label", "name", "kind", "model", "thinking", "commit")},
            "wins": wins, "done": len(full), "mean_ante": mean, "same_seeds": same, "cards": cards}


def build_payload(source, baseline=None, data_dir=DATA):
    """A JSON-safe, capability-driven snapshot; all batch inputs are read-only."""
    loaded = load_source(source, data_dir)
    generated_time = time.time()
    state_mtime = _first_timestamp(_mtime(loaded["split_dir"] / "state.json") if loaded["split_dir"] else None,
                                   generated_time)
    label, state, cells = loaded["label"], loaded["state"], loaded["cells"]
    current_records = [record for _, _, record in cells if not record.get("_live")
                       and (record.get("label") or record.get("ante") is not None or record.get("won") is not None)]
    seeds = list(dict.fromkeys([task.get("seed") for _, task, _ in cells if task.get("seed")] + [r.get("seed") for r in current_records if r.get("seed")]))
    description = _public_description(label, current_records, state)
    description.update(seeds=seeds or description["seeds"], active=loaded["active"], pilot=loaded["pilot"])
    all_records = loaded["all_records"]
    runs, warnings = completed_runs(current_records, all_records, label, seeds, baseline, state)
    for run in runs:
        run["records"] = attach_saved_logs(run["records"], data_dir)
    current_name = short_name(description["model"]) if description["kind"] == "llm" else "New"
    description["current_name"] = current_name
    description["warnings"] = warnings
    public_cells, anomalies = [], []

    def add_anomaly(kind, seed, worker, message, timestamp):
        moment = _first_timestamp(timestamp, state_mtime, generated_time)
        anomalies.append({"time": _event_time(moment), "timestamp": moment, "kind": kind,
                          "seed": seed or "batch", "worker": worker or "queue",
                          "message": re.sub(r"\s+", " ", str(message)).strip()})

    for key, task, record in cells:
        seed = task.get("seed") or record.get("seed")
        state_code = _state(record, task)
        worker = record.get("_worker") or task.get("on") or task.get("slot") or None
        if worker == "?":
            worker = None
        worker_name = _worker_name(worker, state) if worker else "queue"
        summary_path = (loaded["split_dir"] / f"{task.get('id', 'none')}.json"
                        if loaded["split_dir"] and task.get("id") else None)
        record_moment = _first_timestamp(record.get("time"), _mtime(summary_path), _mtime(record.get("_log")),
                                         task.get("started"), state_mtime, generated_time)
        progress = progress_for(record)
        details = legacy_details(record["_log"]) if record.get("_log") else None
        decisions, _ = decisions_for(record)
        tool_events = tool_events_for(record)
        status = _run_status(record, task, progress, decisions, details)
        pin_decisions = decisions
        if progress.get("source") == "legacy-verbose" and (details or {}).get("decisions"):
            pin_decisions = details["decisions"]  # shared line numbers with the verbose points
        overrides = _override_pins(progress.get("points") or [], pin_decisions)
        unpositioned = sum(pin.get("boundary") is None for pin in overrides)
        if unpositioned:
            add_anomaly("warning", seed, worker_name,
                        f"{seed}: {unpositioned} overrides had no shared log order and were not pinned", record_moment)
        others = {run["label"]: _saved_cell(record if state_code in ("won", "lost") else {}, run["records"][seed])
                  for run in runs if seed in run["records"]}
        remote_live = bool(record.get("_live") and worker and worker != "pc"
                           and not record.get("_folder") and not record.get("_log"))
        cell = {
            "key": key, "seed": seed, "deck": record.get("deck") or bench_seeds([seed]).get(seed), "worker": worker, "state": state_code,
            "won": record.get("won"), "ante": record.get("ante"), "minutes": record.get("minutes"),
            "run_id": task.get("id") or pathlib.PurePosixPath(str(record.get("_folder") or seed)).name,
            "remote_live": remote_live, "content": bool(record.get("_folder") or record.get("_log") or record.get("progress")),
            "record": _public_record(record), "progress": progress, "runs": others,
            "status": status, "ante_progress": _blind_progress(progress.get("points") or [], status, state_code,
                                                                 record.get("ante"), record.get("won")),
            "overrides": overrides, "retry": task.get("tries") or 0,
        }
        public_cells.append(cell)
        worker_id = worker or "queue"
        pauses = pauses_for(record, generated_time)
        for pause in pauses:
            if pause["waiting"]:
                cell["paused_until"] = pause["until"]
                add_anomaly("pause", seed, worker_name, f"{seed}: paused until {pause['until']}: {pause['why']}", pause["began"])
            else:
                until = f" until {pause['until']}" if pause["until"] else ""
                said = (f"stopped while paused{until}" if pause["cut"] else
                        f"paused for about {pause['minutes']} min{',' if until else ''}{until}")
                add_anomaly("pause", seed, worker_name, f"{seed}: {said}: {pause['why']}", pause["ends"] or record_moment)
        quiet = quiet_seconds(record, generated_time, pauses) if state_code == "live" and not remote_live else None
        if quiet is not None and quiet > QUIET_S and not cell.get("paused_until"):
            cell["quiet_min"] = int(quiet // 60)
            # without a log of its own a wait for the limit can't be seen
            reason = "a hang or a very slow analysis" + (
                "" if record.get("_log") or description["kind"] == "bot" else ", or a wait for the plan's limit")
            add_anomaly("stall", seed, worker_name, f"{seed}: nothing logged for {cell['quiet_min']} min, {reason}", generated_time)
        if task.get("tries", 0) > 1:
            add_anomaly("retry", seed, worker_name, f"{seed}: attempt {task['tries']} on {worker_id}",
                        _first_timestamp(task.get("started"), record_moment))
        if record.get("errors"):
            add_anomaly("error", seed, worker_name, f"{seed}: {record['errors']} logged errors", record_moment)
        for item in record.get("not_followed") or []:
            add_anomaly("not_followed", seed, worker_name, f"{seed}: not_followed: {item}", record_moment)
        agent = record.get("agent") or {}
        if agent.get("fallbacks"):
            add_anomaly("error", seed, worker_name, f"{seed}: {agent['fallbacks']} advisor fallbacks", record_moment)
        for item in agent.get("unasked") or []:
            add_anomaly("error", seed, worker_name, f"{seed}: not asked: {item}", record_moment)
        for event in tool_events:
            kind, message = _tool_anomaly(seed, event["tool"])
            add_anomaly(kind, seed, worker_name, message, _first_timestamp(event.get("time"), record_moment))
        if record.get("_log"):
            _, logged = parse_legacy_log(record["_log"])
            log_moment = _first_timestamp(_mtime(record["_log"]), record_moment)
            for line in logged[-10:]:
                add_anomaly("error", seed, worker_name, f"{seed}: {line}", log_moment)
        exit_file = loaded["split_dir"] / f"{task.get('id', 'none')}.exit" if loaded["split_dir"] and task.get("id") else None
        if exit_file and exit_file.is_file():
            try:
                code = int(exit_file.read_text().strip())
                if code:
                    add_anomaly("error", seed, worker_name,
                                f"{seed}: exit {code}" + (" (model gone)" if code == 75 else ""),
                                _first_timestamp(_mtime(exit_file), record_moment))
            except ValueError:
                add_anomaly("error", seed, worker_name, f"{seed}: unreadable exit marker",
                            _first_timestamp(_mtime(exit_file), record_moment))
        if remote_live:
            machine = state.get("machines", {}).get(worker) or {}
            heard = machine.get("heard") or machine.get("asked") or task.get("started")
            age = max(0, int(generated_time - heard)) if heard else None
            cell["heartbeat_age"] = age
            try:
                cell["remote_mark"] = int(task.get("mark"))
            except (TypeError, ValueError):
                cell["remote_mark"] = None
            if age is None or age > 180:
                add_anomaly("stall", seed, worker_name,
                            f"{seed}: remote heartbeat {'unknown' if age is None else f'{age}s old'}", generated_time)
    for path in {pathlib.Path(r["_source"]) for r in all_records if r.get("_source")}:
        for problem in read_problems(path):
            if not problem.get("tail"):
                add_anomaly("error", "batch", "local logs", f"read {pathlib.Path(path).name}: {problem['error']}",
                            _first_timestamp(_mtime(path), generated_time))
    public_cells.sort(key=lambda cell: (_natural_key(cell["seed"]), _natural_key(cell["worker"]), cell["key"]))
    done = [cell for cell in public_cells if cell["state"] in ("won", "lost")]
    wins = sum(cell["state"] == "won" for cell in done)
    mean_ante = _mean_ante(done)
    cards = [{"id": "done", "label": "DONE", "value": f"{len(done)}/{len(public_cells)}", "detail": f"{wins} wins"},
             {"id": "current", "label": current_name.upper(), "value": f"{wins}/{len(done)} wins",
              "detail": f"mean Ante {_mean_text(mean_ante)}"}]
    public_runs = [_public_run(run, current_name, done) for run in runs]
    cost = _cost(cells)
    if cost:
        cards.append(_cost_card(cost))
    usage_card = _colab_usage_card(loaded.get("usage_dir"))
    if usage_card:
        cards.append(usage_card)
    workers = []
    worker_ids = sorted({cell["worker"] for cell in public_cells if cell["worker"]}
                        | {worker for worker in (state.get("machines") or {}) if worker},
                        key=lambda worker: (worker != "pc", _natural_key(worker)))
    for worker in worker_ids:
        rows = [cell for cell in public_cells if cell["worker"] == worker]
        remote = worker != "pc" and (worker in (state.get("machines") or {})
                                     or any(cell["remote_live"] for cell in rows)
                                     or str(worker).startswith("colab"))
        workers.append({"id": worker, "name": _lane_name(worker, state),
                        "kind": "remote" if remote else "local",
                        "active": any(cell["state"] == "live" for cell in rows),
                        "cells": [cell["key"] for cell in rows]})
    capabilities = {"cost": bool(cost),
                    "progress": any(cell["progress"]["covered"] for cell in public_cells),
                    "overrides": any(pin.get("boundary") is not None for cell in public_cells for pin in cell["overrides"]),
                    "live": loaded["active"], "remote": any(cell["remote_live"] for cell in public_cells)}
    unique = {}
    for event in anomalies:
        key = event["kind"], event["seed"], event["worker"], event["message"]
        if key not in unique or event["timestamp"] > unique[key]["timestamp"]:
            unique[key] = event
    anomalies = sorted(unique.values(), key=lambda event: event["timestamp"], reverse=True)[:100]
    return {"batch": description, "runs": public_runs,
            "capabilities": capabilities, "cards": cards, "cells": public_cells, "workers": workers,
            "anomalies": anomalies, "cost": cost,
            "generated": int(generated_time)}
