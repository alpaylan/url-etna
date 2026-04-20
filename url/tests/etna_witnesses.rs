//! Deterministic witness tests for every ETNA variant.
//!
//! Each `witness_<name>_case_<tag>` calls `property_<name>` with concrete
//! frozen inputs. On base HEAD every witness passes. With the corresponding
//! variant patch applied, the witness fails (either via a Fail result or a
//! caught panic — property_* functions internally catch panics and return
//! Fail).

use url::etna::{
    property_data_url_no_panic, property_parse_no_panic, property_pop_no_panic,
    property_punycode_decode_no_panic, property_set_path_no_panic,
    property_set_query_roundtrip, property_username_no_panic, PropertyResult,
};

fn assert_pass(r: PropertyResult, label: &str) {
    match r {
        PropertyResult::Pass | PropertyResult::Discard => {}
        PropertyResult::Fail(m) => panic!("{}: {}", label, m),
    }
}

// ---- punycode decode ----

#[test]
fn witness_punycode_decode_no_panic_case_xn_55555577() {
    assert_pass(
        property_punycode_decode_no_panic("55555577".to_string()),
        "witness_punycode_decode_no_panic_case_xn_55555577",
    );
}

#[test]
fn witness_punycode_decode_no_panic_case_long_digits() {
    assert_pass(
        property_punycode_decode_no_panic("9999999999999999999".to_string()),
        "witness_punycode_decode_no_panic_case_long_digits",
    );
}

// ---- set_path on file URLs ----

#[test]
fn witness_set_path_no_panic_case_file_empty() {
    assert_pass(
        property_set_path_no_panic("file:".to_string(), "foo".to_string()),
        "witness_set_path_no_panic_case_file_empty",
    );
}

// ---- username OOB ----

#[test]
fn witness_username_no_panic_case_hostname_rewrite() {
    assert_pass(
        property_username_no_panic(
            "arhttpsps:/.//eom/dae.com/\\\\t\\:".to_string(),
            "//eom/datcom/\\\\t\\://eom/data.cs".to_string(),
        ),
        "witness_username_no_panic_case_hostname_rewrite",
    );
}

// ---- path_segments_mut pop ----

#[test]
fn witness_pop_no_panic_case_cannot_be_base() {
    // A cannot-be-a-base URL. pop()/pop_if_empty() on a URL whose path
    // index is past the serialization length used to panic (3174ea5).
    assert_pass(
        property_pop_no_panic("data:".to_string()),
        "witness_pop_no_panic_case_cannot_be_base",
    );
}

// ---- set_query trailing-space roundtrip ----

#[test]
fn witness_set_query_roundtrip_case_non_special() {
    // Non-special URL with an opaque path ending in spaces. set_query with
    // a fragment pending used to strip those trailing spaces, breaking the
    // roundtrip.
    assert_pass(
        property_set_query_roundtrip("non-special:opaque ".to_string(), "q".to_string()),
        "witness_set_query_roundtrip_case_non_special",
    );
}

// ---- data-url stray % ----

#[test]
fn witness_data_url_no_panic_case_stray_percent() {
    // Non-base64 data URL with a '%' not followed by two hex digits.
    assert_pass(
        property_data_url_no_panic("data:text/plain,hello%ZZworld".to_string()),
        "witness_data_url_no_panic_case_stray_percent",
    );
}

// ---- generic parse no-panic (regression smoke) ----

#[test]
fn witness_parse_no_panic_case_ipv6_empty() {
    assert_pass(
        property_parse_no_panic("http://[]".to_string()),
        "witness_parse_no_panic_case_ipv6_empty",
    );
}
