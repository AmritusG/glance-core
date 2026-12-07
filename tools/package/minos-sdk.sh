#!/usr/bin/env bash
# tools/package/minos-sdk.sh [minos] — puts Apple's MacOSX<minos>.sdk link stubs (.tbd files and SDKSettings, no
# headers) into KIT_SDK_HOME (default ~/Library/Developer/glance-kit/SDKs) for minos-check.sh. The SDK comes from
# Apple's own Command Line Tools package, as Software Update serves it (swcdn.apple.com, no account), pinned by URL and
# SHA-256 and refused unless pkgutil says it is signed by Apple; it is never copied into a repo (Apple's licence).
#
# 14.0: product 042-32697 of the macOS 14 software-update catalog, "Command Line Tools beta 7 for Xcode" 15.0, posted
# 2023-08-22, CLTools_macOSNMOS_SDK.pkg -> MacOSX14.0.sdk (ProductBuildVersion 23A5326c). The only CLT package left
# in Apple's catalog whose macOS 14 SDK is 14.0 (the next, 15.3 / 052-59890, carries 14.4: a symbol added in 14.1-14.4
# would pass with it). Apple ships only the newest CLT for the running macOS through softwareupdate; the final
# Xcode 15.0 needs an Apple ID download, which this kit does not do.
set -euo pipefail
die() { echo "minos-sdk: $*" >&2; exit 1; }
minos="${1:-14.0}"
case "$minos" in
    14.0)
        url="https://swcdn.apple.com/content/downloads/11/17/042-32697-A_1GOTVNQE4A/hy88qtn1sygbgxswlmbfdepd4pcg52xyrx/CLTools_macOSNMOS_SDK.pkg"
        sha="fa3eb19eceab6d27a3ff55860f6e7753bec8193845d03787fce9735e7efb7dc9"
        inner="Payload/Library/Developer/CommandLineTools/SDKs/MacOSX14.0.sdk";;
    *) die "no pinned SDK for minos $minos (add its Command Line Tools package here)";;
esac
home="${KIT_SDK_HOME:-$HOME/Library/Developer/glance-kit/SDKs}"
dest="$home/MacOSX$minos.sdk"
if [ -f "$dest/SDKSettings.json" ]; then echo "minos-sdk: $dest is there"; exit 0; fi
work="$(mktemp -d "${TMPDIR:-/tmp}/minos-sdk.XXXXXXXX")"
trap 'rm -rf "$work"' EXIT
echo "==> $url"
curl -fsSL --retry 3 -o "$work/sdk.pkg" "$url"
got="$(shasum -a 256 "$work/sdk.pkg" | cut -d' ' -f1)"
[ "$got" = "$sha" ] || die "SHA-256 $got, pinned $sha"
pkgutil --check-signature "$work/sdk.pkg" | grep -q "signed Apple Software" || die "the package is not signed by Apple"
pkgutil --expand-full "$work/sdk.pkg" "$work/x" >/dev/null
sdk="$work/x/$inner"
[ "$(/usr/libexec/PlistBuddy -c 'Print :Version' "$sdk/SDKSettings.plist")" = "$minos" ] || die "the package's SDK is not $minos"
# Keep the link stubs and the settings; headers, modules and the rest go.
find "$sdk" -type f ! -name '*.tbd' ! -name 'SDKSettings.*' -delete
find "$sdk" -type l ! -exec test -e {} \; -delete
find "$sdk" -depth -type d -empty -delete
mkdir -p "$home"
ditto "$sdk" "$dest"
echo "minos-sdk: $dest ($(find "$dest" -name '*.tbd' | wc -l | tr -d ' ') .tbd files, $(du -sh "$dest" | cut -f1))"
