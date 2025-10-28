use crate::gpio::alt;
use crate::rcc::{Rcc, MCOPRE, MOCSEL};

pub trait Instance<const C: u8>: alt::RccMcoPin<C> {}

pub struct Mco<const C: u8>;

impl<const C: u8> Mco<C> {
    pub fn config(src: MOCSEL, psc: MCOPRE, rcc: &mut Rcc) {
        match C {
            1 => {
                rcc.cfgr().modify(|_, w| unsafe {
                    w.mcopre().bits(psc as u8);
                    w.mcosel().bits(src as u8)
                });
            }
            2 => {
                rcc.cfgr().modify(|_, w| unsafe {
                    w.mco2pre().bits(psc as u8);
                    w.mco2sel().bits(src as u8)
                });
            }
            _ => (),
        }
    }
}

impl<const C: u8> Instance<C> for Mco<C> where Mco<C>: alt::RccMcoPin<C> {}

pub struct McoPin<const C: u8>
where
    Mco<C>: alt::RccMcoPin<C>,
{
    _pin: <Mco<C> as alt::RccMcoPin<C>>::OutputPin,
}

impl<const C: u8> McoPin<C>
where
    Mco<C>: alt::RccMcoPin<C>,
{
    pub fn new(pin: impl Into<<Mco<C> as alt::RccMcoPin<C>>::OutputPin>) -> Self {
        Self { _pin: pin.into() }
    }
}

pub type Mco1 = Mco<1>;
pub type Mco2 = Mco<2>;
pub type McoPin1 = McoPin<1>;
pub type McoPin2 = McoPin<2>;
