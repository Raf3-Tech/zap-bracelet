//! ZAP Bracelet v2 firmware
//!
//! Loop: wait_for_card → read_uid → POST /tap → haptic + LED feedback.
//!
//! GPIO MAP (frozen — matches hardware/ZapBracelet.zen schematic):
//!   GPIO0  = SPI_CLK   → ST25R3911B
//!   GPIO1  = SPI_MOSI  → ST25R3911B
//!   GPIO2  = SPI_MISO  → ST25R3911B
//!   GPIO3  = SPI_CS    → ST25R3911B (active low)
//!   GPIO4  = NFC_IRQ   → ST25R3911B (active low, Pull::Up, falling edge)
//!   GPIO5  = NFC_NRST  → ST25R3911B (active low, idle high)
//!   GPIO6  = I2C_SDA   → ATECC608A (0x60) + DRV2605L (0x5A)
//!   GPIO7  = I2C_SCL   → ATECC608A (0x60) + DRV2605L (0x5A)
//!   GPIO8  = VBUS_SENSE (ADC, charge detect — reserved)
//!   GPIO9  = USER_BTN  (boot button — reserved)
//!   GPIO10 = HAPTIC_EN → DRV2605L IN/TRIG (reserved for future GPIO trigger mode)
//!   GPIO11 = LED_R     (common anode, active LOW)
//!   GPIO12 = LED_G     (common anode, active LOW)
//!   GPIO13 = LED_B     (common anode, active LOW)
//!
//! LED polarity: common anode → set_low() = ON, set_high() = OFF.
//!
//! Build-time env vars required:
//!   WIFI_SSID, WIFI_PASS, BACKEND_HOST, BACKEND_PORT, DEVICE_SECRET
//!   DEVICE_ID_FALLBACK  (used only if ATECC608A does not respond)

#![no_std]
#![no_main]
#![feature(impl_trait_in_assoc_type)]

mod nfc;
mod haptic;
mod atecc;

use defmt_rtt as _;
use esp_backtrace as _;

use embassy_executor::Spawner;
use embassy_net::{tcp::TcpSocket, Config as NetConfig, IpEndpoint, Ipv4Address, Stack, StackResources};
use embassy_time::{Duration, Timer};
use esp_hal::{
    clock::ClockControl,
    gpio::{Io, Level, Output, Input, Pull},
    i2c::I2C,
    peripherals::Peripherals,
    prelude::*,
    rng::Rng,
    spi::{master::Spi, SpiMode},
    system::SystemControl,
    timer::timg::TimerGroup,
};
use esp_wifi::{
    wifi::{
        ClientConfiguration, Configuration, WifiController, WifiDevice, WifiEvent, WifiStaDevice,
    },
    EspWifiInitFor,
};
use static_cell::StaticCell;

// ── Compile-time config ───────────────────────────────────────────────────────

const WIFI_SSID:          &str = env!("WIFI_SSID");
const WIFI_PASS:          &str = env!("WIFI_PASS");
const BACKEND_HOST:       &str = env!("BACKEND_HOST");
const BACKEND_PORT:       u16  = const_parse_u16(env!("BACKEND_PORT"));
const DEVICE_SECRET:      &str = env!("DEVICE_SECRET");
const DEVICE_ID_FALLBACK: &str = env!("DEVICE_ID_FALLBACK");

const fn const_parse_u16(s: &str) -> u16 {
    let b = s.as_bytes();
    let mut n: u32 = 0;
    let mut i = 0;
    while i < b.len() {
        n = n * 10 + (b[i] - b'0') as u32;
        i += 1;
    }
    n as u16
}

fn parse_ipv4(s: &str) -> Ipv4Address {
    let mut octs = [0u8; 4];
    let mut idx = 0;
    let mut cur: u32 = 0;
    for &ch in s.as_bytes() {
        if ch == b'.' {
            octs[idx] = cur as u8;
            idx += 1;
            cur = 0;
        } else {
            cur = cur * 10 + (ch - b'0') as u32;
        }
    }
    octs[idx] = cur as u8;
    Ipv4Address::new(octs[0], octs[1], octs[2], octs[3])
}

// ── Static storage ────────────────────────────────────────────────────────────

static STACK_RESOURCES: StaticCell<StackResources<3>> = StaticCell::new();
static STACK: StaticCell<Stack<WifiDevice<'static, WifiStaDevice>>> = StaticCell::new();

// ── Entry ─────────────────────────────────────────────────────────────────────

#[esp_hal_embassy::main]
async fn main(spawner: Spawner) {
    let peripherals = Peripherals::take();
    let system      = SystemControl::new(peripherals.SYSTEM);
    let clocks      = ClockControl::max(system.clock_control).freeze();

    let timg0 = TimerGroup::new(peripherals.TIMG0, &clocks);
    let timg1 = TimerGroup::new(peripherals.TIMG1, &clocks);

    esp_hal_embassy::init(&clocks, timg1.timer0);

    let io = Io::new(peripherals.GPIO, peripherals.IO_MUX);

    // ── SPI (GPIO0=CLK, GPIO1=MOSI, GPIO2=MISO) — ST25R3911B ─────────────────
    let mut spi = Spi::new(peripherals.SPI2, 6u32.MHz(), SpiMode::Mode1, &clocks)
        .with_sck(io.pins.gpio0)
        .with_mosi(io.pins.gpio1)
        .with_miso(io.pins.gpio2);

    let mut nfc_cs   = Output::new(io.pins.gpio3, Level::High);
    let mut nfc_irq  = Input::new(io.pins.gpio4, Pull::Up);
    let mut nfc_nrst = Output::new(io.pins.gpio5, Level::High);

    // ── I2C (GPIO6=SDA, GPIO7=SCL) — ATECC608A + DRV2605L ───────────────────
    let mut i2c = I2C::new(
        peripherals.I2C0,
        io.pins.gpio6,
        io.pins.gpio7,
        400u32.kHz(),
        &clocks,
    );

    // ── LED outputs (common anode — active LOW) ───────────────────────────────
    let mut led_r = Output::new(io.pins.gpio11, Level::High);
    let mut led_g = Output::new(io.pins.gpio12, Level::High);
    let mut led_b = Output::new(io.pins.gpio13, Level::High);

    let _haptic_en = Output::new(io.pins.gpio10, Level::Low);

    // ── ATECC608A: derive device identity from chip serial number ─────────────
    // Wake the secure element and read its unique 9-byte serial number.
    // Format as 18-char hex → used as X-Device-ID in every POST /tap.
    // Falls back to DEVICE_ID_FALLBACK (compile-time) if the chip is absent.
    let device_id: heapless::String<18> = if atecc::wake(&mut i2c).await {
        match atecc::read_serial(&mut i2c).await {
            Ok(serial) => {
                let mut s: heapless::String<18> = heapless::String::new();
                for &b in &serial {
                    use core::fmt::Write;
                    write!(s, "{:02x}", b).ok();
                }
                defmt::info!("device_id from ATECC: {}", s.as_str());
                s
            }
            Err(_) => {
                defmt::warn!("ATECC608A serial read failed — using fallback device ID");
                let mut s: heapless::String<18> = heapless::String::new();
                s.push_str(DEVICE_ID_FALLBACK).ok();
                s
            }
        }
    } else {
        defmt::warn!("ATECC608A did not wake — using fallback device ID");
        let mut s: heapless::String<18> = heapless::String::new();
        s.push_str(DEVICE_ID_FALLBACK).ok();
        s
    };

    // ── Haptic init ───────────────────────────────────────────────────────────
    if haptic::init(&mut i2c).is_err() {
        defmt::warn!("DRV2605L init failed — haptic disabled");
    }

    // ── WiFi init ─────────────────────────────────────────────────────────────
    let rng = Rng::new(peripherals.RNG);
    let wifi_init = esp_wifi::initialize(
        EspWifiInitFor::Wifi,
        timg0.timer0,
        rng,
        peripherals.RADIO_CLK,
        &clocks,
    )
    .unwrap();

    let (wifi_iface, controller) =
        esp_wifi::wifi::new_with_mode(&wifi_init, peripherals.WIFI, WifiStaDevice).unwrap();

    let resources = STACK_RESOURCES.init(StackResources::new());
    let stack = STACK.init(Stack::new(
        wifi_iface,
        NetConfig::dhcpv4(Default::default()),
        resources,
        0xDEAD_BEEF_u64,
    ));

    spawner.spawn(wifi_task(controller)).ok();
    spawner.spawn(net_task(stack)).ok();

    // ── Boot indicator: white blink while associating ─────────────────────────
    defmt::info!("ZAP v{} — booting", env!("CARGO_PKG_VERSION"));
    loop {
        if stack.is_link_up() { break; }
        led_r.set_low(); led_g.set_low(); led_b.set_low();
        Timer::after(Duration::from_millis(100)).await;
        led_r.set_high(); led_g.set_high(); led_b.set_high();
        Timer::after(Duration::from_millis(400)).await;
    }
    loop {
        if let Some(cfg) = stack.config_v4() {
            let ip = cfg.address.address().0;
            defmt::info!("IP: {}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3]);
            break;
        }
        Timer::after(Duration::from_millis(200)).await;
    }

    // ── NFC init ──────────────────────────────────────────────────────────────
    match nfc::init(&mut spi, &mut nfc_cs, &mut nfc_nrst).await {
        Ok(_) => {},
        Err(_) => {
            defmt::error!("NFC init failed — blinking red, halting");
            loop {
                led_r.set_low();
                Timer::after(Duration::from_millis(200)).await;
                led_r.set_high();
                Timer::after(Duration::from_millis(200)).await;
            }
        }
    }

    // ── Tap loop ─────────────────────────────────────────────────────────────
    defmt::info!("ZAP ready — waiting for NFC tap");

    let mut rx = [0u8; 512];
    let mut tx = [0u8; 512];

    loop {
        let uid = match nfc::poll_for_card(&mut spi, &mut nfc_cs, &mut nfc_irq).await {
            Some(u) => u,
            None => {
                Timer::after(Duration::from_millis(100)).await;
                continue;
            }
        };

        let mut uid_hex: heapless::String<20> = heapless::String::new();
        for &b in uid.iter() {
            use core::fmt::Write;
            write!(uid_hex, "{:02X}", b).ok();
        }
        defmt::info!("NFC tap: UID={}", uid_hex.as_str());

        haptic::play(&mut i2c, haptic::EFFECT_SINGLE_TAP).ok();

        let ok = post_tap(stack, &mut rx, &mut tx, uid_hex.as_str(), device_id.as_str()).await;

        if ok {
            defmt::info!("tap OK");
            haptic::play(&mut i2c, haptic::EFFECT_DOUBLE_CLICK).ok();
            blink_green(&mut led_g, 2).await;
        } else {
            defmt::warn!("tap FAILED");
            haptic::play(&mut i2c, haptic::EFFECT_LONG_BUZZ).ok();
            blink_red(&mut led_r, 3).await;
        }

        Timer::after(Duration::from_secs(2)).await;
    }
}

// ── LED helpers ───────────────────────────────────────────────────────────────

async fn blink_green(led: &mut Output<'_, impl esp_hal::gpio::OutputPin>, n: u8) {
    for _ in 0..n {
        led.set_low();
        Timer::after(Duration::from_millis(200)).await;
        led.set_high();
        Timer::after(Duration::from_millis(200)).await;
    }
}

async fn blink_red(led: &mut Output<'_, impl esp_hal::gpio::OutputPin>, n: u8) {
    for _ in 0..n {
        led.set_low();
        Timer::after(Duration::from_millis(400)).await;
        led.set_high();
        Timer::after(Duration::from_millis(400)).await;
    }
}

// ── HTTP POST /tap ────────────────────────────────────────────────────────────

async fn post_tap(
    stack:     &'static Stack<WifiDevice<'static, WifiStaDevice>>,
    rx:        &mut [u8],
    tx:        &mut [u8],
    uid:       &str,
    device_id: &str,
) -> bool {
    use core::fmt::Write as _;
    use embedded_io_async::Write as _;

    let ip       = parse_ipv4(BACKEND_HOST);
    let endpoint = IpEndpoint::new(ip.into(), BACKEND_PORT);

    let mut socket = TcpSocket::new(stack, rx, tx);
    socket.set_timeout(Some(Duration::from_secs(10)));

    if socket.connect(endpoint).await.is_err() {
        defmt::error!("TCP connect failed");
        return false;
    }

    let mut body: heapless::String<64> = heapless::String::new();
    write!(body, "{{\"uid\":\"{}\"}}", uid).ok();

    let mut req: heapless::String<512> = heapless::String::new();
    write!(
        req,
        "POST /tap HTTP/1.1\r\n\
         Host: {}:{}\r\n\
         Content-Type: application/json\r\n\
         X-Device-ID: {}\r\n\
         X-Device-Secret: {}\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\
         \r\n\
         {}",
        BACKEND_HOST, BACKEND_PORT, device_id, DEVICE_SECRET, body.len(), body,
    )
    .ok();

    if socket.write_all(req.as_bytes()).await.is_err() {
        defmt::error!("TCP write failed");
        return false;
    }

    let mut resp = [0u8; 128];
    match embedded_io_async::Read::read(&mut socket, &mut resp).await {
        Ok(n) if n >= 12 => {
            let status = &resp[9..12];
            let ok = status == b"200" || status == b"202";
            defmt::info!(
                "backend {} uid={}",
                core::str::from_utf8(status).unwrap_or("?"),
                uid,
            );
            ok
        }
        _ => {
            defmt::error!("bad/no response from backend");
            false
        }
    }
}

// ── Background tasks ──────────────────────────────────────────────────────────

#[embassy_executor::task]
async fn wifi_task(mut controller: WifiController<'static>) {
    controller
        .set_configuration(&Configuration::Client(ClientConfiguration {
            ssid:     WIFI_SSID.try_into().unwrap(),
            password: WIFI_PASS.try_into().unwrap(),
            ..Default::default()
        }))
        .unwrap();
    controller.start().await.unwrap();

    loop {
        match controller.connect().await {
            Ok(_) => {
                defmt::info!("WiFi connected");
                controller.wait_for_event(WifiEvent::StaDisconnected).await;
                defmt::warn!("WiFi disconnected, retrying in 5 s");
                Timer::after(Duration::from_secs(5)).await;
            }
            Err(_) => {
                defmt::error!("WiFi connect error, retrying in 5 s");
                Timer::after(Duration::from_secs(5)).await;
            }
        }
    }
}

#[embassy_executor::task]
async fn net_task(stack: &'static Stack<WifiDevice<'static, WifiStaDevice>>) {
    stack.run().await
}
