#!/usr/bin/env bash
#
# hw-pipeline.sh — run the full hardware pipeline as a status report:
#   Schematics → Layout → Routing → DRC → Ordering
#
# Stages 1–2 (Schematics, Layout) are HARD gates: if the schematic and the
# layout disagree, the pipeline stops. Stages 3–5 (Routing, DRC, Ordering) are
# reported but do not abort — they describe how close the board is to being
# manufacturable. All steps are READ-ONLY on hardware/ZapBracelet.kicad_pcb.
#
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
incomplete=0

echo "══ Stage 1/5 · Schematics — schem ↔ .zen ↔ firmware pin map ══"
bash "$ROOT/scripts/check-hardware-pinmap.sh" \
  || { echo "✗ schematic stage failed — resolve before continuing"; exit 1; }

echo
echo "══ Stage 2/5 · Layout — schematic ↔ PCB netlist ══"
python3 "$ROOT/scripts/hw_netlist_check.py" \
  || { echo "✗ layout stage failed — the board does not match the schematic"; exit 1; }

echo
echo "══ Stage 3/5 · Routing ══"
python3 "$ROOT/scripts/hw_routing_status.py" || incomplete=1

echo
echo "══ Stage 4/5 · DRC ══"
bash "$ROOT/scripts/hw_drc_report.sh" || incomplete=1

echo
echo "══ Stage 5/5 · Ordering — fab outputs ══"
bash "$ROOT/scripts/hw-fab.sh" || incomplete=1

echo
echo "────────────────────────────────────────────────────────"
if [ "$incomplete" -eq 0 ]; then
  echo "✓ pipeline complete — board is MANUFACTURABLE; see hardware/ORDERING.md"
else
  echo "⚠ pipeline complete — Schematics + Layout PASS, board NOT yet manufacturable"
  echo "  Routing/DRC are incomplete and fab outputs are DRAFT."
  echo "  Finish routing + clear DRC errors in KiCad, then re-run \`make hw\`."
fi
exit 0
