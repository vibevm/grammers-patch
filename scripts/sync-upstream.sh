#!/usr/bin/env bash
# Mirror every upstream grammers branch and tag into our fork repository on
# GitHub and GitVerse. Never forces: a rejected ref means upstream rewrote
# history, and the owner decides what to keep.
#
# Usage: scripts/sync-upstream.sh [--dry-run] [<fork-tree>]
# The fork tree's `upstream` remote must point at Codeberg; any proxy it needs
# belongs in that repository's local git config, never here.
set -euo pipefail
dry=()
if [[ "${1:-}" == "--dry-run" ]]; then dry=(--dry-run); shift; fi
tree="${1:-$(cd "$(dirname "$0")/../.." && pwd)/grammers}"
remotes=(git@github.com:vibevm/grammers.git git@gitverse.ru:vibevm/grammers.git)

git -C "$tree" fetch --prune upstream '+refs/heads/*:refs/remotes/upstream/*' 'refs/tags/*:refs/tags/*'
mapfile -t heads < <(git -C "$tree" for-each-ref --format='%(refname:lstrip=3)' refs/remotes/upstream | grep -vx HEAD)
specs=()
for h in "${heads[@]}"; do specs+=("refs/remotes/upstream/$h:refs/heads/$h"); done
git -C "$tree" branch -f master upstream/master >/dev/null 2>&1 || true
status=0
for url in "${remotes[@]}"; do
	echo "== $url"
	if ! GIT_SSH_COMMAND="${GIT_SSH_COMMAND:-ssh -o BatchMode=yes -o ConnectTimeout=10}" \
		git -C "$tree" push "${dry[@]}" "$url" "${specs[@]}" 'refs/tags/*:refs/tags/*'; then
		status=1
	fi
done
exit $status
