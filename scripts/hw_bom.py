#!/usr/bin/env python3
"""
hw_bom.py — emit a manufacturing BOM (CSV) from the PCB.

Stage: Ordering.

Reads (READ-ONLY) hardware/ZapBracelet.kicad_pcb via pcbnew and groups the
placed footprints by (value, footprint) into a JLCPCB/PCBWay-style BOM with
columns: Comment, Designator, Footprint, Quantity. Footprints flagged
"exclude from BOM" and test points (TP*) are skipped. Writes CSV to stdout.
"""
import csv
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PCB = ROOT / "hardware" / "ZapBracelet.kicad_pcb"


def natural_key(ref: str):
    m = re.match(r"([A-Za-z_]+)(\d+)", ref)
    return (m.group(1), int(m.group(2))) if m else (ref, 0)


def main():
    try:
        import pcbnew
    except ImportError:
        sys.exit("pcbnew Python module not available (install KiCad with python support)")

    board = pcbnew.LoadBoard(str(PCB))
    groups = {}
    for fp in board.GetFootprints():
        ref = fp.GetReference()
        if ref.startswith("TP"):
            continue
        try:
            if fp.IsExcludedFromBOM():
                continue
        except AttributeError:
            pass
        value = fp.GetValue()
        footprint = fp.GetFPID().GetLibItemName()
        groups.setdefault((value, str(footprint)), []).append(ref)

    writer = csv.writer(sys.stdout)
    writer.writerow(["Comment", "Designator", "Footprint", "Quantity"])
    for (value, footprint), refs in sorted(groups.items(), key=lambda kv: kv[0]):
        refs_sorted = sorted(refs, key=natural_key)
        writer.writerow([value, ",".join(refs_sorted), footprint, len(refs)])


if __name__ == "__main__":
    main()
