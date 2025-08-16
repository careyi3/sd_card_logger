#![no_main]
#![no_std]

mod data_logger;
use crate::data_logger::create_logger;

use core::fmt::Write;
use heapless::String;

use panic_rtt_target as _;
use rtt_target::{rprintln, rtt_init_print};

use cortex_m_rt::entry;
use stm32f4xx_hal::rtc::Rtc;
use stm32f4xx_hal::{
    pac,
    prelude::*,
    sdio::{ClockFreq, SdCard, Sdio},
};

#[entry]
fn main() -> ! {
    rtt_init_print!();
    rprintln!("Starting...");

    if let (Some(mut device), Some(core)) = (
        pac::Peripherals::take(),
        cortex_m::peripheral::Peripherals::take(),
    ) {
        rprintln!("Configuring clock...");
        let rcc = device.RCC.constrain();
        let clocks = rcc
            .cfgr
            .require_pll48clk()
            .sysclk(96.MHz())
            .hclk(96.MHz())
            .pclk1(48.MHz())
            .pclk2(96.MHz())
            .freeze();

        assert!(clocks.is_pll48clk_valid());

        Rtc::new(device.RTC, &mut device.PWR);

        let mut delay = core.SYST.delay(&clocks);

        let gpioa = device.GPIOA.split();
        let gpiob = device.GPIOB.split();

        let d0 = gpiob.pb7.internal_pull_up(true);
        let d1 = gpioa.pa8.internal_pull_up(true);
        let d2 = gpioa.pa9.internal_pull_up(true);
        let d3 = gpiob.pb5.internal_pull_up(true);
        let clk = gpiob.pb15;
        let cmd = gpioa.pa6.internal_pull_up(true);
        let mut sdio: Sdio<SdCard> = Sdio::new(device.SDIO, (clk, cmd, d0, d1, d2, d3), &clocks);

        rprintln!("Waiting for card...");
        loop {
            match sdio.init(ClockFreq::F400Khz) {
                Ok(_) => break,
                Err(err) => rprintln!("{:?}", err),
            }

            delay.delay_ms(1000);
        }

        let nblocks = sdio.card().map(|c| c.block_count()).unwrap_or(0);
        rprintln!("Card detected: nbr of blocks: {:?}", nblocks);

        let mut logger = create_logger(sdio).unwrap();

        for i in 0..100 {
            let mut buf: String<32> = String::new();
            write!(&mut buf, "{},{},{}\n", i, i * i, i * i * i).unwrap();
            let write_result = logger.log(buf.as_bytes());
            if write_result.is_err() {
                rprintln!("Error")
            }
            delay.delay_ms(1);
        }

        rprintln!("Content written");
    }
    loop {}
}
