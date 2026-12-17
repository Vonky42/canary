#![no_std]
#![no_main]

mod record;

use core::cell::RefCell;
use cortex_m_rt::entry;
use defmt_rtt as _;
use embedded_graphics::{
    mono_font::{MonoTextStyleBuilder, ascii::FONT_9X18_BOLD},
    prelude::*,
    text::{Baseline, Text},
};
use embedded_hal_bus::{i2c::RefCellDevice, spi::ExclusiveDevice};
use epd_waveshare::{
    epd2in9_v2::{Display2in9, Epd2in9},
    prelude::*,
};
use panic_probe as _;
use scd4x::Scd4x;
use sen5x_rs::Sen5x;
use stm32f1xx_hal::{
    gpio::PinState,
    hal::delay::DelayNs,
    i2c::{I2c, Mode},
    pac,
    prelude::*,
    spi::{Mode as SpiMode, Phase, Polarity, Spi},
};

// Shared DelayNs for the sensor drivers
pub struct SharedDelay<'a, D>(&'a RefCell<D>);
impl<D: DelayNs> DelayNs for SharedDelay<'_, D> {
    fn delay_ns(&mut self, ns: u32) {
        self.0.borrow_mut().delay_ns(ns);
    }
    fn delay_ms(&mut self, ms: u32) {
        self.0.borrow_mut().delay_ms(ms);
    }
}

#[entry]
fn main() -> ! {
    defmt::info!("Hello poard!\nCanary has awoken.");

    let cp = cortex_m::Peripherals::take().unwrap();
    let dp = pac::Peripherals::take().unwrap();

    let mut _flash = dp.FLASH.constrain();
    let mut rcc = dp.RCC.constrain();
    let delay = RefCell::new(cp.SYST.delay(&rcc.clocks));
    let mut main_delay = SharedDelay(&delay);

    let mut gpioa = dp.GPIOA.split(&mut rcc);
    let gpiob = dp.GPIOB.split(&mut rcc);

    // I2C sensors (SCD41 & SEN55)
    let i2c = I2c::new(
        dp.I2C1,
        (gpiob.pb6, gpiob.pb7),
        Mode::standard(100.kHz()),
        &mut rcc,
    );
    let i2c_bus = RefCell::new(i2c);
    let mut scd41 = Scd4x::new(RefCellDevice::new(&i2c_bus), SharedDelay(&delay));
    let mut sen55 = Sen5x::new(RefCellDevice::new(&i2c_bus), SharedDelay(&delay));

    // SPI e-Paper display
    let spi = Spi::new(
        dp.SPI1,
        (Some(gpioa.pa5), pac::SPI1::NoMiso, Some(gpioa.pa7)),
        SpiMode {
            polarity: Polarity::IdleLow,
            phase: Phase::CaptureOnFirstTransition,
        },
        1.MHz(),
        &mut rcc,
    );
    let cs = gpioa
        .pa4
        .into_push_pull_output_with_state(&mut gpioa.crl, PinState::High);
    let mut spi = ExclusiveDevice::new_no_delay(spi, cs).unwrap();
    let busy = gpioa.pa1.into_pull_down_input(&mut gpioa.crl);
    let dc = gpioa.pa3.into_push_pull_output(&mut gpioa.crl);
    let rst = gpioa
        .pa2
        .into_push_pull_output_with_state(&mut gpioa.crl, PinState::High);
    let mut epd = Epd2in9::new(&mut spi, busy, dc, rst, &mut main_delay, None).unwrap();
    let mut display = Display2in9::default();
    display.set_rotation(DisplayRotation::Rotate270);
    display.clear(Color::White).unwrap();
    let style = MonoTextStyleBuilder::new()
        .font(&FONT_9X18_BOLD)
        .text_color(Color::Black)
        .background_color(Color::White)
        .build();

    // 100 ms startup time for sensors (although datasheets say 0-1000 ms)
    main_delay.delay_ms(100);

    // alive?
    match sen55.serial_number() {
        Ok(sn) => defmt::info!("SEN55 serial: {=u64:#x}", sn),
        Err(e) => defmt::error!("serial read failed: {}", defmt::Debug2Format(&e)),
    }
    match scd41.serial_number() {
        Ok(sn) => defmt::info!("SCD41 serial: {=u64:#x}", sn),
        Err(e) => defmt::error!("SCD41 serial read failed: {}", defmt::Debug2Format(&e)),
    }

    // display hello poard
    Text::with_baseline("Hello poard", Point::new(10, 10), style, Baseline::Top).draw(&mut display);
    epd.update_and_display_frame(&mut spi, display.buffer(), &mut main_delay)
        .unwrap();
    epd.sleep(&mut spi, &mut main_delay).unwrap();

    loop {
        cortex_m::asm::nop();
    }
}
