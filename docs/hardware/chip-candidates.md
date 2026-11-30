# Chips added from datasheets

Addressable LEDs sold under their maker's own part number, read from their datasheets and
compared against the catalogue in `crates/ledkit-core/src/chips.rs`. All nine are in the
catalogue now (see "What was added"). None has been tested on hardware.
Eight are one-wire, 24 bits per pixel, most significant bit first; the Würth part is
clocked (data and clock) and has its own section. All nine are in a 5050 package.

Read on 2026-11-30. Ranges are typical ± the datasheet's allowance.

## Timing

| Part | 0 high | 0 low | 1 high | 1 low | Reset | Order |
|---|---|---|---|---|---|---|
| Inolux IN-PI556FCH | 300 ±150 | 900 ±150 | 600 ±150 | 600 ±150 | 80 µs | GRB |
| Lite-On LTST-E563CEGBW | 300 ±80 | 900 ±80 | 900 ±80 | 300 ±80 | >50 µs (table), >250 µs (diagram) | RGB |
| Lumex SMD-LX5050RGB-TR | 300 ±80 | 900 ±80 | 900 ±80 | 300 ±80 | >50 µs | RGB |
| Kingbright AAAF5050-MC-K12 | 300 ±100 | 900 ±100 | 900 ±100 | 300 ±100 | >200 µs | GRB |
| Dialight 587-2056-147F | 300 ±150 | 900 ±150 | 900 ±150 | 300 ±150 | ≥250 µs (>200 µs in the diagram) | RGB |
| Bivar SMTLA5050RGB | 295 (245–345) | 595 (545–645) | 595 (545–645) | 295 (245–345) | ≥80 µs | GRB |
| Feztek FZ2812-5050 | 220–480 | 750–2000 | 750–2000 | 220–480 | 300 µs | not stated |
| Harvatek T3A53RGB-12C610111U1930 | 300 (200–400) | ≥800 | 670 (600–1000) | ≥200 | >80 µs | GRB |

Times are in nanoseconds unless marked. The Feztek sheet gives ranges only, no typical values.
The Harvatek sheet is marked preliminary and also asks for a bit period of at least 1.2 µs.

## Match against the catalogue as it was

| Part | Verdict |
|---|---|
| Inolux IN-PI556FCH | Same as `Sk6812`: all four typical values, the 80 µs reset and GRB. An alias is enough. |
| Lite-On LTST-E563CEGBW | No match. `Ws2813` timing (375/875/875/375) is inside the range by only 5 ns, and the order is RGB, not GRB. |
| Lumex SMD-LX5050RGB-TR | No match. Same numbers as the Lite-On part, so the same verdict. |
| Kingbright AAAF5050-MC-K12 | `Ws2813` fits: GRB, timing inside the range with 25 ns to spare, 300 µs reset covers >200 µs. |
| Dialight 587-2056-147F | No match. `Ws2813` timing fits comfortably, but the order is RGB. |
| Bivar SMTLA5050RGB | No match. `Sk6812` has the right high times and GRB, but its low times (900 and 600 ns) are outside the Bivar maximums (645 and 345 ns). |
| Feztek FZ2812-5050 | `Ws2813` timing fits and its 300 µs reset matches. The color order is not in the datasheet, so it needs a bench check. |
| Harvatek T3A53RGB | `Ws2813` fits with room on every phase: GRB, 1.25 µs bit, 300 µs reset. `Sk6812` only fits at the limits (its 600 ns 1-high is the minimum, and its 80 µs reset is not above 80 µs). |

`Ws2812b` fits none of the 300/900/900/300 parts: its 600 ns low time for a 1 bit is above
every one of their maximums, and its 400 and 800 ns high times miss the Lite-On and Lumex ranges.

## What was added

| Part | Type | Timing and order |
|---|---|---|
| Lite-On LTST-E563CEGBW | `LiteOnLtstE563` | 300/900/900/300 ns ±80, 250 µs reset, RGB |
| Lumex SMD-LX5050RGB-TR | `LumexSmdLx5050` | alias of `LiteOnLtstE563` |
| Kingbright AAAF5050-MC-K12 | `KingbrightAaaf5050` | 300/900/900/300 ns ±100, 200 µs reset, GRB |
| Dialight 587-2056-147F | `Dialight587` | 300/900/900/300 ns ±150, 250 µs reset, RGB |
| Bivar SMTLA5050RGB | `BivarSmtla5050` | 295/595/595/295 ns ±50, 80 µs reset, GRB |
| Harvatek T3A53RGB | `HarvatekT3a53` | 300/1000/670/600 ns, 80 µs reset, GRB |
| Feztek FZ2812-5050 | `FeztekFz2812` | 300/900/900/300 ns, 300 µs reset, GRB (assumed) |
| Inolux IN-PI556FCH | `InoluxInPi556` | alias of `Sk6812` |
| Würth 1315050930246 | `WurthIcled1315050930246` | alias of `Apa102` |

Choices made:

- Each part has its own entry with its own datasheet windows, not one shared
  300/900/900/300 entry: the allowances differ from ±80 to ±150 ns.
- Low times may be up to 5000 ns, as for every other chip in the catalogue, although
  these datasheets give tighter limits. This is not only on paper: the SPI and UART
  encoders stretch the lows (a UART at 3.2 Mbaud sends about 940 and 1250 ns), so those
  backends drive these parts outside their datasheet low-time limits. The reasoning is
  that these chips read a bit from its high time and treat only a low of 50 µs or more
  as a reset. Two datasheets back that up: Bivar lists an 800 kHz typical data rate
  (a 1250 ns bit) next to an 890 ns typical bit, and Lumex allows the bit period ±600 ns.
  It is still unproven on hardware; if a part misbehaves over SPI or UART, tighten its
  low-time maximums.
- Lite-On reset: the datasheet says 50 µs in the table and 250 µs in the diagram; the
  entry uses 250 µs. The Lumex alias gets the same, longer than its sheet's 50 µs.
- Harvatek: the datasheet asks for a bit of at least 1200 ns and gives no typical low
  times. The timing search treats the four phases separately, so the entry's low-time
  minimums are raised (1000 ns after a 0, 600 ns after a 1) until any allowed high plus
  any allowed low is at least 1200 ns. A typical bit is 1300 ns.
- Feztek: the datasheet gives ranges but no typical times and no color order. The entry
  uses 300/900/900/300 ns and assumes GRB. If red and green are swapped on the bench,
  change the order.
- All of them use the default 20 mA power model (see the roadmap).

## Electrical

| Part | Supply | Logic high, minimum | Current per color | PWM | Pins |
|---|---|---|---|---|---|
| Inolux IN-PI556FCH | 5.2 V typical (3.5–5.5 V absolute) | 3.4 V at 5 V | 12 mA | 1.2 kHz | 6 (VDD and VCC separate) |
| Lite-On LTST-E563CEGBW | 4.2–5.5 V | 3.3 V | 5 mA | not stated | 4 |
| Lumex SMD-LX5050RGB-TR | 4.2–5.5 V | 3.3 V | 5 mA | not stated | 6 (2 unused) |
| Kingbright AAAF5050-MC-K12 | 3.5–5.5 V | 3.5 V typical | 12 mA | 1 kHz | 6 (2 VDD, 1 unused) |
| Dialight 587-2056-147F | 3.3–5.5 V | 0.45 × VDD + 0.5 V (2.75 V at 5 V) | 20 mA | 20 kHz | 6 (2 VDD, 1 unused) |
| Bivar SMTLA5050RGB | 3.5–7.5 V | 0.7 × VDD (3.5 V at 5 V) | 12 mA | 4 kHz | 4 |
| Feztek FZ2812-5050 | 3.0–7.0 V | not stated | 20 mA (test current) | 2 kHz | 4 |
| Harvatek T3A53RGB | 3.7–5.5 V | 0.7 × VDD (3.5 V at 5 V) | 12 mA | 1 kHz | 4 |
| Würth 1315050930246 | 3.3–5.5 V | 0.6 × VDD (3.0 V at 5 V) | 21 mA | 20 kHz | 6 (data and clock, in and out) |

Notes:

- Only the Dialight and Würth parts are in spec with 3.3 V logic at a 5 V supply. The others need a
  level shifter, or are right at the limit (Lite-On, Lumex).
- The 5 mA and 12 mA parts draw far less than a 20 mA NeoPixel, so they need their own
  power figures.
- Lite-On and Lumex suggest an RC filter on the first LED's data input (33 Ω and 120 pF
  as a starting point).
- The Feztek text describes a backup data input, but the package has four pins and no
  such pin.

## Würth 1315050930246 (WL-ICLED, clocked)

This one is not one-wire. It has data and clock lines and uses the APA102 frame:

- A start frame of 32 zero bits.
- 32 bits per LED, most significant bit first: 3 flag bits (`111`), a 5-bit global
  current gain, then blue, green and red, 8 bits each.
- An end frame of one 1-bit for every two LEDs.
- Clock high and low at least 30 ns each, data setup 10 ns, hold 5 ns.

That is what `Apa102` already sends (clocked, BGR, 5-bit gain), so it is an alias.
One difference to check on the bench: our APA102 end frame is black LED frames
(`FF 00 00 00`), not all 1-bits. It supplies enough clock pulses, and a black frame
carries the normal `111` flag.

The flag `101` puts the LED into a sleep mode (about 1 µA); the gain and color bits must
be zero. It wakes about 1 ms after the next normal frame. ledkit has no way to send that.

## Sources

- Inolux: <https://www.inolux-corp.com/datasheet/SMDLED/Addressable%20LED/IN-PI556FCH.pdf> (version 2.2, 2016-10-31)
- Lite-On: <https://optoelectronics.liteon.com/upload/download/DS35-2018-0038/LTST-E563CEGBW.PDF> (revision F, 2023-05-18)
- Kingbright: <https://www.kingbrightusa.com/images/catalog/SPEC/AAAF5050-MC-K12.pdf> (V.4B, 2023-04-07)
- Dialight: <https://s3-us-west-2.amazonaws.com/catsy.557/Dialight_datasheet_587-2056-147F_Addressable_RGB.pdf>
- Lumex SMD-LX5050RGB-TR: revision A, 2018-11-27 (owner's local PDF)
- Bivar SMTLA5050RGB: revision A, 03/25 (owner's local PDF)
- Feztek: <https://www.feztek.com/uploads/1/2/6/3/126369845/fz2812-5050_datasheet.pdf> (rev 1)
- Harvatek T3A53RGB-12C610111U1930: preliminary, 2023-03-29 (owner's local PDF)
- Würth: <https://www.we-online.com/components/products/datasheet/1315050930246.pdf> (revision 001.000, 2024-07-05)
