#!/bin/bash
# Apply the GL4Metal overlay to a local clone of the Amethyst fork, commit it, and (optionally)
# push the branch and open the pull request.
#
# This exists because the sandbox this overlay was written in can read the Amethyst fork but has no
# write access to it. Run this from a machine whose `gh` is authorised for the fork.
#
# Usage:
#   contrib/amethyst-gl4metal/apply.sh [--workdir DIR] [--push]
#
#   --workdir DIR   where to clone (default: a fresh mktemp -d)
#   --push          push the branch and open the PR (needs `gh auth status` to succeed)
#
# Without --push it stops after committing locally and prints the diff summary, which is enough to
# inspect or build the result.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
repo="${AMETHYST_REPO:-https://github.com/vetcuongje-boop/Amethyst-iOS-VIP.git}"
base_branch="${AMETHYST_BASE:-master}"
patch="$here/patches/0001-gl4metal-renderer.patch"
branch="feat/gl4metal-renderer"

workdir=""
push=0
while [ $# -gt 0 ]; do
    case "$1" in
        --workdir) workdir="$2"; shift 2 ;;
        --push) push=1; shift ;;
        -h|--help) sed -n '2,20p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "unknown argument: $1" >&2; exit 2 ;;
    esac
done

[ -f "$patch" ] || { echo "error: $patch not found" >&2; exit 1; }
command -v git >/dev/null || { echo "error: git is required" >&2; exit 1; }

if [ -z "$workdir" ]; then
    workdir="$(mktemp -d)"
    echo "Cloning into $workdir"
    git clone --branch "$base_branch" "$repo" "$workdir"
else
    mkdir -p "$workdir"
    if [ ! -d "$workdir/.git" ]; then
        git clone --branch "$base_branch" "$repo" "$workdir"
    fi
fi

cd "$workdir"

if [ -n "$(git status --porcelain)" ]; then
    echo "error: $workdir has uncommitted changes; refusing to patch over them" >&2
    exit 1
fi

# A fresh clone in a bare environment has no committer identity; use the authenticated GitHub
# login rather than failing half-way through, but only locally to this clone.
if ! git config user.email >/dev/null || ! git config user.name >/dev/null; then
    login="$(gh api user --jq .login 2>/dev/null || echo unknown)"
    git config user.name "$login"
    git config user.email "${login}@users.noreply.github.com"
    echo "Set a local committer identity: $login <${login}@users.noreply.github.com>"
fi

echo "Checking the patch applies to $(git rev-parse --short HEAD) ($(git branch --show-current))"

if git show-ref --verify --quiet "refs/heads/$branch"; then
    git checkout "$branch"
else
    git checkout -b "$branch"
fi

# `git am`, not `git apply`: the patch adds a submodule gitlink (160000), and git apply turns that
# into an empty file instead -- the submodule would silently never be registered.
git am --3way "$patch"

echo
echo "Committed on $branch:"
git --no-pager log --oneline -1
git --no-pager show --stat --oneline HEAD | tail -n +2

echo
echo "Next:"
echo "  git -C $workdir submodule update --init --recursive Natives/external/gl4metal"
echo "  git -C $workdir/Natives/external/gl4metal submodule update --init --recursive"
echo "  export SDKPATH=\"\$(xcrun --sdk iphoneos --show-sdk-path)\" && make -C $workdir native"

if [ "$push" = 0 ]; then
    echo
    echo "Not pushed. Re-run with --push to push and open the pull request."
    exit 0
fi

gh auth status >/dev/null 2>&1 || { echo "error: --push needs an authenticated gh" >&2; exit 1; }
git push -u origin "$branch"
# `gh` infers the repository from the origin remote, so no --repo is needed (and a slug guessed
# from the URL would be wrong for a remote like git@github.com:owner/repo.git).
gh pr create --base "$base_branch" --head "$branch" \
    --title "GL4Metal renderer (OpenGL 3.3 Core on Metal), iOS 16+" \
    --body-file "$here/pr-body.md"
