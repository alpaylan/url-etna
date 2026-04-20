# url — Injected Bugs

Total mutations: 4

## Bug Index

| # | Name | Variant | File | Injection | Fix Commit |
|---|------|---------|------|-----------|------------|
| 1 | `set_path_file_panic` | `set_path_file_panic_a08aa2c_1` | `patches/set_path_file_panic_a08aa2c_1.patch` | `patch` | `a08aa2c7bc9fb8a05517f4ed74d5e586069b97a9` |
| 2 | `pop_empty_path_panic` | `pop_empty_path_panic_3174ea5_1` | `patches/pop_empty_path_panic_3174ea5_1.patch` | `patch` | `3174ea50f822eb63797776d7be1ae4418163c724` |
| 3 | `search_setter_trailing_space` | `search_setter_trailing_space_67fc273_1` | `patches/search_setter_trailing_space_67fc273_1.patch` | `patch` | `67fc2730b6585ea60f7da6987459c554775967af` |
| 4 | `data_url_slice_start` | `data_url_slice_start_e654efb_1` | `patches/data_url_slice_start_e654efb_1.patch` | `patch` | `e654efb9c19732f680f14db43a673a726b834f42` |

## Property Mapping

| Variant | Property | Witness(es) |
|---------|----------|-------------|
| `set_path_file_panic_a08aa2c_1` | `property_set_path_no_panic` | `witness_set_path_no_panic_case_file_empty` |
| `pop_empty_path_panic_3174ea5_1` | `property_pop_no_panic` | `witness_pop_no_panic_case_empty_path_non_special` |
| `search_setter_trailing_space_67fc273_1` | `property_set_query_preserves_path` | `witness_set_query_preserves_path_case_sc_space_fragment` |
| `data_url_slice_start_e654efb_1` | `property_data_url_decode_length_bound` | `witness_data_url_decode_length_bound_case_stray_percent` |

## Framework Coverage

| Property | proptest | quickcheck | crabcheck | hegel |
|----------|---------:|-----------:|----------:|------:|
| `property_set_path_no_panic` | OK | OK | OK | OK |
| `property_pop_no_panic` | OK | OK | OK | OK |
| `property_set_query_preserves_path` | OK | OK | OK | OK |
| `property_data_url_decode_length_bound` | OK | OK | OK | OK |

## Bug Details

### 1. set_path_file_panic (a08aa2c_1)
- **Variant**: `set_path_file_panic_a08aa2c_1`
- **Location**: `url/src/parser.rs`, file-URL branch of `Parser::parse_path`
- **Property**: `property_set_path_no_panic`
- **Witness**: `witness_set_path_no_panic_case_file_empty`
- **Fix commit**: `a08aa2c7bc9fb8a05517f4ed74d5e586069b97a9` — "Fix panic in set_path for file URLs with empty path"
- **Invariant violated**: `Url::parse(&base).and_then(|mut u| { u.set_path(&p); Ok(u.as_str().to_string()) })` never panics for arbitrary `base` / `p` pairs.
- **How the mutation triggers**: The buggy path removes the `serialization.len() > path_start` guard before slicing `serialization[path_start + 1..]` into `is_normalized_windows_drive_letter`. For a `file:` URL with no existing path, the serialization at this point is exactly `path_start` bytes long; `set_path("foo")` first truncates to `path_start` and then the drive-letter slice starts *one past* the end of the string, triggering a string-index panic. The fix reintroduces the length guard.

### 2. pop_empty_path_panic (3174ea5_1)
- **Variant**: `pop_empty_path_panic_3174ea5_1`
- **Location**: `url/src/path_segments.rs`, `PathSegmentsMut::pop` and `PathSegmentsMut::pop_if_empty`
- **Property**: `property_pop_no_panic`
- **Witness**: `witness_pop_no_panic_case_empty_path_non_special`
- **Fix commit**: `3174ea50f822eb63797776d7be1ae4418163c724` — "Fix pop()/pop_if_empty() panic on empty path"
- **Invariant violated**: Calling `path_segments_mut().pop()` and `pop_if_empty()` on any URL that yields a `PathSegmentsMut` never panics.
- **How the mutation triggers**: The buggy code removes the `after_first_slash >= serialization.len()` early-returns from both `pop` and `pop_if_empty`. On a non-special URL like `m://` the path after the authority is empty — `after_first_slash` points exactly at `serialization.len()`. The subsequent slice `self.url.serialization[self.after_first_slash..]` is itself a valid empty slice, but the following `.pop()` (in `pop_if_empty`) or `rfind('/')`-then-truncate dance corrupts state; in debug builds the boundary check in `String::truncate` catches this and panics. The fix reinstates the length guard.

### 3. search_setter_trailing_space (67fc273_1)
- **Variant**: `search_setter_trailing_space_67fc273_1`
- **Location**: `url/src/lib.rs`, `Url::set_query(None)` branch
- **Property**: `property_set_query_preserves_path`
- **Witness**: `witness_set_query_preserves_path_case_sc_space_fragment`
- **Fix commit**: `67fc2730b6585ea60f7da6987459c554775967af` — "url: guard opaque-path space-strip behind missing-fragment check"
- **Invariant violated**: On a URL that has a fragment, `set_query(None)` leaves the path byte-for-byte unchanged.
- **How the mutation triggers**: The buggy code unconditionally calls `strip_trailing_spaces_from_opaque_path()` after clearing the query, regardless of whether a fragment is present. On a non-special URL like `sc:space  ?query#fragment` (opaque path `space  ` with two trailing spaces, plus a fragment), clearing the query strips the trailing spaces from the path — even though the WHATWG spec requires them to be preserved when a fragment is present. The fix re-guards the strip with `if fragment.is_none()`. The property discards URLs without a fragment to avoid flagging the spec-conforming strip path.

### 4. data_url_slice_start (e654efb_1)
- **Variant**: `data_url_slice_start_e654efb_1`
- **Location**: `data-url/src/lib.rs`, `decode_with_fragment` non-base64 branch
- **Property**: `property_data_url_decode_length_bound`
- **Witness**: `witness_data_url_decode_length_bound_case_stray_percent`
- **Fix commit**: `e654efb9c19732f680f14db43a673a726b834f42` — "data-url: advance slice_start on percent-decode writes"
- **Invariant violated**: For a non-base64 data URL `data:text/plain,<body>` whose body contains no `#`, the decoded output is at most `body.len()` bytes long (each input byte contributes at most one output byte).
- **How the mutation triggers**: The buggy code removes the `slice_start = i;` assignment after `write_bytes(&bytes[slice_start..i])`, so `slice_start` stays at the beginning of the already-written range. When the end-of-input flush then emits `bytes[slice_start..]`, it re-emits every byte that was already written once per flush. With a body ending in a stray `%` (not followed by two hex digits), the decoded output becomes longer than the input body. The fix re-adds the `slice_start = i;` advance.
