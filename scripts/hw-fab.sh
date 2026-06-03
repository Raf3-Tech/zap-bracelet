#!/usr/bin/env bash
#
# hw-fab.sh — generate manufacturing (ordering) outputs from the PCB.
#
# Stage: Ordering. READ-ONLY on the .kicad_pcb (uses kicad-cli + pcbnew).
#
# Produces, under hardware/fab/ (gitignored):
#   gerbers/                 Gerber copper/mask/silk layers + Excellon drill
#   ZapBracelet-gerbers.zip  zipped gerbers+drill (upload this to the fab house)
#   ZapBracelet-cpl.csv      pick-and-place / component position file
#   ZapBracelet-bom.csv      bill of materials
#
# The board's routing state is checked first: if it is not fully routed the
# outputs are clearly labelled DRAFT and are NOT manufacturable. See
# hardware/ORDERING.md for how to send these to JLCPCB / PCBWay.
#
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PCB="$ROOT/hardware/ZapBracelet.kicad_pcb"
OUT="$ROOT/hardware/fab"
GERB="$OUT/gerbers"

command -v kicad-cli >/dev/null || { echo "kicad-cli not found" >&2; exit 1; }

# Routing gate — outputs are only manufacturable on a fully-routed board.
if python3 "$ROOT/scripts/hw_routing_status.py" >/dev/null 2>&1; then
  STATUS="OK — board fully routed"
  DRAFT=""
else
  STATUS="DRAFT — board NOT fully routed (outputs are preliminary, do not order)"
  DRAFT=".DRAFT"
fi

rm -rf "$OUT"
mkdir -p "$GERB"

echo "• exporting Gerbers"
kicad-cli pcb export gerbers -o "$GERB" "$PCB" >/dev/null
echo "• exporting drill file"
kicad-cli pcb export drill -o "$GERB/" "$PCB" >/dev/null
echo "• exporting pick-and-place (CPL)"
kicad-cli pcb export pos --format csv --units mm --side both \
  -o "$OUT/ZapBracelet-cpl${DRAFT}.csv" "$PCB" >/dev/null
echo "• generating BOM"
python3 "$ROOT/scripts/hw_bom.py" > "$OUT/ZapBracelet-bom${DRAFT}.csv"
echo "• zipping Gerbers + drill"
( cd "$GERB" && zip -q -r "../ZapBracelet-gerbers${DRAFT}.zip" . )

echo
echo "fab outputs written to hardware/fab/"
echo "status: $STATUS"
if [ -n "$DRAFT" ]; then
  echo "→ files are suffixed .DRAFT until routing is complete; see hardware/ORDERING.md"
  exit 1
fi
echo "→ upload ZapBracelet-gerbers.zip + ZapBracelet-bom.csv + ZapBracelet-cpl.csv (see hardware/ORDERING.md)"
