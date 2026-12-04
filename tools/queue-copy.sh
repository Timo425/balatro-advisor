#!/usr/bin/env bash
# The owner's read-only copy of the work queue (docs/queue.md, as on origin/main) in the Obsidian
# vault, `Arvutimängud/Balatro/advisor-queue.md`, for reading in Obsidian. One writer, the main PC
# (its chats' start, tools/pull-fixtures.sh, and its 10-minute timer, tools/push-data.sh), so
# Syncthing never meets two versions; the other machines get it by Syncthing. Written only after a
# fetch that worked and from a newer commit than the copy holds, and never over a copy edited by
# hand (its text no longer matches the hash in its first line): that is reported, for a chat to
# carry the edit into docs/queue.md first. Never fails.
repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
vault="${BAV_VAULT:-/media/timo/Storage/Proton Drive/Obsidian/Obsidian hoidla/Arvutimängud/Balatro}"
[ -d "$vault" ] || exit 0
timeout 60 git -C "$repo" fetch -q origin main 2>/dev/null || exit 0
ref=origin/main
git -C "$repo" cat-file -e "$ref:docs/queue.md" 2>/dev/null || exit 0
f="$vault/advisor-queue.md"
ts=$(git -C "$repo" log -1 --format=%ct "$ref" -- docs/queue.md)
if [ -f "$f" ]; then
  read -r _ _ have sum _ < <(head -1 "$f")
  case "$have" in ''|*[!0-9]*) have="";; esac
  if [ -n "$have" ]; then
    [ "$(tail -n +3 "$f" | sha1sum | cut -c1-12)" = "$sum" ] \
      || { echo "WARNING: the vault's advisor-queue.md was edited by hand (or by a chat on the old rules): carry the edit into docs/queue.md, then delete the vault copy so it's written again."; exit 0; }
    [ "$have" -ge "$ts" ] && exit 0
  fi
fi
h=$(git -C "$repo" log -1 --format='%h, %ci' "$ref" -- docs/queue.md)
body=$(git -C "$repo" show "$ref:docs/queue.md") || exit 0
sum=$(printf '%s\n' "$body" | sha1sum | cut -c1-12)
{
  echo "<!-- queue-copy $ts $sum --> _Read-only copy of the balatro-advisor repo's \`docs/queue.md\` (commit $h); edits here are not read. Chats change the queue there and claim cards with \`tools/claim.py\`. Until 2026-12-04 this file was the queue itself: its history is in this vault's git backup._"
  echo
  printf '%s\n' "$body"
} > "$f.tmp" && mv "$f.tmp" "$f"
exit 0
