# wire-letter

`wire-letter` names NMEA wire letters and refuses looking those letters up as colliding catalog symbols. Letter `C` on MTW is Celsius. Letter `K` on VHW or MWV is kilometres per hour. Letter `N` is knots. Catalog symbol `C` is coulomb. Catalog symbol `K` is kelvin. Catalog symbol `N` is newton.

This crate does not parse NMEA, convert units, add catalog rows, or open a serial port. The caller lifts first and passes the sentence family with the wire letter.

Published `exact-units` 0.1.2 `src/unit.rs` still has `C` coulomb, `K` kelvin, `N` newton, and `kn` knot. It has no `m/s` row, no `km/h` row, and no Celsius row. GitHub `exact-units` `src/unit.rs` matches that published file.

This is an independent crate. The library has no dependencies.

## Install

The library name is `wire_letter`.

```rust
use wire_letter::{meaning, refuse_catalog_lookup, LetterError, SentenceFamily, WireMeaning};

assert_eq!(meaning(SentenceFamily::Mtw, "C"), Ok(WireMeaning::Celsius));

match refuse_catalog_lookup("C") {
    Err(LetterError::CatalogCollision { letter, catalog_name }) => {
        println!("refused: letter {letter} is not catalog {catalog_name}")
    }
    Ok(()) => println!("no catalog collision"),
    Err(reason) => println!("refused: {reason}"),
}
```

## Level 1 — name the wire meaning

| Sentence | Letter | NMEA meaning |
|---|---|---|
| MTW | `C` | Celsius |
| VHW | `N` | knot |
| VHW | `K` | kilometre per hour |
| MWV | `N` | knot |
| MWV | `K` | kilometre per hour |
| MWV | `M` | metre per second |
| VTG | `N` | knot |

Published `nmea-mtw` 0.1.0 stores letter `C` on `temp_unit`. Published `nmea-vhw` 0.1.0 stores knot letter `N` and km/h letter `K`. MWV letters `K`, `M`, and `N` stay a caller job until that lifter is on crates.io.

## Level 2 — refuse the catalog lookup

| Letter | Catalog name if looked up | This crate |
|---|---|---|
| `C` | coulomb | `CatalogCollision` |
| `K` | kelvin | `CatalogCollision` |
| `N` | newton | `CatalogCollision` |
| `kn` | knot | accepted as the catalog knot symbol |

Do not call a catalog lookup with `C`, `K`, or `N`. The catalog knot symbol is `kn`.

## Level 3 — missing catalog rows

`km/h`, `m/s`, and Celsius are not catalog rows. This crate refuses adding those rows. A later catalog change is a leaf change of `exact-units`. This crate owns the refusal to look up the NMEA letter.

`refuse_conversion` returns `ConversionRefused`. This crate does not convert Celsius, knots, kilometres per hour, or metres per second.

## Level 4 — what a successful name does not prove

Naming MTW `C` as Celsius does not show that a catalog lookup of `C` is safe. Naming VHW `K` as kilometres per hour does not show that `K` is kelvin. Naming letter `N` as knots does not show that `N` is newton. A named wire letter does not show that a conversion happened.

The tests refuse catalog lookup of `C`, `K`, and `N`, keep `kn` as the knot symbol, refuse missing catalog rows, and refuse conversion.

## For agents

1. Lift first. Pass the sentence family and the wire letter.
2. Do not look up `C`, `K`, or `N` as catalog symbols.
3. Use catalog `kn` only after the knot letter has been named. Do not pass `N` as `kn`.
4. Do not convert units in this crate. Do not add catalog rows.
5. Read [docs/guide.md](docs/guide.md) for the collisions and [docs/agents.md](docs/agents.md) for the call contract.

## License

MIT OR Apache-2.0.
