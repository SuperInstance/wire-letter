use wire_letter::{
    catalog_symbol_for_knot_letter, catalog_trap, meaning, refuse_catalog_lookup,
    refuse_celsius_catalog_row, refuse_conversion, refuse_kmh_catalog_row, refuse_ms_catalog_row,
    LetterError, SentenceFamily, WireMeaning, CATALOG_C, CATALOG_K, CATALOG_KNOT, CATALOG_N,
};

/// Rematch of published `exact-units` 0.1.2 `src/unit.rs`: `C` coulomb,
/// `K` kelvin, `N` newton, `kn` knot. No `m/s`, `km/h`, or Celsius row.
#[test]
fn catalog_traps_match_exact_units_0_1_2() {
    assert_eq!(CATALOG_C, "C");
    assert_eq!(CATALOG_K, "K");
    assert_eq!(CATALOG_N, "N");
    assert_eq!(CATALOG_KNOT, "kn");
    assert_eq!(catalog_trap("C"), Some("coulomb"));
    assert_eq!(catalog_trap("K"), Some("kelvin"));
    assert_eq!(catalog_trap("N"), Some("newton"));
    assert_eq!(catalog_trap("kn"), None);
}

/// Published `nmea-mtw` 0.1.0 stores letter `C` as Celsius on `temp_c_e1`.
#[test]
fn mtw_letter_c_must_not_become_coulomb() {
    assert_eq!(meaning(SentenceFamily::Mtw, "C"), Ok(WireMeaning::Celsius));
    assert_ne!(meaning(SentenceFamily::Mtw, "C").unwrap().name(), "coulomb");
    match refuse_catalog_lookup("C") {
        Err(LetterError::CatalogCollision {
            letter,
            catalog_name,
        }) => {
            assert_eq!(letter, "C");
            assert_eq!(catalog_name, "coulomb");
        }
        other => panic!("expected CatalogCollision for C, got {other:?}"),
    }
}

/// Published `nmea-vhw` 0.1.0 stores knot letter `N` and km/h letter `K`.
#[test]
fn vhw_letter_k_must_not_become_kelvin() {
    assert_eq!(
        meaning(SentenceFamily::Vhw, "K"),
        Ok(WireMeaning::KilometrePerHour)
    );
    match refuse_catalog_lookup("K") {
        Err(LetterError::CatalogCollision {
            letter,
            catalog_name,
        }) => {
            assert_eq!(letter, "K");
            assert_eq!(catalog_name, "kelvin");
        }
        other => panic!("expected CatalogCollision for K, got {other:?}"),
    }
}

#[test]
fn mwv_letter_k_must_not_become_kelvin() {
    assert_eq!(
        meaning(SentenceFamily::Mwv, "K"),
        Ok(WireMeaning::KilometrePerHour)
    );
    assert!(refuse_catalog_lookup("K").is_err());
}

#[test]
fn letter_n_must_not_become_newton() {
    for family in [
        SentenceFamily::Vhw,
        SentenceFamily::Mwv,
        SentenceFamily::Vtg,
    ] {
        assert_eq!(meaning(family, "N"), Ok(WireMeaning::Knot));
        assert_ne!(meaning(family, "N").unwrap().name(), "newton");
    }
    match refuse_catalog_lookup("N") {
        Err(LetterError::CatalogCollision {
            letter,
            catalog_name,
        }) => {
            assert_eq!(letter, "N");
            assert_eq!(catalog_name, "newton");
        }
        other => panic!("expected CatalogCollision for N, got {other:?}"),
    }
}

#[test]
fn catalog_knot_symbol_is_kn_not_n() {
    assert_eq!(catalog_symbol_for_knot_letter("kn"), Ok("kn"));
    assert!(catalog_symbol_for_knot_letter("N").is_err());
    assert_ne!(CATALOG_KNOT, CATALOG_N);
}

#[test]
fn mwv_letter_m_is_metres_per_second_and_m_per_s_row_is_absent() {
    assert_eq!(
        meaning(SentenceFamily::Mwv, "M"),
        Ok(WireMeaning::MetrePerSecond)
    );
    assert_eq!(
        refuse_ms_catalog_row(),
        Err(LetterError::CatalogRowAbsent { name: "m/s" })
    );
}

#[test]
fn kmh_and_celsius_catalog_rows_are_absent() {
    assert_eq!(
        refuse_kmh_catalog_row(),
        Err(LetterError::CatalogRowAbsent { name: "km/h" })
    );
    assert_eq!(
        refuse_celsius_catalog_row(),
        Err(LetterError::CatalogRowAbsent { name: "Celsius" })
    );
}

#[test]
fn this_crate_does_not_convert_units() {
    assert_eq!(refuse_conversion(), Err(LetterError::ConversionRefused));
}

#[test]
fn lowercase_letters_are_not_the_wire_letters() {
    assert_eq!(
        meaning(SentenceFamily::Mtw, "c"),
        Err(LetterError::UnknownLetter {
            family: SentenceFamily::Mtw,
            letter: "c".into(),
        })
    );
    assert_eq!(refuse_catalog_lookup("c"), Ok(()));
    assert_eq!(catalog_trap("c"), None);
}

#[test]
fn vhw_does_not_accept_mtw_celsius_letter() {
    assert_eq!(
        meaning(SentenceFamily::Vhw, "C"),
        Err(LetterError::UnknownLetter {
            family: SentenceFamily::Vhw,
            letter: "C".into(),
        })
    );
}
