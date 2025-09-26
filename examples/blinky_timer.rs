#![deny(unsafe_code)]
#![deny(warnings)]
#![no_main]
#![no_std]

use panic_halt as _;

use stm32c0xx_hal as hal;

use crate::hal::{pac, prelude::*};
use cortex_m_rt::entry;
use nb::block;

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().expect("cannot take peripherals");
    let mut rcc = dp.RCC.constrain();

    let gpioa = dp.GPIOA.split(&mut rcc);
    let mut led = gpioa.pa5.into_push_pull_output();

    let mut timer = dp.TIM17.counter_us(&mut rcc);
    timer.start(500.millis()).unwrap();

    loop {
        led.toggle();
        block!(timer.wait()).unwrap();
    }
}
