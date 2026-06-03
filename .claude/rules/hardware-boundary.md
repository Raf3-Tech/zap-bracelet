---
description: Hardware-firmware boundary rules — loaded for all .zen and .rs files
---

The Zener schematic and the Rust firmware must always agree on pin assignments.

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
2. Never change pin assignments in the schematic without updating firmware
3. When in doubt, the schematic is the source of truth — firmware adapts to hardware
4. After any pin change, run both `pcb build` and `cargo build --release` before reporting done
