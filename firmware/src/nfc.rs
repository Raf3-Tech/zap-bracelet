//! ST25R3911B SPI NFC driver — ISO 14443A card detection and UID read.
//!
//! Register addresses: ST25R3911B datasheet + RFAL reference
//!   (github.com/tobbad/nfc05_uart_reader_c, st25r3911_com.h / st25r3911.h)
//! Command codes: st25r3911.h (ST25R3911_CMD_* constants)
//! NUM_TX_BYTES format: st25r3911SetNumTxBits() — 16-bit bit count,
//!   NUM_TX_BYTES2 = bits[7:0], NUM_TX_BYTES1 = bits[15:8].
//!
//! SPI: Mode 1 (CPOL=0, CPHA=1), max 6 MHz.  CS active low (GPIO3).
//! IRQ: GPIO4, active low, Pull::Up — asserted while interrupt pending.

use embassy_time::{Duration, Timer};
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal::spi::SpiBus;
use heapless::Vec;

// ── SPI byte format ────────────────────────────────────────────────────────────
const FIFO_WRITE: u8 = 0x80; // write data to FIFO
const FIFO_READ:  u8 = 0xBF; // read data from FIFO

#[inline(always)]
fn wr(reg: u8) -> u8 { reg & 0x3F }         // write-register byte
#[inline(always)]
fn rd(reg: u8) -> u8 { 0x40 | (reg & 0x3F) } // read-register byte

// ── Direct-command codes (sent as single byte, [7:6] = 11) ────────────────────
const CMD_SET_DEFAULT:       u8 = 0xC1;
const CMD_CLEAR_FIFO:        u8 = 0xC2;
const CMD_TRANSMIT_WITH_CRC: u8 = 0xC4;
const CMD_TRANSMIT_NO_CRC:   u8 = 0xC5;
const CMD_TRANSMIT_REQA:     u8 = 0xC6;
const CMD_ADJUST_REGULATORS: u8 = 0xD6;

// ── Register addresses ─────────────────────────────────────────────────────────
const REG_IO_CONF2:          u8 = 0x01;
const REG_OP_CONTROL:        u8 = 0x02;
const REG_MODE:              u8 = 0x03;
const REG_IRQ_MASK_MAIN:     u8 = 0x14;
const REG_IRQ_MASK_TIMER:    u8 = 0x15;
const REG_IRQ_MASK_ERROR:    u8 = 0x16;
const REG_IRQ_MAIN:          u8 = 0x17;
const REG_IRQ_TIMER_NFC:     u8 = 0x18;
const REG_IRQ_ERROR_WUP:     u8 = 0x19;
const REG_FIFO_STATUS1:      u8 = 0x1A;
const REG_NUM_TX_BYTES1:     u8 = 0x1D; // upper 8 bits of bit count
const REG_NUM_TX_BYTES2:     u8 = 0x1E; // lower 8 bits of bit count
const REG_IC_IDENTITY:       u8 = 0x3F;

// ── OP_CONTROL bits (register 0x02) ───────────────────────────────────────────
const OP_EN:    u8 = 1 << 7; // 0x80 — enable oscillator + LDO
const OP_RX_EN: u8 = 1 << 6; // 0x40 — enable receiver chain
const OP_TX_EN: u8 = 1 << 3; // 0x08 — enable transmitter (RF field)

// ── MODE bits (register 0x03) — om field at [6:3] ─────────────────────────────
const MODE_OM_ISO14443A: u8 = 0x01 << 3; // 0x08 — ISO 14443A / NFC 106 kbps

// ── IRQ_MAIN bits (register 0x17) ─────────────────────────────────────────────
const IRQ_OSC: u8 = 1 << 1; // 0x02 — oscillator stable
const IRQ_RXE: u8 = 1 << 4; // 0x10 — receive end
const IRQ_TXE: u8 = 1 << 5; // 0x20 — transmit end
const IRQ_COL: u8 = 1 << 6; // 0x40 — collision detected

// ── IC_IDENTITY (register 0x3F) — ic_type in bits [7:3] ──────────────────────
const IC_ID_TYPE_MASK:   u8 = 0xF8;
const IC_ID_TYPE_EXPECT: u8 = 0x09; // expected (reg & 0xF8) >> 3 for ST25R3911B

// ── ISO 14443A constants ───────────────────────────────────────────────────────
const CASCADE_TAG: u8 = 0x88; // first UID byte in cascade levels 2/3
const SEL_L1:      u8 = 0x93;
const SEL_L2:      u8 = 0x95;
const SEL_NVB_AC:  u8 = 0x20; // NVB for anticollision (2 bytes, 0 bits)
const SEL_NVB_SEL: u8 = 0x70; // NVB for select (7 bytes)

// ── Public error type ─────────────────────────────────────────────────────────
pub struct NfcError;

// ── Low-level SPI helpers ─────────────────────────────────────────────────────

fn reg_write<S: SpiBus, C: OutputPin>(spi: &mut S, cs: &mut C, reg: u8, val: u8) {
    cs.set_low().ok();
    spi.write(&[wr(reg), val]).ok();
    cs.set_high().ok();
}

fn reg_read<S: SpiBus, C: OutputPin>(spi: &mut S, cs: &mut C, reg: u8) -> u8 {
    cs.set_low().ok();
    let mut buf = [rd(reg), 0x00];
    spi.transfer_in_place(&mut buf).ok();
    cs.set_high().ok();
    buf[1]
}

fn direct_cmd<S: SpiBus, C: OutputPin>(spi: &mut S, cs: &mut C, cmd: u8) {
    cs.set_low().ok();
    spi.write(&[cmd]).ok();
    cs.set_high().ok();
}

fn fifo_write<S: SpiBus, C: OutputPin>(spi: &mut S, cs: &mut C, data: &[u8]) {
    cs.set_low().ok();
    spi.write(&[FIFO_WRITE]).ok();
    spi.write(data).ok();
    cs.set_high().ok();
}

fn fifo_read<S: SpiBus, C: OutputPin>(spi: &mut S, cs: &mut C, buf: &mut [u8]) {
    cs.set_low().ok();
    spi.write(&[FIFO_READ]).ok();
    spi.read(buf).ok();
    cs.set_high().ok();
}

fn set_num_tx_bits<S: SpiBus, C: OutputPin>(spi: &mut S, cs: &mut C, n_bits: u16) {
    reg_write(spi, cs, REG_NUM_TX_BYTES2, (n_bits & 0xFF) as u8);
    reg_write(spi, cs, REG_NUM_TX_BYTES1, ((n_bits >> 8) & 0xFF) as u8);
}

fn clear_irqs<S: SpiBus, C: OutputPin>(spi: &mut S, cs: &mut C) -> (u8, u8, u8) {
    let main  = reg_read(spi, cs, REG_IRQ_MAIN);
    let timer = reg_read(spi, cs, REG_IRQ_TIMER_NFC);
    let err   = reg_read(spi, cs, REG_IRQ_ERROR_WUP);
    (main, timer, err)
}

// Poll the IRQ pin (active low) for up to `timeout_ms` milliseconds.
// Returns the three IRQ register values and clears them. Returns None on timeout.
async fn wait_irq<S, C, I>(
    spi: &mut S,
    cs: &mut C,
    irq: &mut I,
    timeout_ms: u64,
) -> Option<(u8, u8, u8)>
where
    S: SpiBus,
    C: OutputPin,
    I: InputPin,
{
    for _ in 0..timeout_ms {
        Timer::after(Duration::from_millis(1)).await;
        if irq.is_low().unwrap_or(false) {
            return Some(clear_irqs(spi, cs));
        }
    }
    let _ = clear_irqs(spi, cs); // discard stale interrupt state
    None
}

// ── Public API ────────────────────────────────────────────────────────────────

/// Initialise ST25R3911B: hardware reset → chip-ID verify → ISO 14443A mode → RF on.
pub async fn init<S, C, N>(
    spi:  &mut S,
    cs:   &mut C,
    nrst: &mut N,
) -> Result<(), NfcError>
where
    S: SpiBus,
    C: OutputPin,
    N: OutputPin,
{
    // Hardware reset: active-low pulse ≥100 ms
    nrst.set_low().ok();
    Timer::after(Duration::from_millis(100)).await;
    nrst.set_high().ok();
    Timer::after(Duration::from_millis(3)).await;

    // Soft reset — returns all registers to datasheet defaults
    direct_cmd(spi, cs, CMD_SET_DEFAULT);
    Timer::after(Duration::from_millis(1)).await;

    // Verify chip identity
    let id = reg_read(spi, cs, REG_IC_IDENTITY);
    let ic_type = (id & IC_ID_TYPE_MASK) >> 3;
    if ic_type != IC_ID_TYPE_EXPECT {
        defmt::warn!("ST25R3911B id=0x{:02X} ic_type=0x{:02X} (expected 0x09)", id, ic_type);
        // Continue anyway — revision bits may shift the value on some samples
    } else {
        defmt::info!("ST25R3911B id=0x{:02X} OK", id);
    }

    // IO_CONF2: enable MISO pull-down (prevents floating MISO when CS is high)
    reg_write(spi, cs, REG_IO_CONF2, 0x18);

    // Mask all interrupts while configuring (0xFF = mask all)
    reg_write(spi, cs, REG_IRQ_MASK_MAIN,  0xFF);
    reg_write(spi, cs, REG_IRQ_MASK_TIMER, 0xFF);
    reg_write(spi, cs, REG_IRQ_MASK_ERROR, 0xFF);

    // Clear any stale IRQ flags
    let _ = clear_irqs(spi, cs);

    // Enable oscillator (EN bit) — chip will assert IRQ when OSC is stable
    reg_write(spi, cs, REG_OP_CONTROL, OP_EN);

    // Unmask only OSC interrupt so we can detect when oscillator is ready
    reg_write(spi, cs, REG_IRQ_MASK_MAIN, !(IRQ_OSC)); // 0 = unmasked

    // Wait for oscillator ready (typically ~3 ms)
    let mut osc_ready = false;
    for _ in 0..50u32 {
        Timer::after(Duration::from_millis(1)).await;
        let (main, _, _) = clear_irqs(spi, cs);
        if main & IRQ_OSC != 0 {
            osc_ready = true;
            break;
        }
    }
    if !osc_ready {
        defmt::error!("ST25R3911B oscillator did not start");
        return Err(NfcError);
    }
    defmt::info!("ST25R3911B oscillator stable");

    // Adjust internal regulators for best performance
    direct_cmd(spi, cs, CMD_ADJUST_REGULATORS);
    Timer::after(Duration::from_millis(1)).await;

    // Unmask TXE and RXE for polling during card detection
    // Mask everything else (set to 1) except TXE (bit5) and RXE (bit4)
    reg_write(spi, cs, REG_IRQ_MASK_MAIN,  !(IRQ_TXE | IRQ_RXE | IRQ_COL));
    reg_write(spi, cs, REG_IRQ_MASK_TIMER, 0xFF);
    reg_write(spi, cs, REG_IRQ_MASK_ERROR, 0xFF);
    let _ = clear_irqs(spi, cs);

    // Set ISO 14443A / NFC 106 kbps operating mode
    reg_write(spi, cs, REG_MODE, MODE_OM_ISO14443A);

    // Enable RF field: oscillator + transmitter + receiver
    reg_write(spi, cs, REG_OP_CONTROL, OP_EN | OP_TX_EN | OP_RX_EN);
    Timer::after(Duration::from_millis(5)).await; // let RF field stabilise

    defmt::info!("ST25R3911B RF on — ISO 14443A mode");
    Ok(())
}

/// Poll for a single ISO 14443A card. Returns UID bytes (4 or 7) on success.
/// Returns None when no card is detected within the polling timeout.
pub async fn poll_for_card<S, C, I>(
    spi: &mut S,
    cs:  &mut C,
    irq: &mut I,
) -> Option<Vec<u8, 10>>
where
    S: SpiBus,
    C: OutputPin,
    I: InputPin,
{
    // Clear stale interrupt state and FIFO before issuing REQA
    let _ = clear_irqs(spi, cs);
    direct_cmd(spi, cs, CMD_CLEAR_FIFO);

    // Transmit REQA (7-bit short frame, handled automatically by chip)
    direct_cmd(spi, cs, CMD_TRANSMIT_REQA);

    // Wait for RXE (ATQA received) or timeout (no card)
    // After REQA transmit, TXE fires first (~300 µs), then RXE within ~1 ms.
    // Polling at 1 ms intervals ensures both are captured in a single read.
    let (mut irq_main, _, _) = wait_irq(spi, cs, irq, 30).await?;

    // If only TXE came back (very fast polling caught it before RXE), wait one more cycle
    if (irq_main & IRQ_TXE != 0) && (irq_main & IRQ_RXE == 0) {
        if let Some((m, _, _)) = wait_irq(spi, cs, irq, 10).await {
            irq_main |= m;
        }
    }

    if irq_main & IRQ_RXE == 0 {
        return None; // no card responded (NRE / timeout)
    }

    // Read ATQA from FIFO (2 bytes) — we don't need it for UID extraction
    let atqa_count = reg_read(spi, cs, REG_FIFO_STATUS1) & 0x7F;
    if atqa_count >= 2 {
        let mut atqa = [0u8; 2];
        fifo_read(spi, cs, &mut atqa);
        defmt::debug!("ATQA: {:02X} {:02X}", atqa[0], atqa[1]);
    }

    // ── Cascade Level 1 anticollision ─────────────────────────────────────────
    let _ = clear_irqs(spi, cs);
    direct_cmd(spi, cs, CMD_CLEAR_FIFO);
    fifo_write(spi, cs, &[SEL_L1, SEL_NVB_AC]);
    set_num_tx_bits(spi, cs, 16); // 2 bytes = 16 bits
    direct_cmd(spi, cs, CMD_TRANSMIT_NO_CRC);

    let (irq_main, _, _) = wait_irq(spi, cs, irq, 30).await?;
    if irq_main & IRQ_RXE == 0 {
        defmt::warn!("NFC: no anticollision response");
        return None;
    }

    let count = reg_read(spi, cs, REG_FIFO_STATUS1) & 0x7F;
    if count < 5 {
        defmt::warn!("NFC: short anticollision response ({} bytes)", count);
        return None;
    }
    let mut ac1 = [0u8; 5]; // uid[0..3] + bcc (or CT + uid[0..2] + bcc for cascade)
    fifo_read(spi, cs, &mut ac1);
    defmt::debug!("AC L1: {:02X} {:02X} {:02X} {:02X} {:02X}", ac1[0], ac1[1], ac1[2], ac1[3], ac1[4]);

    // SELECT Level 1 — confirms single-card presence and retrieves SAK
    let bcc1 = ac1[0] ^ ac1[1] ^ ac1[2] ^ ac1[3];
    let sak1 = select_level(spi, cs, irq, SEL_L1, &ac1[..4], bcc1).await?;
    defmt::debug!("SAK L1: 0x{:02X}", sak1);

    if sak1 & 0x04 == 0 {
        // UID complete — 4-byte UID
        let mut uid: Vec<u8, 10> = Vec::new();
        for &b in &ac1[..4] {
            uid.push(b).ok();
        }
        return Some(uid);
    }

    // ── Cascade Level 2 (7-byte UID) ─────────────────────────────────────────
    // ac1[0] == CASCADE_TAG (0x88); ac1[1..3] are first 3 UID bytes
    let _ = clear_irqs(spi, cs);
    direct_cmd(spi, cs, CMD_CLEAR_FIFO);
    fifo_write(spi, cs, &[SEL_L2, SEL_NVB_AC]);
    set_num_tx_bits(spi, cs, 16);
    direct_cmd(spi, cs, CMD_TRANSMIT_NO_CRC);

    let (irq_main, _, _) = wait_irq(spi, cs, irq, 30).await?;
    if irq_main & IRQ_RXE == 0 {
        defmt::warn!("NFC: no L2 anticollision response");
        return None;
    }

    let count2 = reg_read(spi, cs, REG_FIFO_STATUS1) & 0x7F;
    if count2 < 5 {
        return None;
    }
    let mut ac2 = [0u8; 5];
    fifo_read(spi, cs, &mut ac2);

    let bcc2 = ac2[0] ^ ac2[1] ^ ac2[2] ^ ac2[3];
    let sak2 = select_level(spi, cs, irq, SEL_L2, &ac2[..4], bcc2).await?;
    defmt::debug!("SAK L2: 0x{:02X}", sak2);

    // Build 7-byte UID: ac1[1..3] (skip CT) + ac2[0..3] (skip BCC)
    let mut uid: Vec<u8, 10> = Vec::new();
    for &b in &ac1[1..4] { uid.push(b).ok(); } // 3 bytes from L1
    for &b in &ac2[0..4] { uid.push(b).ok(); } // 4 bytes from L2
    Some(uid)
}

// Send a SELECT frame for the given cascade level and return the SAK byte.
async fn select_level<S, C, I>(
    spi:  &mut S,
    cs:   &mut C,
    irq:  &mut I,
    sel_cmd: u8,
    uid4: &[u8], // 4 UID bytes for this level
    bcc:  u8,
) -> Option<u8>
where
    S: SpiBus,
    C: OutputPin,
    I: InputPin,
{
    let _ = clear_irqs(spi, cs);
    direct_cmd(spi, cs, CMD_CLEAR_FIFO);

    // SELECT frame: SEL, NVB=0x70, uid[0..3], BCC  (7 bytes, CRC appended by chip)
    let mut frame = [0u8; 7];
    frame[0] = sel_cmd;
    frame[1] = SEL_NVB_SEL;
    frame[2] = uid4[0]; frame[3] = uid4[1]; frame[4] = uid4[2]; frame[5] = uid4[3];
    frame[6] = bcc;
    fifo_write(spi, cs, &frame);
    set_num_tx_bits(spi, cs, 56); // 7 bytes = 56 bits (chip appends 2-byte CRC)
    direct_cmd(spi, cs, CMD_TRANSMIT_WITH_CRC);

    let (irq_main, _, _) = wait_irq(spi, cs, irq, 30).await?;
    if irq_main & IRQ_RXE == 0 {
        return None;
    }

    // SAK response: 1 byte data + 2 CRC bytes = 3 bytes in FIFO
    let count = reg_read(spi, cs, REG_FIFO_STATUS1) & 0x7F;
    if count < 1 {
        return None;
    }
    let mut sak_buf = [0u8; 3];
    fifo_read(spi, cs, &mut sak_buf[..count.min(3) as usize]);
    Some(sak_buf[0])
}
