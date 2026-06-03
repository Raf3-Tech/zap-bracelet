//! DRV2605L haptic driver (I2C addr 0x5A).
//!
//! Register map from TI datasheet (SLVSD39) and Rust drv2605 crate
//! (github.com/wez/drv2605). Waveform library effects from Table 3
//! in the DRV2605L datasheet (SLVSD39, §11.2).

use embedded_hal::i2c::I2c;

const ADDR: u8 = 0x5A;

// ── Registers ─────────────────────────────────────────────────────────────────
const REG_STATUS:         u8 = 0x00;
const REG_MODE:           u8 = 0x01;
const REG_RTP:            u8 = 0x02;
const REG_LIBRARY:        u8 = 0x03;
const REG_WAVEFORM0:      u8 = 0x04; // first effect slot (slots 0-7 = 0x04-0x0B)
const REG_WAVEFORM1:      u8 = 0x05; // sequence terminator slot
const REG_GO:             u8 = 0x0C;
const REG_FEEDBACK_CTRL:  u8 = 0x1A; // bit7: 0=ERM, 1=LRA
const REG_CTRL3:          u8 = 0x1D; // bit5: ERM_OPEN_LOOP

// ── MODE register values ──────────────────────────────────────────────────────
const MODE_INTERNAL_TRIG: u8 = 0x00; // I2C-triggered playback, exit standby

// ── Waveform library selection (REG_LIBRARY bits [2:0]) ───────────────────────
const LIBRARY_ERM_A: u8 = 0x01; // Library A — standard ERM (most compatible)

// ── Published haptic effects (Waveform Library A — ERM) ──────────────────────
pub const EFFECT_SINGLE_TAP:    u8 = 1;  // 100% strength, instant
pub const EFFECT_DOUBLE_CLICK:  u8 = 10; // double-tap pattern (success feedback)
pub const EFFECT_LONG_BUZZ:     u8 = 58; // 750 ms alert buzz (failure feedback)

pub struct HapticError;

fn write2<I: I2c>(i2c: &mut I, reg: u8, val: u8) -> Result<(), HapticError> {
    i2c.write(ADDR, &[reg, val]).map_err(|_| HapticError)
}

/// Initialise DRV2605L for open-loop ERM, internal I2C trigger mode.
pub fn init<I: I2c>(i2c: &mut I) -> Result<(), HapticError> {
    // Exit standby, set internal trigger mode
    write2(i2c, REG_MODE, MODE_INTERNAL_TRIG)?;
    write2(i2c, REG_RTP, 0x00)?;

    // Select Library A (ERM)
    write2(i2c, REG_LIBRARY, LIBRARY_ERM_A)?;

    // ERM mode (bit7 = 0) in FeedbackControl
    let mut fb = [0u8; 1];
    i2c.write_read(ADDR, &[REG_FEEDBACK_CTRL], &mut fb).map_err(|_| HapticError)?;
    write2(i2c, REG_FEEDBACK_CTRL, fb[0] & 0x7F)?; // clear LRA bit

    // Open-loop ERM (bit5 = 1 in CTRL3) — avoids back-EMF calibration requirement
    let mut c3 = [0u8; 1];
    i2c.write_read(ADDR, &[REG_CTRL3], &mut c3).map_err(|_| HapticError)?;
    write2(i2c, REG_CTRL3, c3[0] | 0x20)?;

    defmt::info!("DRV2605L ready");
    Ok(())
}

/// Play a single waveform library effect. Blocks until GO bit is written.
/// The DRV2605L plays the effect asynchronously (self-timed).
pub fn play<I: I2c>(i2c: &mut I, effect: u8) -> Result<(), HapticError> {
    write2(i2c, REG_WAVEFORM0, effect)?; // load effect into slot 0
    write2(i2c, REG_WAVEFORM1, 0x00)?;  // slot 1 = 0 (end of sequence)
    write2(i2c, REG_GO, 0x01)?;          // trigger playback
    Ok(())
}
