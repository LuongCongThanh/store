#!/usr/bin/env bash
# One-command install and update of the delivering-tickets skill (macOS, Linux, Git Bash on Windows).
#   curl -fsSL <raw>/install.sh | bash                            # global: every project on this machine
#   curl -fsSL <raw>/install.sh | bash -s -- --project            # this project only (run from its root)
#   curl -fsSL <raw>/install.sh | bash -s -- --project --dir PATH # another project
#   ... --dry-run                                                  # fetch the skill and dt, then print the plan only
# Env: DT_REPO (git URL), DT_REF (branch or tag, default the latest release), DT_RELEASE_BASE (mirror of the release downloads).
set -euo pipefail

REPO="${DT_REPO:-https://github.com/LuongCongThanh/delivery-ticket.git}"
REF="${DT_REF:-}"
RELEASES="${DT_RELEASE_BASE:-${REPO%.git}/releases/download}"
NAME="delivering-tickets"
SCOPE="global"
DIR="$PWD"
DRY_RUN=0

die() { echo "delivering-tickets: $*" >&2; exit 1; }
checksum() { if command -v sha256sum >/dev/null 2>&1; then sha256sum; else shasum -a 256; fi | cut -d ' ' -f 1; }

while [ $# -gt 0 ]; do
  case "$1" in
    --project) SCOPE="project" ;;
    --global) SCOPE="global" ;;
    --dir) [ $# -ge 2 ] || die "--dir needs a path"; DIR="$2"; shift ;;
    --dry-run) DRY_RUN=1 ;;
    -h|--help) sed -n '2,7p' "$0" 2>/dev/null || true; exit 0 ;;
    *) die "unknown option: $1" ;;
  esac
  shift
done

command -v git >/dev/null 2>&1 || die "git is required"

# The names dt.sh and the release files use.
EXE="" OS="" CPU=""
case "$(uname -s)" in
  Darwin) OS=macos ;;
  Linux) OS=linux ;;
  MINGW*|MSYS*|CYGWIN*) OS=windows EXE=.exe ;;
esac
CPU="$(uname -m)"
case "$OS ${PROCESSOR_IDENTIFIER:-}" in "windows ARM"*) CPU=arm64 ;; esac
case "$CPU" in
  x86_64|amd64) CPU=x64 ;;
  arm64|aarch64) CPU=arm64 ;;
esac
ASSET="dt-$OS-$CPU$EXE"

# The tag of the latest published release. A tag without a release has no binaries yet, so tags are not asked.
latest() {
  local url
  if [ -n "${DT_RELEASE_BASE:-}" ]; then
    curl -fsSL "$RELEASES/latest" 2>/dev/null | tr -d '\r\n'
    return
  fi
  url="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "${REPO%.git}/releases/latest" 2>/dev/null)" || url=""
  case "$url" in
    */releases/tag/*) echo "${url##*/}" ;;
    *) command -v gh >/dev/null 2>&1 && gh release view --repo "${REPO%.git}" --json tagName --jq .tagName 2>/dev/null ;;
  esac
}
# fetch <release version> <file name> <target>: gh reads a private repo that curl cannot.
# The shell opens the target, because curl for Windows cannot open every path with accents.
fetch() {
  curl -fsSL "$RELEASES/v$1/$2" 2>/dev/null >"$3" && return
  [ -z "${DT_RELEASE_BASE:-}" ] && command -v gh >/dev/null 2>&1 \
    && gh release download "v$1" --repo "${REPO%.git}" --pattern "$2" --output - 2>/dev/null >"$3"
}
version_in() { tr -d '\r' | sed -n 's/^version: *//p' | head -n 1; }
# newer <a> <b>: version a is higher than b.
newer() {
  awk -v a="$1" -v b="$2" 'BEGIN { split(a, x, "."); split(b, y, "."); for (i = 1; i <= 3; i++) if (x[i] + 0 != y[i] + 0) exit !(x[i] + 0 > y[i] + 0); exit 1 }'
}
# git in the skill folder. Git Bash would rewrite arguments such as a:b as Windows paths.
skill_git() { (cd "$DEST" && MSYS_NO_PATHCONV=1 git "$@"); }

# An update replaces the files of the skill: work that exists only in this copy stops it.
check_copy() {
  local changed unpushed branch
  changed="$(skill_git status --porcelain --untracked-files=no)" || die "cannot read the git state of $DEST"
  unpushed="$(skill_git rev-list -n 1 HEAD --not --remotes --tags)" || die "cannot read the history of $DEST"
  [ -z "$changed" ] \
    || die "$DEST has uncommitted changes: commit and push them, or discard them, then rerun. Nothing was changed"
  [ -z "$unpushed" ] \
    || die "$DEST has commits that were not pushed: push them, then rerun. Nothing was changed"
  branch="$(skill_git branch --show-current)"
  case "$branch" in
    ""|main|"$REF") ;;
    *) die "$DEST is on branch $branch, a development copy: switch it to main, or set DT_REF=$branch, then rerun. Nothing was changed" ;;
  esac
}
# Fetch $REF; KIND becomes branch or tag, TARGET its commit.
fetch_ref() {
  local refs depth=""
  refs="$(skill_git ls-remote origin "refs/heads/$REF" "refs/tags/$REF")" || die "cannot read $(skill_git remote get-url origin)"
  case "$refs" in
    *"refs/heads/$REF"*)
      KIND=branch
      skill_git fetch --quiet origin "+refs/heads/$REF:refs/remotes/origin/$REF"
      TARGET="$(skill_git rev-parse "refs/remotes/origin/$REF")" ;;
    *"refs/tags/$REF"*)
      KIND=tag
      # A full clone must stay full.
      [ "$(skill_git rev-parse --is-shallow-repository)" = false ] || depth="--depth=1"
      skill_git fetch --quiet $depth origin "+refs/tags/$REF:refs/tags/$REF"
      TARGET="$(skill_git rev-parse "refs/tags/$REF^{commit}")" ;;
    *) die "there is no branch or tag $REF" ;;
  esac
}
switch_to_target() {
  if [ "$KIND" = tag ]; then
    skill_git checkout --quiet --detach "$TARGET"
  elif skill_git rev-parse --quiet --verify "refs/heads/$REF" >/dev/null; then
    skill_git checkout --quiet "$REF"
    skill_git merge --quiet --ff-only "$TARGET"
  else
    skill_git checkout --quiet -b "$REF" "$TARGET"
  fi
}

# Put the dt of commit $TARGET into $TMP, verified: the release binary for this machine, or a build from source when
# there is none. Leaves no $TMP/dt when the installed one is already right.
prepare_dt() {
  local version sum source="$DEST"
  version="$(skill_git show "$TARGET:SKILL.md" | version_in)"
  if fetch "$version" SHA256SUMS "$TMP/SHA256SUMS"; then
    sum="$(tr -d '\r' <"$TMP/SHA256SUMS" | sed -n "s/^\([0-9a-f]\{64\}\) [ *]$ASSET\$/\1/p")"
    [ -n "$sum" ] || die "release v$version has no $ASSET"
    if [ -f "$BIN/dt$EXE" ] && [ "$(checksum <"$BIN/dt$EXE")" = "$sum" ]; then
      echo "DT $version is up to date"
    else
      echo "DOWNLOAD $ASSET $version"
      fetch "$version" "$ASSET" "$TMP/dt$EXE" || die "cannot download $ASSET of release v$version"
      [ "$(checksum <"$TMP/dt$EXE")" = "$sum" ] || die "$ASSET does not match the checksum of release v$version: nothing was installed"
      chmod +x "$TMP/dt$EXE"
    fi
  elif command -v cargo >/dev/null 2>&1; then
    echo "BUILD dt $version (release v$version cannot be downloaded)"
    rm -f "$TMP/SHA256SUMS"
    if [ "$TARGET" != "$(skill_git rev-parse HEAD)" ]; then
      source="$TMP/source"
      skill_git worktree add --quiet --detach "bin/${TMP##*/}/source" "$TARGET"
    fi
    cargo build --quiet --release --locked --manifest-path "$source/rust/Cargo.toml" --target-dir "$DEST/rust/target"
    cp "$DEST/rust/target/release/dt$EXE" "$TMP/dt$EXE"
  else
    die "cannot download release v$version from $RELEASES, and there is no Rust toolchain to build it: check the connection and your access to the repo, or install Rust (https://rustup.rs), then rerun"
  fi
}
place_dt() {
  if [ -f "$TMP/dt$EXE" ]; then
    # Windows renames a program that runs, such as the dt of `dt update`, but does not replace it.
    if [ -n "$EXE" ] && [ -f "$BIN/dt$EXE" ]; then mv -f "$BIN/dt$EXE" "$BIN/old.$$$EXE"; fi
    mv -f "$TMP/dt$EXE" "$BIN/dt$EXE"
  fi
  if [ -f "$TMP/SHA256SUMS" ]; then mv -f "$TMP/SHA256SUMS" "$BIN/SHA256SUMS"; else rm -f "$BIN/SHA256SUMS"; fi
}
clean_up() {
  [ -n "${TMP:-}" ] || return 0
  rm -rf "$TMP"
  skill_git worktree prune
  # The one that still runs stays until the next update.
  rm -f "$BIN"/old.* 2>/dev/null || true
}

if [ "$SCOPE" = "project" ]; then
  [ -d "$DIR" ] || die "project folder not found: $DIR"
  DIR="$(cd "$DIR" && pwd)"
  DEST="$DIR/.agents/skills/$NAME"
else
  DEST="${DT_HOME:-$HOME}/.agents/skills/$NAME"
fi
[ -d "$DEST/.git" ] || [ ! -e "$DEST" ] || die "$DEST exists and is not a git clone of the skill: move it aside, then rerun"
[ ! -d "$DEST/.git" ] || check_copy

CHOSEN="$REF"
if [ -z "$REF" ]; then
  REF="$(latest)" || REF=""
  [ -n "$REF" ] || die "cannot find the latest release of ${REPO%.git}: check the connection and your access to the repo, or set DT_REF=main to take the branch"
fi

OLD="" KIND="" TARGET=""
if [ -d "$DEST/.git" ]; then
  OLD="$(version_in <"$DEST/SKILL.md")"
  if [ -z "$CHOSEN" ] && ! newer "${REF#v}" "$OLD"; then
    echo "KEEP $DEST: $OLD, and the latest release is ${REF#v}"
    TARGET="$(skill_git rev-parse HEAD)"
  else
    echo "UPDATE $DEST: $OLD -> $REF"
    fetch_ref
  fi
else
  echo "CLONE $REPO ($REF) -> $DEST"
  mkdir -p "$(dirname "$DEST")"
  git -c advice.detachedHead=false clone --quiet --depth 1 --branch "$REF" "$REPO" "$DEST"
  TARGET="$(skill_git rev-parse HEAD)"
fi

BIN="$DEST/bin"
mkdir -p "$BIN"
TMP="$(mktemp -d "$BIN/new.XXXXXX")"
trap clean_up EXIT
# dt first: when it cannot be had, the skill and its dt stay as they were.
prepare_dt
[ -z "$KIND" ] || switch_to_target
place_dt

set -- install
[ "$DRY_RUN" = 1 ] || set -- "$@" --apply
[ "$SCOPE" = "global" ] || set -- "$@" --project --dir "$DIR"
# An older release that DT_REF asked for may not know --since.
if [ -n "$OLD" ] && "$BIN/dt$EXE" install --help | grep -q -e --since; then set -- "$@" --since "$OLD"; fi
"$BIN/dt$EXE" "$@" || die "the skill is installed, but the links or companion skills are not complete: see the lines above, then rerun"

if [ "$DRY_RUN" = 1 ]; then
  echo "DRY RUN ($SCOPE): skill and dt fetched, nothing linked or installed. Rerun without --dry-run to apply."
else
  echo "DONE ($SCOPE). Restart your agent session so it loads the skill."
fi
