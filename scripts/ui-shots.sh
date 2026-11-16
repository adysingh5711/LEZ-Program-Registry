#!/usr/bin/env bash
# Offscreen render of modules/lez_registry_ui/qml/Main.qml against a mocked core: every screen and state at 1280 px
# (wide) and 800 px (narrow), plus the list and the six trust verdicts at 360, 560, 720, 1000 and 1700 px (w360 ... w1700; 360 only has to not break; the facts
# column of the entry page shows from an 880 px detail pane: a card's entry has the whole panel, the table's entry 60% of it), plus the program card and the shelf at 360, 560 and 1000 (cards). Prints QML warnings and exits non-zero on any. All PNGs go to the out dir; the seven
# README shots (wide) are also written to docs/screenshots/.
#   Also runs examples/qml-resolve/check.qml (the docs/integrate.md sample) and examples/integration-module/check.qml.
#   scripts/ui-shots.sh [out dir]      default: $TMPDIR/lez-ui-shots
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out="${1:-${TMPDIR:-/tmp}/lez-ui-shots}"; docs="$here/../docs/screenshots"; mkdir -p "$out" "$docs"
pkgs=github:NixOS/nixpkgs/e9f00bd893984bc8ce46c895c3bf7cac95331127   # the Qt 6.9.2 the module builder uses
{ read -r qd; read -r qb; read -r qs; } < <(nix build --accept-flake-config --no-link --print-out-paths "$pkgs#qt6.qtdeclarative" "$pkgs#qt6.qtbase" "$pkgs#qt6.qtsvg")
fail=0
for w in 1280:wide 800:narrow 360:w360 560:w560 720:w720 1000:w1000 1700:w1700; do
  mode=full; case "${w##*:}" in w[0-9]*) mode=matrix;; esac
  QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_LOGGING_RULES="qt.qpa.*=false;qt.text.*=false" \
  QT_PLUGIN_PATH="$qb/lib/qt-6/plugins:$qd/lib/qt-6/plugins:$qs/lib/qt-6/plugins" QML_IMPORT_PATH="$qd/lib/qt-6/qml" \
    "$qd/bin/qml" "$here/ui-shots.qml" -- "file://$here/../modules/lez_registry_ui/qml/Main.qml" "${w%%:*}" "$out" "${w##*:}" "$docs" "$mode" 2>&1 | tee "$out/log-${w##*:}" || true
  if grep -v "does not support createPlatformOpenGLContext" "$out/log-${w##*:}" | grep -q .; then fail=1; fi
done
# The program card and the shelf (scripts/ui-cards.qml, in ui-shots.qml's "cards" mode): w360-cards-*.png, w560-cards-*.png and w1000-cards-*.png.
for w in 360 560 1000; do
  QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_LOGGING_RULES="qt.qpa.*=false;qt.text.*=false" \
  QT_PLUGIN_PATH="$qb/lib/qt-6/plugins:$qd/lib/qt-6/plugins:$qs/lib/qt-6/plugins" QML_IMPORT_PATH="$qd/lib/qt-6/qml" \
    "$qd/bin/qml" "$here/ui-shots.qml" -- "file://$here/ui-cards.qml" "$w" "$out" "w$w" "$docs" cards 2>&1 | tee "$out/log-cards$w" || true
  if grep -v "does not support createPlatformOpenGLContext" "$out/log-cards$w" | grep -q .; then fail=1; fi
done
# The six trust seals at 14, 24 and 56 px, in colour and in greyscale (scripts/ui-seals.qml): trust-seals*.png, also copied to docs/screenshots/.
rm -f "$out/log-seals"
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_LOGGING_RULES="qt.qpa.*=false;qt.text.*=false" \
QT_PLUGIN_PATH="$qb/lib/qt-6/plugins:$qd/lib/qt-6/plugins:$qs/lib/qt-6/plugins" QML_IMPORT_PATH="$qd/lib/qt-6/qml" \
  "$qd/bin/qml" "$here/ui-seals.qml" -- "$out" "$docs" 2>&1 | tee "$out/log-seals" || true
if grep -v "does not support createPlatformOpenGLContext" "$out/log-seals" | grep -q .; then fail=1; fi
[ -s "$out/trust-seals-grey.png" ] || { echo "ui-seals.qml wrote no greyscale image" >&2; fail=1; }
# The QML sample of docs/integrate.md (examples/qml-resolve/Resolve.qml) against a mocked core. Its check.qml exits non-zero on a text mismatch.
rm -f "$out/log-resolve"
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_LOGGING_RULES="qt.qpa.*=false;qt.text.*=false" \
QT_PLUGIN_PATH="$qb/lib/qt-6/plugins:$qd/lib/qt-6/plugins:$qs/lib/qt-6/plugins" QML_IMPORT_PATH="$qd/lib/qt-6/qml" \
  "$qd/bin/qml" "$here/../examples/qml-resolve/check.qml" -- "$out" 2>&1 | tee "$out/log-resolve" || true
grep -q "all states ok" "$out/log-resolve" || fail=1
if grep -v "does not support createPlatformOpenGLContext\|all states ok" "$out/log-resolve" | grep -q .; then fail=1; fi
cmp -s "$here/../examples/qml-resolve/Resolve.qml" "$here/../examples/integration-module/qml/Resolve.qml" \
  || { echo "examples/integration-module/qml/Resolve.qml differs from examples/qml-resolve/Resolve.qml" >&2; fail=1; }
# The integration kit module (examples/integration-module/qml/Main.qml): type an ID, press Enter, check the answer.
rm -f "$out/log-integration"
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_LOGGING_RULES="qt.qpa.*=false;qt.text.*=false" \
QT_PLUGIN_PATH="$qb/lib/qt-6/plugins:$qd/lib/qt-6/plugins:$qs/lib/qt-6/plugins" QML_IMPORT_PATH="$qd/lib/qt-6/qml" \
  "$qd/bin/qml" "$here/../examples/integration-module/check.qml" -- "$out" 2>&1 | tee "$out/log-integration" || true
grep -q "integration module: ok" "$out/log-integration" || fail=1
if grep -v "does not support createPlatformOpenGLContext\|integration module: ok" "$out/log-integration" | grep -q .; then fail=1; fi
# Keyboard check of the search page (scripts/ui-keys.qml, QtTest): Tab order, scope arrows, filter chips, "/" and Esc.
rm -f "$out/log-keys"
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_LOGGING_RULES="qt.qpa.*=false;qt.text.*=false" \
QT_PLUGIN_PATH="$qb/lib/qt-6/plugins:$qd/lib/qt-6/plugins:$qs/lib/qt-6/plugins" QML_IMPORT_PATH="$qd/lib/qt-6/qml" \
  "$qd/bin/qmltestrunner" -input "$here/ui-keys.qml" 2>&1 | tee "$out/log-keys" || true
grep -q "^Totals: .* 0 failed" "$out/log-keys" || fail=1
# The author icon path (scripts/ui-icons-check.qml, QtTest): base64 decoder, Canvas pixels, fallback mark, the listing queue, card icon rules.
rm -f "$out/log-icons"
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_LOGGING_RULES="qt.qpa.*=false;qt.text.*=false" \
QT_PLUGIN_PATH="$qb/lib/qt-6/plugins:$qd/lib/qt-6/plugins:$qs/lib/qt-6/plugins" QML_IMPORT_PATH="$qd/lib/qt-6/qml" \
  "$qd/bin/qmltestrunner" -input "$here/ui-icons-check.qml" 2>&1 | tee "$out/log-icons" || true
grep -q "^Totals: .* 0 failed" "$out/log-icons" || fail=1
# The program mark (scripts/ui-marks.qml): 24 sample IDs at 20, 40 and 72 px and one ID at eight sizes, in colour: program-marks.png in the out dir.
rm -f "$out/log-marks" "$out/program-marks.png"
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_LOGGING_RULES="qt.qpa.*=false;qt.text.*=false" \
QT_PLUGIN_PATH="$qb/lib/qt-6/plugins:$qd/lib/qt-6/plugins:$qs/lib/qt-6/plugins" QML_IMPORT_PATH="$qd/lib/qt-6/qml" \
  "$qd/bin/qml" "$here/ui-marks.qml" -- "$out" 2>&1 | tee "$out/log-marks" || true
if grep -v "does not support createPlatformOpenGLContext" "$out/log-marks" | grep -q .; then fail=1; fi
[ -s "$out/program-marks.png" ] || { echo "ui-marks.qml wrote no image" >&2; fail=1; }
# The store helpers and the program mark's hash (scripts/ui-store-check.qml, QtTest): grouping, faces, shelves, known tags, ordering, mark distinctness. No UI.
rm -f "$out/log-store"
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_LOGGING_RULES="qt.qpa.*=false;qt.text.*=false" \
QT_PLUGIN_PATH="$qb/lib/qt-6/plugins:$qd/lib/qt-6/plugins:$qs/lib/qt-6/plugins" QML_IMPORT_PATH="$qd/lib/qt-6/qml" \
  "$qd/bin/qmltestrunner" -input "$here/ui-store-check.qml" 2>&1 | tee "$out/log-store" || true
grep -q "^Totals: .* 0 failed" "$out/log-store" || fail=1
echo "$(ls "$out"/*.png | wc -l | tr -d ' ') shots in $out; $(ls "$docs"/*.png | wc -l | tr -d ' ') in $docs"
exit $fail
