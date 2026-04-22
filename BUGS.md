# url — Injected Bugs

Total mutations: 4

## Bug Index

| # | Variant | Name | Location | Injection | Fix Commit |
|---|---------|------|----------|-----------|------------|
| 1 | `data_url_slice_start_e654efb_1` | `data_url_slice_start` | `data-url/src/lib.rs` | `patch` | `e654efb9c19732f680f14db43a673a726b834f42` |
| 2 | `pop_empty_path_panic_3174ea5_1` | `pop_empty_path_panic` | `url/src/path_segments.rs` | `patch` | `3174ea50f822eb63797776d7be1ae4418163c724` |
| 3 | `search_setter_trailing_space_67fc273_1` | `search_setter_trailing_space` | `url/src/lib.rs` | `patch` | `67fc2730b6585ea60f7da6987459c554775967af` |
| 4 | `set_path_file_panic_a08aa2c_1` | `set_path_file_panic` | `url/src/parser.rs` | `patch` | `a08aa2cd10a67d9922ecd4fa96584cfc97820e87` |

## Property Mapping

| Variant | Property | Witness(es) |
|---------|----------|-------------|
| `data_url_slice_start_e654efb_1` | `DataUrlDecodeLengthBound` | `witness_data_url_decode_length_bound_case_stray_percent` |
| `pop_empty_path_panic_3174ea5_1` | `PopNoPanic` | `witness_pop_no_panic_case_empty_path_non_special` |
| `search_setter_trailing_space_67fc273_1` | `SetQueryPreservesPath` | `witness_set_query_preserves_path_case_sc_space_fragment` |
| `set_path_file_panic_a08aa2c_1` | `SetPathNoPanic` | `witness_set_path_no_panic_case_file_empty` |

## Framework Coverage

| Property | proptest | quickcheck | crabcheck | hegel |
|----------|---------:|-----------:|----------:|------:|
| `DataUrlDecodeLengthBound` | ✓ | ✓ | ✓ | ✓ |
| `PopNoPanic` | ✓ | ✓ | ✓ | ✓ |
| `SetQueryPreservesPath` | ✓ | ✓ | ✓ | ✓ |
| `SetPathNoPanic` | ✓ | ✓ | ✓ | ✓ |

## Bug Details

### 1. data_url_slice_start

- **Variant**: `data_url_slice_start_e654efb_1`
- **Location**: `data-url/src/lib.rs`
- **Property**: `DataUrlDecodeLengthBound`
- **Witness(es)**:
  - `witness_data_url_decode_length_bound_case_stray_percent`
- **Source**: data-url: advance slice_start on percent-decode writes
  > `decode_with_fragment` did not advance `slice_start` after calling `write_bytes(&bytes[slice_start..i])`, so the end-of-input flush re-emitted every already-written byte. With a body ending in a stray `%`, the decoded output grew larger than the input body.
- **Fix commit**: `e654efb9c19732f680f14db43a673a726b834f42` — data-url: advance slice_start on percent-decode writes
- **Invariant violated**: For a non-base64 data URL `data:text/plain,<body>` whose body contains no `#`, the decoded output is at most `body.len()` bytes long (each input byte contributes at most one output byte).
- **How the mutation triggers**: The buggy code removes the `slice_start = i;` assignment after `write_bytes(&bytes[slice_start..i])`, so `slice_start` stays at the beginning of the already-written range. When the end-of-input flush then emits `bytes[slice_start..]`, it re-emits every byte that was already written once per flush. With a body ending in a stray `%` (not followed by two hex digits), the decoded output becomes longer than the input body. The fix re-adds the `slice_start = i;` advance.

### 2. pop_empty_path_panic

- **Variant**: `pop_empty_path_panic_3174ea5_1`
- **Location**: `url/src/path_segments.rs`
- **Property**: `PopNoPanic`
- **Witness(es)**:
  - `witness_pop_no_panic_case_empty_path_non_special`
- **Source**: Fix pop()/pop_if_empty() panic on empty path
  > `PathSegmentsMut::pop` and `pop_if_empty` lacked an `after_first_slash >= serialization.len()` early-return, so on a non-special URL like `m://` (with an empty path after the authority) the subsequent truncate panicked on a debug-build string-boundary check.
- **Fix commit**: `3174ea50f822eb63797776d7be1ae4418163c724` — Fix pop()/pop_if_empty() panic on empty path
- **Invariant violated**: Calling `path_segments_mut().pop()` and `pop_if_empty()` on any URL that yields a `PathSegmentsMut` never panics.
- **How the mutation triggers**: The buggy code removes the `after_first_slash >= serialization.len()` early-returns from both `pop` and `pop_if_empty`. On a non-special URL like `m://` the path after the authority is empty — `after_first_slash` points exactly at `serialization.len()`. The subsequent slice `self.url.serialization[self.after_first_slash..]` is itself a valid empty slice, but the following `.pop()` (in `pop_if_empty`) or `rfind('/')`-then-truncate dance corrupts state; in debug builds the boundary check in `String::truncate` catches this and panics. The fix reinstates the length guard.

### 3. search_setter_trailing_space

- **Variant**: `search_setter_trailing_space_67fc273_1`
- **Location**: `url/src/lib.rs`
- **Property**: `SetQueryPreservesPath`
- **Witness(es)**:
  - `witness_set_query_preserves_path_case_sc_space_fragment`
- **Source**: url: guard opaque-path space-strip behind missing-fragment check
  > `Url::set_query(None)` unconditionally called `strip_trailing_spaces_from_opaque_path()` after clearing the query. On URLs that have a fragment, the WHATWG spec requires trailing spaces on the opaque path to be preserved; the fix guards the strip with `if fragment.is_none()`.
- **Fix commit**: `67fc2730b6585ea60f7da6987459c554775967af` — url: guard opaque-path space-strip behind missing-fragment check
- **Invariant violated**: On a URL that has a fragment, `set_query(None)` leaves the path byte-for-byte unchanged.
- **How the mutation triggers**: The buggy code unconditionally calls `strip_trailing_spaces_from_opaque_path()` after clearing the query, regardless of whether a fragment is present. On a non-special URL like `sc:space  ?query#fragment` (opaque path `space  ` with two trailing spaces, plus a fragment), clearing the query strips the trailing spaces from the path — even though the WHATWG spec requires them to be preserved when a fragment is present. The fix re-guards the strip with `if fragment.is_none()`. The property discards URLs without a fragment to avoid flagging the spec-conforming strip path.

### 4. set_path_file_panic

- **Variant**: `set_path_file_panic_a08aa2c_1`
- **Location**: `url/src/parser.rs`
- **Property**: `SetPathNoPanic`
- **Witness(es)**:
  - `witness_set_path_no_panic_case_file_empty`
- **Source**: Fix panic in set_path for file URLs with empty path
  > `Parser::parse_path` sliced `serialization[path_start + 1..]` into `is_normalized_windows_drive_letter` without first checking that the serialization extends past `path_start`. On a `file:` URL whose serialization ends exactly at `path_start`, `set_path` would panic with an out-of-bounds string index.
- **Fix commit**: `a08aa2cd10a67d9922ecd4fa96584cfc97820e87` — Fix panic in set_path for file URLs with empty path
- **Invariant violated**: `Url::parse(&base).and_then(|mut u| { u.set_path(&p); Ok(u.as_str().to_string()) })` never panics for arbitrary `base` / `p` pairs.
- **How the mutation triggers**: The buggy path removes the `serialization.len() > path_start` guard before slicing `serialization[path_start + 1..]` into `is_normalized_windows_drive_letter`. For a `file:` URL with no existing path, the serialization at this point is exactly `path_start` bytes long; `set_path("foo")` first truncates to `path_start` and then the drive-letter slice starts *one past* the end of the string, triggering a string-index panic. The fix reintroduces the length guard.
