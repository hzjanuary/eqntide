#!/bin/sh
# Run as the logged-in user after closing EqnTide. Preserve documents and preferences.
set -eu
[ "$(uname -s)" = Darwin ] && [ "$(id -u)" != 0 ] || exit 1
app=/Applications/EqnTide.app
cli=/usr/local/bin/eqntide-cli
label=com.eqntide.EqnTide.bridge
agent=/Library/LaunchAgents/$label.plist
receipt=com.eqntide.EqnTide.pkg
/usr/sbin/pkgutil --pkg-info "$receipt" >/dev/null
[ ! -L "$app" ] && [ ! -L "$agent" ] || exit 1
[ "$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$app/Contents/Info.plist")" = com.eqntide.EqnTide ] || exit 1
[ "$(/usr/libexec/PlistBuddy -c 'Print :Label' "$agent")" = "$label" ] || exit 1
[ "$(/usr/bin/readlink "$cli")" = "$app/Contents/MacOS/eqntide-cli" ] || exit 1
"$app/Contents/MacOS/eqntide-cli" --wps remove
service="gui/$(id -u)/$label"
if /bin/launchctl print "$service" >/dev/null 2>&1; then
    /bin/launchctl bootout "$service"
fi
/usr/bin/sudo /bin/rm -f "$cli" "$agent"
/usr/bin/sudo /bin/rm -R "$app"
/usr/bin/sudo /usr/sbin/pkgutil --forget "$receipt"
