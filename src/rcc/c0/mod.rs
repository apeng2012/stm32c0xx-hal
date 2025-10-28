use crate::pac::RCC;

use super::*;

use fugit::HertzU32 as Hertz;
use fugit::RateExtU32;

mod enable;

/// Built-in high speed clock frequency
pub const HSISYS: u32 = 12_000_000; // Hz

/// Maximum APB peripheral clock frequency
pub const PCLK_MAX: u32 = 48_000_000;

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy)]
#[repr(u8)]
pub enum HPRE {
    Div1 = 0,
    Div2 = 8,
    Div4 = 9,
    Div8 = 10,
    Div16 = 11,
    Div64 = 12,
    Div128 = 13,
    Div256 = 14,
    Div512 = 15,
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy)]
#[repr(u8)]
pub enum SW {
    ///0: HSISYS selected as system clock
    HsiSys = 0,
    ///1: HSE selected as system clock
    Hse = 1,
    ///3: LSI selected as system clock
    Lsi = 3,
    ///4: LSE selected as system clock
    Lse = 4,
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy)]
#[repr(u8)]
pub enum MCOPRE {
    Div1 = 0,
    Div2 = 1,
    Div4 = 2,
    Div8 = 3,
    Div16 = 4,
    Div32 = 5,
    Div64 = 6,
    Div128 = 7,
    Div256 = 8,
    Div512 = 9,
    Div1024 = 10,
}

#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy)]
#[repr(u8)]
pub enum MOCSEL {
    NoClock = 0,
    SysClk = 1,
    Lsi48 = 3,
    Lse = 4,
    Lsi = 6,
    Hse = 7,
}

#[derive(Clone, Copy, Debug)]
pub struct Config {
    hse: Option<u32>,
    hse_bypass: bool,
    hclk: Option<u32>,
    pclk: Option<u32>,
    sysclk: Option<u32>,

    i2s_ckin: Option<u32>,
}

impl Default for Config {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Config {
    pub const DEFAULT: Self = Self {
        hse: None,
        hse_bypass: false,
        hclk: None,
        pclk: None,
        sysclk: None,

        i2s_ckin: None,
    };

    pub fn hsi() -> Self {
        Self::DEFAULT
    }

    pub fn hse(freq: Hertz) -> Self {
        Self::DEFAULT.use_hse(freq)
    }

    /// Uses HSE (external oscillator) instead of HSI (internal RC oscillator) as the clock source.
    /// Will result in a hang if an external oscillator is not connected or it fails to start.
    pub fn use_hse(mut self, freq: Hertz) -> Self {
        self.hse = Some(freq.raw());
        self
    }

    /// Bypasses the high-speed external oscillator and uses an external clock input on the OSC_IN
    /// pin.
    ///
    /// For this configuration, the OSC_IN pin should be connected to a clock source with a
    /// frequency specified in the call to use_hse(), and the OSC_OUT pin should not be connected.
    ///
    /// This function has no effect unless use_hse() is also called.
    pub fn bypass_hse_oscillator(self) -> Self {
        Self {
            hse_bypass: true,
            ..self
        }
    }

    pub fn hclk(mut self, freq: Hertz) -> Self {
        self.hclk = Some(freq.raw());
        self
    }

    pub fn pclk(mut self, freq: Hertz) -> Self {
        self.pclk = Some(freq.raw());
        self
    }

    pub fn sysclk(mut self, freq: Hertz) -> Self {
        self.sysclk = Some(freq.raw());
        self
    }

    /// Declares that the selected frequency is available at the I2S clock input pin (I2S_CKIN).
    ///
    /// If this frequency matches the requested SAI or I2S frequencies, the external I2S clock is
    /// used to generate the clocks.
    pub fn i2s_ckin(mut self, freq: Hertz) -> Self {
        self.i2s_ckin = Some(freq.raw());
        self
    }
}

impl Rcc {
    fn flash_setup(sysclk: u32) {
        use crate::pac::FLASH;

        let flash_latency_step = 24_000_000;

        unsafe {
            let flash = &(*FLASH::ptr());
            // Adjust flash wait states
            flash.acr().modify(|_, w| {
                w.latency().bits(((sysclk - 1) / flash_latency_step) as u8);
                w.prften().set_bit();
                w.icen().set_bit()
            });
        }
    }

    /// Apply clock configuration
    pub fn freeze(self, rcc_cfg: Config) -> Self {
        self.freeze_internal(rcc_cfg, false)
    }

    /// Initialises the hardware according to Config state returning a Clocks instance.
    /// Allows overclocking.
    ///
    /// # Safety
    ///
    /// This method does not check if the clocks are bigger or smaller than the officially
    /// recommended.
    pub unsafe fn freeze_unchecked(self, rcc_cfg: Config) -> Self {
        self.freeze_internal(rcc_cfg, true)
    }

    fn freeze_internal(self, rcc_cfg: Config, unchecked: bool) -> Self {
        let rcc = unsafe { &*RCC::ptr() };

        let sysclk = rcc_cfg.sysclk.unwrap_or(HSISYS);
        let hclk = rcc_cfg.hclk.unwrap_or(sysclk);
        let (hpre_bits, hpre_div) = match sysclk.div_ceil(hclk) {
            0 => unreachable!(),
            1 => (HPRE::Div1, 1),
            2 => (HPRE::Div2, 2),
            3..=5 => (HPRE::Div4, 4),
            6..=11 => (HPRE::Div8, 8),
            12..=39 => (HPRE::Div16, 16),
            40..=95 => (HPRE::Div64, 64),
            96..=191 => (HPRE::Div128, 128),
            192..=383 => (HPRE::Div256, 256),
            _ => (HPRE::Div512, 512),
        };

        // Calculate real AHB clock
        let hclk = sysclk / hpre_div;

        let pclk = rcc_cfg
            .pclk
            .unwrap_or_else(|| crate::min_u32(PCLK_MAX, hclk));
        let (ppre_bits, ppre) = match hclk.div_ceil(pclk) {
            0 => unreachable!(),
            1 => (0b000, 1u8),
            2 => (0b100, 2),
            3..=5 => (0b101, 4),
            6..=11 => (0b110, 8),
            _ => (0b111, 16),
        };

        // Calculate real APB1 clock
        let pclk = hclk / u32::from(ppre);

        assert!(unchecked || pclk <= PCLK_MAX);

        Self::flash_setup(sysclk);

        if rcc_cfg.hse.is_some() {
            // enable HSE and wait for it to be ready
            rcc.cr().modify(|_, w| {
                if rcc_cfg.hse_bypass {
                    w.hsebyp().set_bit();
                }
                w.hseon().set_bit()
            });
            while rcc.cr().read().hserdy().bit_is_clear() {}
        }

        // Set scaling factors
        rcc.cfgr().modify(|_, w| unsafe {
            w.ppre().bits(ppre_bits);
            w.hpre().bits(hpre_bits as u8)
        });

        // Wait for the new prescalers to kick in
        // "The clocks are divided with the new prescaler factor from 1 to 16 AHB cycles after write"
        cortex_m::asm::delay(16);

        // Select system clock source
        rcc.cfgr().modify(|_, w| unsafe {
            w.sw().bits(if rcc_cfg.hse.is_some() {
                SW::Hse as u8
            } else {
                SW::HsiSys as u8
            })
        });

        let pclk_mul = if ppre == 1 { 1 } else { 2 };
        let timclk = Hertz::from_raw(pclk * pclk_mul);

        let clocks = Clocks {
            hclk: hclk.Hz(),
            pclk: pclk.Hz(),
            timclk,
            sysclk: sysclk.Hz(),
        };

        Self {
            rb: self.rb,
            clocks,
        }
    }
}

/// Frozen clock frequencies
///
/// The existence of this value indicates that the clock configuration can no longer be changed
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Clocks {
    pub(super) hclk: Hertz,
    pub(super) pclk: Hertz,
    pub(super) timclk: Hertz,
    pub(super) sysclk: Hertz,
}

impl Default for Clocks {
    fn default() -> Clocks {
        let freq = HSISYS.Hz();
        Clocks {
            hclk: freq,
            pclk: freq,
            timclk: freq,
            sysclk: freq,
        }
    }
}

impl Clocks {
    /// Returns the frequency of the AHB1
    pub fn hclk(&self) -> Hertz {
        self.hclk
    }

    /// Returns the frequency of the APB1
    pub fn pclk(&self) -> Hertz {
        self.pclk
    }

    /// Returns the frequency for timers on APB
    pub fn timclk(&self) -> Hertz {
        self.timclk
    }

    /// Returns the system (core) frequency
    pub fn sysclk(&self) -> Hertz {
        self.sysclk
    }
}
