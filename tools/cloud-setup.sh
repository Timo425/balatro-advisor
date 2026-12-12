#!/usr/bin/env bash
# A cloud session's start (CLAUDE.md, "Cloud sessions"): give it what the local machines have
# outside this repo. The cloud environment clones three repos: this one, the private fixtures
# (Timo425/balatro-advisor-fixtures) and the run data (Timo425/balatro-advisor-data, a mirror the
# main PC pushes: tools/push-data.sh). This links the fixtures in as tests/fixtures/private,
# brings both up to date and copies the run data into ~/.local/share/balatro-advisor, where every
# tool and check reads it. A session with several repos runs no repo hooks, so the chat runs this
# itself (CLAUDE.md). The environment needs no setup script: one that ran this would only cache
# the toolchain it installs, if the image lacks one.
# Safe to run again. Never fails: it says what's missing instead.
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
say() { echo "cloud-setup: $*"; }

# The other two clones: by folder name, beside this repo or anywhere shallow
find_clone() {
  local d
  for d in "$repo/../$1" "$HOME/$1" "/workspace/$1" "/home/user/$1"; do
    [ -d "$d/.git" ] && { (cd "$d" && pwd); return; }
  done
  d=$(find / -maxdepth 4 -type d -name "$1" -not -path '/proc/*' -not -path '/sys/*' 2>/dev/null | while read -r x; do [ -d "$x/.git" ] && echo "$x" && break; done)
  [ -n "$d" ] && echo "$d"
}

# This repo: the snapshot a cached setup keeps can be days old (a branch of this session's own is left alone)
if [ "$(git -C "$repo" branch --show-current)" = main ] && [ -z "$(git -C "$repo" status --porcelain --untracked-files=no)" ]; then
  git -C "$repo" pull -q --ff-only 2>/dev/null || say "pull of this repo failed: it may be behind main"
fi
say "this repo at $(git -C "$repo" log -1 --format='%h, %cr') on $(git -C "$repo" branch --show-current)"

# Toolchain (the environment's setup script runs as root: installs land in its cached snapshot)
missing=""
for t in unzip rsync python3; do command -v "$t" >/dev/null || missing="$missing $t"; done
if [ -n "$missing" ] && [ "$(id -u)" = 0 ] && command -v apt-get >/dev/null; then
  apt-get update -qq && apt-get install -y -qq $missing >/dev/null && missing=""
fi
[ -n "$missing" ] && say "missing tools:$missing"
if ! command -v cargo >/dev/null && [ -x "$HOME/.cargo/bin/cargo" ]; then export PATH="$HOME/.cargo/bin:$PATH"; fi
if ! command -v cargo >/dev/null; then
  curl -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal -c clippy >/dev/null 2>&1 \
    && export PATH="$HOME/.cargo/bin:$PATH" || say "no Rust toolchain and rustup failed: cargo is missing"
fi
v=$(cargo --version 2>/dev/null) && say "$v"

# Fixtures
fx=$(find_clone balatro-advisor-fixtures)
if [ -z "$fx" ]; then
  say "no clone of balatro-advisor-fixtures: add it to the environment's repositories (no fixtures here)"
else
  mkdir -p "$repo/tests/fixtures"
  link="$repo/tests/fixtures/private"
  { [ -e "$link" ] && ! [ -L "$link" ]; } || ln -sfn "$fx" "$link"   # a link left by an older clone path is redone
  git -C "$fx" pull -q --ff-only 2>/dev/null || say "fixtures pull failed: $fx may be stale"
  say "fixtures at $(git -C "$fx" log -1 --format='%h, %cr') ($fx)"
fi

# Run data: the repo is one commit, force-pushed (push-data.sh), so reset to it, never merge
dt=$(find_clone balatro-advisor-data)
data="$HOME/.local/share/balatro-advisor"
if [ -z "$dt" ]; then
  say "no clone of balatro-advisor-data: add it to the environment's repositories (no history or bot runs here)"
else
  git -C "$dt" fetch -q origin 2>/dev/null || say "data fetch failed: $dt may be stale"
  # origin/main by name: a session's clone can sit on a branch of its own with no upstream and no
  # origin/HEAD, where both left the data as first cloned, silently (2026-12-01)
  git -C "$dt" checkout -q -B main origin/main 2>/dev/null || git -C "$dt" reset -q --hard origin/HEAD 2>/dev/null \
    || say "data reset failed: $dt stays at its own commit, may be stale"
  mkdir -p "$data"
  # the folders the main PC prunes or edits (saved games, bot runs) exactly as pushed, since the
  # history check samples every saved game there; the loose files on top
  for sub in "$dt"/*/; do
    sub=$(basename "$sub"); rsync -a --delete "$dt/$sub/" "$data/$sub/"
  done
  # the queue's copy before 2026-12-04, left by an older setup: the queue is docs/queue.md now
  rm -rf "$data/vault"
  rsync -a --exclude .git --exclude '*/' "$dt/" "$data/"
  say "run data: $(git -C "$dt" log -1 --format='%s (pushed %cr)'), $(find "$data/history" -name '*.jkr' | wc -l) saved states"
  # Codex and Antigravity read the mirrored copy. Preserve any pre-existing personal skill.
  for root in "${CODEX_HOME:-$HOME/.codex}/skills" "$HOME/.gemini/config/skills"; do
    target="$root/fan-out-review"
    [ -f "$data/skills/fan-out-review/SKILL.md" ] || continue
    [ ! -e "$target" ] && [ ! -L "$target" ] || continue
    mkdir -p "$root" && ln -s "$data/skills/fan-out-review" "$target" \
      && say "linked $target" || say "read $data/skills/fan-out-review/SKILL.md directly"
  done
  # The skills CLAUDE.md names (/fan-out-review), from the owner's vault by push-data.sh: a cloud
  # session doesn't read the owner's ~/.claude/skills. A link there (a local machine's, into the
  # vault) is left alone, never written through.
  for s in "$dt"/skills/*/; do
    [ -d "$s" ] || continue
    t="$HOME/.claude/skills/$(basename "$s")"
    [ -L "$t" ] && continue
    mkdir -p "$t" && rsync -a --delete "$s" "$t/" && say "skill $(basename "$s") in ~/.claude/skills"
  done
fi
exit 0
