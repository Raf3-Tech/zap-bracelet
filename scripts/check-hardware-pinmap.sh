#!/usr/bin/env bash
#
# check-hardware-pinmap.sh — verify the ESP32-C3 GPIO pin map agrees across the
# three artifacts that describe the ZAP Bracelet hardware boundary:
#
#   1. hardware/ZapBracelet.schem  (via the schem compiler's emitted netlist)
#   2. hardware/ZapBracelet.zen    (Zener schematic — the source of truth)
#   3. firmware/src/main.rs        (Rust firmware GPIO initialisation)
#
# It enforces the contract in .claude/rules/hardware-boundary.md and exits
# non-zero on any disagreement, so it can be wired into CI / pre-commit.
#
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SCHEM_SRC="$ROOT/hardware/ZapBracelet.schem"
SCHEM_NET="$ROOT/hardware/ZapBracelet.net"
ZEN="$ROOT/hardware/ZapBracelet.zen"
FW="$ROOT/firmware/src/main.rs"

fail() { echo "✗ pin-map check FAILED: $*" >&2; exit 1; }

# 1. Build the schem netlist fresh from source.
echo "• building $(basename "$SCHEM_SRC")"
( cd "$ROOT/schem" && cargo run -q -- build "$SCHEM_SRC" >/dev/null )

# 2. schem: extract U1's numeric GPIO -> net map from the emitted netlist.
#    (vcc/gnd power pins are skipped — only numbered GPIOs are part of the map.)
schem_map=$(awk '
  /\(name "/ {
    n = $0; sub(/.*\(name "/, "", n); sub(/".*/, "", n); net = n
  }
  /\(ref "U1"\)/ {
    p = $0; sub(/.*\(pin "/, "", p); sub(/".*/, "", p)
    if (p ~ /^[0-9]+$/) print p " " net
  }
' "$SCHEM_NET" | sort -n)

# 3. .zen: extract GPIO# -> net from the U1 instantiation (e.g. "GPIO0 = SPI_SCK,").
zen_map=$(grep -oE 'GPIO[0-9]+[[:space:]]*=[[:space:]]*[A-Za-z0-9_]+' "$ZEN" \
  | sed -E 's/GPIO([0-9]+)[[:space:]]*=[[:space:]]*/\1 /' | sort -n)

if [ "$schem_map" != "$zen_map" ]; then
  echo "--- schem (.net)            vs            .zen ---" >&2
  diff <(echo "$schem_map") <(echo "$zen_map") >&2 || true
  fail "schem and Zener pin maps differ"
fi
echo "✓ schem ↔ .zen pin map agree ($(echo "$schem_map" | grep -c .) pins)"

# 4. firmware: the set of GPIO numbers it actually drives (io.pins.gpioN) must
#    match the schematic's set of GPIO numbers. (Net-name spelling is firmware-
#    local — e.g. SPI_CLK vs SPI_SCK — so we compare pin numbers, not names.)
schem_pins=$(echo "$schem_map" | awk '{print $1}' | sort -n)
fw_pins=$(grep -oE 'io\.pins\.gpio[0-9]+' "$FW" | sed -E 's/.*gpio//' | sort -n -u)

if [ "$schem_pins" != "$fw_pins" ]; then
  echo "--- schematic GPIO pins      vs      firmware GPIO pins ---" >&2
  diff <(echo "$schem_pins") <(echo "$fw_pins") >&2 || true
  fail "firmware drives a different set of GPIO pins than the schematic"
fi
echo "✓ firmware ↔ schematic GPIO pin set agree"

echo "✓ all hardware pin maps agree"
