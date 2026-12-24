#!/usr/bin/env bash
# Deletes the branches cloud sessions leave on GitHub, in this repo and the private fixtures
# (docs/cloud-sessions.md): run by tools/pull-fixtures.sh at a local chat's start. A session pushes
# its `claude/*` branch as a backup while it works, or because its stop hook asks, then lands on
# main itself, so no merged PR ever takes the branch away.
# Only a `claude/*` branch whose every commit is in origin/main and whose last one is over a day old
# goes: nothing is lost, and one with unmerged work stays however old. The delete names the commit
# that was checked, so a branch pushed to meanwhile stays too. Never fails; silent with nothing to do.
#   tools/prune-branches.sh [--dry-run]
export GIT_TERMINAL_PROMPT=0
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
for repo in "$root" "$root/tests/fixtures/private"; do
  [ -e "$repo/.git" ] || continue
  timeout 30 git -C "$repo" fetch -q --prune origin 2>/dev/null || continue
  specs=() leases=() names=""
  while read -r sha ts name; do
    [ $(( $(date +%s) - ts )) -gt 86400 ] || continue
    git -C "$repo" merge-base --is-ancestor "$sha" refs/remotes/origin/main 2>/dev/null || continue
    leases+=("--force-with-lease=refs/heads/$name:$sha") specs+=(":refs/heads/$name") names="$names ${name#claude/}"
  done < <(git -C "$repo" for-each-ref --format='%(objectname) %(committerdate:unix) %(refname:lstrip=3)' refs/remotes/origin/claude/)
  [ ${#specs[@]} -gt 0 ] || continue
  what="${#specs[@]} cloud branch(es) already in main, $(basename "$(git -C "$repo" remote get-url origin)" .git):$names"
  if [ "${1:-}" = --dry-run ]; then
    echo "Would delete $what"
  elif timeout 60 git -C "$repo" push -q "${leases[@]}" origin "${specs[@]}" 2>/dev/null; then
    echo "Deleted $what"
  fi
done
exit 0
