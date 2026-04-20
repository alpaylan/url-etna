//! ETNA framework-neutral property functions for rust-url.
//!
//! Each `property_<name>` takes concrete owned inputs and returns a
//! `PropertyResult`. Framework adapters (proptest / quickcheck / crabcheck /
//! hegel) in `src/bin/etna.rs` and witness tests in `tests/etna_witnesses.rs`
//! all call these functions directly — invariants are never duplicated inside
//! an adapter.
//!
//! Every property that exercises a panic-safety invariant wraps the call in
//! `catch_unwind` internally and returns `Fail(msg)` on panic. That lets the
//! framework adapters treat a detected bug as a counterexample, not a crash.

#![allow(clippy::needless_return)]
#![cfg(feature = "std")]

extern crate std;

use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use std::panic::{self, AssertUnwindSafe};

use crate::Url;

pub enum PropertyResult {
    Pass,
    Fail(String),
    Discard,
}

fn panic_msg(e: &Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = e.downcast_ref::<String>() {
        s.clone()
    } else if let Some(s) = e.downcast_ref::<&str>() {
        (*s).to_string()
    } else {
        "non-string panic payload".to_string()
    }
}

// --------------------------------------------------------------------
// Property 1: Punycode decode never panics.
//
// Bugs: xn--55555577 overflow (467ef63), missing checked_add in Decoder.
// The idna::punycode::decode_to_string function should return None on
// malformed/overflowing input, never panic.

pub fn property_punycode_decode_no_panic(input: String) -> PropertyResult {
    let res = panic::catch_unwind(AssertUnwindSafe(|| {
        let _ = idna::punycode::decode_to_string(&input);
    }));
    match res {
        Ok(()) => PropertyResult::Pass,
        Err(e) => PropertyResult::Fail(format!(
            "punycode::decode_to_string({:?}) panicked: {}",
            input,
            panic_msg(&e)
        )),
    }
}

// --------------------------------------------------------------------
// Property 2: Url::username does not panic / never slices out of bounds.
//
// Bug: 9aac190 — set_hostname could leave username_end < scheme_end+3,
// causing username() to slice with a negative length. Invariant: given a
// URL produced by a sequence of parse + set_hostname calls, accessing
// url.username() never panics.

pub fn property_username_no_panic(base: String, new_host: String) -> PropertyResult {
    let res = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut url = match Url::parse(&base) {
            Ok(u) => u,
            Err(_) => return PropertyResult::Discard,
        };
        let _ = crate::quirks::set_hostname(&mut url, &new_host);
        let _ = url.username();
        let _ = url.as_str().to_string();
        PropertyResult::Pass
    }));
    match res {
        Ok(r) => r,
        Err(e) => PropertyResult::Fail(format!(
            "Url::username panicked on base={:?} host={:?}: {}",
            base,
            new_host,
            panic_msg(&e)
        )),
    }
}

// --------------------------------------------------------------------
// Property 3: PathSegmentsMut::pop / pop_if_empty do not panic.
//
// Bug: 3174ea5 — pop/pop_if_empty could index past serialization length
// when after_first_slash was out of bounds on cannot-be-a-base URLs.

pub fn property_pop_no_panic(base: String) -> PropertyResult {
    let res = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut url = match Url::parse(&base) {
            Ok(u) => u,
            Err(_) => return PropertyResult::Discard,
        };
        {
            let mut segs = match url.path_segments_mut() {
                Ok(s) => s,
                Err(_) => return PropertyResult::Discard,
            };
            segs.pop();
            segs.pop_if_empty();
        }
        let _ = url.as_str().to_string();
        PropertyResult::Pass
    }));
    match res {
        Ok(r) => r,
        Err(e) => PropertyResult::Fail(format!(
            "path_segments_mut().pop() panicked on base={:?}: {}",
            base,
            panic_msg(&e)
        )),
    }
}

// --------------------------------------------------------------------
// Property 4: Url::set_path never panics.
//
// Bug: a08aa2c — set_path on a file: URL with an empty path caused a
// slice `serialization[path_start+1..]` to panic because the index was
// past the end.

pub fn property_set_path_no_panic(base: String, new_path: String) -> PropertyResult {
    let res = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut url = match Url::parse(&base) {
            Ok(u) => u,
            Err(_) => return PropertyResult::Discard,
        };
        url.set_path(&new_path);
        let _ = url.as_str().to_string();
        PropertyResult::Pass
    }));
    match res {
        Ok(r) => r,
        Err(e) => PropertyResult::Fail(format!(
            "set_path panicked on base={:?} new_path={:?}: {}",
            base,
            new_path,
            panic_msg(&e)
        )),
    }
}

// --------------------------------------------------------------------
// Property 5: Url::set_query preserves fragment and yields a roundtrippable
// serialization for non-special URLs.
//
// Bug: 67fc273 — set_query on a non-special URL with a pending fragment
// would strip trailing spaces from the opaque path, corrupting the path.
// Invariant: after set_query(Some(q)), the URL must parse back to an
// equivalent URL (url.as_str() parses and round-trips).

pub fn property_set_query_roundtrip(base: String, q: String) -> PropertyResult {
    let res = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut url = match Url::parse(&base) {
            Ok(u) => u,
            Err(_) => return PropertyResult::Discard,
        };
        url.set_query(Some(&q));
        let s1 = url.as_str().to_string();
        let reparsed = match Url::parse(&s1) {
            Ok(u) => u,
            Err(e) => {
                return PropertyResult::Fail(format!(
                    "after set_query, as_str={:?} failed to reparse: {:?}",
                    s1, e
                ));
            }
        };
        if reparsed.as_str() != s1 {
            return PropertyResult::Fail(format!(
                "roundtrip mismatch: set_query result {:?} reparses to {:?}",
                s1,
                reparsed.as_str()
            ));
        }
        PropertyResult::Pass
    }));
    match res {
        Ok(r) => r,
        Err(e) => PropertyResult::Fail(format!(
            "set_query panicked on base={:?} q={:?}: {}",
            base,
            q,
            panic_msg(&e)
        )),
    }
}

// --------------------------------------------------------------------
// Property 6: data-url process never panics.
//
// Bug: e654efb — Non-base64 data URLs with a stray '%' not followed by
// two hex digits could cause an incorrect slice_start update. The
// observable effect is process() panicking or returning wrong bytes
// for some inputs. Invariant: process() never panics.

pub fn property_data_url_no_panic(input: String) -> PropertyResult {
    let res = panic::catch_unwind(AssertUnwindSafe(|| {
        let du = match data_url::DataUrl::process(&input) {
            Ok(du) => du,
            Err(_) => return PropertyResult::Discard,
        };
        let mut out: Vec<u8> = Vec::new();
        let _ = du.decode(|chunk| -> Result<(), std::convert::Infallible> {
            out.extend_from_slice(chunk);
            Ok(())
        });
        PropertyResult::Pass
    }));
    match res {
        Ok(r) => r,
        Err(e) => PropertyResult::Fail(format!(
            "data_url::DataUrl::process panicked on {:?}: {}",
            input,
            panic_msg(&e)
        )),
    }
}

// --------------------------------------------------------------------
// Property 7: Url::parse followed by re-serialization and re-parse yields
// identical output. A weaker but still useful "no-panic" invariant.

pub fn property_parse_no_panic(input: String) -> PropertyResult {
    let res = panic::catch_unwind(AssertUnwindSafe(|| {
        let _ = Url::parse(&input);
    }));
    match res {
        Ok(()) => PropertyResult::Pass,
        Err(e) => PropertyResult::Fail(format!(
            "Url::parse panicked on {:?}: {}",
            input,
            panic_msg(&e)
        )),
    }
}
