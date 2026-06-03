#!/usr/bin/env python3
"""
hw_routing_status.py — report PCB routing completeness.

Stage: Layout -> Routing.

Reads (READ-ONLY) hardware/ZapBracelet.kicad_pcb via pcbnew and reports the
number of placed footprints, copper tracks, vias, and — crucially — how many
ratsnest connections remain unrouted.

Exit codes:
  0  fully routed (0 unrouted connections)
  1  routing incomplete  (used by the pipeline to gate `fab`)
"""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PCB = ROOT / "hardware" / "ZapBracelet.kicad_pcb"


def main():
    try:
        import pcbnew
    except ImportError:
        sys.exit("pcbnew Python module not available (install KiCad with python support)")

    board = pcbnew.LoadBoard(str(PCB))
    footprints = len(board.GetFootprints())
    tracks = [t for t in board.GetTracks()]
    n_vias = sum(1 for t in tracks if isinstance(t, pcbnew.PCB_VIA))
    n_seg = len(tracks) - n_vias
    unrouted = board.GetConnectivity().GetUnconnectedCount(False)

    print("Routing status — ZapBracelet.kicad_pcb")
    print(f"  footprints placed     : {footprints}")
    print(f"  copper track segments : {n_seg}")
    print(f"  vias                  : {n_vias}")
    print(f"  unrouted connections  : {unrouted}")

    if unrouted == 0:
        print("✓ board is fully routed")
        return 0

    print(f"✗ board is NOT fully routed — {unrouted} ratsnest connection(s) remain")
    print("  (complete routing in KiCad before generating manufacturable fab outputs)")
    return 1


if __name__ == "__main__":
    sys.exit(main())
