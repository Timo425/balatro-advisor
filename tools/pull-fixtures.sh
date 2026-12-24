#!/usr/bin/env bash
# SessionStart hook (.claude/settings.json): bring tests/fixtures/private up to date with the
# private fixtures repo (CLAUDE.md, "Private fixtures"), or say why it can't. Never fails.
d="${CLAUDE_PROJECT_DIR:-.}/tests/fixtures/private"
# The claims on the queue's cards (tools/claim.py; docs/queue.md's header), read at the given commit:
# HEAD after a pull, the fetched remote when the pull failed. An unpaused claim unchanged for a day is
# named, for the owner's word on whether its chat still runs. Files in cloud-outbox/ are a session's
# on the rules before 2026-12-04 (docs/decisions.md D23): their edits go into docs/queue.md.
claims() {
  local n stale="" f ts
  n=$(git -C "$d" ls-tree --name-only "$1" claims/ 2>/dev/null | grep -c '\.md$')
  for f in $(git -C "$d" ls-tree --name-only "$1" claims/ 2>/dev/null | grep '\.md$'); do
    # Match claim.py's explicit pause markers at the same revision as the age.
    git -C "$d" show "$1:$f" | grep -Eiq '^- State:[[:blank:]]*(step [0-9]+ )?paused:' && continue
    ts=$(git -C "$d" log -1 --format=%ct "$1" -- "$f")
    [ -n "$ts" ] && [ $(( $(date +%s) - ts )) -gt 86400 ] && stale="$stale $(basename "$f" .md)"
  done
  echo "Claims on queue cards: $n$2 (tools/claim.py list).${stale:+ STALE (no change for a day: ask the owner whether its chat still runs):$stale}"
  n=$(git -C "$d" ls-tree --name-only "$1" reviews/owed/ 2>/dev/null | grep -c '/soon-')
  f=$(git -C "$d" ls-tree --name-only "$1" reviews/owed/ 2>/dev/null | grep -c '/later-')
  [ $((n + f)) -gt 0 ] && echo "Outside reviews owed: $n soon, $f later (tests/fixtures/private/reviews/owed/, its README says how)."
  n=$(git -C "$d" ls-tree --name-only "$1" cloud-outbox/ 2>/dev/null | grep -c '\.md$')
  [ "$n" -gt 0 ] && echo "OLD-RULES FILES: $n in the fixtures repo's cloud-outbox/, left by a session started before 2026-12-04: carry each into docs/queue.md or claims/ (tools/claim.py), then git rm it."
}
if [ ! -d "$d" ]; then
  echo "No private fixtures here (a cloud session, or not cloned yet: gh repo clone Timo425/balatro-advisor-fixtures tests/fixtures/private)."
elif [ ! -d "$d/.git" ]; then
  echo "WARNING: tests/fixtures/private is not a clone of the private fixtures repo yet: join it first (CLAUDE.md, \"Private fixtures\")."
elif timeout 60 git -C "$d" pull --ff-only -q 2>/dev/null; then
  dirty=$(git -C "$d" status --porcelain | wc -l)
  ahead=$(git -C "$d" rev-list --count @{u}..HEAD 2>/dev/null || echo 0)
  msg="Fixtures pulled (at $(git -C "$d" log -1 --format='%h, %cr'))."
  [ "$dirty" -gt 0 ] && msg="$msg $dirty uncommitted change(s) in tests/fixtures/private."
  [ "$ahead" -gt 0 ] && msg="$msg $ahead commit(s) not pushed."
  echo "$msg"
  claims HEAD ""
else
  echo "WARNING: fixture pull failed (offline, or local changes in the way): tests/fixtures/private may be stale; see git status there."
  # A failed pull must not hide the cloud's results: read the outbox from the fetched remote.
  if timeout 60 git -C "$d" fetch -q 2>/dev/null; then
    behind=$(git -C "$d" rev-list --count HEAD..@{u} 2>/dev/null || echo "?")
    # Uncommitted files the remote also changed: what stops the fast-forward. Each holds some
    # chat's work (a claim's fixtures): its chat commits it, never discard it unseen.
    blocking=$(comm -12 <(git -C "$d" diff --name-only HEAD | sort) \
      <(git -C "$d" diff --name-only HEAD...@{u} 2>/dev/null | sort) | tr '\n' ' ')
    echo "  $behind commit(s) behind origin.${blocking:+ Uncommitted here and changed there: $blocking}"
    claims @{u} " (on origin, not pulled here)"
  fi
fi

# The run data (the owner's play history, the bot's runs, calibration) is made on the main PC.
# Devices get its live data folder by Syncthing (since 2026-11-01): the Windows laptop receives it
# (Receive Only) and balatro-pull.ps1 copies it into its own data folder, which every tool reads
# and which also holds the laptop's own files, in seconds, so at every chat's start. The WSL
# laptop's Windows side receives the same folder (Receive Only), WSL mounts it read-only and
# ~/.local/bin/balatro-pull copies it with rsync, also at every chat's start (since 2026-11-02;
# before, it downloaded the main PC's 3-hourly Proton backup with rclone). See the vault's
# advisor-windows-laptop.md / advisor-second-machine.md. Every chat is told how fresh the data
# is. The main PC has neither: skip. A machine's own bot runs go the other way, through a send-only Syncthing folder
# (`bot-<machine>/`, botrun's BAV_BOT_DIR).
data="$HOME/.local/share/balatro-advisor"
stamp="$data/last-pull" result="$data/last-pull.result" log="$data/last-pull.log"
pull="" every=0
if [ -x "$HOME/.local/bin/balatro-pull" ]; then
  pull="nice -n 19 $HOME/.local/bin/balatro-pull"
elif [ -f "$HOME/.local/bin/balatro-pull.ps1" ] && command -v powershell.exe >/dev/null; then
  pull="powershell.exe -NoProfile -ExecutionPolicy Bypass -File $(cygpath -w "$HOME/.local/bin/balatro-pull.ps1" 2>/dev/null || echo "$HOME/.local/bin/balatro-pull.ps1")"
fi
if [ -n "$pull" ]; then
  mkdir -p "$data"
  age_h() { echo $(( ($(date +%s) - $(date -r "$1" +%s)) / 3600 )); }
  if [ ! -f "$stamp" ] || [ "$(age_h "$stamp")" -ge "$every" ]; then
    touch "$stamp"
    ( if $pull >"$log" 2>&1; then echo ok >"$result"; else echo "failed (exit $?)" >"$result"; fi ) </dev/null >/dev/null 2>&1 &
    disown 2>/dev/null
    started=" A new pull started in the background."
  fi
  if [ -f "$result" ]; then
    last="$(cat "$result")"
    when="$(age_h "$result")"
    if [ "$last" != ok ]; then
      echo "WARNING: the last pull of the run data (history, bot runs) from the main PC $last, ${when}h ago; see $log.${started:-}"
    elif [ "$when" -ge 48 ]; then
      echo "WARNING: the run data (history, bot runs) was last pulled ${when}h ago: it may be stale.${started:-}"
    else
      echo "Run data (history, bot runs) pulled from the main PC ${when}h ago.${started:-}"
    fi
  else
    echo "Run data (history, bot runs): no finished pull yet on this machine.${started:-}"
  fi
fi

# Branches cloud sessions left on GitHub, once all in main and a day old
[ "${CLAUDE_CODE_REMOTE:-}" = true ] || timeout 45 bash "${CLAUDE_PROJECT_DIR:-.}/tools/prune-branches.sh"

# The vault's read-only copy of docs/queue.md (writes only on the main PC)
[ "${CLAUDE_CODE_REMOTE:-}" = true ] || bash "${CLAUDE_PROJECT_DIR:-.}/tools/queue-copy.sh"

# The main PC mirrors the run data every 10 minutes (tools/push-data.sh, by
# a systemd user timer): say when its last run failed or it stopped running.
log="$HOME/.local/share/balatro-advisor-mirror/.git/last-push.log"
if [ -z "$pull" ] && [ "${CLAUDE_CODE_REMOTE:-}" != true ] && [ -d "${log%/*}" ]; then
  [ -f "$log" ] && grep -q '^push-data: \(pushed\|nothing new\)' "$log" \
    || echo "WARNING: the last run-data push to the cloud's data repo failed or never ran: see $log"
  [ -n "$(find "$log" -mmin -30 2>/dev/null)" ] || echo "WARNING: the run-data push hasn't run for 30 minutes: install or check its timer (tools/push-data.sh --install; systemctl --user status balatro-push-data.timer)"
fi
