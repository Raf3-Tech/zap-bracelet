# ZAP Bracelet

**Zero-friction Access & Payment** — an NFC wearable for the Malawian market.

Tap a ZAP bracelet against a reader to trigger a contactless Airtel Money or TNM Mpamba payment, or to purchase an Afrimax WiFi session. The entire stack runs on Malawi Kwacha (MWK). No USD. No floats.

---

## Table of Contents

- [Project Overview](#project-overview)
- [Project Boundaries](#project-boundaries)
- [Repository Structure](#repository-structure)
- [Architecture](#architecture)
- [Tech Stack](#tech-stack)
- [Hardware Overview](#hardware-overview)
- [Getting Started](#getting-started)
  - [Firmware](#firmware)
  - [Backend](#backend)
  - [Payment Sidecar (Adapters)](#payment-sidecar-adapters)
  - [Dashboard](#dashboard)
  - [Full Stack via Docker Compose](#full-stack-via-docker-compose)
- [Environment Variables](#environment-variables)
- [API Reference](#api-reference)
- [Database Schema](#database-schema)
- [Deployment](#deployment)

---

## Project Overview

ZAP is a wearable NFC payment bracelet targeting point-of-sale use in Malawi. A bracelet holds an NFC UID linked to a registered Airtel Money or TNM Mpamba mobile money account. Merchants install a ZAP Reader (an ESP32-C3 module) that reads the bracelet UID and triggers a payment via the ZAP backend API.

The project is a full hardware-to-cloud stack:

| Layer | What it does |
|-------|-------------|
| Hardware | 30×12 mm PCB wristband with ESP32-C3, ST25R3911B NFC frontend, ATECC608A secure element |
| Firmware | Rust `no_std` on ESP32-C3 — reads ISO 14443A UIDs, POSTs to backend over WiFi |
| Backend | Rust Actix-web API — stores accounts/devices/transactions, delegates payments to sidecar |
| Payment sidecar | Node.js Express — thin adapter layer for Airtel Money, TNM Mpamba, Afrimax |
| Dashboard | Next.js web UI — admin views (transactions, devices, accounts) plus a customer self-service portal (signup/login, bracelet management, spending limits, lost-bracelet freeze, WiFi purchase) |

---

## Project Boundaries

**ZAP does:**

- Contactless NFC payment initiation for registered bracelets
- Airtel Money and TNM Mpamba mobile money (MWK only)
- Afrimax WiFi session purchase (MAC-address based, no money movement)
- Per-device payment amount configuration
- 30-second tap deduplication (same bracelet, same pending transaction)
- Reader authentication via pre-shared device secret
- Customer self-service: phone+PIN signup/login, bracelet claiming and renaming, daily spending limits, a PIN-required threshold for large taps, and lost/stolen-bracelet freeze (a frozen bracelet is rejected with HTTP 403 before the payment provider is ever contacted)

**ZAP does NOT:**

- Support any currency other than MWK (amounts stored as `u64`/`BIGINT` tambala; 1 MWK = 100 tambala)
- Move money itself — it delegates to Airtel/Mpamba APIs
- Handle payment disputes, refunds, or chargebacks
- Run a mobile app (browser dashboard and customer portal only)
- Provide card-present cryptographic proof of identity — the ATECC608A secure element's I2C wake/read driver is implemented and its unique per-chip serial is used as the device identity, but the *signing* capability (a cryptographic proof that a given reader, not just a claimed ID, produced a tap) is still a roadmap item
- Support contactless standards beyond ISO 14443A (no EMV, no MIFARE crypto)

---

## Repository Structure

```
zap-bracelet/
├── cli/                       # zap CLI — end-user + maintainer tool (Rust)
│   ├── src/
│   │   ├── main.rs            # Entry: clap command dispatch
│   │   ├── client.rs          # HTTP client + response types
│   │   ├── fmt.rs             # MWK formatting, timestamp display
│   │   └── cmd/               # Subcommands: health, account, device, txn, reader
│   └── Cargo.toml
│
├── hardware/                  # PCB schematic & layout
│   ├── ZapBracelet.zen        # Zener (Diode Computers) schematic source — source of truth
│   ├── ZapBracelet.schem      # schem DSL cross-check (connectivity + pin map)
│   ├── ZapBracelet.kicad_pcb  # KiCad PCB layout (routed from .zen)
│   └── lib/                   # Zener component library (.zen modules)
│       ├── ESP32-C3-QFN32.zen
│       ├── ST25R3911B.zen
│       ├── ATECC608A.zen
│       ├── DRV2605L.zen
│       ├── MCP73831.zen
│       ├── AP2112K.zen
│       └── ...
│
├── firmware/                  # Rust no_std for ESP32-C3
│   ├── src/
│   │   ├── main.rs            # Embassy async entry: WiFi + NFC tap loop
│   │   ├── nfc.rs             # ST25R3911B SPI driver (ISO 14443A)
│   │   ├── haptic.rs          # DRV2605L I2C driver
│   │   └── atecc.rs           # ATECC608A I2C wake + serial read (CRC16-checked)
│   ├── Cargo.toml
│   ├── rust-toolchain.toml    # nightly, riscv32imc-unknown-none-elf
│   └── .cargo/config.toml     # build target, espflash runner, env defaults
│
├── backend/                   # Rust Actix-web REST API
│   ├── src/
│   │   ├── main.rs            # Server startup, SQLite pool, route wiring
│   │   ├── routes/
│   │   │   ├── tap.rs         # POST /tap — core payment flow
│   │   │   ├── accounts.rs    # POST /api/accounts, GET /api/accounts/:id
│   │   │   ├── devices.rs     # device register/get/deregister
│   │   │   ├── readers.rs     # POST /api/readers (reader provisioning)
│   │   │   ├── transactions.rs# GET /api/transactions[/:id]
│   │   │   └── health.rs      # GET /health
│   │   ├── models.rs          # SQLx FromRow structs
│   │   ├── adapters.rs        # PaymentAdapter trait + types
│   │   ├── sidecar_adapter.rs # HTTP client wrapping the Node.js sidecar
│   │   ├── reader_auth.rs     # X-Device-ID / X-Device-Secret middleware
│   │   ├── uid.rs             # UID hex validation
│   │   └── error.rs           # AppError → HTTP status mapping
│   ├── migrations/
│   │   ├── 0001_initial.sql   # accounts, devices, transactions tables
│   │   ├── 0002_device_amount.sql
│   │   └── 0003_readers.sql
│   ├── Cargo.toml
│   └── Dockerfile
│
├── adapters/                  # Node.js payment sidecar
│   ├── src/
│   │   ├── sidecar.ts         # Express app + /payment/initiate /payment/status /wifi/session
│   │   ├── airtel.ts          # Airtel Money adapter
│   │   ├── mpamba.ts          # TNM Mpamba adapter
│   │   ├── afrimax.ts         # Afrimax WiFi session adapter
│   │   ├── types.ts           # PaymentAdapter interface, shared types
│   │   └── index.ts           # Re-exports
│   ├── package.json
│   ├── tsconfig.json
│   ├── vitest.config.ts
│   └── Dockerfile
│
├── dashboard/                 # Next.js 14 web dashboard
│   ├── app/
│   │   ├── layout.tsx         # Root layout with nav
│   │   ├── page.tsx           # Home / summary (admin)
│   │   ├── transactions/      # Transaction list + detail (admin)
│   │   ├── accounts/          # Account list + detail (admin)
│   │   ├── devices/           # Device list (admin)
│   │   ├── login/, signup/    # Customer auth (phone + PIN)
│   │   ├── logout/route.ts    # Session teardown
│   │   ├── account/           # Customer self-service portal
│   │   │   ├── page.tsx       #   profile + spending limits
│   │   │   ├── bracelets/     #   claim/rename/freeze bracelets
│   │   │   ├── security/      #   change PIN
│   │   │   ├── wifi/          #   buy Afrimax WiFi session
│   │   │   └── actions.ts     #   server actions calling /api/me/*
│   │   ├── actions.ts         # Admin server actions
│   │   └── components/        # NavLink, StatusBadge, TopBar, Clock
│   ├── lib/api.ts             # Backend API client
│   ├── package.json
│   └── Dockerfile
│
├── nginx/
│   └── nginx.conf             # Reverse proxy: /api + /tap → backend; / → dashboard
│
├── docker-compose.yml         # Full stack: backend + sidecar + dashboard + nginx + postgres
├── .env.example               # Required environment variables
└── CLAUDE.md                  # Development conventions
```

---

## Architecture

```mermaid
flowchart TD
    subgraph Bracelet["ZAP Bracelet (wearable)"]
        NFC_CARD["NFC Card / Bracelet\n(ISO 14443A UID)"]
    end

    subgraph Reader["ZAP Reader (ESP32-C3)"]
        ST25R["ST25R3911B\nNFC frontend\n(SPI)"]
        FW["Rust Firmware\n(no_std / Embassy)"]
        ATECC["ATECC608A\nSecure Element\n(I2C — serial read done,\nsigning is roadmap)"]
        ST25R -- "UID bytes" --> FW
        FW -. "reads chip serial\nas device identity" .-> ATECC
    end

    subgraph Cloud["Server (Docker Compose)"]
        NGINX["Nginx\n:80"]
        BE["Rust Backend\nActix-web :8080"]
        SC["Node.js Sidecar\nExpress :3001"]
        DB[("PostgreSQL 16")]
        DASH["Next.js Dashboard\n(admin + customer portal)\n:3000"]
    end

    subgraph Providers["Payment Providers"]
        AIRTEL["Airtel Money\nAPI"]
        MPAMBA["TNM Mpamba\nAPI"]
        AFRIMAX["Afrimax WiFi\nAPI"]
    end

    NFC_CARD -- "RF tap" --> ST25R
    FW -- "POST /tap\nHTTP/1.1 over WiFi\n(X-Device-ID + Secret)" --> NGINX
    NGINX --> BE
    BE -- "sqlx" --> DB
    BE -- "POST /payment/initiate" --> SC
    SC --> AIRTEL
    SC --> MPAMBA
    SC --> AFRIMAX
    NGINX --> DASH
    DASH -- "fetch /api/..." --> BE
```

**Tap flow (happy path):**

1. Bracelet enters RF field → ST25R3911B asserts IRQ → firmware reads ISO 14443A UID
2. Firmware POSTs `{"uid":"AABBCCDD"}` to `POST /tap` with device credentials
3. Backend validates UID → looks up linked account + payment amount → checks the bracelet isn't frozen, the amount against the account's PIN threshold and daily limit, and the 30-second dedup window
4. Backend writes `pending` transaction → calls sidecar `/payment/initiate`
5. Sidecar calls Airtel or Mpamba API → returns `txn_id_ext` + status
6. Backend updates transaction → returns 202 Accepted
7. Firmware receives 200/202 → plays double-click haptic + blinks green LED

---

## Tech Stack

| Layer | Language | Framework / Tool | Build System | Notes |
|-------|----------|-----------------|--------------|-------|
| Hardware | Zener (Python-like DSL) | Diode Computers toolchain | `pcb build` | Exports to KiCad; `.zen` is source of truth |
| Hardware cross-check | schem (Rust DSL) | pest + clap | `cargo run -- build` | `.schem` → KiCad netlist; `scripts/check-hardware-pinmap.sh` asserts `.zen`==`.schem`==firmware |
| Hardware pipeline | — | `make` + `kicad-cli` / `pcbnew` | `make hw` | Schematics→Layout→Routing→Ordering with read-only gates; see [`hardware/ORDERING.md`](hardware/ORDERING.md) |
| PCB layout | — | KiCad 7+ | KiCad GUI | placed; routing in progress (`make routing` for status) |
| Firmware | Rust (nightly) | `esp-hal 0.20`, `embassy 0.6` | `cargo build --release` | `no_std`, no heap; target `riscv32imc-unknown-none-elf` |
| Firmware flash | — | `espflash` / `cargo-espflash` | `cargo run` | Runner configured in `.cargo/config.toml` |
| Backend | Rust (stable 1.81+) | Actix-web 4, sqlx 0.7 | `cargo build` | PostgreSQL via sqlx + chrono; auto-migrates on startup |
| Payment sidecar | TypeScript (ESM) | Express 4, Node.js 20 | `tsc` | Strict TS; `bigint` for tambala amounts |
| Sidecar tests | TypeScript | Vitest 2 | `npm test` | httpmock for provider API mocking |
| Dashboard | TypeScript | Next.js 14, React 18 | `next build` | App Router; server components by default |
| CLI | Rust (stable) | clap 4, reqwest 0.12 | `cargo build` | `zap` binary for users and maintainers |
| Reverse proxy | — | Nginx (alpine) | Docker | Routes `/tap`, `/api/` → backend; `/` → dashboard |
| Database | SQL | PostgreSQL 16 | sqlx migrations | `TIMESTAMPTZ` timestamps; `BIGINT` amounts |
| Containerisation | — | Docker, Docker Compose | `docker compose up` | Multi-stage builds; standalone Next.js output |
| Logging | — | `tracing` (Rust), `defmt` (firmware) | — | JSON structured logs in backend; RTT in firmware |

---

## Hardware Overview

### PCB: ZapBracelet v2

- **Form factor:** 30 × 12 mm, 1.6 mm FR4, 4-layer, rounded corners (r = 1.5 mm)
- **Wearing method:** Housed in a silicone wristband; pogo-pin charge pads on B.Cu

### Components

| Ref | Part | Interface | Role |
|-----|------|-----------|------|
| U1 | ESP32-C3 QFN32 | — | SoC: WiFi, SPI master, I2C master, GPIO |
| U2 | ST25R3911B | SPI @ 6 MHz | NFC frontend — ISO 14443A card detection & UID read |
| U3 | ATECC608A | I2C @ 400 kHz (0x60) | Secure element — wake + Config-zone read implemented; unique serial used as device identity. Cryptographic signing is roadmap |
| U4 | DRV2605L | I2C @ 400 kHz (0x5A) | Haptic driver — LRA/ERM actuator |
| U5 | MCP73831 | — | LiPo charge controller (50 mA via 20 kΩ PROG) |
| U6 | AP2112K-3.3 | — | 600 mA LDO: VBAT → VCC_3V3 |
| D1 | RGB LED 0606 | GPIO | User feedback (common anode, active-low) |
| J1 | JST-PH 2-pin | — | LiPo cell connector |

### GPIO Map (frozen — matches schematic)

| GPIO | Signal | Direction | Connected to |
|------|--------|-----------|-------------|
| 0 | SPI_SCK | Out | ST25R3911B CLK |
| 1 | SPI_MOSI | Out | ST25R3911B MOSI |
| 2 | SPI_MISO | In | ST25R3911B MISO |
| 3 | SPI_NSS | Out (active low) | ST25R3911B CS |
| 4 | NFC_IRQ | In (active low) | ST25R3911B IRQ |
| 5 | NFC_NRST | Out (active low) | ST25R3911B NRST |
| 6 | I2C_SDA | Bidirectional | ATECC608A + DRV2605L |
| 7 | I2C_SCL | Out | ATECC608A + DRV2605L |
| 10 | HAPTIC_EN | Out | DRV2605L IN/TRIG (reserved) |
| 11 | LED_R | Out (active low) | Red LED anode via 33 Ω |
| 12 | LED_G | Out (active low) | Green LED anode via 33 Ω |
| 13 | LED_B | Out (active low) | Blue LED anode via 33 Ω |

### Power Path

```
Wireless Rx → VBUS → MCP73831 → VBAT (LiPo) → AP2112K LDO → VCC_3V3
```

Charge pads on B.Cu (P1–P4) allow pogo-pin charging through the bracelet housing.

---

## Getting Started

### Prerequisites

| Tool | Version | Used for |
|------|---------|----------|
| Rust toolchain | nightly (see `firmware/rust-toolchain.toml`) | Firmware |
| `espflash` | ≥ 3.0 | Flashing ESP32-C3 |
| Rust stable 1.81+ | — | Backend + CLI |
| Node.js | 20 LTS | Sidecar + Dashboard |
| Docker + Compose | v2 | Full stack (includes PostgreSQL) |
| PostgreSQL 16 | local or Docker | Backend database |

---

### Firmware

The firmware takes configuration at **compile time** via environment variables. The **device identity** (`X-Device-ID`) is read at runtime from the ATECC608A secure element's unique 9-byte serial number — no per-device compilation needed.

```bash
cd firmware

# 1. Install the Rust toolchain (first time only)
rustup show   # triggers rust-toolchain.toml, installs nightly + riscv32imc target

# 2. Install espflash (first time only)
cargo install espflash

# 3. Configure build-time variables (edit .cargo/config.toml or export env vars)
export WIFI_SSID="your-network"
export WIFI_PASS="your-password"
export BACKEND_HOST="192.168.1.100"     # IP of the machine running the backend
export BACKEND_PORT="8080"
export DEVICE_SECRET="strong-secret"   # register this with: zap reader provision
export DEVICE_ID_FALLBACK="dev-001"    # used only if ATECC608A does not respond

# 4. Build
cargo build --release

# 5. Flash (device must be in download mode: hold BOOT, press RESET)
cargo run --release       # builds + flashes + opens monitor
# or explicitly:
espflash flash --monitor target/riscv32imc-unknown-none-elf/release/zap-firmware
```

On first boot, the defmt log prints the ATECC serial:

```
ATECC608A serial: 0123aabbccddeeff01
```

Use that hex string as the `--id` when provisioning the reader:

```bash
zap reader provision --id 0123aabbccddeeff01 --secret strong-secret
```

**LED indicators during boot:**
- White blink (all three LEDs) — connecting to WiFi
- Solid green (2 × blink) — tap succeeded
- Solid red (3 × blink) — tap failed / backend unreachable
- Rapid red blink loop — NFC init failed (hardware fault)

**defmt log output** is available over RTT. Connect with `probe-rs` or via the `--monitor` flag in espflash.

---

### Backend

Requires a running PostgreSQL 16 instance. The fastest way to get one:

```bash
docker compose up -d postgres
```

```bash
cd backend

# 1. Copy and fill in environment variables
cp ../.env.example .env
# DATABASE_URL defaults to postgres://zap:zap@localhost/zap

# 2. Create the database (first time only)
psql -U zap -h localhost -c "CREATE DATABASE zap;"
psql -U zap -h localhost -c "CREATE DATABASE zap_test;"   # for tests

# 3. Build
cargo build

# 4. Run (auto-applies migrations on startup)
cargo run
# Server starts on 0.0.0.0:8080

# 5. Run tests (requires a live postgres on DATABASE_TEST_URL)
DATABASE_TEST_URL=postgres://zap:zap@localhost/zap_test cargo test
```

The backend expects the Node.js sidecar at `SIDECAR_URL` (default `http://localhost:3001`) for any `/tap` requests that reach the payment stage. Health, account, device, and transaction read endpoints work without it.

---

### CLI

The `zap` CLI talks to the backend REST API. It works for both end users (checking balances, transaction history) and maintainers (provisioning readers, managing devices).

```bash
cd cli
cargo build --release
# Binary at: cli/target/release/zap
# Optional: cp target/release/zap ~/.local/bin/

# Point at your backend (default: http://localhost:8080)
export ZAP_API_URL=http://localhost:8080

# Check system health
zap health

# ── End-user commands ──────────────────────────────────────
# Register a mobile money account
zap account create --phone +265888123456 --provider airtel

# View account
zap account show <account-id>

# Register a bracelet to an account with a MWK 1,000.00 payment amount
zap device register --uid a3ff1209 --account <account-id> --amount 100000

# View bracelet
zap device show a3ff1209

# Recent transactions (default: last 20)
zap txn list
zap txn list --device a3ff1209
zap txn list --limit 50

# Transaction detail
zap txn show <txn-id>

# ── Maintainer commands ────────────────────────────────────
# Provision a reader (uses ATECC serial printed on first boot)
zap reader provision --id 0123aabbccddeeff01 --secret my-strong-secret
```

Amount arguments are always in **tambala** (100 tambala = MWK 1.00). Output always displays amounts as `MWK X,XXX.XX`.

### Payment Sidecar (Adapters)

```bash
cd adapters

npm install

# Run tests (no external network needed — all providers are mocked)
npm test

# Build TypeScript
npm run build

# Start sidecar (requires provider API keys in env)
npm run sidecar
# Listens on :3001 by default (SIDECAR_PORT overrides)
```

Provider credentials must be set before the sidecar will successfully call Airtel or Mpamba. See [Environment Variables](#environment-variables).

---

### Dashboard

```bash
cd dashboard

npm install

# Development server (hot reload, proxies to backend on :8080)
npm run dev
# Opens on http://localhost:3000

# Production build
npm run build
npm start
```

The dashboard calls the backend API directly. Set `NEXT_PUBLIC_API_URL` if the backend is not on `localhost:8080`.

---

### Full Stack via Docker Compose

```bash
# 1. Copy and fill in all required variables
cp .env.example .env
# Edit: DATABASE_URL, SIDECAR_URL, AIRTEL_*, MPAMBA_*, AFRIMAX_*, POSTGRES_*

# 2. Build and start everything
docker compose up --build

# Services:
#   nginx       → http://localhost:80  (public entry point)
#   zap-backend → :8080 (internal)
#   node-sidecar → :3001 (internal)
#   dashboard   → :3000 (internal)
#   postgres    → :5432
```

The backend connects to PostgreSQL via `sqlx::PgPool` and runs its migrations automatically on startup — there is no SQLite path in this codebase; `DATABASE_URL` must be a `postgres://` URI.

---

## Environment Variables

Copy `.env.example` to `.env`. All variables without defaults are required in production.

### Backend (`.env`)

| Variable | Default | Description |
|----------|---------|-------------|
| `DATABASE_URL` | `postgres://zap:zap@localhost/zap` | PostgreSQL connection string |
| `DATABASE_TEST_URL` | `postgres://zap:zap@localhost/zap_test` | Used by `cargo test` |
| `SIDECAR_URL` | `http://localhost:3001` | URL of the Node.js payment sidecar |
| `RUST_LOG` | `info` | Log level (`trace`, `debug`, `info`, `warn`, `error`) |

### Payment Sidecar (`.env`)

| Variable | Default | Description |
|----------|---------|-------------|
| `SIDECAR_PORT` | `3001` | Listening port |
| `AIRTEL_BASE_URL` | — | `https://openapi.airtel.africa` |
| `AIRTEL_CLIENT_ID` | — | Airtel Money OAuth2 client ID |
| `AIRTEL_CLIENT_SECRET` | — | Airtel Money OAuth2 client secret |
| `AIRTEL_CURRENCY` | `MWK` | Must remain `MWK` |
| `MPAMBA_BASE_URL` | — | TNM Mpamba API base URL |
| `MPAMBA_API_KEY` | — | TNM Mpamba API key |
| `AFRIMAX_BASE_URL` | — | Afrimax WiFi session API base URL |
| `AFRIMAX_API_KEY` | — | Afrimax API key |

### Firmware (compile-time — `.cargo/config.toml` or exported env)

| Variable | Default in config | Description |
|----------|------------------|-------------|
| `WIFI_SSID` | `CHANGE_ME` | WiFi network name |
| `WIFI_PASS` | `CHANGE_ME` | WiFi password |
| `BACKEND_HOST` | `192.168.1.1` | IPv4 address of the backend server |
| `BACKEND_PORT` | `8080` | Backend TCP port |
| `DEVICE_SECRET` | `CHANGE_ME` | Pre-shared secret (SHA-256 hashed in DB via `zap reader provision`) |
| `DEVICE_ID_FALLBACK` | `dev-fallback` | Used only if ATECC608A does not respond |

`DEVICE_ID` is no longer a compile-time variable — it is derived at runtime from the ATECC608A chip's unique 9-byte serial number. Changing `DEVICE_SECRET` requires a reflash.

### Docker Compose extras

| Variable | Description |
|----------|-------------|
| `POSTGRES_USER` | PostgreSQL superuser (future use) |
| `POSTGRES_PASSWORD` | PostgreSQL password |
| `POSTGRES_DB` | PostgreSQL database name |

---

## API Reference

All endpoints return JSON. Amounts are in **tambala** (integer). 1 MWK = 100 tambala.

### Public

| Method | Path | Auth | Description |
|--------|------|------|-------------|
| GET | `/health` | None | Returns `{"status":"ok"}` |
| POST | `/tap` | `X-Device-ID` + `X-Device-Secret` | NFC tap — initiates payment |

### Admin / maintainer (`/api/`)

| Method | Path | Description |
|--------|------|-------------|
| POST | `/api/readers` | Provision a new reader (returns device credentials) |
| POST | `/api/accounts` | Register a mobile money account |
| GET | `/api/accounts/:id` | Get account details |
| POST | `/api/devices` | Register a bracelet UID → account link |
| GET | `/api/devices/:uid` | Get device + linked account |
| DELETE | `/api/devices/:uid` | Deregister a bracelet |
| GET | `/api/transactions` | List transactions (paginated) |
| GET | `/api/transactions/:id` | Get single transaction |

### Customer auth (`/api/auth/`)

| Method | Path | Description |
|--------|------|-------------|
| POST | `/api/auth/signup` | Create an account with phone + PIN, returns a 30-day session token |
| POST | `/api/auth/login` | Verify phone + PIN, returns a session token |
| POST | `/api/auth/logout` | Invalidate the presented session token |

### Customer self-service (`/api/me/`, session bearer token required)

| Method | Path | Description |
|--------|------|-------------|
| GET | `/api/me` | Current account profile |
| PATCH | `/api/me` | Update phone / provider |
| PATCH | `/api/me/limits` | Set daily spending cap and/or PIN-required threshold |
| POST | `/api/me/pin` | Change PIN (verifies the current one first) |
| GET | `/api/me/devices` | List bracelets owned by this account |
| POST | `/api/me/devices` | Claim/register a bracelet |
| PATCH | `/api/me/devices/:uid` | Rename, set tap amount, or freeze/unfreeze a bracelet |
| DELETE | `/api/me/devices/:uid` | Deregister an owned bracelet |
| GET | `/api/me/transactions` | This account's recent transactions |
| POST | `/api/me/wifi` | Buy/extend an Afrimax WiFi session |

A tap (`POST /tap`) is rejected outright (no provider call made) if the bracelet is frozen, and requires the account's PIN if the amount exceeds `pin_threshold_tambala` or would exceed `daily_limit_tambala` for the day.

### Sidecar (internal, called by backend only)

| Method | Path | Description |
|--------|------|-------------|
| POST | `/payment/initiate` | Initiate Airtel Money or Mpamba payment |
| POST | `/payment/status` | Poll payment status by `txn_id` |
| POST | `/wifi/session` | Start Afrimax WiFi session by device MAC |

---

## Database Schema

PostgreSQL 16 (auto-migrated by the backend on startup via sqlx).

```sql
-- Mobile money accounts (pin_hash: SHA-256 of the customer's PIN;
-- daily_limit_tambala / pin_threshold_tambala: NULL = no cap/never required)
accounts (id TEXT PK, phone TEXT UNIQUE, provider TEXT CHECK('airtel','mpamba'),
          pin_hash TEXT, daily_limit_tambala BIGINT, pin_threshold_tambala BIGINT,
          created_at TIMESTAMPTZ DEFAULT NOW())

-- NFC bracelets (frozen: lost/stolen — rejects taps with 403, no provider call)
devices  (uid TEXT PK, account_id TEXT → accounts, label TEXT,
          amount_tambala BIGINT, frozen BOOLEAN DEFAULT FALSE,
          registered_at TIMESTAMPTZ DEFAULT NOW())

-- Readers (ESP32-C3 modules authenticating to /tap via ATECC608A serial)
readers  (id TEXT PK DEFAULT gen_random_uuid()::text,
          device_id TEXT UNIQUE, secret_hash TEXT,
          created_at TIMESTAMPTZ DEFAULT NOW())

-- Customer portal sessions (bearer tokens, 30-day expiry)
sessions (token TEXT PK, account_id TEXT → accounts,
          created_at TIMESTAMPTZ DEFAULT NOW(), expires_at TIMESTAMPTZ)

-- Payment records (all amounts in tambala — BIGINT, never float)
transactions (
  id TEXT PK, device_uid → devices, account_id → accounts,
  provider TEXT, amount_tambala BIGINT > 0,
  status TEXT CHECK('pending','success','failed','cancelled'),
  txn_id_ext TEXT,
  created_at TIMESTAMPTZ DEFAULT NOW(),
  updated_at TIMESTAMPTZ DEFAULT NOW()
)
```

Seed demo data (for local dev / investor demo):

```bash
psql "$DATABASE_URL" -f backend/seed_demo.sql
```

---

## Deployment

### Firmware

- **Runs on:** ESP32-C3 module embedded in the ZAP bracelet PCB
- **Flashed via:** `espflash` over USB-UART (one-time per device; subsequent OTA TBD)
- **No runtime config:** all parameters compiled in; reflash required to change WiFi or backend host
- **Power:** LiPo cell, charged via pogo-pin contacts on the bracelet housing

### Backend

- **Runs in:** Docker container (Debian bookworm-slim, single binary)
- **Database:** PostgreSQL 16 (`pgdata` Docker volume); connection string from `DATABASE_URL`
- **Port:** 8080 (internal), proxied via nginx
- **Migrations:** applied automatically on startup via sqlx `migrate!()`
- **Logging:** JSON structured logs to stdout, consumed by host log driver

### Payment Sidecar

- **Runs in:** Docker container (Node.js 20-slim)
- **Port:** 3001 (internal only — not exposed to host)
- **Network:** reachable only by the backend container via Docker internal DNS (`node-sidecar:3001`)

### Dashboard

- **Runs in:** Docker container using Next.js standalone output (Node.js 20-slim)
- **Port:** 3000 (internal), proxied via nginx at `/`
- **Distribution:** no CDN currently; served from the same host as the backend
- **Build:** `next build` with `output: 'standalone'` produces a self-contained Node.js server

### Nginx

- **Runs on:** port 80 (host-exposed)
- **Routing:**
  - `GET /health`, `POST /tap`, `/**/api/**` → `zap-backend:8080`
  - Everything else → `dashboard:3000`
- **TLS:** not configured; add a Certbot/Let's Encrypt sidecar or terminate at a load balancer upstream

---

## Known Issues

Stated plainly, in one place, rather than only scattered through the sections above:

- **PCB routing is incomplete.** `hardware/ZapBracelet.kicad_pcb` has components placed but is not fully routed — DRC currently reports unrouted connections, including the NFC antenna differential pair. `make fab` is gated to emit `.DRAFT`-suffixed manufacturing output until DRC is clean; see `hardware/ORDERING.md`.
- **ATECC608A cryptographic signing is not implemented.** The I2C wake sequence and Config-zone read (with CRC16 validation) work and are used to derive a stable per-device identity from the chip's real unique serial — but there is no signing/attestation yet, so a reader's claimed identity is not cryptographically provable.
- **No firmware OTA.** Every field update requires a physical USB reflash.
- **Dependency vulnerabilities are unaddressed.** `npm audit` currently reports vulnerabilities in both `adapters/` (including high/critical) and `dashboard/` — run `npm audit` in each before any production deployment and update or patch as needed.
