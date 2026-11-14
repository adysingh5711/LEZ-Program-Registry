#!/usr/bin/env bash
# Offscreen load check of modules/lez_registry_ui/qml/Main.qml against a mocked core. Prints QML warnings and
# exits non-zero on any. PNGs (wide 1280 px, narrow 800 px) go to the out dir. P4-07 supersedes this with ui-shots.sh.
#   scripts/ui-check.sh [out dir]      default: $TMPDIR/lez-ui-check
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out="${1:-${TMPDIR:-/tmp}/lez-ui-check}"; mkdir -p "$out"
pkgs=github:NixOS/nixpkgs/e9f00bd893984bc8ce46c895c3bf7cac95331127   # the Qt 6.9.2 the module builder uses
{ read -r qd; read -r qb; read -r qs; } < <(nix build --accept-flake-config --no-link --print-out-paths "$pkgs#qt6.qtdeclarative" "$pkgs#qt6.qtbase" "$pkgs#qt6.qtsvg")
fail=0
for w in 1280:wide 800:narrow; do
  QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_LOGGING_RULES="qt.qpa.*=false;qt.text.*=false" \
  QT_PLUGIN_PATH="$qb/lib/qt-6/plugins:$qd/lib/qt-6/plugins:$qs/lib/qt-6/plugins" QML_IMPORT_PATH="$qd/lib/qt-6/qml" \
    "$qd/bin/qml" "$here/ui-check.qml" -- "file://$here/../modules/lez_registry_ui/qml/Main.qml" "${w%%:*}" "$out" "${w##*:}" 2>&1 | tee "$out/log-${w##*:}" || true
  if grep -v "does not support createPlatformOpenGLContext" "$out/log-${w##*:}" | grep -q .; then fail=1; fi
done
ls "$out"/*.png
exit $fail
