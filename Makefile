# ZAP Bracelet — hardware pipeline
#
# Stages: Schematics → Layout → Routing → DRC → Ordering.
# All targets are READ-ONLY on hardware/ZapBracelet.kicad_pcb (safe to run while
# KiCad has the board open). See hardware/ORDERING.md for the fab/order process.

.PHONY: hw schematic layout routing drc fab fab-clean schem-test help

help:
	@echo "ZAP Bracelet hardware pipeline targets:"
	@echo "  make hw         full pipeline as a status run (schematic→…→fab)"
	@echo "  make schematic  assert schem == .zen == firmware pin map"
	@echo "  make layout     assert schematic connectivity is realised on the PCB"
	@echo "  make routing    report routing completeness (ratsnest/tracks/vias)"
	@echo "  make drc        summarise the KiCad DRC report"
	@echo "  make fab        generate Gerbers/drill/BOM/CPL into hardware/fab/"
	@echo "  make schem-test run the schem compiler's unit tests"
	@echo "  make fab-clean  remove hardware/fab/ outputs"

## Full pipeline, run as a status report (hard-gates on schematic + layout).
hw:
	@bash scripts/hw-pipeline.sh

## Stage 1 — Schematics: schem cross-check agrees with .zen and firmware.
schematic:
	@bash scripts/check-hardware-pinmap.sh

## Stage 2 — Layout: every schematic net is realised on the board.
layout:
	@python3 scripts/hw_netlist_check.py

## Stage 3 — Routing: how much of the board is routed.
routing:
	@python3 scripts/hw_routing_status.py

## Stage 4 — DRC: summarise hardware/DRC.rpt.
drc:
	@bash scripts/hw_drc_report.sh

## Stage 5 — Ordering: emit manufacturing outputs (DRAFT until fully routed).
fab:
	@bash scripts/hw-fab.sh

## schem compiler unit tests.
schem-test:
	cd schem && cargo test

fab-clean:
	rm -rf hardware/fab
