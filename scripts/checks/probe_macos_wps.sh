#!/bin/sh
# Read-only host inventory. Never read tokens, add-in entries or document contents.
set -eu
[ "$(uname -s)" = Darwin ] || { echo "Run on the tester's Mac." >&2; exit 1; }
printf 'macOS %s (%s)\n' "$(sw_vers -productVersion)" "$(uname -m)"
for app in /Applications/*[Ww][Pp][Ss]*.app "$HOME"/Applications/*[Ww][Pp][Ss]*.app; do
    [ -f "$app/Contents/Info.plist" ] || continue
    /usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$app/Contents/Info.plist"
    /usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app/Contents/Info.plist"
    if [ -f "$app/Contents/_MASReceipt/receipt" ]; then echo 'App Store receipt present'; fi
done
for base in "$HOME/Library/Application Support" "$HOME/Library/Containers" "$HOME/Library/Group Containers"; do
    for vendor in "$base"/*[Kk]ingsoft* "$base"/*[Ww][Pp][Ss]*; do
        [ -d "$vendor" ] || continue
        find "$vendor" -type d -iname jsaddons -prune -print 2>/dev/null |
        while IFS= read -r profile; do
            printf 'Candidate ~%s\n' "${profile#"$HOME"}"
            for file in publish.xml authaddin.json; do
                if [ -f "$profile/$file" ]; then printf '  %s present\n' "$file"; fi
            done
        done
    done
done
