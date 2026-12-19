#!/bin/sh
# Runs the dt version pinned in dt.lock from a cache on this machine: no skill, agent, Node.js or Rust toolchain needed.
#   sh dt.sh setup        download the pinned binary once and verify its checksum
#   sh dt.sh hook <name>  what the project's hooks call; works offline
# Written by `dt install-hooks`; `dt install-hooks --upgrade --write` moves the pin.
lock=$(dirname -- "$0")/dt.lock

stop() {
  echo "delivery hooks: $1" >&2
  exit 1
}
# From stdin: sha256sum escapes some file names, and then its first field is not the bare checksum.
checksum() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum; else shasum -a 256; fi | cut -d ' ' -f 1
}

ext=
case $(uname -s) in
  Darwin) os=macos ;;
  Linux) os=linux ;;
  MINGW* | MSYS* | CYGWIN*) os=windows ext=.exe ;;
  *) stop "there is no dt build for $(uname -s)" ;;
esac
cpu=$(uname -m)
# The x64 Git for Windows reports x86_64 on an ARM machine.
case "$os ${PROCESSOR_IDENTIFIER:-}" in "windows ARM"*) cpu=arm64 ;; esac
case $cpu in
  x86_64 | amd64) cpu=x64 ;;
  arm64 | aarch64) cpu=arm64 ;;
  *) stop "there is no dt build for $cpu" ;;
esac
target=$os-$cpu

[ -f "$lock" ] || stop "$lock is missing: restore it, or run dt install-hooks again"
version= repo= sha= cr=$(printf '\r')
while read -r name value hash || [ -n "$name" ]; do
  value=${value%"$cr"} hash=${hash%"$cr"}
  case "$name $value" in
    "version "*) version=$value ;;
    "repo "*) repo=$value ;;
    "sha256 $target") sha=$hash ;;
  esac
done <"$lock"
[ -n "$sha" ] || stop "$lock pins no checksum for $target: run dt install-hooks --upgrade --write with the skill on this machine"
bin=${DT_CACHE_DIR:-$HOME/.cache/delivering-tickets}/$sha/dt$ext

if [ "${1:-}" = setup ]; then
  if [ ! -f "$bin" ] || [ "$(checksum <"$bin")" != "$sha" ]; then
    url=${DT_RELEASE_BASE:-$repo/releases/download}/v$version/dt-$target$ext
    part=$bin.$$
    mkdir -p "$(dirname -- "$bin")" || stop "cannot create $(dirname -- "$bin")"
    # gh reads a private repo that curl cannot. The shell opens the file: curl for Windows fails on some accents.
    curl -fsSL "$url" >"$part" || { [ -z "${DT_RELEASE_BASE:-}" ] && command -v gh >/dev/null 2>&1 &&
      gh release download "v$version" --repo "$repo" --pattern "dt-$target$ext" --output - >"$part"; } ||
      { rm -f "$part"; stop "cannot download $url"; }
    [ "$(checksum <"$part")" = "$sha" ] || { rm -f "$part"; stop "the file at $url does not have the checksum pinned in $lock"; }
    chmod +x "$part" && mv -f "$part" "$bin" || stop "cannot write $bin"
  fi
  echo "dt $version is ready: $bin"
  exit 0
fi

[ -f "$bin" ] || stop "dt $version is not set up on this machine. Run: sh \"$0\" setup"
[ "$(checksum <"$bin")" = "$sha" ] || stop "the cached dt $version does not match its checksum. Run: sh \"$0\" setup"
exec "$bin" "$@"
