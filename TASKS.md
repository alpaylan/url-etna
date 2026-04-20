# url — ETNA Tasks

Total tasks: 16

ETNA tasks are **mutation/property/witness triplets**. Each row below is one runnable task. The `<PropertyKey>` token in the command column uses the PascalCase key recognised by `url/src/bin/etna.rs`; passing `All` runs every property for the named framework in a single invocation.

## Property keys

| Property | PropertyKey |
|----------|-------------|
| `property_set_path_no_panic` | `SetPathNoPanic` |
| `property_pop_no_panic` | `PopNoPanic` |
| `property_set_query_preserves_path` | `SetQueryPreservesPath` |
| `property_data_url_decode_length_bound` | `DataUrlDecodeLengthBound` |

## Task Index

| Task | Variant | Framework | Property | Witness | Command |
|------|---------|-----------|----------|---------|---------|
| 001 | `set_path_file_panic_a08aa2c_1` | proptest | `property_set_path_no_panic` | `witness_set_path_no_panic_case_file_empty` | `cargo run --release --bin etna -- proptest SetPathNoPanic` |
| 002 | `set_path_file_panic_a08aa2c_1` | quickcheck | `property_set_path_no_panic` | `witness_set_path_no_panic_case_file_empty` | `cargo run --release --bin etna -- quickcheck SetPathNoPanic` |
| 003 | `set_path_file_panic_a08aa2c_1` | crabcheck | `property_set_path_no_panic` | `witness_set_path_no_panic_case_file_empty` | `cargo run --release --bin etna -- crabcheck SetPathNoPanic` |
| 004 | `set_path_file_panic_a08aa2c_1` | hegel | `property_set_path_no_panic` | `witness_set_path_no_panic_case_file_empty` | `cargo run --release --bin etna -- hegel SetPathNoPanic` |
| 005 | `pop_empty_path_panic_3174ea5_1` | proptest | `property_pop_no_panic` | `witness_pop_no_panic_case_empty_path_non_special` | `cargo run --release --bin etna -- proptest PopNoPanic` |
| 006 | `pop_empty_path_panic_3174ea5_1` | quickcheck | `property_pop_no_panic` | `witness_pop_no_panic_case_empty_path_non_special` | `cargo run --release --bin etna -- quickcheck PopNoPanic` |
| 007 | `pop_empty_path_panic_3174ea5_1` | crabcheck | `property_pop_no_panic` | `witness_pop_no_panic_case_empty_path_non_special` | `cargo run --release --bin etna -- crabcheck PopNoPanic` |
| 008 | `pop_empty_path_panic_3174ea5_1` | hegel | `property_pop_no_panic` | `witness_pop_no_panic_case_empty_path_non_special` | `cargo run --release --bin etna -- hegel PopNoPanic` |
| 009 | `search_setter_trailing_space_67fc273_1` | proptest | `property_set_query_preserves_path` | `witness_set_query_preserves_path_case_sc_space_fragment` | `cargo run --release --bin etna -- proptest SetQueryPreservesPath` |
| 010 | `search_setter_trailing_space_67fc273_1` | quickcheck | `property_set_query_preserves_path` | `witness_set_query_preserves_path_case_sc_space_fragment` | `cargo run --release --bin etna -- quickcheck SetQueryPreservesPath` |
| 011 | `search_setter_trailing_space_67fc273_1` | crabcheck | `property_set_query_preserves_path` | `witness_set_query_preserves_path_case_sc_space_fragment` | `cargo run --release --bin etna -- crabcheck SetQueryPreservesPath` |
| 012 | `search_setter_trailing_space_67fc273_1` | hegel | `property_set_query_preserves_path` | `witness_set_query_preserves_path_case_sc_space_fragment` | `cargo run --release --bin etna -- hegel SetQueryPreservesPath` |
| 013 | `data_url_slice_start_e654efb_1` | proptest | `property_data_url_decode_length_bound` | `witness_data_url_decode_length_bound_case_stray_percent` | `cargo run --release --bin etna -- proptest DataUrlDecodeLengthBound` |
| 014 | `data_url_slice_start_e654efb_1` | quickcheck | `property_data_url_decode_length_bound` | `witness_data_url_decode_length_bound_case_stray_percent` | `cargo run --release --bin etna -- quickcheck DataUrlDecodeLengthBound` |
| 015 | `data_url_slice_start_e654efb_1` | crabcheck | `property_data_url_decode_length_bound` | `witness_data_url_decode_length_bound_case_stray_percent` | `cargo run --release --bin etna -- crabcheck DataUrlDecodeLengthBound` |
| 016 | `data_url_slice_start_e654efb_1` | hegel | `property_data_url_decode_length_bound` | `witness_data_url_decode_length_bound_case_stray_percent` | `cargo run --release --bin etna -- hegel DataUrlDecodeLengthBound` |

## Witness catalog

Each witness is a deterministic concrete test. Base build: passes. Variant-active build: fails. Witnesses live in `url/tests/etna_witnesses.rs`.

| Witness | Property | Detects | Input shape |
|---------|----------|---------|-------------|
| `witness_set_path_no_panic_case_file_empty` | `property_set_path_no_panic` | `set_path_file_panic_a08aa2c_1` | `base = "file:"`, `new_path = "foo"` — `file:` parses to a URL whose serialization length equals `path_start`, so the buggy drive-letter slice goes one past the end of the string. |
| `witness_pop_no_panic_case_empty_path_non_special` | `property_pop_no_panic` | `pop_empty_path_panic_3174ea5_1` | `base = "m://"` — non-special URL with an empty authority path; `after_first_slash == serialization.len()` so the buggy pop/pop_if_empty hits the debug panic in `String::truncate`. |
| `witness_set_query_preserves_path_case_sc_space_fragment` | `property_set_query_preserves_path` | `search_setter_trailing_space_67fc273_1` | `base = "sc:space  ?query#fragment"` — non-special URL with trailing spaces on the opaque path *and* a fragment; unguarded strip changes `space  ` to `space`. |
| `witness_data_url_decode_length_bound_case_stray_percent` | `property_data_url_decode_length_bound` | `data_url_slice_start_e654efb_1` | `body = "X%"` embedded in `data:text/plain,X%`; stray `%` delays the slice_start advance so the end-of-input flush re-emits `"X"`, producing 3 bytes of output from a 2-byte body. |
