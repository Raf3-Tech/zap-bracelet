# ZAP Bracelet — Hardware Pipeline & Ordering

This board moves through four stages. The repo integrates them with read-only
verification gates so each stage can only be trusted once the previous one
passes. Everything is driven from the repo root with `make` (see the
[`Makefile`](../Makefile)); all checks are READ-ONLY on `ZapBracelet.kicad_pcb`,
so they are safe to run while KiCad has the board open.

```
Schematics ──▶ Layout ──▶ Routing ──▶ Ordering
   (gate)       (gate)     (report)    (gated export)
```

| Stage | Source of truth | Command | Gate |
|-------|-----------------|---------|------|
| **Schematics** | `ZapBracelet.zen` (Zener); `ZapBracelet.schem` mirrors it | `make schematic` | `.zen` == `.schem` == firmware pin map |
| **Layout** | `ZapBracelet.kicad_pcb` (placement) | `make layout` | every schematic net is realised on the board |
| **Routing** | `ZapBracelet.kicad_pcb` (copper) | `make routing` | report: unrouted ratsnest must reach 0 |
| **Ordering** | generated `fab/` outputs | `make fab` | export blocked to DRAFT until fully routed |

Run the whole thing as a status report with **`make hw`**.

## Current status

The board is **placed but not yet routed** (run `make routing` for live numbers —
at last check 40 footprints, ~4 track segments, ~108 unrouted connections) and
the DRC report still has error-severity violations (`make drc`). Until routing is
finished and DRC is clean, `make fab` emits files suffixed **`.DRAFT`** — these
are for review only and **must not be sent to a fab house**.

## Generating ordering outputs

```bash
make fab        # or: make hw   (runs the full pipeline first)
```

This writes to `hardware/fab/` (gitignored):

| File | Purpose |
|------|---------|
| `gerbers/` | Gerber copper/mask/silk layers + Excellon `.drl` drill |
| `ZapBracelet-gerbers.zip` | zipped Gerbers+drill — upload this to the fab house |
| `ZapBracelet-cpl.csv` | pick-and-place / component positions (assembly) |
| `ZapBracelet-bom.csv` | bill of materials (grouped by value + footprint) |

`.DRAFT` is appended to each name while the board is unrouted.

## Ordering (JLCPCB / PCBWay)

Once `make hw` reports the board is manufacturable:

1. **PCB**: upload `ZapBracelet-gerbers.zip`.
   - Stackup: **4 layers**, FR4. Board size ≈ 30 × 12 mm.
   - The NFC TX/RX lines (`NFC_TXA/TXB/RXA/RXB`) are a **differential pair** to a
     0.5 mm FPC connector — request controlled impedance and keep the pair on the
     specified layer; do not let the fab re-route or optimise it.
2. **Assembly (optional)**: upload `ZapBracelet-bom.csv` + `ZapBracelet-cpl.csv`.
   - **Do Not Install**: the antenna matching caps `C13`, `C14`, `C15` are DNI and
     `R10` is a 0 Ω jumper — they are bench-tuned per ST25R3911B AN2972 **after**
     the first prototype. Exclude C13–C15 from the assembly order (mark them DNP in
     the BOM) and hand-tune on the bench.
   - Confirm the ATECC608A (`U3`) and DRV2605L (`U4`) share the I2C bus (0x60 / 0x5A).

## Notes & limitations

- **DRC**: `kicad-cli` 7.x has no `pcb drc` subcommand, so DRC is run from the
  KiCad GUI (Inspect → Design Rules Checker), which writes `DRC.rpt`; `make drc`
  summarises it and warns when it is older than the board. Upgrading to KiCad 8+
  enables headless `kicad-cli pcb drc`, which should then replace
  `scripts/hw_drc_report.sh`.
- The BOM is derived from the placed footprints' value/footprint fields, so it is
  only as accurate as the layout. Keep `ZapBracelet.zen` (the source of truth) and
  the layout in sync.
