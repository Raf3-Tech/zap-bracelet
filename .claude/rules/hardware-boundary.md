---
description: Hardware-firmware boundary rules — loaded for all .zen and .rs files
---

The Zener schematic, the `schem` cross-check, and the Rust firmware must always agree on pin assignments.

There are three artifacts describing this boundary:
- `hardware/ZapBracelet.zen` — Zener schematic, the source of truth (feeds KiCad layout)
- `hardware/ZapBracelet.schem` — readable cross-check; must mirror the same GPIO → net map
- `firmware/src/main.rs` — must drive exactly the same GPIO pins

Canonical pin map — v2 (source of truth: `hardware/ZapBracelet.zen`):
- GPIO0  → SPI_SCK   (ST25R3911B SPI clock)
- GPIO1  → SPI_MOSI  (ST25R3911B SPI data in)
- GPIO2  → SPI_MISO  (ST25R3911B SPI data out)
- GPIO3  → SPI_NSS   (ST25R3911B chip select — output, active low)
- GPIO4  → NFC_IRQ   (ST25R3911B interrupt — input, active low)
- GPIO5  → NFC_NRST  (ST25R3911B reset — output, active low)
- GPIO6  → I2C_SDA   (ATECC608A secure element)
- GPIO7  → I2C_SCL   (ATECC608A secure element)
- GPIO10 → HAPTIC    (DRV2605L trigger)
- GPIO11 → LED_R     (red LED anode via 33Ω)
- GPIO12 → LED_G     (green LED anode via 33Ω)
- GPIO13 → LED_B     (blue LED anode via 33Ω)

Rules:
1. Never change pin assignments in firmware without updating the schematic first
2. Never change pin assignments in the schematic without updating firmware (and the `.schem` cross-check)
3. When in doubt, the schematic is the source of truth — firmware adapts to hardware
4. After any pin change, run `pcb build`, `cargo build --release`, and
   `bash scripts/check-hardware-pinmap.sh` (asserts `.zen` == `.schem` == firmware) before reporting done
