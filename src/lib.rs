//! Name NMEA wire letters and refuse catalog lookups that collide.
//!
//! Letter `C` on MTW is Celsius. Letter `K` on VHW or MWV is kilometres
//! per hour. Letter `N` on VHW, MWV, or VTG is knots. Catalog symbol
//! `C` is coulomb. Catalog symbol `K` is kelvin. Catalog symbol `N` is
//! newton. This crate refuses looking those letters up as catalog
//! symbols. It does not convert units and does not add catalog rows.
//!
//! ```
//! use wire_letter::{meaning, refuse_catalog_lookup, LetterError, SentenceFamily, WireMeaning};
//!
//! assert_eq!(meaning(SentenceFamily::Mtw, "C"), Ok(WireMeaning::Celsius));
//! assert_eq!(
//!     refuse_catalog_lookup("C"),
//!     Err(LetterError::CatalogCollision {
//!         letter: "C".into(),
//!         catalog_name: "coulomb",
//!     })
//! );
//! ```

#![forbid(unsafe_code)]

use std::fmt;

/// Catalog knot symbol. NMEA letter `N` is not this symbol.
pub const CATALOG_KNOT: &str = "kn";
/// Catalog coulomb symbol. NMEA letter `C` is not this unit.
pub const CATALOG_C: &str = "C";
/// Catalog kelvin symbol. NMEA letter `K` is not this unit.
pub const CATALOG_K: &str = "K";
/// Catalog newton symbol. NMEA letter `N` is not this unit.
pub const CATALOG_N: &str = "N";

/// Sentence family that carries a wire letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SentenceFamily {
    /// Water temperature. Letter `C` is Celsius.
    Mtw,
    /// Water speed and heading. Letter `N` is knots. Letter `K` is km/h.
    Vhw,
    /// Wind speed. Letter `N` is knots. Letter `K` is km/h. Letter `M` is m/s.
    Mwv,
    /// Course and speed over ground. Knot letter `N`.
    Vtg,
}

impl SentenceFamily {
    /// Stable sentence id.
    pub const fn id(self) -> &'static str {
        match self {
            SentenceFamily::Mtw => "MTW",
            SentenceFamily::Vhw => "VHW",
            SentenceFamily::Mwv => "MWV",
            SentenceFamily::Vtg => "VTG",
        }
    }
}

impl fmt::Display for SentenceFamily {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

/// NMEA meaning of a wire letter. These names are not catalog symbols.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WireMeaning {
    /// MTW letter `C`. Celsius. Not coulomb.
    Celsius,
    /// Letter `N`. Knots. Not newton.
    Knot,
    /// Letter `K`. Kilometres per hour. Not kelvin.
    KilometrePerHour,
    /// MWV letter `M`. Metres per second. Not a catalog `m/s` row.
    MetrePerSecond,
}

impl WireMeaning {
    /// Stable name.
    pub const fn name(self) -> &'static str {
        match self {
            WireMeaning::Celsius => "celsius",
            WireMeaning::Knot => "knot",
            WireMeaning::KilometrePerHour => "kilometre-per-hour",
            WireMeaning::MetrePerSecond => "metre-per-second",
        }
    }
}

impl fmt::Display for WireMeaning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Why a wire-letter check was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LetterError {
    /// Looking this letter up as a catalog symbol collides with a
    /// different unit.
    CatalogCollision {
        letter: String,
        catalog_name: &'static str,
    },
    /// The letter is not a named NMEA wire letter for that sentence.
    UnknownLetter {
        family: SentenceFamily,
        letter: String,
    },
    /// Catalog symbol `m/s` or `km/h` is absent. This crate does not add it.
    CatalogRowAbsent { name: &'static str },
    /// A conversion was requested. This crate does not convert units.
    ConversionRefused,
}

impl fmt::Display for LetterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LetterError::CatalogCollision {
                letter,
                catalog_name,
            } => write!(
                f,
                "letter {letter} must not be looked up as catalog {catalog_name}"
            ),
            LetterError::UnknownLetter { family, letter } => {
                write!(f, "unknown {family} letter {letter}")
            }
            LetterError::CatalogRowAbsent { name } => {
                write!(f, "catalog row {name} is absent")
            }
            LetterError::ConversionRefused => write!(f, "unit conversion refused"),
        }
    }
}

impl std::error::Error for LetterError {}

/// Catalog trap name if this letter is looked up as an `exact-units`
/// symbol. `C` is coulomb. `K` is kelvin. `N` is newton.
pub fn catalog_trap(letter: &str) -> Option<&'static str> {
    match letter {
        "C" => Some("coulomb"),
        "K" => Some("kelvin"),
        "N" => Some("newton"),
        _ => None,
    }
}

/// Name the NMEA meaning of a wire letter on a sentence family.
pub fn meaning(family: SentenceFamily, letter: &str) -> Result<WireMeaning, LetterError> {
    match (family, letter) {
        (SentenceFamily::Mtw, "C") => Ok(WireMeaning::Celsius),
        (SentenceFamily::Vhw, "N") | (SentenceFamily::Mwv, "N") | (SentenceFamily::Vtg, "N") => {
            Ok(WireMeaning::Knot)
        }
        (SentenceFamily::Vhw, "K") | (SentenceFamily::Mwv, "K") => {
            Ok(WireMeaning::KilometrePerHour)
        }
        (SentenceFamily::Mwv, "M") => Ok(WireMeaning::MetrePerSecond),
        (family, letter) => Err(LetterError::UnknownLetter {
            family,
            letter: letter.to_string(),
        }),
    }
}

/// Refuse looking NMEA letters `C`, `K`, and `N` up as catalog symbols.
pub fn refuse_catalog_lookup(letter: &str) -> Result<(), LetterError> {
    if let Some(catalog_name) = catalog_trap(letter) {
        return Err(LetterError::CatalogCollision {
            letter: letter.to_string(),
            catalog_name,
        });
    }
    Ok(())
}

/// Catalog knot symbol for NMEA letter `N`. The letter itself is not
/// the catalog symbol.
pub fn catalog_symbol_for_knot_letter(letter: &str) -> Result<&'static str, LetterError> {
    refuse_catalog_lookup(letter)?;
    if letter == CATALOG_KNOT {
        return Ok(CATALOG_KNOT);
    }
    Err(LetterError::UnknownLetter {
        family: SentenceFamily::Vhw,
        letter: letter.to_string(),
    })
}

/// `km/h` is not a catalog row. This crate does not add it.
pub fn refuse_kmh_catalog_row() -> Result<(), LetterError> {
    Err(LetterError::CatalogRowAbsent { name: "km/h" })
}

/// `m/s` is not a catalog row. This crate does not add it.
pub fn refuse_ms_catalog_row() -> Result<(), LetterError> {
    Err(LetterError::CatalogRowAbsent { name: "m/s" })
}

/// Celsius is not a catalog row. This crate does not add it.
pub fn refuse_celsius_catalog_row() -> Result<(), LetterError> {
    Err(LetterError::CatalogRowAbsent { name: "Celsius" })
}

/// This crate does not convert units.
pub fn refuse_conversion() -> Result<(), LetterError> {
    Err(LetterError::ConversionRefused)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mtw_c_is_celsius_and_catalog_c_is_coulomb() {
        assert_eq!(meaning(SentenceFamily::Mtw, "C"), Ok(WireMeaning::Celsius));
        assert_eq!(catalog_trap("C"), Some("coulomb"));
        assert_eq!(
            refuse_catalog_lookup("C"),
            Err(LetterError::CatalogCollision {
                letter: "C".into(),
                catalog_name: "coulomb",
            })
        );
        assert_ne!(WireMeaning::Celsius.name(), "coulomb");
    }

    #[test]
    fn vhw_k_is_kmh_and_catalog_k_is_kelvin() {
        assert_eq!(
            meaning(SentenceFamily::Vhw, "K"),
            Ok(WireMeaning::KilometrePerHour)
        );
        assert_eq!(
            meaning(SentenceFamily::Mwv, "K"),
            Ok(WireMeaning::KilometrePerHour)
        );
        assert_eq!(catalog_trap("K"), Some("kelvin"));
        assert_eq!(
            refuse_catalog_lookup("K"),
            Err(LetterError::CatalogCollision {
                letter: "K".into(),
                catalog_name: "kelvin",
            })
        );
    }

    #[test]
    fn letter_n_is_knot_and_catalog_n_is_newton() {
        for family in [
            SentenceFamily::Vhw,
            SentenceFamily::Mwv,
            SentenceFamily::Vtg,
        ] {
            assert_eq!(meaning(family, "N"), Ok(WireMeaning::Knot));
        }
        assert_eq!(catalog_trap("N"), Some("newton"));
        assert_eq!(
            refuse_catalog_lookup("N"),
            Err(LetterError::CatalogCollision {
                letter: "N".into(),
                catalog_name: "newton",
            })
        );
        assert_eq!(CATALOG_KNOT, "kn");
        assert_ne!(CATALOG_KNOT, "N");
    }

    #[test]
    fn mwv_m_is_metres_per_second() {
        assert_eq!(
            meaning(SentenceFamily::Mwv, "M"),
            Ok(WireMeaning::MetrePerSecond)
        );
        assert_eq!(catalog_trap("M"), None);
    }

    #[test]
    fn missing_catalog_rows_are_refused() {
        assert_eq!(
            refuse_kmh_catalog_row(),
            Err(LetterError::CatalogRowAbsent { name: "km/h" })
        );
        assert_eq!(
            refuse_ms_catalog_row(),
            Err(LetterError::CatalogRowAbsent { name: "m/s" })
        );
        assert_eq!(
            refuse_celsius_catalog_row(),
            Err(LetterError::CatalogRowAbsent { name: "Celsius" })
        );
    }

    #[test]
    fn conversion_is_refused() {
        assert_eq!(refuse_conversion(), Err(LetterError::ConversionRefused));
    }

    #[test]
    fn unknown_letter_is_refused() {
        assert_eq!(
            meaning(SentenceFamily::Mtw, "F"),
            Err(LetterError::UnknownLetter {
                family: SentenceFamily::Mtw,
                letter: "F".into(),
            })
        );
        assert_eq!(
            meaning(SentenceFamily::Vhw, "C"),
            Err(LetterError::UnknownLetter {
                family: SentenceFamily::Vhw,
                letter: "C".into(),
            })
        );
    }

    #[test]
    fn catalog_kn_is_accepted_as_the_knot_symbol() {
        assert_eq!(refuse_catalog_lookup("kn"), Ok(()));
        assert_eq!(catalog_symbol_for_knot_letter("kn"), Ok("kn"));
        assert!(catalog_symbol_for_knot_letter("N").is_err());
    }
}
