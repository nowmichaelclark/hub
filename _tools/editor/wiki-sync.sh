#!/usr/bin/env bash
# Keep Otterwiki's copy of the wiki and the hub repo on GitHub in step.
#
# Otterwiki shows every Markdown file of its git repo as a page, from the
# repo's top. The pages are in the hub's wiki/ folder, next to _tools/ and
# .claude/. So Otterwiki gets its own repo, whose top is wiki/:
#
#   /app-data/hub         a full clone of the hub repo (Otterwiki never sees it)
#   /app-data/repository  Otterwiki's repo: the history of wiki/ only, made by
#                         "git subtree split", so page history still shows
#
# Usage (compose.yaml runs both):
#   wiki-sync.sh init   as root, once at each start: make the two repos
#   wiki-sync.sh        as www-data, every minute: one round of sync
#
# One round:
#   1. pull GitHub's main into the hub clone
#   2. copy each new Otterwiki commit into the hub clone, under wiki/
#   3. push the hub clone to GitHub
#   4. split wiki/ again and move Otterwiki's repo onto it
# Step 4 drops the Otterwiki commits that step 2 copied, because the same
# change is now in the split history.
#
# Needs: git with "git subtree", and HUB_REMOTE in the environment (the
# GitHub URL with the token). A clash stops the round and logs
# "wiki-sync: ..."; nothing is lost, and the next round tries again.
set -u
HUB=${HUB_DIR:-/app-data/hub}
REPO=${REPO_DIR:-/app-data/repository}
PREFIX=${WIKI_PREFIX:-wiki}

log() { echo "wiki-sync: $*" >&2; }

split() {
    # The history of wiki/ as its own branch, wiki-only, in the hub clone.
    local new
    new=$(git -C "$HUB" subtree split -q --prefix="$PREFIX" HEAD) || return 1
    git -C "$HUB" update-ref refs/heads/wiki-only "$new"
}

init() {
    if ! git subtree -h >/dev/null 2>&1 && [ ! -x "$(git --exec-path)/git-subtree" ]; then
        log "this git has no 'git subtree'; the editor cannot start"
        exit 1
    fi
    if [ ! -d "$HUB/.git" ]; then
        rm -rf "$HUB"
        git clone -q "$HUB_REMOTE" "$HUB" || { log "clone from GitHub failed"; exit 1; }
    else
        git -C "$HUB" remote set-url origin "$HUB_REMOTE"
    fi
    # A repository from the setup before the move (the whole hub repo) would
    # show every page as wiki/Page. Keep it aside, untouched.
    if [ -d "$REPO/.git" ] && [ -d "$REPO/$PREFIX" ] && [ -d "$REPO/_tools" ]; then
        local old="$REPO.before-wiki-folder"
        log "moving the old full-repo copy aside to $old"
        rm -rf "$old"
        mv "$REPO" "$old"
    fi
    split || { log "git subtree split failed"; exit 1; }
    if [ ! -d "$REPO/.git" ]; then
        rm -rf "$REPO"
        git clone -q --branch wiki-only "$HUB" "$REPO"
        git -C "$REPO" checkout -q -B main origin/wiki-only
    fi
    git -C "$REPO" remote set-url origin "$HUB"
}

sync_round() {
    # 1. GitHub's changes into the hub clone.
    if ! git -C "$HUB" pull -q --rebase origin main; then
        git -C "$HUB" rebase --abort 2>/dev/null
        log "pull from GitHub failed"
        return 0
    fi
    # 2. Otterwiki's new commits into the hub clone, under wiki/.
    git -C "$REPO" fetch -q origin wiki-only || { log "fetch in Otterwiki's repo failed"; return 0; }
    local c
    for c in $(git -C "$REPO" rev-list --reverse --no-merges origin/wiki-only..HEAD); do
        git -C "$HUB" fetch -q "$REPO" "$c" || { log "fetch of $c failed"; return 0; }
        if ! git -C "$HUB" cherry-pick --allow-empty -Xsubtree="$PREFIX" "$c" >/dev/null 2>&1; then
            git -C "$HUB" cherry-pick --abort 2>/dev/null
            log "an edit here clashes with one on GitHub ($c)"
            return 0
        fi
    done
    # 3. The hub clone to GitHub. If this fails, the next round pulls and tries again.
    git -C "$HUB" push -q origin HEAD:main 2>/dev/null || log "push to GitHub failed"
    # 4. Otterwiki's repo onto the new split.
    split || { log "git subtree split failed"; return 0; }
    git -C "$REPO" fetch -q origin wiki-only || return 0
    if ! git -C "$REPO" -c advice.skippedCherryPicks=false rebase -q --autostash origin/wiki-only >/dev/null 2>&1; then
        git -C "$REPO" rebase --abort 2>/dev/null
        log "could not move Otterwiki's repo onto GitHub's pages"
    fi
    return 0
}

case "${1:-}" in
    init) init ;;
    "") sync_round ;;
    *) echo "usage: wiki-sync.sh [init]" >&2; exit 2 ;;
esac
