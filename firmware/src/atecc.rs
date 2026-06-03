//! ATECC608A secure element driver.
//!
//! Implements the I2C wake sequence and config-zone Read command to retrieve
//! the chip's unique 9-byte serial number.  The serial is used as the device
//! identity sent in every POST /tap request (X-Device-ID header), replacing
//! the old compile-time DEVICE_ID env var.
//!
//! I2C address: 0x60.  Speed: 400 kHz.
//!
//! Packet framing (ATECC608A datasheet §2.1):
//!   Command write → word addr 0x03, then [Count, Opcode, P1, P2L, P2H, CRC0, CRC1]
//!   Response read  → [Count, Data..., CRC0, CRC1]
//!   CRC16: poly=0x8005, init=0, LSB-first.

use embassy_time::{Duration, Timer};
use embedded_hal::i2c::I2c;
use heapless::Vec;

pub const ADDR: u8 = 0x60;
const WAKE_RESPONSE: [u8; 4] = [0x04, 0x11, 0x33, 0x43];
const CMD_READ: u8 = 0x02;
const TREAD_MS: u64 = 6; // Read exec time ≤5 ms; we wait 6 ms

// ── CRC ──────────────────────────────────────────────────────────────────────

/// ATECC608A CRC-16: poly 0x8005, init 0, LSB-first per bit.
fn crc16(data: &[u8]) -> [u8; 2] {
    let mut crc: u16 = 0;
    for &b in data {
        let mut byte = b;
        for _ in 0..8 {
            let mix = ((crc >> 15) as u8 ^ (byte & 1)) != 0;
            crc <<= 1;
            if mix { crc ^= 0x8005; }
            byte >>= 1;
        }
    }
    [crc as u8, (crc >> 8) as u8]
}

// ── Low-level command/response ────────────────────────────────────────────────

/// Write a 4-parameter command packet to the ATECC608A.
/// Word address 0x03 selects the command channel.
fn send_command<I: I2c>(i2c: &mut I, opcode: u8, p1: u8, p2: u16) -> Result<(), ()> {
    let count: u8 = 7; // count(1) + opcode(1) + p1(1) + p2(2) + crc(2) = 7
    let p2l = (p2 & 0xFF) as u8;
    let p2h = ((p2 >> 8) & 0xFF) as u8;
    let [c0, c1] = crc16(&[count, opcode, p1, p2l, p2h]);
    i2c.write(ADDR, &[0x03, count, opcode, p1, p2l, p2h, c0, c1])
        .map_err(|_| ())
}

/// Read the response packet after a command completes.
/// `expected_data` is the number of data bytes expected (4 for a word Read).
/// Returns the data bytes (excluding the leading count and trailing CRC).
fn read_response<I: I2c>(i2c: &mut I, expected_data: usize) -> Result<Vec<u8, 35>, ()> {
    let total = 1 + expected_data + 2; // count + data + 2 CRC
    let mut buf = [0u8; 38];
    i2c.read(ADDR, &mut buf[..total.min(38)]).map_err(|_| ())?;

    let count = buf[0] as usize;
    if count < 4 || count > 35 {
        defmt::warn!("ATECC608A: bad response count={}", count);
        return Err(());
    }

    // CRC covers [count, data...]
    let [c0, c1] = crc16(&buf[..count - 2]);
    if c0 != buf[count - 2] || c1 != buf[count - 1] {
        defmt::warn!("ATECC608A: CRC mismatch");
        return Err(());
    }

    // count=4 with a non-zero data byte signals an error status code
    if count == 4 && buf[1] != 0x00 {
        defmt::warn!("ATECC608A: error status 0x{:02X}", buf[1]);
        return Err(());
    }

    let mut out: Vec<u8, 35> = Vec::new();
    for &b in &buf[1..count - 2] {
        out.push(b).ok();
    }
    Ok(out)
}

// ── Config zone read ──────────────────────────────────────────────────────────

/// Read 4 bytes from the Config zone at `word_addr` (word = 4 bytes).
async fn read_config_word<I: I2c>(i2c: &mut I, word_addr: u16) -> Result<[u8; 4], ()> {
    // Param1 = 0x00: Config zone, 4-byte read (length bit = 0)
    send_command(i2c, CMD_READ, 0x00, word_addr)?;
    Timer::after(Duration::from_millis(TREAD_MS)).await;
    let data = read_response(i2c, 4)?;
    if data.len() < 4 { return Err(()); }
    Ok([data[0], data[1], data[2], data[3]])
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Send the ATECC608A wake token and confirm the device responds.
/// Returns true if the chip acknowledged with the expected wake response.
/// The chip remains in the Active/Idle state after this call — send commands
/// immediately; the watchdog resets the chip to Sleep after ~1.7 s of inactivity.
pub async fn wake<I: I2c>(i2c: &mut I) -> bool {
    // Wake token: write to address 0x00 drives SDA low long enough to satisfy
    // the ≥60 µs requirement at 400 kHz (start + 8-bit address = ~22.5 µs per
    // bit × enough bits).  A NAK is expected — ignore the error.
    let _ = i2c.write(0x00u8, &[]);
    Timer::after(Duration::from_micros(1600)).await;

    let mut resp = [0u8; 4];
    if i2c.read(ADDR, &mut resp).is_err() {
        defmt::warn!("ATECC608A wake: I2C read failed");
        return false;
    }

    if resp == WAKE_RESPONSE {
        defmt::info!("ATECC608A awake");
        true
    } else {
        defmt::warn!(
            "ATECC608A unexpected wake response: {:02X} {:02X} {:02X} {:02X}",
            resp[0], resp[1], resp[2], resp[3]
        );
        false
    }
}

/// Read the 9-byte unique serial number from the Config zone.
///
/// Config zone layout (word-addressed, 4 bytes per word):
///   Word 0 → bytes 0-3:  SN[0], SN[1], SN[2], SN[3]
///   Word 1 → bytes 4-7:  RevNum (not serial)
///   Word 2 → bytes 8-11: SN[4], SN[5], SN[6], SN[7]
///   Word 3 → bytes 12-15: SN[8], Reserved, I2C_Enable, Reserved
///
/// SN[0] = 0x01, SN[1] = 0x23 are fixed for all ATECC608A.
/// Bytes SN[2:8] are unique per chip.
///
/// Assumes the chip is awake (call `wake()` first).
pub async fn read_serial<I: I2c>(i2c: &mut I) -> Result<[u8; 9], ()> {
    let w0 = read_config_word(i2c, 0).await?;
    let w2 = read_config_word(i2c, 2).await?;
    let w3 = read_config_word(i2c, 3).await?;
    let serial = [
        w0[0], w0[1], w0[2], w0[3],
        w2[0], w2[1], w2[2], w2[3],
        w3[0],
    ];
    defmt::info!(
        "ATECC608A serial: {:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
        serial[0], serial[1], serial[2], serial[3],
        serial[4], serial[5], serial[6], serial[7], serial[8]
    );
    Ok(serial)
}
