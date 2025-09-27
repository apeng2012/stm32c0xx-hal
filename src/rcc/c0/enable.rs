use super::*;

macro_rules! bus_enable {
    ($PER:ident => $en:ident) => {
        impl Enable for crate::pac::$PER {
            #[inline(always)]
            fn enable(rcc: &mut RCC) {
                Self::Bus::enr(rcc).modify(|_, w| w.$en().set_bit());
                // Stall the pipeline to work around erratum 2.1.13 (DM00037591)
                cortex_m::asm::dsb();
            }
            #[inline(always)]
            fn disable(rcc: &mut RCC) {
                Self::Bus::enr(rcc).modify(|_, w| w.$en().clear_bit());
            }
            #[inline(always)]
            fn is_enabled() -> bool {
                let rcc = RCC::ptr();
                Self::Bus::enr(unsafe { &*rcc }).read().$en().bit_is_set()
            }
        }
    };
}
macro_rules! bus_lpenable {
    ($PER:ident => $smen:ident) => {
        impl LPEnable for crate::pac::$PER {
            #[inline(always)]
            fn enable_in_low_power(rcc: &mut RCC) {
                Self::Bus::lpenr(rcc).modify(|_, w| w.$smen().set_bit());
                // Stall the pipeline to work around erratum 2.1.13 (DM00037591)
                cortex_m::asm::dsb();
            }
            #[inline(always)]
            fn disable_in_low_power(rcc: &mut RCC) {
                Self::Bus::lpenr(rcc).modify(|_, w| w.$smen().clear_bit());
            }
            #[inline(always)]
            fn is_enabled_in_low_power() -> bool {
                let rcc = RCC::ptr();
                Self::Bus::lpenr(unsafe { &*rcc })
                    .read()
                    .$smen()
                    .bit_is_set()
            }
        }
    };
}
macro_rules! bus_reset {
    ($PER:ident => $rst:ident) => {
        impl Reset for crate::pac::$PER {
            #[inline(always)]
            fn reset(rcc: &mut RCC) {
                Self::Bus::rstr(rcc).modify(|_, w| w.$rst().set_bit());
                Self::Bus::rstr(rcc).modify(|_, w| w.$rst().clear_bit());
            }
        }
    };
}
macro_rules! bus {
    ($($PER:ident => ($busX:ty, $($en:ident)?, $($smen:ident)?, $($rst:ident)?),)+) => {
        $(
            impl RccBus for crate::pac::$PER {
                type Bus = $busX;
            }
            $(bus_enable!($PER => $en);)?
            $(bus_lpenable!($PER => $smen);)?
            $(bus_reset!($PER => $rst);)?
        )+
    }
}

bus! {
    GPIOA => (IOP, gpioaen, gpioasmen, gpioarst),
    GPIOB => (IOP, gpioben, gpiobsmen, gpiobrst),
    GPIOC => (IOP, gpiocen, gpiocsmen, gpiocrst),
    GPIOF => (IOP, gpiofen, gpiofsmen, gpiofrst),
}

bus! {
    SPI1 => (APB_2, spi1en, spi1smen, spi1rst),
}

bus! {
    SYSCFG => (APB_2, syscfgen, syscfgsmen, syscfgrst),
}

bus! {
    TIM1 => (APB_2, tim1en, tim1smen, tim1rst),
    TIM3 => (APB_1, tim3en, tim3smen, tim3rst),
    TIM14 => (APB_2, tim14en, tim14smen, tim14rst),
    TIM16 => (APB_2, tim16en, tim16smen, tim16rst),
    TIM17 => (APB_2, tim17en, tim17smen, tim17rst),
}
