# ZAP Bracelet — Claude Code Instructions

## Project identity

ZAP (Zero-friction Access & Payment) is a wearable NFC bracelet for the African market.
It does two things: extends Afrimax WiFi sessions via a mesh node, and enables contactless
payments via Airtel Money and TNM Mpamba (Malawi, MWK only — no USD).

Built by a solo developer using Claude as pair programmer. Stack:
- `hardware/`  → Zener `.zen` PCB schematics (Diode Computers tooling) — source of truth
- `schem/`     → Rust DSL compiler: a readable `.schem` cross-check of the connectivity + pin map (emits a KiCad netlist; does not replace Zener)
- `firmware/`  → Rust `no_std` for ESP32-C3 (`esp-hal 0.20`) — v2 targets ST25R3911B via SPI
- `backend/`   → Rust Actix-web payment API server
- `adapters/`  → TypeScript payment provider clients (Airtel, Mpamba, Afrimax)
- `dashboard/` → TypeScript Next.js web UI

## How to work with me

You are my pair programmer, not an autocomplete tool. Before writing any code:
1. Read the relevant existing files in the repo first
2. State your plan in 2–3 sentences
3. Ask one clarifying question if genuinely blocked — not to delay, to avoid wasted work
4. Then implement, run the validation command, and report the result

When running non-interactively (`claude -p` / headless, where I cannot answer a
question mid-run): do not block. Instead, pick the most reasonable assumption that
respects the architecture rules below, state it explicitly at the top of your output,
proceed with the implementation, and flag anything I should confirm afterward.

Never rewrite a working file to "clean it up" unless I explicitly ask.

## Commands you must know

```bash
# Hardware (Zener — source of truth)
pcb build hardware/ZapBracelet.zen          # validate schematic
pcb layout hardware/ZapBracelet.zen         # open KiCad

# Hardware cross-check (schem DSL)
cd schem && cargo test                      # run schem compiler tests
cd schem && cargo run -- build ../hardware/ZapBracelet.schem   # emit KiCad netlist
bash scripts/check-hardware-pinmap.sh       # assert schem == .zen == firmware pin map

# Hardware pipeline: Schematics → Layout → Routing → Ordering (read-only on .kicad_pcb)
make hw                                     # full pipeline as a status run
make schematic | make layout | make routing | make drc   # individual stages
make fab                                    # emit Gerbers/drill/BOM/CPL → hardware/fab/ (see hardware/ORDERING.md)

# Firmware (Rust no_std)
cd firmware && cargo build --release        # compile for riscv32imc-unknown-none-elf
cd firmware && espflash flash --monitor     # flash to ESP32-C3

# Backend (Rust)
cd backend && cargo build                   # compile API server
cd backend && cargo test                    # run tests
cd backend && cargo run                     # start on :8080

# Adapters + Dashboard (TypeScript)
cd adapters && npm install && npm test
cd dashboard && npm install && npm run dev  # Next.js on :3000
```

Always run the relevant build/test command after editing a file. Report failures verbatim.

## Architecture rules — never violate these

**Hardware**
- All Zener nets follow the naming in `hardware/ZapBracelet.zen` exactly
- `hardware/ZapBracelet.zen` is the source of truth; `hardware/ZapBracelet.schem` is a cross-check that must mirror the same connectivity + pin map. After any pin/net change run `bash scripts/check-hardware-pinmap.sh`
- v2 pin map: SPI (GPIO0-3) → ST25R3911B; NFC ctrl GPIO4/5; I2C (GPIO6/7) → ATECC608A; HAPTIC GPIO10; LED R/G/B GPIO11/12/13
- NFC frontend is ST25R3911B via SPI. Antenna is external flex PCB via 0.5 mm FPC connector
- Secure element is ATECC608A via I2C (address 0x60)
- Power path: wireless Rx → VBUS → MCP73831 → VBAT → AP2112K LDO → VCC_3V3
- Do not add new components without updating the `.zen` schematic first (and the `.schem` cross-check)

**Firmware**
- Target: `riscv32imc-unknown-none-elf` — no `std`, no heap allocations
- Use `heapless::Vec` and `heapless::String` for all collections
- All delays via `esp_hal::delay::Delay` — never `std::thread::sleep`
- NFC card UIDs are `heapless::Vec<u8, 10>`
- The firmware only reads UIDs and fires HTTP POST to backend — no payment logic here

**Backend**
- Rust Actix-web, port 8080
- Payment routing is a `PaymentAdapter` trait — each provider implements it
- Currencies: MWK only. Reject any amount in a different currency with HTTP 422
- Airtel Money and TNM Mpamba are the only two payment providers
- Afrimax integration is for WiFi session purchase only — not money movement
- All amounts stored as `u64` in tambala (1 MWK = 100 tambala) — no floats ever

**Adapters (TypeScript)**
- Each provider is a separate file: `adapters/airtel.ts`, `adapters/mpamba.ts`, `adapters/afrimax.ts`
- Shared types in `adapters/types.ts` — `PaymentRequest`, `PaymentResult`, `Provider`
- No `any` types. Strict TypeScript throughout
- All API keys come from environment variables — never hardcoded

**Dashboard**
- Next.js App Router. Server components by default
- Shows: transaction history, device (bracelet) registration, payment status
- No USD amounts displayed anywhere in the UI

## Zener language quick reference

```python
# Nets
VCC = Power("VCC_3V3", voltage="3.3V")
GND = Ground()
SIG = Net("SIGNAL_NAME")

# Components
Resistor = Module("@stdlib/generics/Resistor.zen")
Resistor(name="R1", value="10k", package="0402", P1=vcc, P2=gnd)

# Modules declare interface with io() and config()
VCC = io(Power)
GND = io(Ground)
some_param = config(str, default="value")
```

## Rust firmware patterns

```rust
// Correct: no_std delay
esp_hal::delay::Delay::new(&clocks).delay_millis(100u32);

// Correct: heapless collection
let mut uid: heapless::Vec<u8, 10> = heapless::Vec::new();

// Correct: defmt logging (not println!)
defmt::info!("NFC tap: UID={:02X}", uid.as_slice());
```

## Payment adapter pattern (Rust backend)

```rust
#[async_trait]
pub trait PaymentAdapter: Send + Sync {
    async fn initiate(&self, req: &PaymentRequest) -> Result<PaymentResult, AdapterError>;
    async fn status(&self, txn_id: &str)    -> Result<TxnStatus, AdapterError>;
    fn provider(&self) -> Provider;
}
```

## What I will never do

- Add USD support or any currency other than MWK
- Use `unwrap()` in production paths — use `?` or explicit error handling
- Allocate on the heap in firmware (`Box`, `Vec` from std, `String` from std)
- Hardcode API credentials anywhere in source files
- Rewrite working code without being asked
- Skip running the build command before reporting completion
