//! Deterministic witness tests for every ETNA variant.
//!
//! Each `witness_<name>_case_<tag>` calls `property_<name>` with concrete
//! frozen inputs. On base HEAD every witness passes. With the corresponding
//! variant patch applied, the witness fails (either via a Fail result or a
//! caught panic — property_* functions internally catch panics and return
//! Fail).

use url::etna::{
    property_data_url_decode_length_bound, property_parse_no_panic, property_pop_no_panic,
    property_set_path_no_panic, property_set_query_preserves_path, PropertyResult,
};

fn assert_pass(r: PropertyResult, label: &str) {
    match r {
        PropertyResult::Pass | PropertyResult::Discard => {}
        PropertyResult::Fail(m) => panic!("{}: {}", label, m),
    }
}

// ---- set_path on file URLs ----

#[test]
fn witness_set_path_no_panic_case_file_empty() {
    assert_pass(
        property_set_path_no_panic("file:".to_string(), "foo".to_string()),
        "witness_set_path_no_panic_case_file_empty",
    );
}

// ---- path_segments_mut pop ----

#[test]
fn witness_pop_no_panic_case_empty_path_non_special() {
    // Non-special URL parsed from "m://" has an empty path after the
    // authority. pop()/pop_if_empty() on after_first_slash past the
    // serialization length used to panic (3174ea5).
    assert_pass(
        property_pop_no_panic("m://".to_string()),
        "witness_pop_no_panic_case_empty_path_non_special",
    );
}

// ---- set_query trailing-space roundtrip ----

#[test]
fn witness_set_query_preserves_path_case_sc_space_fragment() {
    // Non-special URL whose opaque path ends with trailing spaces, followed
    // by a fragment. Clearing the query used to strip those trailing spaces
    // from the path (67fc273).
    assert_pass(
        property_set_query_preserves_path("sc:space  ?query#fragment".to_string()),
        "witness_set_query_preserves_path_case_sc_space_fragment",
    );
}

// ---- data-url stray % ----

#[test]
fn witness_data_url_decode_length_bound_case_stray_percent() {
    // Non-base64 data URL body with a stray '%' at the end. Buggy decoder
    // re-emits accumulated bytes on end-of-input, making output longer
    // than the input body (e654efb).
    assert_pass(
        property_data_url_decode_length_bound("X%".to_string()),
        "witness_data_url_decode_length_bound_case_stray_percent",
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
