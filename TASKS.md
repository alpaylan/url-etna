# url — ETNA Tasks

Total tasks: 16

## Task Index

| Task | Variant | Framework | Property | Witness |
|------|---------|-----------|----------|---------|
| 001 | `data_url_slice_start_e654efb_1` | proptest | `DataUrlDecodeLengthBound` | `witness_data_url_decode_length_bound_case_stray_percent` |
| 002 | `data_url_slice_start_e654efb_1` | quickcheck | `DataUrlDecodeLengthBound` | `witness_data_url_decode_length_bound_case_stray_percent` |
| 003 | `data_url_slice_start_e654efb_1` | crabcheck | `DataUrlDecodeLengthBound` | `witness_data_url_decode_length_bound_case_stray_percent` |
| 004 | `data_url_slice_start_e654efb_1` | hegel | `DataUrlDecodeLengthBound` | `witness_data_url_decode_length_bound_case_stray_percent` |
| 005 | `pop_empty_path_panic_3174ea5_1` | proptest | `PopNoPanic` | `witness_pop_no_panic_case_empty_path_non_special` |
| 006 | `pop_empty_path_panic_3174ea5_1` | quickcheck | `PopNoPanic` | `witness_pop_no_panic_case_empty_path_non_special` |
| 007 | `pop_empty_path_panic_3174ea5_1` | crabcheck | `PopNoPanic` | `witness_pop_no_panic_case_empty_path_non_special` |
| 008 | `pop_empty_path_panic_3174ea5_1` | hegel | `PopNoPanic` | `witness_pop_no_panic_case_empty_path_non_special` |
| 009 | `search_setter_trailing_space_67fc273_1` | proptest | `SetQueryPreservesPath` | `witness_set_query_preserves_path_case_sc_space_fragment` |
| 010 | `search_setter_trailing_space_67fc273_1` | quickcheck | `SetQueryPreservesPath` | `witness_set_query_preserves_path_case_sc_space_fragment` |
| 011 | `search_setter_trailing_space_67fc273_1` | crabcheck | `SetQueryPreservesPath` | `witness_set_query_preserves_path_case_sc_space_fragment` |
| 012 | `search_setter_trailing_space_67fc273_1` | hegel | `SetQueryPreservesPath` | `witness_set_query_preserves_path_case_sc_space_fragment` |
| 013 | `set_path_file_panic_a08aa2c_1` | proptest | `SetPathNoPanic` | `witness_set_path_no_panic_case_file_empty` |
| 014 | `set_path_file_panic_a08aa2c_1` | quickcheck | `SetPathNoPanic` | `witness_set_path_no_panic_case_file_empty` |
| 015 | `set_path_file_panic_a08aa2c_1` | crabcheck | `SetPathNoPanic` | `witness_set_path_no_panic_case_file_empty` |
| 016 | `set_path_file_panic_a08aa2c_1` | hegel | `SetPathNoPanic` | `witness_set_path_no_panic_case_file_empty` |

## Witness Catalog

- `witness_data_url_decode_length_bound_case_stray_percent` — base passes, variant fails
- `witness_pop_no_panic_case_empty_path_non_special` — base passes, variant fails
- `witness_set_query_preserves_path_case_sc_space_fragment` — base passes, variant fails
- `witness_set_path_no_panic_case_file_empty` — base passes, variant fails
