#!/usr/bin/env python3
"""
hw_netlist_check.py — verify the schematic intent is realised in the PCB layout.

Stage: Schematics -> Layout.

Reads (READ-ONLY):
  - hardware/ZapBracelet.net           (netlist emitted by `schem build`)
  - hardware/ZapBracelet.kicad_pcb     (KiCad layout, via the pcbnew API)

For every net in the schem netlist it checks that the same net exists on the
board and that every component the schem says belongs on that net actually has a
pad on it. The board is allowed to carry *extra* parts on a net (pull-ups,
decoupling, test points) — those live in the Zener .zen and are not a mismatch.

Exit codes:
  0  layout realises the schematic
  2  one or more schematic connections are missing on the board
"""
import re
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NET = ROOT / "hardware" / "ZapBracelet.net"
PCB = ROOT / "hardware" / "ZapBracelet.kicad_pcb"


def parse_schem_netlist(path: Path):
    """net name -> set(component refs), parsed from the KiCad-legacy .net."""
    text = path.read_text()
    net_refs = defaultdict(set)
    current = None
    for line in text.splitlines():
        m = re.search(r'\(net\s+\(code\s+"[^"]*"\)\s+\(name\s+"([^"]+)"\)', line)
        if m:
            current = m.group(1)
            net_refs.setdefault(current, set())
            continue
        m = re.search(r'\(node\s+\(ref\s+"([^"]+)"\)', line)
        if m and current is not None:
            net_refs[current].add(m.group(1))
    return net_refs


def board_net_refs(path: Path):
    """net name -> set(component refs), read from the .kicad_pcb via pcbnew."""
    import pcbnew

    board = pcbnew.LoadBoard(str(path))
    refs = defaultdict(set)
    for fp in board.GetFootprints():
        ref = fp.GetReference()
        for pad in fp.Pads():
            name = pad.GetNetname()
            if name:
                refs[name].add(ref)
    return refs


def main():
    if not NET.exists():
        sys.exit(f"missing {NET} — run `schem build hardware/ZapBracelet.schem` first")
    try:
        import pcbnew  # noqa: F401
    except ImportError:
        sys.exit("pcbnew Python module not available (install KiCad with python support)")

    schem = parse_schem_netlist(NET)
    board = board_net_refs(PCB)

    problems = []
    for net, refs in sorted(schem.items()):
        if net not in board:
            problems.append(f"net '{net}' is in the schematic but not on the board")
            continue
        missing = refs - board[net]
        if missing:
            problems.append(
                f"net '{net}': {sorted(missing)} expected by schematic but not on the board"
            )

    checked = len(schem)
    if problems:
        print(f"✗ schematic ↔ layout MISMATCH ({len(problems)} issue(s)):", file=sys.stderr)
        for p in problems:
            print(f"    - {p}", file=sys.stderr)
        sys.exit(2)

    print(f"✓ schematic ↔ layout agree: all {checked} schem nets realised on the board")


if __name__ == "__main__":
    main()
