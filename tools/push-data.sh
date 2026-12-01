#!/usr/bin/env bash
# Main PC only: mirror the run data (the owner's saved games, every machine's bot runs, calibration,
# the timing states, the work queue) to the private repo Timo425/balatro-advisor-data, which cloud sessions clone
# (tools/cloud-setup.sh; CLAUDE.md, "Cloud sessions"). One way: nothing reads the repo back here.
# The local machines keep getting the data by Syncthing, which is faster and carries their bot
# runs back; this copy exists only because a cloud session can't reach Syncthing.
#
# The repo holds one commit, amended and force-pushed each time: the saved games and bot runs come
# and go (the live page prunes the history at 500 MB), so old commits would only grow every clone.
# The bot's shops are pruned by nothing (192 MB in their first month): the size is printed, and
# past 900 MB it warns (GitHub asks repos to stay under 1 GB). Only this
# script writes to the repo. Started in the background by tools/pull-fixtures.sh at a chat's start
# on the main PC (at most once an hour); by hand: `tools/push-data.sh`.
set -euo pipefail
data="$HOME/.local/share/balatro-advisor"
mirror="$HOME/.local/share/balatro-advisor-mirror"   # outside the Syncthing folder
remote="https://github.com/Timo425/balatro-advisor-data.git"

if [ ! -d "$mirror/.git" ]; then
  git clone -q "$remote" "$mirror" 2>/dev/null || { mkdir -p "$mirror" && git -C "$mirror" init -q -b main && git -C "$mirror" remote add origin "$remote"; }
fi

# What the checks and tools read; not the parity scratch (it holds code the parity harness built
# from the game's), patches (in the fixtures repo), backups, logs or the live page's own state
rsync -a --delete --prune-empty-dirs \
  --exclude '.git/' --exclude '.st*' --exclude '*.bak*' --exclude 'console.log' --exclude 'state.jkr' \
  --include '/history/***' \
  --include '/bot/' --include '/bot/runs.jsonl' --include '/bot/shops/***' \
  --include '/bot-*/' --include '/bot-*/runs.jsonl' --include '/bot-*/shops/***' \
  --include '/timing-states/***' \
  --include '/calibration.jsonl' --include '/hands.jsonl' --include '/shop_judge_cache.tsv' \
  --exclude '*' \
  "$data/" "$mirror/"

# The work queue and its claims, read-only for a cloud session (it can't reach the vault: CLAUDE.md,
# "Cloud sessions")
vault="/media/timo/Storage/Proton Drive/Obsidian/Obsidian hoidla/Arvutimängud/Balatro"
[ -d "$vault" ] && rsync -a --delete --exclude '*.sync-conflict-*' --include advisor-queue.md \
  --include 'advisor-active/***' --exclude '*' "$vault/" "$mirror/vault/"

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
    [ "$(git rev-parse HEAD)" = "$(git ls-remote origin refs/heads/main | cut -f1)" ] && { echo "push-data: nothing new"; exit 0; }
    git push -q -f origin main
    echo "push-data: pushed (an earlier commit not sent before)"; exit 0
  fi
  git commit -q --amend -m "Run data as of $(date '+%Y-%m-%d %H:%M %Z')"
else
  git commit -q -m "Run data as of $(date '+%Y-%m-%d %H:%M %Z')"
fi
git push -q -f origin main
size=$(du -sm --exclude=.git . | cut -f1)
echo "push-data: pushed ${size} MB"
[ "$size" -lt 900 ] || echo "push-data: WARNING: ${size} MB, near GitHub's 1 GB: prune the bot's old shops" >&2
