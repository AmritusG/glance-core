#!/usr/bin/env bash
# tools/package/minos-check.sh <binary | .app> — refuses a binary that needs a system library or symbol its own minos
# does not have. MaCrate 0.17.3 (minos 14.0, built on macOS 27 with the 27.2 SDK) imported _sqlite3_set_clientdata from
# /usr/lib/libsqlite3.dylib, which only macOS 26 and later export: dyld stopped it at launch on macOS 14 and 15
# ("Symbol not found", DYLD code 4). Nothing in the build saw it: rustc and ld link against the build SDK's .tbd files,
# which list what the NEWEST system exports, and a C symbol from libsqlite3 carries no availability attribute.
#
# The source of truth is Apple's own SDK for the minos (MacOSX<minos>.sdk, its .tbd stubs: what that macOS release
# exports), checked by Apple's own linker: for every slice, for every system library the slice loads (LC_LOAD_DYLIB,
# LC_REEXPORT_DYLIB, LC_LOAD_UPWARD_DYLIB), `ld -platform_version macos <minos> <sdk> -syslibroot <minos SDK>` links that
# one library's .tbd with `-u <symbol>` for every non-weak symbol the slice binds from it. ld follows the .tbd's
# re-exports as dyld does (two-level namespace: a symbol is looked for in its own library and what that re-exports),
# so a symbol the minos library does not have fails here exactly as it fails in dyld. A library missing from the minos
# SDK fails unless the binary loads it weakly. Weak imports pass (dyld binds them to NULL). Libraries outside /usr/lib
# and /System (none in the family's apps) are refused: their availability is not Apple's data.
#
# The minos SDK is found in KIT_SDK_HOME (default ~/Library/Developer/glance-kit/SDKs, filled by minos-sdk.sh), then in
# the Command Line Tools' and Xcode's SDK folders. Only MacOSX<minos>.sdk itself is accepted: a newer SDK would pass a
# symbol added after the minos.
set -euo pipefail

die() { echo "minos-check: $*" >&2; exit 1; }
[ $# -eq 1 ] || die "usage: $(basename "$0") <binary | .app>"
bin="$1"
if [ -d "$bin" ]; then
    exe="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$bin/Contents/Info.plist")" || die "no CFBundleExecutable in $bin"
    bin="$bin/Contents/MacOS/$exe"
fi
[ -f "$bin" ] || die "no binary at $bin"

sdk_for() {
    local v="$1" d
    for d in "${KIT_SDK_HOME:-$HOME/Library/Developer/glance-kit/SDKs}" /Library/Developer/CommandLineTools/SDKs \
        "$(xcode-select -p 2>/dev/null)/Platforms/MacOSX.platform/Developer/SDKs"; do
        if [ -f "$d/MacOSX$v.sdk/SDKSettings.json" ]; then echo "$d/MacOSX$v.sdk"; return 0; fi
    done
    return 1
}

work="$(mktemp -d "${TMPDIR:-/tmp}/minos-check.XXXXXXXX")"
trap 'rm -r "$work"' EXIT
fail=0
for arch in $(lipo -archs "$bin"); do
    minos="$(vtool -arch "$arch" -show-build "$bin" | awk '$1 == "minos" { print $2; exit }')"
    [ -n "$minos" ] || die "$arch: no LC_BUILD_VERSION minos"
    sdk="$(sdk_for "$minos")" || die "$arch: no MacOSX$minos.sdk (run tools/package/minos-sdk.sh $minos)"
    sdkver="$(/usr/libexec/PlistBuddy -c 'Print :Version' "$sdk/SDKSettings.plist" 2>/dev/null || echo "$minos")"
    printf '' > "$work/empty.s"
    clang -arch "$arch" -mmacosx-version-min="$minos" -c "$work/empty.s" -o "$work/empty-$arch.o"
    # Load commands: "<cmd> <install name>" for each dylib the slice loads.
    otool -arch "$arch" -l "$bin" | awk '
        $1 == "cmd" { cmd = $2 }
        $1 == "name" && cmd ~ /^LC_(LOAD|LOAD_WEAK|REEXPORT|LOAD_UPWARD|LAZY_LOAD)_DYLIB$/ { print cmd, $2 }' > "$work/libs"
    # Undefined symbols with the library nm names them by ("(from libsqlite3)", "(from AppKit)"); weak ones are left.
    nm -arch "$arch" -m -u "$bin" | awk '/\(undefined\)/ && !/weak/ {
        from = $0; sub(/.*\(from /, "", from); sub(/\).*/, "", from)
        for (i = 1; i <= NF; i++) if ($i == "external") { print from, $(i + 1); break } }' > "$work/syms"
    nsyms=0
    nlibs=0
    while read -r cmd name; do
        case "$name" in
            /usr/lib/* | /System/*) ;;
            *) echo "  $arch: FAIL $name: not a system library (its availability is not in the SDK)"; fail=1; continue;;
        esac
        base="${name##*/}"
        short="${base%%.*}"
        case "$name" in *.dylib) tbd="$sdk${name%.dylib}.tbd";; *) tbd="$sdk$name.tbd";; esac
        if [ ! -f "$tbd" ]; then
            if [ "$cmd" = LC_LOAD_WEAK_DYLIB ]; then echo "  $arch: weak $name: not in macOS $minos (loaded weakly: allowed)"; continue; fi
            echo "  $arch: FAIL $name: not in macOS $minos's SDK"; fail=1; continue
        fi
        awk -v s="$short" '$1 == s { print "-u"; print $2 }' "$work/syms" > "$work/args"
        n=$(($(wc -l < "$work/args") / 2))
        nlibs=$((nlibs + 1))
        [ "$n" -gt 0 ] || continue
        nsyms=$((nsyms + n))
        if ! xargs ld -arch "$arch" -platform_version macos "$minos" "$sdkver" -syslibroot "$sdk" -dylib -o "$work/out" \
            "$work/empty-$arch.o" "$tbd" < "$work/args" > "$work/ld.out" 2>&1; then
            missing="$(sed -n 's/^  "\(.*\)", referenced from:$/\1/p' "$work/ld.out")"
            [ -n "$missing" ] || { cat "$work/ld.out" >&2; die "$arch: ld failed on $name for a reason other than a missing symbol"; }
            for m in $missing; do echo "  $arch: FAIL $m (from $name): not in macOS $minos"; done
            fail=1
        fi
    done < "$work/libs"
    # Every non-weak import must have been checked against a library the slice loads.
    unmatched="$(awk 'NR == FNR { n = $2; sub(/.*\//, "", n); sub(/\..*/, "", n); seen[n] = 1; next } !($1 in seen)' "$work/libs" "$work/syms")"
    if [ -n "$unmatched" ]; then echo "  $arch: FAIL imports from no loaded system library: $unmatched"; fail=1; fi
    echo "  $arch: minos $minos, SDK $(basename "$sdk") ($sdkver): $nlibs libraries, $nsyms non-weak symbols checked"
done
[ "$fail" = 0 ] || die "$bin needs what its minos does not have (above)"
echo "minos-check: OK ($bin)"
