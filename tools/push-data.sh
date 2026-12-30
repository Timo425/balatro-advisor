#!/usr/bin/env bash
# Main PC only: mirror the run data (the owner's saved games, every machine's bot runs, calibration,
# the timing states) to the private repo Timo425/balatro-advisor-data, which cloud sessions clone
# (tools/cloud-setup.sh; CLAUDE.md, "Cloud sessions"). One way: nothing reads the repo back here.
# The local machines keep getting the data by Syncthing, which is faster and carries their bot
# runs back; this copy exists because a cloud session can't reach Syncthing. The laptops read
# Colab's runs here too: Syncthing leaves out /bot-* (vault advisor-second-machine.md, section 3).
#
# The repo holds one commit, amended and force-pushed each time: the saved games and bot runs come
# and go (the live page prunes the history at 500 MB), so old commits would only grow every clone.
# Superseded `bench-gold-*` shop folders (not referenced in docs/ or tools/*.txt) are excluded from
# the mirror so GitHub stays well under 1 GB without deleting local run data (the Colab batches,
# `bot-colab-split-*`, are all kept). The size printed is the compressed one, which is what GitHub
# counts (its docs, 2026-12-27: ideally under 1 GB, 10 GB at most): about a third of the files' own
# (305 of 918 MB then, a batch adding about 25). Past 900 MB it warns. Only this script writes to the repo.
#
# It also refreshes the vault's read-only copy of the work queue (tools/queue-copy.sh); the queue
# and its claims are in git since 2026-12-04, reached by the cloud directly (docs/decisions.md D23).
#
# Runs every 10 minutes on the main PC, by the systemd user timer balatro-push-data.timer (made by
# `tools/push-data.sh --install`); by hand: `tools/push-data.sh`. Its log is the mirror's
# .git/last-push.log (written when the push has ended), which tools/pull-fixtures.sh checks at a chat's start.
set -euo pipefail
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [ "${1:-}" = --install ]; then
  u="$HOME/.config/systemd/user"; mkdir -p "$u"
  printf '[Unit]\nDescription=Mirror balatro-advisor run data and refresh the vault queue copy\n\n[Service]\nType=oneshot\nNice=19\nExecStart=/bin/bash -c '"'"'l="%%h/.local/share/balatro-advisor-mirror/.git/last-push.log"; "%s/tools/push-data.sh" > "$l.new" 2>&1; r=$?; mv "$l.new" "$l"; exit $r'"'"'\n' "$repo" > "$u/balatro-push-data.service"
  printf '[Unit]\nDescription=Mirror balatro-advisor run data every 10 minutes\n\n[Timer]\nOnBootSec=2min\nOnUnitActiveSec=10min\n\n[Install]\nWantedBy=timers.target\n' > "$u/balatro-push-data.timer"
  systemctl --user daemon-reload && systemctl --user enable --now balatro-push-data.timer
  exit
fi
data="$HOME/.local/share/balatro-advisor"
mirror="$HOME/.local/share/balatro-advisor-mirror"   # outside the Syncthing folder
remote="https://github.com/Timo425/balatro-advisor-data.git"

# A push cut off by the PC's sleep never ends by itself, and the timer starts no other while it hangs (16
# hours on 2026-12-30). 15 minutes awake is ample: 396 MB in all, a day's change goes in 2.
net() { timeout 15m git "$@" || { r=$?; [ $r -ne 124 ] || echo "push-data: git $1 took over 15 minutes, stopped; the timer tries again" >&2; return $r; }; }

bash "$repo/tools/queue-copy.sh"

if [ ! -d "$mirror/.git" ]; then
  net clone -q "$remote" "$mirror" 2>/dev/null || { mkdir -p "$mirror" && git -C "$mirror" init -q -b main && git -C "$mirror" remote add origin "$remote"; }
fi

# Exclude superseded `bench-gold-*` shop folders from the mirror (local data stays untouched),
# always keeping the latest benchmark commit's batch (and its `-noskip` pair) plus any folder
# cited in docs/*.md or tools/*.txt.
bench_excludes=$(mktemp)
trap 'rm -f "$bench_excludes"' EXIT
python3 - "$data" "$repo" > "$bench_excludes" <<'PY'
import glob, json, os, re, sys

data, repo = sys.argv[1], sys.argv[2]
runs_path = os.path.join(data, "bot", "runs.jsonl")
shops_dir = os.path.join(data, "bot", "shops")
if not (os.path.isfile(runs_path) and os.path.isdir(shops_dir)):
    sys.exit(0)

bench_latest_ts = {}   # bench base prefix (e.g. "bench-gold-56b00e3") -> max timestamp
folder_base = {}       # folder name -> bench base prefix
with open(runs_path) as f:
    for line in f:
        if not line.strip():
            continue
        r = json.loads(line)
        lbl = r.get("label") or ""
        m = re.match(r"^(bench-gold-[0-9a-f]+)", lbl)
        if not m:
            continue
        base = m.group(1)
        ts = r.get("time") or 0
        if ts > bench_latest_ts.get(base, 0):
            bench_latest_ts[base] = ts
        st = r.get("states") or ""
        if st:
            folder_base[os.path.basename(st.rstrip("/"))] = base

if len(bench_latest_ts) <= 1:
    sys.exit(0)

newest_base = max(bench_latest_ts, key=bench_latest_ts.get)
ref_text = ""
for pat in (os.path.join(repo, "docs", "*.md"), os.path.join(repo, "tools", "*.txt")):
    for p in glob.glob(pat):
        with open(p, errors="ignore") as f:
            ref_text += f.read() + "\n"

for folder, base in sorted(folder_base.items()):
    if base == newest_base:
        continue
    if re.search(rf"(?<![A-Za-z0-9_-]){re.escape(folder)}(?![A-Za-z0-9_-])", ref_text):
        continue
    print(f"/bot/shops/{folder}/")
PY

# What the checks and tools read; not the parity scratch (it holds code the parity harness built
# from the game's), patches (in the fixtures repo), backups, logs or the live page's own state. Of an LLM's
# runs only the decision logs (agent/<run>.jsonl): the folder beside each can hold the CLI's key
rsync -a --delete --prune-empty-dirs \
  --exclude '.git/' --exclude '.st*' --exclude '*.bak*' --exclude 'console.log' --exclude 'state.jkr' \
  --exclude-from="$bench_excludes" \
  --include '/history/***' \
  --include '/bot/' --include '/bot/runs.jsonl' --include '/bot/shops/***' \
  --include '/bot-*/' --include '/bot-*/runs.jsonl' --include '/bot-*/shops/***' \
  --include '/bot/agent/' --include '/bot/agent/*.jsonl' --include '/bot-*/agent/' --include '/bot-*/agent/*.jsonl' \
  --include '/timing-states/***' \
  --include '/calibration.jsonl' --include '/hands.jsonl' --include '/shop_judge_cache.tsv' \
  --exclude '*' \
  "$data/" "$mirror/"

# The queue's copy for the cloud before 2026-12-04 (it reads docs/queue.md now): gone from the mirror
rm -rf "$mirror/vault"

# The skills this repo's CLAUDE.md names, which a cloud session lacks (it doesn't read the owner's
# ~/.claude/skills, links into the vault): tools/cloud-setup.sh installs them there
skills="fan-out-review optimize-performance"
inc=(--exclude '__pycache__/'); for s in $skills; do inc+=(--include "/$s/***"); done
[ -d "$HOME/.claude/skills" ] && rsync -aL --delete "${inc[@]}" --exclude '*' "$HOME/.claude/skills/" "$mirror/skills/"

# The main PC's check times, so a cloud session can size its parts (CLAUDE.md, "Cloud sessions")
t="${TMPDIR:-/tmp}/balatro-advisor-checks.tsv"
[ -f "$t" ] && cp "$t" "$mirror/main-pc-checks.tsv"

big=$(find "$mirror" -path "$mirror/.git" -prune -o -type f -size +50M -print)
[ -n "$big" ] && { echo "push-data: files over GitHub's 50 MB warning, not pushed: $big" >&2; exit 1; }

cd "$mirror"
git add -A
if git rev-parse -q --verify HEAD >/dev/null; then
  if git diff --cached --quiet; then
    # nothing new here, but a push that failed before (its amend made, not sent) is sent now
    [ "$(git rev-parse HEAD)" = "$(net ls-remote origin refs/heads/main | cut -f1)" ] && { echo "push-data: nothing new"; exit 0; }
    net push -q -f origin main
    echo "push-data: pushed (an earlier commit not sent before)"; exit 0
  fi
  git commit -q --amend -m "Run data as of $(date '+%Y-%m-%d %H:%M %Z')"
else
  git commit -q -m "Run data as of $(date '+%Y-%m-%d %H:%M %Z')"
fi
net push -q -f origin main
size=$(( $(git rev-list --objects --disk-usage HEAD) / 1000000 ))
echo "push-data: pushed ${size} MB"
[ "$size" -lt 900 ] || echo "push-data: WARNING: ${size} MB, near the 1 GB GitHub asks to stay under: leave old batches out of the mirror" >&2
