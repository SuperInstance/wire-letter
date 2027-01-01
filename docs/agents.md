# wire-letter agent contract

## Call

- `meaning(family, letter) -> Result<WireMeaning, LetterError>`
- `refuse_catalog_lookup(letter) -> Result<(), LetterError>`
- `catalog_trap(letter) -> Option<&'static str>`
- `catalog_symbol_for_knot_letter(letter) -> Result<&'static str, LetterError>`
- `refuse_kmh_catalog_row() -> Result<(), LetterError>`
- `refuse_ms_catalog_row() -> Result<(), LetterError>`
- `refuse_celsius_catalog_row() -> Result<(), LetterError>`
- `refuse_conversion() -> Result<(), LetterError>`
- `CATALOG_KNOT` is `kn`
- Families: `Mtw`, `Vhw`, `Mwv`, `Vtg`

The caller lifts first. Pass the sentence family and the wire letter. Do not parse NMEA here. Do not open a serial port. Do not call a catalog lookup from this crate.

## Success

`Ok(WireMeaning)` names the NMEA meaning of that letter on that sentence.

| Family | Letter | Meaning |
|---|---|---|
| MTW | `C` | Celsius |
| VHW | `N` | knot |
| VHW | `K` | kilometre per hour |
| MWV | `N` | knot |
| MWV | `K` | kilometre per hour |
| MWV | `M` | metre per second |
| VTG | `N` | knot |

`refuse_catalog_lookup("kn")` succeeds. `kn` is the catalog knot symbol.

## Failure

| Error | Meaning |
|---|---|
| `LetterError::CatalogCollision` | letter `C`, `K`, or `N` must not be looked up as coulomb, kelvin, or newton |
| `LetterError::UnknownLetter` | the letter is not a named wire letter for that sentence |
| `LetterError::CatalogRowAbsent` | `km/h`, `m/s`, or Celsius is not a catalog row |
| `LetterError::ConversionRefused` | a conversion was requested |

On `CatalogCollision`, do not retry with the catalog name. Do not treat MTW `C` as coulomb.

## Invariants

- Letter `C` on MTW is Celsius. Catalog `C` is coulomb.
- Letter `K` on VHW or MWV is kilometres per hour. Catalog `K` is kelvin.
- Letter `N` is knots. Catalog `N` is newton. Catalog knot is `kn`.
- Lookup is case-sensitive. Lowercase `c` is not the MTW letter.
- `exact-units` 0.1.2 has no `m/s`, `km/h`, or Celsius row.
- This crate does not convert units and does not add catalog rows.
- MWV letter rules stay a caller job while that lifter is unpublished.

## Out of scope

NMEA parsing, checksums, serial I/O, calling a lifter, catalog conversion, adding catalog rows, and any change to `exact-units`, `nmea-mtw`, `nmea-vhw`, `nmea-quantity`, or an MWV lifter.

## does-not-prove

Naming MTW `C` as Celsius does not prove that a catalog lookup of `C` is safe.

Naming VHW or MWV `K` as kilometres per hour does not prove that `K` is kelvin.

Naming letter `N` as knots does not prove that `N` is newton.

A named wire letter does not prove that a unit conversion happened.

A missing catalog row does not prove that this crate added one.
