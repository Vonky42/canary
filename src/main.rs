#![no_std]
#![no_main]

mod record;

use cortex_m_rt::entry;
use defmt_rtt as _;
use panic_probe as _;
use stm32f1xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    defmt::info!("Hello poard!\nCanary has awoken.");

    // blinky, why v0.11 docs outdated?!
    let cp = cortex_m::Peripherals::take().unwrap();
    let dp = pac::Peripherals::take().unwrap();

    let mut rcc = dp.RCC.constrain();

    let mut gpioc = dp.GPIOC.split(&mut rcc);
    let mut led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    let mut delay = cp.SYST.delay(&rcc.clocks);

    loop {
        led.set_low(); // LED on
        delay.delay_ms(100_u16);
        led.set_high(); // LED off
        delay.delay_ms(900_u16);
    }
}
