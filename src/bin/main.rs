#![no_std]
#![no_main]

use esp_hal::{
    clock::CpuClock,
    gpio::Level,
    main,
    rmt::{PulseCode, Rmt, TxChannelConfig, TxChannelCreator},
    time::{Duration, Instant, Rate},
};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

esp_bootloader_esp_idf::esp_app_desc!();

const BUFFER_SIZE: usize = 25;

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());

    let peripherals = esp_hal::init(config);

    let rmt = Rmt::new(peripherals.RMT, Rate::from_mhz(80)).unwrap();

    let tx_config = TxChannelConfig::default().with_clk_divider(1);

    let mut channel = rmt
        .channel0
        .configure_tx(&tx_config)
        .unwrap()
        .with_pin(peripherals.GPIO48);

    loop {
        channel = send_color(channel, 255, 0, 0);
        delay_ms(1000);

        channel = send_color(channel, 0, 255, 0);
        delay_ms(1000);

        channel = send_color(channel, 0, 0, 255);
        delay_ms(1000);

        channel = send_color(channel, 0, 0, 0);
        delay_ms(1000);
    }
}

fn send_color(
    channel: esp_hal::rmt::Channel<'_, esp_hal::Blocking, esp_hal::rmt::Tx>,
    red: u8,
    green: u8,
    blue: u8,
) -> esp_hal::rmt::Channel<'_, esp_hal::Blocking, esp_hal::rmt::Tx> {
    let mut data = [PulseCode::default(); BUFFER_SIZE];

    // WS2812 expects GRB byte order.
    let bytes = [green, red, blue];

    let mut index = 0;

    for byte in bytes {
        for bit in (0..8).rev() {
            let one = (byte & (1 << bit)) != 0;

            data[index] = if one { ws2812_one() } else { ws2812_zero() };

            index += 1;
        }
    }

    data[24] = PulseCode::end_marker();

    let transaction = channel.transmit(&data).unwrap();

    match transaction.wait() {
        Ok(channel) => channel,
        Err((_error, channel)) => channel,
    }
}

fn ws2812_zero() -> PulseCode {
    PulseCode::new(Level::High, 32, Level::Low, 68)
}

fn ws2812_one() -> PulseCode {
    PulseCode::new(Level::High, 64, Level::Low, 36)
}

fn delay_ms(ms: u64) {
    let start = Instant::now();

    while start.elapsed() < Duration::from_millis(ms) {}
}
