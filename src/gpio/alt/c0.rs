use super::*;
use crate::gpio::{self, OpenDrain, PushPull};

pub mod spi1 {
    use super::*;

    pin! {
        <Miso, PushPull> for [
            PA6<0>,

            PA11<0>,

            PB6<9>,
        ],

        <Mosi, PushPull> for [
            PA2<0>,

            PA7<0>,

            PA12<0>,

            PB6<8>,
        ],

        <Nss, PushPull> for [
            PA4<0>,

            PA8<8>,

            PA14<8>,
        ],

        <Sck, PushPull> for [
            PA1<0>,

            PA5<0>,

            PB6<10>,
        ],
    }

    impl SpiCommon for crate::pac::SPI1 {
        type Miso = Miso;
        type Mosi = Mosi;
        type Nss = Nss;
        type Sck = Sck;
    }
}

// pub mod tim1 {
//     use super::*;

//     pin! {
//         <Ch1> default: PushPull for [
//             PA0<5>,

//             PA3<2>,

//             PA5<5>,

//             PA8<2>,

//             PA14<10>,
//         ],

//         <Ch1N> default: PushPull for [
//             PA7<2>,
//         ],

//         <Ch2> default: PushPull for [
//             PA1<5>,

//             PA9<2>,

//             PB6<11>,
//         ],

//         <Ch2N> default: PushPull for [
//             PB4<2>,

//             PA8<9>,
//         ],

//         <Ch3> default: PushPull for [
//             PA2<5>,

//             PA10<2>,

//             PB6<1>,
//         ],

//         <Ch3N> default: PushPull for [
//             PA5<2>,

//             PA8<10>,
//         ],

//         <Ch4> default: PushPull for [
//             PA3<5>,

//             PA11<2>,

//             PB7<1>,

//             PF2<1>,
//         ],
//     }

//     pin! {
//         <Bkin, PushPull> for [
//             PA6<2>,
//         ],

//         <Bkin2, PushPull> for [
//             PA11<5>,

//             PC14<2>,
//         ],

//         <Etr, PushPull> for [
//             PA12<2>,

//             PC14<1>,

//             PC15<2>,
//         ],
//     }

//     use crate::pac::TIM1 as TIM;

//     impl TimCPin<0> for TIM {
//         type Ch<Otype> = Ch1<Otype>;
//     }
//     impl TimCPin<1> for TIM {
//         type Ch<Otype> = Ch2<Otype>;
//     }
//     impl TimCPin<2> for TIM {
//         type Ch<Otype> = Ch3<Otype>;
//     }
//     impl TimCPin<3> for TIM {
//         type Ch<Otype> = Ch4<Otype>;
//     }
//     impl TimNCPin<0> for TIM {
//         type ChN<Otype> = Ch1N<Otype>;
//     }
//     impl TimNCPin<1> for TIM {
//         type ChN<Otype> = Ch2N<Otype>;
//     }
//     impl TimNCPin<2> for TIM {
//         type ChN<Otype> = Ch3N<Otype>;
//     }
//     impl TimBkin for TIM {
//         type Bkin = Bkin;
//     }
//     impl TimBkin2 for TIM {
//         type Bkin2 = Bkin2;
//     }
//     impl TimEtr for TIM {
//         type Etr = Etr;
//     }
// }

// pub mod tim3 {
//     use super::*;

//     pin! {
//         <Ch1> default: PushPull for [
//             PA6<1>,

//             PB6<12>,

//             PB7<11>,
//         ],

//         <Ch2> default: PushPull for [
//             PA7<2>,

//             PB6<13>,

//             PC14<11>,
//         ],

//         <Ch3> default: PushPull for [
//             PA8<11>,

//             PB6<3>,

//             PC15<3>,
//         ],

//         <Ch4> default: PushPull for [
//             PA8<12>,

//             PB7<3>,
//         ],
//     }

//     pin! {
//         <Etr, PushPull> for [
//             PA2<3>,

//             PA9<3>,

//             PA13<3>,
//         ],
//     }

//     use crate::pac::TIM3 as TIM;

//     impl TimCPin<0> for TIM {
//         type Ch<Otype> = Ch1<Otype>;
//     }
//     impl TimCPin<1> for TIM {
//         type Ch<Otype> = Ch2<Otype>;
//     }
//     impl TimCPin<2> for TIM {
//         type Ch<Otype> = Ch3<Otype>;
//     }
//     impl TimCPin<3> for TIM {
//         type Ch<Otype> = Ch4<Otype>;
//     }
//     impl TimEtr for TIM {
//         type Etr = Etr;
//     }
// }

// pub mod tim14 {
//     use super::*;

//     pin! {
//         <Ch1> default: PushPull for [
//             PA4<4>,

//             PA7<4>,

//             PA8<13>,
//         ],
//     }

//     use crate::pac::TIM14 as TIM;

//     impl TimCPin<0> for TIM {
//         type Ch<Otype> = Ch1<Otype>;
//     }
// }

// pub mod tim16 {
//     use super::*;

//     pin! {
//         <Ch1> default: PushPull for [
//             PA0<2>,

//             PA6<5>,

//             PB7<10>,
//         ],

//         <Ch1N> default: PushPull for [
//             PA2<2>,

//             PB6<2>,
//         ],
//     }

//     pin! {
//         <Bkin, PushPull> for [
//             PA6<14>,
//         ],
//     }

//     use crate::pac::TIM16 as TIM;

//     impl TimCPin<0> for TIM {
//         type Ch<Otype> = Ch1<Otype>;
//     }
//     impl TimNCPin<0> for TIM {
//         type ChN<Otype> = Ch1N<Otype>;
//     }
//     impl TimBkin for TIM {
//         type Bkin = Bkin;
//     }
// }

// pub mod tim17 {
//     use super::*;

//     pin! {
//         <Ch1> default: PushPull for [
//             PA1<2>,

//             PA7<5>,

//             PC14<10>,
//         ],

//         <Ch1N> default: PushPull for [
//             PA4<5>,

//             PB7<2>,
//         ],
//     }

//     pin! {
//         <Bkin, PushPull> for [
//             PA10<5>,

//             PB6<15>,
//         ],
//     }

//     use crate::pac::TIM17 as TIM;

//     impl TimCPin<0> for TIM {
//         type Ch<Otype> = Ch1<Otype>;
//     }
//     impl TimNCPin<0> for TIM {
//         type ChN<Otype> = Ch1N<Otype>;
//     }
//     impl TimBkin for TIM {
//         type Bkin = Bkin;
//     }
// }
