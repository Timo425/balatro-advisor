#!/usr/bin/env python3
"""Read-only benchmark data for the dashboard.

The canonical result series is ``bot/runs.jsonl`` plus ``bot-*/runs.jsonl``.  A
split's ``state.json`` and per-attempt files describe work still in flight.
Structured ``progress`` records are preferred; old ``-v`` stdout is an explicitly
labelled fallback.  Nothing here creates a directory or writes a batch file.
"""
import collections
import json
import os
import pathlib
import re
import time

HOME = pathlib.Path.home()
DATA = pathlib.Path(os.environ.get("XDG_DATA_HOME") or HOME / ".local/share") / "balatro-advisor"
BENCH_SEEDS = [f"BAVANG{i:02d}" for i in range(1, 26)]
BENCH_PREFIXES = ("bench-gold-", "llm-gold-")
MAX_ANTE = 8
PROGRESS_VERSION = 1
SLOTS = {"small": 0, "big": 1, "boss": 2}
_COMPARISON_BREAKS = ((None, "2026-11-01"), ("4a06dd3", "2026-11-02"), ("1c91aa0", "2026-12-07"))
_CACHE = {}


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
    return {
        "deck": first.get("deck") or arg("--deck", "ANAGLYPH" if "--bench" in args else "RED"),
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
                reasons.append(f"baseline {commit or 'record'} predates the {date} comparison break")
    return list(dict.fromkeys(reasons))


def choose_baseline(current_records, all_records, current_label, seeds, explicit=None, state=None):
    """An explicit exact label, or the latest complete compatible non-agent bot series."""
    if explicit and explicit.lower() == "none":
        return None, []
    labels = series_labels(all_records)
    if explicit:
        records = select_series(all_records, explicit, seeds)
        if not records:
            return None, [f"baseline {explicit}: no non-void records"]
        return records, compatibility(current_records, list(records.values()), state) + ([f"baseline {explicit} is incomplete"] if set(records) != set(seeds) else [])
    candidates = []
    for label, rows in labels.items():
        if label == current_label or label.startswith("llm-gold-"):
            continue
        selected = select_series(all_records, label, seeds)
        if set(selected) != set(seeds) or not selected:
            continue
        rows = list(selected.values())
        if any(r.get("strategy") == "agent" or r.get("agent") or r.get("budget") or r.get("never_skip") or r.get("deadline_s") for r in rows):
            continue
        if compatibility(current_records, rows, state):
            continue
        candidates.append((max(r.get("time") or 0 for r in rows), label, selected))
    if not candidates:
        return None, ["no complete compatible saved bot baseline"]
    _, label, selected = max(candidates)
    return selected, []


def _number(value):
    return value if isinstance(value, (int, float)) and not isinstance(value, bool) else None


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
    for record in records or []:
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
                      "score": score, "target": target, "win": win, "ratio": ratio})
    groups = collections.defaultdict(list)
    for point in clean:
        groups[point["blind_index"]].append(point)
    out = []
    for index, points in groups.items():
        for i, point in enumerate(points):
            fraction = (i + 1) / (len(points) + 1)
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


def parse_legacy_log(path):
    """The old print-only win line; action logs are deliberately not accepted."""
    try:
        lines = pathlib.Path(path).read_text(encoding="utf-8", errors="replace").splitlines()
    except OSError:
        return {"points": [], "metric": None, "covered": 0, "unpositioned": 0, "source": "legacy-verbose", "lines": 0}, []
    records, anomalies = [], []
    positions, next_slot = {}, {}
    for line in lines:
        match = _VERBOSE.match(line)
        if match:
            ante, blind, chips, target, hands, discards, move, hand, score, win = match.groups()
            ante_number = int(ante)
            key = (ante_number, blind)
            if key not in positions:
                known = next((index for name, index in SLOTS.items() if name in blind.lower()), None)
                slot = next_slot.get(ante_number) if known is None else known
                positions[key] = (slot, known is None)
                if slot is not None:
                    next_slot[ante_number] = max(next_slot.get(ante_number, 0), slot + 1)
            slot, inferred = positions[key]
            action = re.search(r"\b(play|discard)\b", move)
            records.append({"v": 1, "ante": ante_number, "blind": blind, "slot": slot, "slot_inferred": inferred,
                            "chips": float(chips), "target": float(target), "hands": int(hands), "discards": int(discards),
                            "action": action.group(1) if action else "move", "hand": hand,
                            "score": float(score), "win": _win(win)})
        if re.search(r"error|timed out|!!!|session didn't start|not followed", line, re.I):
            anomalies.append(line.strip()[:400])
    normalized = normalize_progress(records)
    normalized.update(source="legacy-verbose", lines=len(lines))
    return normalized, anomalies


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


def align_metrics(current, baseline):
    """Use a shared logged metric for a ghost, or withhold an incomparable ghost."""
    if not current.get("metric") or not baseline.get("metric") or current["metric"] == baseline["metric"]:
        return
    if any(p.get("ratio") is not None for p in current.get("points") or []) and any(p.get("ratio") is not None for p in baseline.get("points") or []):
        for series in (current, baseline):
            for point in series["points"]:
                point["value"] = point.get("ratio")
            series["metric"] = "projected score / target (common fallback)"
            series["covered"] = sum(p["value"] is not None for p in series["points"])
    else:
        baseline.update(points=[], metric=None, covered=0, source="incompatible metric")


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
        records = [decision for line in lines if (decision := parse_agent_line(line))]
    out, tools = [], []
    fields = ("time", "screen", "ante", "round", "money", "pick", "advisor", "fallback", "override")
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
            "active": active, "pilot": bool(state.get("pilot")), "split_dir": split_dir, "all_records": records}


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
            "split_dir": None, "all_records": all_records}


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


def _comparison(record, baseline):
    if not baseline or record.get("won") is None or baseline.get("won") is None:
        return None
    if bool(record.get("won")) != bool(baseline.get("won")):
        return "current" if record.get("won") else "baseline"
    if record.get("won"):
        return "tie"
    a, b = record.get("ante"), baseline.get("ante")
    return "current" if (a or 0) > (b or 0) else "baseline" if (b or 0) > (a or 0) else "tie"


def _public_record(record):
    return {key: record.get(key) for key in ("won", "ante", "minutes", "ended", "errors", "jokers", "shop_money", "not_followed", "agent")
            if key in record}


def _cost(cells):
    records = [record for _, _, record in cells]
    usd = [_number((r.get("agent") or {}).get("usd")) for r in records]
    if any(value is not None for value in usd):
        return {"value": round(sum(v or 0 for v in usd), 4), "unit": "USD", "label": "notional CLI cost", "approximate": False}
    tokens = [_number((r.get("agent") or {}).get("tokens")) for r in records]
    if any(value is not None for value in tokens):
        return {"value": int(sum(v or 0 for v in tokens)), "unit": "tokens", "label": "reported tokens", "approximate": False}
    samples = []
    for record in records:
        pair = (record.get("agent") or {}).get("budget_used_eur") or []
        values = [_number(v) for v in pair]
        if len(values) >= 2 and values[0] is not None and values[-1] is not None:
            samples.append((record.get("time") or 0, values[0], values[-1]))
    if samples:
        ordered = sorted(samples, key=lambda sample: sample[0])
        delta = ordered[-1][2] - ordered[0][1]
        if delta >= 0:
            return {"value": round(delta, 3), "unit": "EUR", "approximate": True,
                    "label": "shared account-window delta; overlapping runs are not summed",
                    "open": any(record.get("_live") for _, _, record in cells)}
    return None


def build_payload(source, baseline=None, data_dir=DATA):
    """A JSON-safe, capability-driven snapshot; all batch inputs are read-only."""
    loaded = load_source(source, data_dir)
    label, state, cells = loaded["label"], loaded["state"], loaded["cells"]
    current_records = [record for _, _, record in cells if not record.get("_live")
                       and (record.get("label") or record.get("ante") is not None or record.get("won") is not None)]
    seeds = list(dict.fromkeys([task.get("seed") for _, task, _ in cells if task.get("seed")] + [r.get("seed") for r in current_records if r.get("seed")]))
    description = _public_description(label, current_records, state)
    description.update(seeds=seeds or description["seeds"], active=loaded["active"], pilot=loaded["pilot"])
    all_records = loaded["all_records"]
    if baseline is None:
        baseline_records, warnings = choose_baseline(current_records, all_records, label, seeds, state=state)
    elif isinstance(baseline, str):
        baseline_records, warnings = choose_baseline(current_records, all_records, label, seeds, baseline, state)
    else:
        baseline_records, warnings = baseline, compatibility(current_records, list(baseline.values()), state)
    baseline_label = next((r.get("label") for r in (baseline_records or {}).values() if r.get("label")), None) if baseline_records else None
    description["warnings"] = warnings
    public_cells, anomalies, comparisons = [], [], collections.Counter()
    for key, task, record in cells:
        seed = task.get("seed") or record.get("seed")
        base = (baseline_records or {}).get(seed)
        progress = progress_for(record)
        base_progress = progress_for(base) if base else {"points": [], "metric": None, "covered": 0, "unpositioned": 0, "source": "none"}
        if base:
            align_metrics(progress, base_progress)
        decisions, tools = decisions_for(record)
        overrides = [{**d, "boundary": (int(d.get("ante") or 1) - 1) * 3 + blind_slot(d) + 1}
                     for d in decisions if d.get("override") or d.get("fallback")]
        comparison = _comparison(record, base) if _state(record, task) in ("won", "lost") and base else None
        if comparison:
            comparisons[comparison] += 1
        worker = record.get("_worker") or task.get("on") or task.get("slot") or "?"
        remote_live = bool(record.get("_live") and worker != "pc" and not record.get("_folder") and not record.get("_log"))
        cell = {
            "key": key, "seed": seed, "worker": worker, "state": _state(record, task),
            "won": record.get("won"), "ante": record.get("ante"), "minutes": record.get("minutes"),
            "run_id": task.get("id") or pathlib.PurePosixPath(str(record.get("_folder") or seed)).name,
            "remote_live": remote_live, "content": bool(record.get("_folder") or record.get("_log") or record.get("progress")),
            "record": _public_record(record), "progress": progress, "baseline_progress": base_progress,
            "overrides": overrides, "comparison": comparison,
            "baseline": _public_record(base) if base else None,
            "retry": task.get("tries") or 0,
        }
        public_cells.append(cell)
        if task.get("tries", 0) > 1:
            anomalies.append(f"{seed}: attempt {task['tries']} on {worker}")
        if record.get("errors"):
            anomalies.append(f"{seed}: {record['errors']} logged errors")
        for item in record.get("not_followed") or []:
            anomalies.append(f"{seed}: not_followed: {item}")
        agent = record.get("agent") or {}
        if agent.get("fallbacks"):
            anomalies.append(f"{seed}: {agent['fallbacks']} advisor fallbacks")
        for item in agent.get("unasked") or []:
            anomalies.append(f"{seed}: not asked: {item}")
        anomalies.extend(f"{seed}: tool: {tool}" for tool in tools)
        if record.get("_log"):
            _, logged = parse_legacy_log(record["_log"])
            anomalies.extend(f"{seed}: {line}" for line in logged[-10:])
        exit_file = loaded["split_dir"] / f"{task.get('id', 'none')}.exit" if loaded["split_dir"] and task.get("id") else None
        if exit_file and exit_file.is_file():
            try:
                code = int(exit_file.read_text().strip())
                if code:
                    anomalies.append(f"{seed}: exit {code}" + (" (model gone)" if code == 75 else ""))
            except ValueError:
                anomalies.append(f"{seed}: unreadable exit marker")
        if remote_live:
            machine = state.get("machines", {}).get(worker) or {}
            heard = machine.get("heard") or machine.get("asked") or task.get("started")
            age = int(time.time() - heard) if heard else None
            cell["heartbeat_age"] = age
            if age is None or age > 180:
                anomalies.append(f"{seed}: remote heartbeat {'unknown' if age is None else f'{age}s old'}")
    for path in {pathlib.Path(r["_source"]) for r in all_records if r.get("_source")}:
        for problem in read_problems(path):
            if not problem.get("tail"):
                anomalies.append(f"read {pathlib.Path(path).name}: {problem['error']}")
    done = [c for c in public_cells if c["state"] in ("won", "lost")]
    wins = sum(c["state"] == "won" for c in done)
    mean_ante = sum(c["ante"] or 0 for c in done) / len(done) if done else None
    compared = [c for c in done if c["baseline"]]
    base_wins = sum(bool(c["baseline"].get("won")) for c in compared)
    base_mean = sum(c["baseline"].get("ante") or 0 for c in compared) / len(compared) if compared else None
    current_name = "Nano" if description["kind"] == "llm" else "New"
    cards = [{"id": "done", "label": "DONE", "value": f"{len(done)}/{len(public_cells)}", "detail": f"{wins} wins"},
             {"id": "current", "label": current_name.upper(), "value": f"{wins}/{len(done)} wins",
              "detail": f"mean Ante {mean_ante:.2f}" if mean_ante is not None else "mean Ante —"}]
    if baseline_records:
        cards.append({"id": "baseline", "label": "BASELINE", "value": f"{base_wins}/{len(compared)} wins",
                      "detail": f"mean Ante {base_mean:.2f}" if base_mean is not None else "mean Ante —"})
        cards.append({"id": "h2h", "label": "HEAD-TO-HEAD", "value": f"{current_name} {comparisons['current']}–{comparisons['baseline']} {('Bot' if baseline_label and baseline_label.startswith('bench-') else 'Base')}",
                      "detail": f"{len(compared)} paired · {comparisons['tie']} ties"})
    cost = _cost(cells)
    if cost:
        cards.append({"id": "cost", "label": "SPEND", "value": f"{cost['value']:g} {cost['unit']}", "detail": cost["label"]})
    workers = []
    for worker in dict.fromkeys(c["worker"] for c in public_cells):
        rows = [c for c in public_cells if c["worker"] == worker]
        workers.append({"id": worker, "name": "This PC" if worker == "pc" else f"Worker {worker}",
                        "kind": "remote" if any(c["remote_live"] for c in rows) else "local",
                        "active": any(c["state"] == "live" for c in rows), "cells": [c["key"] for c in rows]})
    capabilities = {"baseline": bool(baseline_records), "cost": bool(cost),
                    "progress": any(c["progress"]["covered"] for c in public_cells),
                    "overrides": any(c["overrides"] for c in public_cells),
                    "live": loaded["active"], "remote": any(c["remote_live"] for c in public_cells)}
    return {"batch": description, "baseline": {"label": baseline_label} if baseline_label else None,
            "capabilities": capabilities, "cards": cards, "cells": public_cells, "workers": workers,
            "anomalies": list(dict.fromkeys(anomalies))[-100:], "cost": cost,
            "generated": int(time.time())}
