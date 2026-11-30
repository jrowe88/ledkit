//! The LED chip catalogue.
//!
//! Find the name printed on your product (or its datasheet) and use the
//! matching type.
//!
//! | Printed on the product | Type |
//! |---|---|
//! | NeoPixel strip, ring, matrix, "WS2812B" | [`Ws2812b`] |
//! | "WS2812" (older, 5 V) | [`Ws2812`] |
//! | "WS2813" (backup data line) | [`Ws2813`] |
//! | "WS2815", 12 V strip | [`Ws2815`] |
//! | "WS2811", 12 V pixel strings or bullet lights | [`Ws2811`] |
//! | "WS2811" at 400 kHz (very old strings) | [`Ws2811Slow`] |
//! | "SK6812", "SK6812 Mini", "SK6805" | [`Sk6812`] (aliases [`Sk6812Mini`], [`Sk6805`]) |
//! | "SK6812 RGBW", RGBW NeoPixel | [`Sk6812Rgbw`] |
//! | "APA106", 8 mm through-hole pixels | [`Apa106`] |
//! | "DotStar", "APA102", "APA102C" | [`Apa102`] |
//! | "SK9822" (APA102 clone) | [`Sk9822`] |
//! | SparkFun LuMini | [`Apa102_2020`] (alias of [`Apa102`]) |
//! | Lite-On "LTST-E563CEGBW" | [`LiteOnLtstE563`] |
//! | Lumex "SMD-LX5050RGB-TR" | [`LumexSmdLx5050`] (alias of [`LiteOnLtstE563`]) |
//! | Kingbright "AAAF5050-MC-K12" | [`KingbrightAaaf5050`] |
//! | Dialight "587-2056-147F" | [`Dialight587`] |
//! | Bivar "SMTLA5050RGB" | [`BivarSmtla5050`] |
//! | Harvatek "T3A53RGB" | [`HarvatekT3a53`] |
//! | Feztek "FZ2812-5050" | [`FeztekFz2812`] |
//! | Inolux "IN-PI556FCH" | [`InoluxInPi556`] (alias of [`Sk6812`]) |
//! | Würth WL-ICLED "1315050930246" (data and clock) | [`WurthIcled1315050930246`] (alias of [`Apa102`]) |

use crate::{ChannelOrder, Chip, ClockedFormat, ClocklessTiming, Phase, Protocol, Rgb, Rgbw};

macro_rules! clockless_chip {
    (
        $(#[$doc:meta])*
        $name:ident, $label:literal, $pixel:ty, $order:ident,
        [$zh:expr, $zl:expr, $oh:expr, $ol:expr], $reset:expr
    ) => {
        $(#[$doc])*
        ///
        /// # Example
        ///
        /// ```
        #[doc = concat!("use ledkit_core::{Chip, Protocol, ", stringify!($name), "};")]
        ///
        #[doc = concat!("assert_eq!(", stringify!($name), "::NAME, ", stringify!($label), ");")]
        #[doc = concat!("assert!(matches!(", stringify!($name), "::PROTOCOL, Protocol::Clockless(_)));")]
        /// ```
        #[derive(Debug, Clone, Copy, Default)]
        pub struct $name;

        impl Chip for $name {
            type Pixel = $pixel;
            const NAME: &'static str = $label;
            const ORDER: ChannelOrder = ChannelOrder::$order;
            const PROTOCOL: Protocol = Protocol::Clockless(ClocklessTiming {
                zero_high: $zh,
                zero_low: $zl,
                one_high: $oh,
                one_low: $ol,
                reset_us: $reset,
            });
        }
    };
}

macro_rules! clocked_chip {
    ($(#[$doc:meta])* $name:ident, $label:literal, $format:ident) => {
        $(#[$doc])*
        ///
        /// # Example
        ///
        /// ```
        #[doc = concat!("use ledkit_core::{Chip, Protocol, ", stringify!($name), "};")]
        ///
        #[doc = concat!("assert_eq!(", stringify!($name), "::NAME, ", stringify!($label), ");")]
        #[doc = concat!("assert!(matches!(", stringify!($name), "::PROTOCOL, Protocol::Clocked(_)));")]
        /// ```
        #[derive(Debug, Clone, Copy, Default)]
        pub struct $name;

        impl Chip for $name {
            type Pixel = Rgb;
            const NAME: &'static str = $label;
            const ORDER: ChannelOrder = ChannelOrder::BGR;
            const PROTOCOL: Protocol = Protocol::Clocked(ClockedFormat::$format);
        }
    };
}

const fn ph(typical: u32, min: u32, max: u32) -> Phase {
    Phase::new(typical, min, max)
}

// Each entry below is kept on a line or two, like a table, so the chips are
// easy to compare. `rustfmt::skip` keeps it that way: from Rust 1.100,
// rustfmt would spread every entry over a dozen lines.

#[rustfmt::skip]
clockless_chip!(
    /// The original WS2812: the chip in early NeoPixel strips and sticks.
    Ws2812, "WS2812", Rgb, GRB,
    [ph(350, 200, 500), ph(800, 650, 5000), ph(700, 550, 850), ph(600, 450, 5000)], 50
);

#[rustfmt::skip]
clockless_chip!(
    /// The WS2812B: the chip in most NeoPixel strips, rings and matrices sold today.
    Ws2812b, "WS2812B", Rgb, GRB,
    [ph(400, 220, 450), ph(900, 580, 5000), ph(800, 580, 1000), ph(600, 450, 5000)], 280
);

#[rustfmt::skip]
clockless_chip!(
    /// The WS2813: like the WS2812B but with a backup data line, found in
    /// more robust 5 V strips.
    Ws2813, "WS2813", Rgb, GRB,
    [ph(375, 300, 450), ph(875, 300, 5000), ph(875, 750, 1000), ph(375, 300, 5000)], 300
);

#[rustfmt::skip]
clockless_chip!(
    /// The WS2815: the 12 V cousin of the WS2813, found in 12 V addressable strips.
    ///
    /// It is a 12 V chip, but its `POWER` uses the 5 V model as an approximation.
    Ws2815, "WS2815", Rgb, GRB,
    [ph(375, 300, 450), ph(875, 300, 5000), ph(875, 750, 1000), ph(375, 300, 5000)], 300
);

#[rustfmt::skip]
clockless_chip!(
    /// The WS2811: the driver chip in 12 V pixel strings, bullet pixels and
    /// some cheap strips (one chip drives three LEDs).
    Ws2811, "WS2811", Rgb, RGB,
    [ph(250, 100, 400), ph(1000, 850, 5000), ph(600, 450, 750), ph(650, 500, 5000)], 280
);

#[rustfmt::skip]
clockless_chip!(
    /// A WS2811 running in its slow 400 kHz mode, found in very old pixel strings.
    Ws2811Slow, "WS2811 (400 kHz)", Rgb, RGB,
    [ph(500, 350, 650), ph(2000, 1850, 10000), ph(1200, 1050, 1350), ph(1300, 1150, 10000)], 280
);

#[rustfmt::skip]
clockless_chip!(
    /// The SK6812: a WS2812B look-alike found in NeoPixel-style strips,
    /// minis and tiny LEDs.
    Sk6812, "SK6812", Rgb, GRB,
    [ph(300, 150, 450), ph(900, 750, 5000), ph(600, 450, 750), ph(600, 450, 5000)], 80
);

#[rustfmt::skip]
clockless_chip!(
    /// The SK6812 RGBW: RGBW NeoPixels with a separate white LED.
    Sk6812Rgbw, "SK6812 RGBW", Rgbw, GRBW,
    [ph(300, 150, 450), ph(900, 750, 5000), ph(600, 450, 750), ph(600, 450, 5000)], 80
);

#[rustfmt::skip]
clockless_chip!(
    /// The APA106: the chip in 8 mm through-hole RGB pixels.
    Apa106, "APA106", Rgb, RGB,
    [ph(350, 200, 500), ph(1360, 1210, 5000), ph(1360, 1210, 1510), ph(350, 200, 5000)], 50
);

// The chips below are 5050 LEDs sold under their maker's own part number,
// read from the datasheets listed in `docs/hardware/chip-candidates.md`.
// Their datasheets give a tight limit for the low times; like the rest of
// the catalogue, the entries allow a low time of up to 5000 ns. That matters:
// the SPI and UART encoders do send lows well past the datasheet figure (a
// UART at 3.2 Mbaud sends lows of about 940 and 1250 ns). These chips read a
// bit from its high time and only treat a low of 50 µs or more as a reset,
// but none has been checked on hardware.

#[rustfmt::skip]
clockless_chip!(
    /// The Lite-On LTST-E563CEGBW: a 5050 RGB LED that takes red first and
    /// draws only 5 mA per color.
    ///
    /// Its datasheet gives two reset times (50 µs and 250 µs); this uses the
    /// longer one. Its `POWER` uses the 20 mA model, so the power limit is
    /// more careful than it needs to be.
    LiteOnLtstE563, "LTST-E563CEGBW", Rgb, RGB,
    [ph(300, 220, 380), ph(900, 820, 5000), ph(900, 820, 980), ph(300, 220, 5000)], 250
);

#[rustfmt::skip]
clockless_chip!(
    /// The Kingbright AAAF5050-MC-K12: a 6-pin 5050 RGB LED, 12 mA per color.
    KingbrightAaaf5050, "AAAF5050-MC-K12", Rgb, GRB,
    [ph(300, 200, 400), ph(900, 800, 5000), ph(900, 800, 1000), ph(300, 200, 5000)], 200
);

#[rustfmt::skip]
clockless_chip!(
    /// The Dialight 587-2056-147F: a 6-pin 5050 RGB LED that takes red first.
    /// It accepts 3.3 V logic on a 5 V supply.
    Dialight587, "587-2056-147F", Rgb, RGB,
    [ph(300, 150, 450), ph(900, 750, 5000), ph(900, 750, 1050), ph(300, 150, 5000)], 250
);

#[rustfmt::skip]
clockless_chip!(
    /// The Bivar SMTLA5050RGB: a 5050 RGB LED with a short 890 ns bit,
    /// 12 mA per color.
    BivarSmtla5050, "SMTLA5050RGB", Rgb, GRB,
    [ph(295, 245, 345), ph(595, 545, 5000), ph(595, 545, 645), ph(295, 245, 5000)], 80
);

#[rustfmt::skip]
clockless_chip!(
    /// The Harvatek T3A53RGB (T3A53RGB-12C610111U1930): a 5050 RGB LED,
    /// 12 mA per color.
    ///
    /// Its datasheet asks for a bit of at least 1200 ns (and gives no typical
    /// low times). The low times here are longer than the datasheet's
    /// minimums so that every allowed high and low add up to 1200 ns or more.
    HarvatekT3a53, "T3A53RGB", Rgb, GRB,
    [ph(300, 200, 400), ph(1000, 1000, 5000), ph(670, 600, 1000), ph(600, 600, 5000)], 80
);

#[rustfmt::skip]
clockless_chip!(
    /// The Feztek FZ2812-5050: a WS2812-style 5050 RGB LED.
    ///
    /// Its datasheet gives ranges but no typical times, and does not give the
    /// color order. This assumes green first, like a WS2812. If red and green
    /// come out swapped, use [`Dialight587`], which has the same timing with
    /// red first.
    FeztekFz2812, "FZ2812-5050", Rgb, GRB,
    [ph(300, 220, 480), ph(900, 750, 5000), ph(900, 750, 2000), ph(300, 220, 5000)], 300
);

#[rustfmt::skip]
clocked_chip!(
    /// The APA102: the chip in DotStar strips.
    Apa102, "APA102", Apa102
);

#[rustfmt::skip]
clocked_chip!(
    /// The SK9822: an APA102 clone found in cheaper DotStar-style strips. It
    /// uses the [`ClockedFormat::Sk9822`] frame, whose end frame starts with
    /// a zero reset frame.
    Sk9822, "SK9822", Sk9822
);

/// The SK6812 Mini, found in compact NeoPixel-style boards. Same as [`Sk6812`].
///
/// # Example
///
/// ```
/// use ledkit_core::{Chip, Sk6812Mini};
///
/// assert_eq!(Sk6812Mini::NAME, "SK6812");
/// ```
pub type Sk6812Mini = Sk6812;

/// The SK6805, a very small NeoPixel-style LED. Same as [`Sk6812`].
///
/// # Example
///
/// ```
/// use ledkit_core::{Chip, Sk6805};
///
/// assert_eq!(Sk6805::NAME, "SK6812");
/// ```
pub type Sk6805 = Sk6812;

/// The tiny APA102-2020 LEDs on the SparkFun LuMini. Same as [`Apa102`].
///
/// # Example
///
/// ```
/// use ledkit_core::{Apa102_2020, Chip};
///
/// assert_eq!(Apa102_2020::NAME, "APA102");
/// ```
#[allow(non_camel_case_types)]
pub type Apa102_2020 = Apa102;

/// The Inolux IN-PI556FCH, a 6-pin 5050 RGB LED. Same as [`Sk6812`].
///
/// # Example
///
/// ```
/// use ledkit_core::{Chip, InoluxInPi556};
///
/// assert_eq!(InoluxInPi556::NAME, "SK6812");
/// ```
pub type InoluxInPi556 = Sk6812;

/// The Lumex SMD-LX5050RGB-TR, a 6-pin 5050 RGB LED. Same as
/// [`LiteOnLtstE563`].
///
/// # Example
///
/// ```
/// use ledkit_core::{Chip, LumexSmdLx5050};
///
/// assert_eq!(LumexSmdLx5050::NAME, "LTST-E563CEGBW");
/// ```
pub type LumexSmdLx5050 = LiteOnLtstE563;

/// The Würth WL-ICLED 1315050930246, a 5050 RGB LED with data and clock
/// lines. Same as [`Apa102`].
///
/// Not tested on hardware. Its datasheet asks for an end frame of 1-bits;
/// this sends the APA102's black LED frames (`FF 00 00 00`), which give the
/// same number of clock pulses and start with the same `111` flag bits.
///
/// # Example
///
/// ```
/// use ledkit_core::{Chip, WurthIcled1315050930246};
///
/// assert_eq!(WurthIcled1315050930246::NAME, "APA102");
/// ```
pub type WurthIcled1315050930246 = Apa102;

#[cfg(test)]
mod tests {
    use crate::*;

    #[test]
    fn ws2812b_timing() {
        let t = ClocklessTiming::of::<Ws2812b>();
        assert_eq!(
            (t.zero_high.typical_ns, t.one_high.typical_ns, t.reset_us),
            (400, 800, 280)
        );
        assert!(t.zero_high.contains(450) && !t.zero_high.contains(451));
    }

    #[test]
    fn orders() {
        assert_eq!(Ws2812b::ORDER, ChannelOrder::GRB);
        assert_eq!(Ws2811::ORDER, ChannelOrder::RGB);
        assert_eq!(Apa102::ORDER, ChannelOrder::BGR);
        assert_eq!(Sk6812Rgbw::ORDER, ChannelOrder::GRBW);
    }

    #[test]
    fn dotstars_are_clocked() {
        assert!(matches!(
            Apa102::PROTOCOL,
            Protocol::Clocked(ClockedFormat::Apa102)
        ));
        assert!(matches!(
            Sk9822::PROTOCOL,
            Protocol::Clocked(ClockedFormat::Sk9822)
        ));
    }

    #[test]
    fn rgbw_chip_uses_rgbw_pixels() {
        assert_eq!(<<Sk6812Rgbw as Chip>::Pixel as Pixel>::CHANNELS, 4);
    }

    #[test]
    fn harvatek_bit_is_never_shorter_than_1200_ns() {
        // The datasheet's minimum bit period. The windows are independent, so
        // the shortest allowed high plus the shortest allowed low must reach it.
        let t = ClocklessTiming::of::<HarvatekT3a53>();
        assert!(t.zero_high.min_ns + t.zero_low.min_ns >= 1200);
        assert!(t.one_high.min_ns + t.one_low.min_ns >= 1200);
    }

    #[test]
    fn ws2815_matches_ws2813() {
        assert_eq!(
            ClocklessTiming::of::<Ws2815>(),
            ClocklessTiming::of::<Ws2813>()
        );
    }

    #[test]
    fn every_typical_value_is_inside_its_window() {
        let chips = [
            (Ws2812::NAME, ClocklessTiming::of::<Ws2812>()),
            (Ws2812b::NAME, ClocklessTiming::of::<Ws2812b>()),
            (Ws2813::NAME, ClocklessTiming::of::<Ws2813>()),
            (Ws2815::NAME, ClocklessTiming::of::<Ws2815>()),
            (Ws2811::NAME, ClocklessTiming::of::<Ws2811>()),
            (Ws2811Slow::NAME, ClocklessTiming::of::<Ws2811Slow>()),
            (Sk6812::NAME, ClocklessTiming::of::<Sk6812>()),
            (Sk6812Rgbw::NAME, ClocklessTiming::of::<Sk6812Rgbw>()),
            (Apa106::NAME, ClocklessTiming::of::<Apa106>()),
            (
                LiteOnLtstE563::NAME,
                ClocklessTiming::of::<LiteOnLtstE563>(),
            ),
            (
                KingbrightAaaf5050::NAME,
                ClocklessTiming::of::<KingbrightAaaf5050>(),
            ),
            (Dialight587::NAME, ClocklessTiming::of::<Dialight587>()),
            (
                BivarSmtla5050::NAME,
                ClocklessTiming::of::<BivarSmtla5050>(),
            ),
            (HarvatekT3a53::NAME, ClocklessTiming::of::<HarvatekT3a53>()),
            (FeztekFz2812::NAME, ClocklessTiming::of::<FeztekFz2812>()),
        ];
        for (name, t) in chips {
            for p in [t.zero_high, t.zero_low, t.one_high, t.one_low] {
                assert!(p.contains(p.typical_ns), "{name}: {p:?}");
            }
        }
        // Every `clockless_chip!` in this file must be in the list above.
        let mut defined = 0;
        for block in include_str!("chips.rs").split("\nclockless_chip!(").skip(1) {
            let label = block
                .lines()
                .map(str::trim)
                .find(|line| !line.is_empty() && !line.starts_with("///"))
                .and_then(|line| line.split('"').nth(1))
                .expect("a chip label");
            assert!(
                chips.iter().any(|(name, _)| *name == label),
                "{label} is missing from this test"
            );
            defined += 1;
        }
        assert_eq!(defined, chips.len());
    }

    /// One row of the catalogue table: `(typical, min, max)` per phase.
    type Row = (
        &'static str,
        ClocklessTiming,
        ChannelOrder,
        usize,
        [(u32, u32, u32); 4],
        u32,
    );

    fn row<C: Chip>(phases: [(u32, u32, u32); 4], reset_us: u32) -> Row {
        (
            C::NAME,
            ClocklessTiming::of::<C>(),
            C::ORDER,
            <C::Pixel as Pixel>::CHANNELS,
            phases,
            reset_us,
        )
    }

    #[test]
    fn clockless_catalogue_matches_the_table() {
        use ChannelOrder as O;
        let ws2813 = [
            (375, 300, 450),
            (875, 300, 5000),
            (875, 750, 1000),
            (375, 300, 5000),
        ];
        let sk6812 = [
            (300, 150, 450),
            (900, 750, 5000),
            (600, 450, 750),
            (600, 450, 5000),
        ];
        #[rustfmt::skip]
        let table: [(Row, ChannelOrder, usize); 15] = [
            (row::<Ws2812>([(350, 200, 500), (800, 650, 5000), (700, 550, 850), (600, 450, 5000)], 50), O::GRB, 3),
            (row::<Ws2812b>([(400, 220, 450), (900, 580, 5000), (800, 580, 1000), (600, 450, 5000)], 280), O::GRB, 3),
            (row::<Ws2813>(ws2813, 300), O::GRB, 3),
            (row::<Ws2815>(ws2813, 300), O::GRB, 3),
            (row::<Ws2811>([(250, 100, 400), (1000, 850, 5000), (600, 450, 750), (650, 500, 5000)], 280), O::RGB, 3),
            (row::<Ws2811Slow>([(500, 350, 650), (2000, 1850, 10000), (1200, 1050, 1350), (1300, 1150, 10000)], 280), O::RGB, 3),
            (row::<Sk6812>(sk6812, 80), O::GRB, 3),
            (row::<Sk6812Rgbw>(sk6812, 80), O::GRBW, 4),
            (row::<Apa106>([(350, 200, 500), (1360, 1210, 5000), (1360, 1210, 1510), (350, 200, 5000)], 50), O::RGB, 3),
            (row::<LiteOnLtstE563>([(300, 220, 380), (900, 820, 5000), (900, 820, 980), (300, 220, 5000)], 250), O::RGB, 3),
            (row::<KingbrightAaaf5050>([(300, 200, 400), (900, 800, 5000), (900, 800, 1000), (300, 200, 5000)], 200), O::GRB, 3),
            (row::<Dialight587>([(300, 150, 450), (900, 750, 5000), (900, 750, 1050), (300, 150, 5000)], 250), O::RGB, 3),
            (row::<BivarSmtla5050>([(295, 245, 345), (595, 545, 5000), (595, 545, 645), (295, 245, 5000)], 80), O::GRB, 3),
            (row::<HarvatekT3a53>([(300, 200, 400), (1000, 1000, 5000), (670, 600, 1000), (600, 600, 5000)], 80), O::GRB, 3),
            (row::<FeztekFz2812>([(300, 220, 480), (900, 750, 5000), (900, 750, 2000), (300, 220, 5000)], 300), O::GRB, 3),
        ];
        for ((name, t, order, channels, phases, reset_us), want_order, want_channels) in table {
            let got = [t.zero_high, t.zero_low, t.one_high, t.one_low]
                .map(|p| (p.typical_ns, p.min_ns, p.max_ns));
            assert_eq!(got, phases, "{name} phases");
            assert_eq!(t.reset_us, reset_us, "{name} reset");
            assert_eq!(order, want_order, "{name} order");
            assert_eq!(channels, want_channels, "{name} pixel channels");
            assert_eq!(order.len(), channels, "{name} order length");
        }
    }

    #[test]
    fn clocked_catalogue_matches_the_table() {
        for (name, protocol, order, channels) in [
            (
                Apa102::NAME,
                Apa102::PROTOCOL,
                Apa102::ORDER,
                <Apa102 as Chip>::Pixel::CHANNELS,
            ),
            (
                Sk9822::NAME,
                Sk9822::PROTOCOL,
                Sk9822::ORDER,
                <Sk9822 as Chip>::Pixel::CHANNELS,
            ),
        ] {
            let format = if name == "SK9822" {
                ClockedFormat::Sk9822
            } else {
                ClockedFormat::Apa102
            };
            assert_eq!(protocol, Protocol::Clocked(format), "{name}");
            assert_eq!(order, ChannelOrder::BGR, "{name}");
            assert_eq!(channels, 3, "{name}");
        }
    }
}
