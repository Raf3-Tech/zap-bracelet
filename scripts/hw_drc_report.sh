#!/usr/bin/env bash
#
# hw_drc_report.sh — summarise the KiCad Design Rule Check report.
#
# Stage: Layout/Routing quality gate.
#
# NOTE: kicad-cli 7.x has no `pcb drc` subcommand (added in KiCad 8), so DRC is
# run from the KiCad GUI (Inspect → Design Rules Checker) which writes
# hardware/DRC.rpt. This script summarises that report. It may be STALE relative
# to the current .kicad_pcb — regenerate it in KiCad after layout/routing edits,
# or upgrade to KiCad 8+ to run DRC headlessly via `kicad-cli pcb drc`.
#
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RPT="$ROOT/hardware/DRC.rpt"
PCB="$ROOT/hardware/ZapBracelet.kicad_pcb"

if [ ! -f "$RPT" ]; then
  echo "⚠ no DRC report at hardware/DRC.rpt — run DRC in KiCad (Inspect → Design Rules Checker)"
  exit 0
fi

# Freshness: warn if the layout is newer than the report.
if [ "$PCB" -nt "$RPT" ]; then
  echo "⚠ DRC.rpt is OLDER than the .kicad_pcb — report may be stale; rerun DRC in KiCad"
fi

header="$(grep -m1 'Found .* DRC violations' "$RPT" || true)"
echo "DRC report — $(basename "$RPT")"
echo "  ${header:-<no violation summary line>}"

# Breakdown by violation type, e.g. [silk_overlap].
echo "  by type:"
grep -oE '^\[[a-z_]+\]' "$RPT" | sort | uniq -c | sort -rn | sed 's/^/    /' || echo "    (none)"

# Surface any error-severity items (warnings are advisory).
errors="$(grep -c 'Severity: error' "$RPT" || true)"
echo "  error-severity violations: ${errors:-0}"
if [ "${errors:-0}" -gt 0 ]; then
  echo "✗ DRC contains error-severity violations — resolve before ordering"
  exit 1
fi
echo "✓ no error-severity DRC violations (warnings are advisory)"
