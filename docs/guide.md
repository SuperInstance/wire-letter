# wire-letter guide

## Why the letter stays a letter

NMEA 0183 writes units as single letters. Those letters collide with SI catalog symbols. Lookup is case-sensitive. `C` is coulomb in the catalog and Celsius on MTW. `K` is kelvin in the catalog and kilometres per hour on VHW and MWV. `N` is newton in the catalog and knots on VHW, MWV, and VTG.

`nmea-quantity` maps MWV letter `N` to catalog `kn` and refuses MWV `K` and `M`. It does not see MTW `C` or VHW `K`. `wire-letter` is the cross-sentence refusal: those letters must not be looked up as catalog symbols.

## Rematch

Published `exact-units` 0.1.2 `src/unit.rs` and GitHub `exact-units` `src/unit.rs` match:

| Symbol | Catalog name |
|---|---|
| `C` | coulomb |
| `K` | kelvin |
| `N` | newton |
| `kn` | knot |
| `m` | meter |
| `s` | second |
| `h` | hour |
| `km` | kilometer |

`M`, `m/s`, `km/h`, and Celsius are absent. This crate does not add those rows.

## Caller job

1. Lift the sentence with the caller's lifter.
2. If the lift is rejected, record reject. Do not invent a letter.
3. Pass the sentence family and the wire letter to `meaning`.
4. Call `refuse_catalog_lookup` before any catalog lookup of that letter.
5. Convert later only with a catalog symbol this crate did not refuse, such as `kn` after letter `N` has been named.

This library does not call `exact-units`. It does not call a lifter.

## Worked MTW Celsius

`$INMTW,17.9,C*1B` stores letter `C`. That letter is Celsius.

```rust
use wire_letter::{meaning, refuse_catalog_lookup, SentenceFamily, WireMeaning};

assert_eq!(meaning(SentenceFamily::Mtw, "C"), Ok(WireMeaning::Celsius));
assert!(refuse_catalog_lookup("C").is_err());
```

A catalog lookup of `C` would name coulomb. That lookup is refused.

## Worked VHW K and N

`$GPVHW,100.5,T,105.5,M,10.5,N,19.4,K*4F` stores knot letter `N` and km/h letter `K`.

```rust
use wire_letter::{meaning, refuse_catalog_lookup, SentenceFamily, WireMeaning};

assert_eq!(meaning(SentenceFamily::Vhw, "N"), Ok(WireMeaning::Knot));
assert_eq!(meaning(SentenceFamily::Vhw, "K"), Ok(WireMeaning::KilometrePerHour));
assert!(refuse_catalog_lookup("N").is_err());
assert!(refuse_catalog_lookup("K").is_err());
```

Letter `N` is not newton. Letter `K` is not kelvin. The catalog knot symbol is `kn`.

## Worked MWV M

MWV letter `M` is metres per second. Catalog `m/s` is absent. This crate names the wire meaning and refuses adding a catalog row.

## No conversion

This crate stores no converted value. Celsius stays a named letter. Knots stay a named letter. Kilometres per hour stay a named letter.
