#!/usr/bin/env bash
# A cloud session's start (CLAUDE.md, "Cloud sessions"): give it what the local machines have
# outside this repo. The cloud environment clones four repos: this one, the private fixtures
# (Timo425/balatro-advisor-fixtures), the run data (Timo425/balatro-advisor-data, a mirror the
# main PC pushes: tools/push-data.sh) and the owner's copy of the game (Timo425/balatro-game, private
# for good). This links the fixtures in as tests/fixtures/private, brings the clones up to date,
# copies the run data into ~/.local/share/balatro-advisor, where every tool and check reads it, and
# sets the game up for the parity tier and `tools/botrun.py --game native` (below). A session with
# several repos runs no repo hooks, so the chat runs this itself (CLAUDE.md). The environment needs no setup script: one that ran this would only cache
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
command -v bwrap >/dev/null || missing="$missing bubblewrap"  # the sandbox of an agent run (tools/cli_session.py)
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

# The game: Balatro.exe where Steam would have it, so every tool finds it with nothing set (the
# parity tier, botrun), the game's own LuaJIT 2.0.5 as `luajit`, and the bot's native setup (LÖVE,
# Lovely, the patched BotMods, its save folder with Profile 3).
gm=$(find_clone balatro-game)
# A link only where there's nothing (or a dead link): a machine's own Steam folder or link stays
link_new() { [ -e "$2" ] || ln -sfn "$1" "$2"; }
if [ -z "$gm" ]; then
  say "no clone of balatro-game: add it to the environment's repositories (no bot runs or parity tier here)"
else
  git -C "$gm" pull -q --ff-only 2>/dev/null || say "game pull failed: $gm may be stale"
  # VERSION.txt holds the file's sha256sum line; a mismatch is a half-made update of the repo
  if (cd "$gm" && grep -E '^[0-9a-f]{64}  ' VERSION.txt | sha256sum -c --status 2>/dev/null); then
    say "game $(sed -n 's/^version: //p' "$gm/VERSION.txt")"
  else
    say "WARNING: Balatro.exe doesn't match VERSION.txt in $gm"
  fi
  steam="$HOME/.steam/debian-installation/steamapps"
  mkdir -p "$steam/common"
  link_new "$gm" "$steam/common/Balatro"

  # LuaJIT at the commit docs/development.md names; built once, kept with the VM's disk
  lj="$HOME/.cache/balatro-advisor-cloud/lj"
  if ! "$lj/src/luajit" -v 2>/dev/null | grep -q '^LuaJIT 2\.0\.5 '; then
    rm -rf "$lj"; mkdir -p "$(dirname "$lj")"
    git clone -q --branch v2.0 --single-branch https://github.com/LuaJIT/LuaJIT.git "$lj" \
      && git -C "$lj" checkout -q 0bf80b0 && make -C "$lj" >/dev/null 2>&1 || say "LuaJIT 2.0.5 didn't build: no parity tier"
  fi
  if [ -x "$lj/src/luajit" ]; then
    command -v luajit >/dev/null || ln -sfn "$lj/src/luajit" /usr/local/bin/luajit 2>/dev/null
    luajit -v 2>/dev/null | grep -q '^LuaJIT 2\.0\.5 ' || say "set BAV_LUAJIT=$lj/src/luajit for the parity tier (the \`luajit\` here isn't 2.0.5)"
  fi

  # The game's graphics libraries, checked each time: an install that failed is tried again
  if ! ldconfig -p | grep -q 'libEGL\.so\.1'; then
    { [ "$(id -u)" = 0 ] && apt-get update -qq && apt-get install -y -qq libegl1 libgl1-mesa-dri libgles2; } >/dev/null 2>&1 \
      || say "the game's graphics libraries (libegl1 libgl1-mesa-dri libgles2) didn't install: no bot runs until they do (rerun this)"
  fi

  # The bot's native setup, a snapshot of the main PC's (the clone's README.md): installed when the
  # archive is new here, so a rerun never resets the bot's save; one this script didn't make is left alone
  bot="$HOME/.local/share/love/BalatroBot"
  arc="$gm/native-bot.tar.gz"
  mark="$HOME/.cache/balatro-advisor-cloud/native-bot.sha256"
  if [ ! -f "$arc" ]; then
    say "no native-bot.tar.gz in $gm: no bot runs or parity tier here"
  elif ! (cd "$gm" && sha256sum -c --status native-bot.tar.gz.sha256 2>/dev/null); then
    say "WARNING: native-bot.tar.gz doesn't match its .sha256 in $gm: not installed"
  elif cmp -s "$gm/native-bot.tar.gz.sha256" "$mark" && [ -d "$data/native" ] && [ -d "$bot" ]; then
    say "the bot's native setup is in place"
  elif [ ! -f "$mark" ] && { [ -e "$data/native" ] || [ -e "$bot" ]; }; then
    say "a native setup this script didn't make is in $data/native or $bot: left as it is"
  elif pgrep -f "$data/native/love/bin/love" >/dev/null; then
    say "a new native setup waits: the bot's game is running; rerun this when it's done"
  else
    mkdir -p "$(dirname "$mark")"
    : > "$mark"   # ours from here on: an install cut halfway is made again, not taken for another's
    rm -rf "$(dirname "$mark")"/native-bot.unpack.*   # left by a run cut halfway
    x=$(mktemp -d "$(dirname "$mark")/native-bot.unpack.XXXXXX")
    if tar -xzf "$arc" --no-same-owner -C "$x" && mkdir -p "$data/native" "$bot" \
      && rsync -a --delete "$x/.local/share/balatro-advisor/native/" "$data/native/" \
      && rsync -a --delete "$x/.local/share/love/BalatroBot/" "$bot/"; then
      cp "$gm/native-bot.tar.gz.sha256" "$mark"
      say "the bot's native setup installed, as of $(git -C "$gm" log -1 --format=%cr -- native-bot.tar.gz): tools/botrun.py --game native"
    else
      say "the bot's native setup didn't install"
    fi
    rm -rf "$x"
  fi
  # The parity tier reads the game's settings and profile where Proton keeps them: the bot's, with
  # every joker unlocked as the owner's (a locked one changes what a shop draws)
  if [ -f "$mark" ] && [ -f "$bot/settings.jkr" ]; then
    app="$steam/compatdata/2379780/pfx/drive_c/users/steamuser/AppData/Roaming"
    mkdir -p "$app"
    link_new "$bot" "$app/Balatro"
  fi
fi
exit 0
