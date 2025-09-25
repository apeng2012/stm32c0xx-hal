use super::*;

pub use super::Input as DefaultMode;

gpio!(GPIOA, gpioa, PA, 'A', PAn, [
    PA0: (pa0, 0, [1, 2, 4, 5]),
    PA1: (pa1, 1, [0, 1, 2, 4, 5, 6, 7]),
    PA2: (pa2, 2, [0, 1, 2, 3, 5]),
    PA3: (pa3, 3, [1, 2, 5, 7]),
    PA4: (pa4, 4, [0, 1, 2, 4, 5, 7]),
    PA5: (pa5, 5, [0, 1, 2, 5, 7]),
    PA6: (pa6, 6, [0, 1, 2, 5]),
    PA7: (pa7, 7, [0, 1, 2, 4, 5]),
    PA8: (pa8, 8, [0, 1, 2, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
    PA9: (pa9, 9, [0, 1, 2, 3, 6, 7]),
    PA10: (pa10, 10, [1, 2, 3, 5, 6, 7]),
    PA11: (pa11, 11, [0, 1, 2, 5]),
    PA12: (pa12, 12, [0, 1, 2, 5]),
    PA13: (pa13, 13, [0, 1, 3, 4, 7], super::Debugger), // SWDIO, PullUp VeryHigh speed
    PA14: (pa14, 14, [0, 1, 7, 8, 9, 10, 11, 12], super::Debugger), // SWCLK, PullDown
]);

gpio!(GPIOB, gpiob, PB, 'B', PBn, [
    PB6: (pb6, 6, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
    PB7: (pb7, 7, [0, 1, 2, 3, 6, 7, 9, 10, 11, 14, 15]),
]);

gpio!(GPIOC, gpioc, PC, 'C', PCn, [
    PC14: (pc14, 14, [0, 1, 2, 8, 9, 10, 11, 14, 15]),
    PC15: (pc15, 15, [0, 1, 2, 3]),
]);

gpio!(GPIOF, gpiof, PF, 'F', PFn, [
    PF2: (pf2, 2, [0, 1]),
]);
