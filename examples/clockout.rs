#![deny(unsafe_code)]
#![deny(warnings)]
#![no_main]
#![no_std]

use panic_halt as _;

use stm32c0xx_hal::{self as hal, rcc::McoPin1};

use crate::hal::{
    pac,
    prelude::*,
    rcc::{Config, Mco, MCOPRE, MOCSEL},
};
use cortex_m_rt::entry;

#[allow(clippy::empty_loop)]
#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().expect("cannot take peripherals");
    let mut rcc = dp.RCC.freeze(Config::hsi());
    let gpioa = dp.GPIOA.split(&mut rcc);

    Mco::<1>::config(MOCSEL::SysClk, MCOPRE::Div2, &mut rcc);
    let pa9 = gpioa.pa9;
    let _ = McoPin1::new(pa9);

    loop {}
}
