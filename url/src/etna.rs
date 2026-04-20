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
// Property: PathSegmentsMut::pop / pop_if_empty do not panic.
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
// Property: on a non-special URL with a fragment, Url::set_query(None)
// preserves the opaque path.
//
// Bug: 67fc273 — clearing the query would unconditionally strip trailing
// spaces from the opaque path; the fix guards the strip with
// `if fragment.is_none()`. So the invariant holds only when a fragment
// is present (the WHATWG spec keeps the opaque path bytes intact in that
// case). URLs without a fragment are discarded to avoid flagging
// spec-conforming trailing-space stripping.

pub fn property_set_query_preserves_path(base: String) -> PropertyResult {
    let res = panic::catch_unwind(AssertUnwindSafe(|| {
        let mut url = match Url::parse(&base) {
            Ok(u) => u,
            Err(_) => return PropertyResult::Discard,
        };
        if url.fragment().is_none() {
            return PropertyResult::Discard;
        }
        let path_before = url.path().to_string();
        url.set_query(None);
        let path_after = url.path().to_string();
        if path_before != path_after {
            return PropertyResult::Fail(format!(
                "set_query(None) changed path: before={:?} after={:?} url={:?}",
                path_before,
                path_after,
                url.as_str()
            ));
        }
        PropertyResult::Pass
    }));
    match res {
        Ok(r) => r,
        Err(e) => PropertyResult::Fail(format!(
            "set_query(None) panicked on base={:?}: {}",
            base,
            panic_msg(&e)
        )),
    }
}

// --------------------------------------------------------------------
// Property: non-base64 data URL decode length is bounded by the
// post-comma body length.
//
// Bug: e654efb — stray '%' not followed by two hex digits left
// slice_start unchanged, so the end-of-input write re-emitted bytes
// that had already been written. Observable effect: decoded output
// is longer than the input body.
//
// Invariant: for "data:text/plain,<body>" (no base64, no '#'),
// decode_output.len() <= body.len(). This is a spec property for the
// non-base64 path: each input byte contributes at most one output byte.

pub fn property_data_url_decode_length_bound(body: String) -> PropertyResult {
    if body.contains('#') {
        return PropertyResult::Discard;
    }
    let input = {
        let mut s = String::from("data:text/plain,");
        s.push_str(&body);
        s
    };
    let res = panic::catch_unwind(AssertUnwindSafe(|| {
        let du = match data_url::DataUrl::process(&input) {
            Ok(du) => du,
            Err(_) => return PropertyResult::Discard,
        };
        let mut out: Vec<u8> = Vec::new();
        if du
            .decode(|chunk| -> Result<(), core::convert::Infallible> {
                out.extend_from_slice(chunk);
                Ok(())
            })
            .is_err()
        {
            return PropertyResult::Discard;
        }
        if out.len() > body.len() {
            return PropertyResult::Fail(format!(
                "decoded length {} > body length {} for body={:?} decoded={:?}",
                out.len(),
                body.len(),
                body,
                out
            ));
        }
        PropertyResult::Pass
    }));
    match res {
        Ok(r) => r,
        Err(e) => PropertyResult::Fail(format!(
            "data_url decode panicked on body={:?}: {}",
            body,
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
