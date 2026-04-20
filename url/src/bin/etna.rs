// ETNA workload runner for rust-url.
//
// Usage: cargo run --release --bin etna -- <tool> <property>
//   tool:     etna | proptest | quickcheck | crabcheck | hegel
//   property: SetPathNoPanic | PopNoPanic | SetQueryPreservesPath |
//             DataUrlDecodeLengthBound | All
//
// Every invocation prints exactly one JSON line to stdout and exits 0
// (except argv parsing, which exits 2).

use crabcheck::quickcheck as crabcheck_qc;
use crabcheck::quickcheck::Arbitrary as CcArbitrary;
use hegel::{generators as hgen, HealthCheck, Hegel, Settings as HegelSettings, TestCase};
use proptest::prelude::*;
use proptest::test_runner::{Config as ProptestConfig, TestCaseError, TestError, TestRunner};
use quickcheck::{Arbitrary as QcArbitrary, Gen, QuickCheck, ResultStatus, TestResult};
use rand::Rng;
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use url::etna::{
    property_data_url_decode_length_bound, property_pop_no_panic, property_set_path_no_panic,
    property_set_query_preserves_path, PropertyResult,
};

#[derive(Default, Clone, Copy)]
struct Metrics {
    inputs: u64,
    elapsed_us: u128,
}

impl Metrics {
    fn combine(self, other: Metrics) -> Metrics {
        Metrics {
            inputs: self.inputs + other.inputs,
            elapsed_us: self.elapsed_us + other.elapsed_us,
        }
    }
}

type Outcome = (Result<(), String>, Metrics);

fn to_err(r: PropertyResult) -> Result<(), String> {
    match r {
        PropertyResult::Pass | PropertyResult::Discard => Ok(()),
        PropertyResult::Fail(m) => Err(m),
    }
}

const ALL_PROPERTIES: &[&str] = &[
    "SetPathNoPanic",
    "PopNoPanic",
    "SetQueryPreservesPath",
    "DataUrlDecodeLengthBound",
];

fn cases_budget() -> u64 {
    std::env::var("ETNA_CASES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(u64::MAX)
}

fn run_all<F: FnMut(&str) -> Outcome>(mut f: F) -> Outcome {
    let mut total = Metrics::default();
    for p in ALL_PROPERTIES {
        let (r, m) = f(p);
        total = total.combine(m);
        if let Err(e) = r {
            return (Err(e), total);
        }
    }
    (Ok(()), total)
}

// ---------- Canonical witness inputs (deterministic replay) ----------

fn canonical_set_path_base() -> String {
    "file:".to_string()
}

fn canonical_set_path_new() -> String {
    "foo".to_string()
}

fn canonical_pop_base() -> String {
    "m://".to_string()
}

fn canonical_set_query_base() -> String {
    "sc:space  ?query#fragment".to_string()
}

fn canonical_data_url_body() -> String {
    "X%".to_string()
}

fn check_set_path_no_panic() -> Result<(), String> {
    to_err(property_set_path_no_panic(
        canonical_set_path_base(),
        canonical_set_path_new(),
    ))
}

fn check_pop_no_panic() -> Result<(), String> {
    to_err(property_pop_no_panic(canonical_pop_base()))
}

fn check_set_query_preserves_path() -> Result<(), String> {
    to_err(property_set_query_preserves_path(canonical_set_query_base()))
}

fn check_data_url_decode_length_bound() -> Result<(), String> {
    to_err(property_data_url_decode_length_bound(
        canonical_data_url_body(),
    ))
}

// ---------- etna (deterministic witness replay) ----------

fn run_etna_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_etna_property);
    }
    let t0 = Instant::now();
    let result = match property {
        "SetPathNoPanic" => check_set_path_no_panic(),
        "PopNoPanic" => check_pop_no_panic(),
        "SetQueryPreservesPath" => check_set_query_preserves_path(),
        "DataUrlDecodeLengthBound" => check_data_url_decode_length_bound(),
        _ => {
            return (
                Err(format!("Unknown property for etna: {property}")),
                Metrics::default(),
            );
        }
    };
    (
        result,
        Metrics {
            inputs: 1,
            elapsed_us: t0.elapsed().as_micros(),
        },
    )
}

// ---------- Shared generators (qc + cc + hegel + proptest) ----------
//
// Four newtype wrappers around `String`, each biased for one bug family:
//
//  * `UrlBaseFile`        — file:/file:/// URLs with varying path shapes,
//                           empty paths, Windows-drive-letter patterns.
//                           Biased to trigger `set_path` on file URLs.
//  * `UrlBaseOpaque`      — non-special URLs (m://, sc:, non-special:)
//                           with opaque paths, empty authorities, and
//                           trailing spaces / fragment markers. Biased
//                           for pop / set_query invariants.
//  * `PathStr`            — arbitrary short strings for `set_path`
//                           arguments. Includes ".", "..", "/foo", empty.
//  * `DataBody`           — ASCII body strings seeded with `%` followed
//                           by both hex digits and non-hex chars, so
//                           stray-percent cases are common.

#[derive(Clone)]
struct UrlBaseFile(String);
#[derive(Clone)]
struct UrlBaseOpaque(String);
#[derive(Clone)]
struct PathStr(String);
#[derive(Clone)]
struct DataBody(String);

impl fmt::Debug for UrlBaseFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl fmt::Debug for UrlBaseOpaque {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl fmt::Debug for PathStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl fmt::Debug for DataBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl fmt::Display for UrlBaseFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}
impl fmt::Display for UrlBaseOpaque {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}
impl fmt::Display for PathStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}
impl fmt::Display for DataBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

// Seed URLs chosen so random mutation (append chars) still parses,
// and each seed exercises an edge case of the parser.
const FILE_SEEDS: &[&str] = &[
    "file:",
    "file:///",
    "file:///foo",
    "file:///C:/",
    "file://host/",
    "file:/",
];

const OPAQUE_SEEDS: &[&str] = &[
    "m://",
    "m:/",
    "sc:space  ?query#fragment",
    "sc:space  ",
    "sc:",
    "non-special:",
    "non-special:opaque ",
    "non-special:/",
    "data:text/plain,hello",
    "data:",
    "javascript:alert(1)",
];

const PATH_TOKENS: &[&str] = &[
    "", ".", "..", "foo", "/foo", "a/b", "C:/x", "/", "//", "%2f",
];

const DATA_BODY_CHARS: &[char] = &[
    'a', 'b', 'X', 'Y', 'Z', ' ', '.', ',', '0', '9', 'f', 'A', 'F', '%', '%', '%', '\t', '\n',
];

fn random_url_file<R: Rng>(rng: &mut R) -> String {
    let seed = FILE_SEEDS[rng.random_range(0..FILE_SEEDS.len())];
    let mut s = String::from(seed);
    if rng.random_range(0u8..2) == 0 {
        let len = rng.random_range(0usize..=6);
        for _ in 0..len {
            let c = rng.random_range(0u8..=127) as char;
            if c.is_ascii_graphic() {
                s.push(c);
            }
        }
    }
    s
}

fn random_url_opaque<R: Rng>(rng: &mut R) -> String {
    let seed = OPAQUE_SEEDS[rng.random_range(0..OPAQUE_SEEDS.len())];
    let mut s = String::from(seed);
    let mode = rng.random_range(0u8..4);
    match mode {
        0 => {}
        1 => {
            let extra = rng.random_range(0usize..=4);
            for _ in 0..extra {
                s.push(' ');
            }
        }
        2 => {
            if !s.contains('#') {
                s.push('#');
                let extra = rng.random_range(0usize..=3);
                for _ in 0..extra {
                    s.push('f');
                }
            }
        }
        _ => {
            if !s.contains('?') {
                s.push('?');
                let extra = rng.random_range(0usize..=3);
                for _ in 0..extra {
                    s.push('q');
                }
            }
        }
    }
    s
}

fn random_path_str<R: Rng>(rng: &mut R) -> String {
    let token = PATH_TOKENS[rng.random_range(0..PATH_TOKENS.len())];
    let mut s = String::from(token);
    let extra = rng.random_range(0usize..=3);
    for _ in 0..extra {
        let c = rng.random_range(0u8..=127) as char;
        if c.is_ascii_graphic() || c == ' ' {
            s.push(c);
        }
    }
    s
}

fn random_data_body<R: Rng>(rng: &mut R) -> String {
    let len = rng.random_range(0usize..=16);
    (0..len)
        .map(|_| DATA_BODY_CHARS[rng.random_range(0..DATA_BODY_CHARS.len())])
        .collect()
}

// ---------- QuickCheck Arbitrary ----------
//
// `quickcheck::Gen` has its own `random_range` and does not implement
// `rand::Rng`, so generators are inlined here rather than reusing the
// `random_*` helpers above.

impl QcArbitrary for UrlBaseFile {
    fn arbitrary(g: &mut Gen) -> Self {
        let seed = FILE_SEEDS[g.random_range(0..FILE_SEEDS.len())];
        let mut s = String::from(seed);
        if g.random_range(0u8..2) == 0 {
            let len = g.random_range(0usize..=6);
            for _ in 0..len {
                let c = g.random_range(0u8..=127) as char;
                if c.is_ascii_graphic() {
                    s.push(c);
                }
            }
        }
        UrlBaseFile(s)
    }
}

impl QcArbitrary for UrlBaseOpaque {
    fn arbitrary(g: &mut Gen) -> Self {
        let seed = OPAQUE_SEEDS[g.random_range(0..OPAQUE_SEEDS.len())];
        let mut s = String::from(seed);
        let mode = g.random_range(0u8..4);
        let extra = g.random_range(0usize..=4);
        match mode {
            0 => {}
            1 => {
                for _ in 0..extra {
                    s.push(' ');
                }
            }
            2 => {
                if !s.contains('#') {
                    s.push('#');
                    for _ in 0..extra {
                        s.push('f');
                    }
                }
            }
            _ => {
                if !s.contains('?') {
                    s.push('?');
                    for _ in 0..extra {
                        s.push('q');
                    }
                }
            }
        }
        UrlBaseOpaque(s)
    }
}

impl QcArbitrary for PathStr {
    fn arbitrary(g: &mut Gen) -> Self {
        let tok = PATH_TOKENS[g.random_range(0..PATH_TOKENS.len())];
        let mut s = String::from(tok);
        let extra = g.random_range(0usize..=3);
        for _ in 0..extra {
            let c = g.random_range(0u8..=127) as char;
            if c.is_ascii_graphic() || c == ' ' {
                s.push(c);
            }
        }
        PathStr(s)
    }
}

impl QcArbitrary for DataBody {
    fn arbitrary(g: &mut Gen) -> Self {
        let len = g.random_range(0usize..=16);
        let body: String = (0..len)
            .map(|_| DATA_BODY_CHARS[g.random_range(0..DATA_BODY_CHARS.len())])
            .collect();
        DataBody(body)
    }
}

// ---------- Crabcheck Arbitrary ----------

impl<R: Rng> CcArbitrary<R> for UrlBaseFile {
    fn generate(rng: &mut R, _n: usize) -> Self {
        UrlBaseFile(random_url_file(rng))
    }
}
impl<R: Rng> CcArbitrary<R> for UrlBaseOpaque {
    fn generate(rng: &mut R, _n: usize) -> Self {
        UrlBaseOpaque(random_url_opaque(rng))
    }
}
impl<R: Rng> CcArbitrary<R> for PathStr {
    fn generate(rng: &mut R, _n: usize) -> Self {
        PathStr(random_path_str(rng))
    }
}
impl<R: Rng> CcArbitrary<R> for DataBody {
    fn generate(rng: &mut R, _n: usize) -> Self {
        DataBody(random_data_body(rng))
    }
}

// ---------- Proptest strategies ----------

fn url_base_file_strategy() -> BoxedStrategy<String> {
    let seeds: Vec<&'static str> = FILE_SEEDS.to_vec();
    (
        prop::sample::select(seeds),
        prop::collection::vec(any::<u8>().prop_map(|b| b as char), 0..=6),
    )
        .prop_map(|(seed, suffix)| {
            let mut s = String::from(seed);
            for c in suffix {
                if c.is_ascii_graphic() {
                    s.push(c);
                }
            }
            s
        })
        .boxed()
}

fn url_base_opaque_strategy() -> BoxedStrategy<String> {
    let seeds: Vec<&'static str> = OPAQUE_SEEDS.to_vec();
    (prop::sample::select(seeds), 0u8..4u8, 0usize..=4)
        .prop_map(|(seed, mode, extra)| {
            let mut s = String::from(seed);
            match mode {
                0 => {}
                1 => {
                    for _ in 0..extra {
                        s.push(' ');
                    }
                }
                2 => {
                    if !s.contains('#') {
                        s.push('#');
                        for _ in 0..extra {
                            s.push('f');
                        }
                    }
                }
                _ => {
                    if !s.contains('?') {
                        s.push('?');
                        for _ in 0..extra {
                            s.push('q');
                        }
                    }
                }
            }
            s
        })
        .boxed()
}

fn path_str_strategy() -> BoxedStrategy<String> {
    let tokens: Vec<&'static str> = PATH_TOKENS.to_vec();
    (
        prop::sample::select(tokens),
        prop::collection::vec(any::<u8>().prop_map(|b| b as char), 0..=3),
    )
        .prop_map(|(tok, suffix)| {
            let mut s = String::from(tok);
            for c in suffix {
                if c.is_ascii_graphic() || c == ' ' {
                    s.push(c);
                }
            }
            s
        })
        .boxed()
}

fn data_body_strategy() -> BoxedStrategy<String> {
    prop::collection::vec(prop::sample::select(DATA_BODY_CHARS.to_vec()), 0..=16)
        .prop_map(|cs: Vec<char>| cs.into_iter().collect())
        .boxed()
}

// ---------- Proptest runner ----------

fn run_proptest_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_proptest_property);
    }
    let counter = Arc::new(AtomicU64::new(0));
    let t0 = Instant::now();
    let cfg = ProptestConfig {
        cases: cases_budget() as u32,
        max_shrink_iters: 32,
        failure_persistence: None,
        ..ProptestConfig::default()
    };
    let mut runner = TestRunner::new(cfg);
    let c = counter.clone();
    let result: Result<(), String> = match property {
        "SetPathNoPanic" => runner
            .run(
                &(url_base_file_strategy(), path_str_strategy()),
                move |(base, new_path)| {
                    c.fetch_add(1, Ordering::Relaxed);
                    let cex_base = base.clone();
                    let cex_path = new_path.clone();
                    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        property_set_path_no_panic(base, new_path)
                    }));
                    match outcome {
                        Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                        Ok(PropertyResult::Fail(_)) | Err(_) => Err(TestCaseError::fail(format!(
                            "({:?} {:?})",
                            cex_base, cex_path
                        ))),
                    }
                },
            )
            .map_err(|e| match e {
                TestError::Fail(reason, _) => reason.to_string(),
                other => other.to_string(),
            }),
        "PopNoPanic" => runner
            .run(&url_base_opaque_strategy(), move |base| {
                c.fetch_add(1, Ordering::Relaxed);
                let cex = base.clone();
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_pop_no_panic(base)
                }));
                match outcome {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                    Ok(PropertyResult::Fail(_)) | Err(_) => {
                        Err(TestCaseError::fail(format!("({:?})", cex)))
                    }
                }
            })
            .map_err(|e| match e {
                TestError::Fail(reason, _) => reason.to_string(),
                other => other.to_string(),
            }),
        "SetQueryPreservesPath" => runner
            .run(&url_base_opaque_strategy(), move |base| {
                c.fetch_add(1, Ordering::Relaxed);
                let cex = base.clone();
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_set_query_preserves_path(base)
                }));
                match outcome {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                    Ok(PropertyResult::Fail(_)) | Err(_) => {
                        Err(TestCaseError::fail(format!("({:?})", cex)))
                    }
                }
            })
            .map_err(|e| match e {
                TestError::Fail(reason, _) => reason.to_string(),
                other => other.to_string(),
            }),
        "DataUrlDecodeLengthBound" => runner
            .run(&data_body_strategy(), move |body| {
                c.fetch_add(1, Ordering::Relaxed);
                let cex = body.clone();
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_data_url_decode_length_bound(body)
                }));
                match outcome {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => Ok(()),
                    Ok(PropertyResult::Fail(_)) | Err(_) => {
                        Err(TestCaseError::fail(format!("({:?})", cex)))
                    }
                }
            })
            .map_err(|e| match e {
                TestError::Fail(reason, _) => reason.to_string(),
                other => other.to_string(),
            }),
        _ => {
            return (
                Err(format!("Unknown property for proptest: {property}")),
                Metrics::default(),
            )
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = counter.load(Ordering::Relaxed);
    (result, Metrics { inputs, elapsed_us })
}

// ---------- QuickCheck runner ----------

static QC_COUNTER: AtomicU64 = AtomicU64::new(0);

fn qc_set_path_no_panic(UrlBaseFile(base): UrlBaseFile, PathStr(p): PathStr) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_set_path_no_panic(base, p) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_pop_no_panic(UrlBaseOpaque(base): UrlBaseOpaque) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_pop_no_panic(base) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_set_query_preserves_path(UrlBaseOpaque(base): UrlBaseOpaque) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_set_query_preserves_path(base) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn qc_data_url_decode_length_bound(DataBody(body): DataBody) -> TestResult {
    QC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_data_url_decode_length_bound(body) {
        PropertyResult::Pass => TestResult::passed(),
        PropertyResult::Discard => TestResult::discard(),
        PropertyResult::Fail(_) => TestResult::failed(),
    }
}

fn run_quickcheck_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_quickcheck_property);
    }
    QC_COUNTER.store(0, Ordering::Relaxed);
    let t0 = Instant::now();
    let budget = cases_budget();
    let mut qc = QuickCheck::new()
        .tests(budget)
        .max_tests(budget.saturating_mul(2))
        .max_time(Duration::from_secs(86_400));
    let result = match property {
        "SetPathNoPanic" => {
            qc.quicktest(qc_set_path_no_panic as fn(UrlBaseFile, PathStr) -> TestResult)
        }
        "PopNoPanic" => qc.quicktest(qc_pop_no_panic as fn(UrlBaseOpaque) -> TestResult),
        "SetQueryPreservesPath" => {
            qc.quicktest(qc_set_query_preserves_path as fn(UrlBaseOpaque) -> TestResult)
        }
        "DataUrlDecodeLengthBound" => {
            qc.quicktest(qc_data_url_decode_length_bound as fn(DataBody) -> TestResult)
        }
        _ => {
            return (
                Err(format!("Unknown property for quickcheck: {property}")),
                Metrics::default(),
            )
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = QC_COUNTER.load(Ordering::Relaxed);
    let status = match result.status {
        ResultStatus::Finished => Ok(()),
        ResultStatus::Failed { arguments } => Err(format!("({})", arguments.join(" "))),
        ResultStatus::Aborted { err } => Err(format!("quickcheck aborted: {err:?}")),
        ResultStatus::TimedOut => Err("quickcheck timed out".to_string()),
        ResultStatus::GaveUp => Err(format!(
            "quickcheck gave up after {} tests",
            result.n_tests_passed
        )),
    };
    (status, Metrics { inputs, elapsed_us })
}

// ---------- Crabcheck runner ----------

static CC_COUNTER: AtomicU64 = AtomicU64::new(0);

fn cc_set_path_no_panic(
    (UrlBaseFile(base), PathStr(p)): (UrlBaseFile, PathStr),
) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_set_path_no_panic(base, p) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_pop_no_panic(UrlBaseOpaque(base): UrlBaseOpaque) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_pop_no_panic(base) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_set_query_preserves_path(UrlBaseOpaque(base): UrlBaseOpaque) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_set_query_preserves_path(base) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn cc_data_url_decode_length_bound(DataBody(body): DataBody) -> Option<bool> {
    CC_COUNTER.fetch_add(1, Ordering::Relaxed);
    match property_data_url_decode_length_bound(body) {
        PropertyResult::Pass => Some(true),
        PropertyResult::Fail(_) => Some(false),
        PropertyResult::Discard => None,
    }
}

fn run_crabcheck_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_crabcheck_property);
    }
    CC_COUNTER.store(0, Ordering::Relaxed);
    let t0 = Instant::now();
    let cc_config = crabcheck_qc::Config {
        tests: cases_budget(),
    };
    let result = match property {
        "SetPathNoPanic" => crabcheck_qc::quickcheck_with_config(cc_config, cc_set_path_no_panic),
        "PopNoPanic" => crabcheck_qc::quickcheck_with_config(cc_config, cc_pop_no_panic),
        "SetQueryPreservesPath" => {
            crabcheck_qc::quickcheck_with_config(cc_config, cc_set_query_preserves_path)
        }
        "DataUrlDecodeLengthBound" => {
            crabcheck_qc::quickcheck_with_config(cc_config, cc_data_url_decode_length_bound)
        }
        _ => {
            return (
                Err(format!("Unknown property for crabcheck: {property}")),
                Metrics::default(),
            )
        }
    };
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = CC_COUNTER.load(Ordering::Relaxed);
    let status = match result.status {
        crabcheck_qc::ResultStatus::Finished => Ok(()),
        crabcheck_qc::ResultStatus::Failed { arguments } => {
            Err(format!("({})", arguments.join(" ")))
        }
        crabcheck_qc::ResultStatus::TimedOut => Err("crabcheck timed out".to_string()),
        crabcheck_qc::ResultStatus::GaveUp => Err(format!(
            "crabcheck gave up: passed={}, discarded={}",
            result.passed, result.discarded
        )),
        crabcheck_qc::ResultStatus::Aborted { error } => {
            Err(format!("crabcheck aborted: {error}"))
        }
    };
    (status, Metrics { inputs, elapsed_us })
}

// ---------- Hegel runner ----------

static HG_COUNTER: AtomicU64 = AtomicU64::new(0);

fn hegel_settings() -> HegelSettings {
    HegelSettings::new()
        .test_cases(cases_budget())
        .suppress_health_check(HealthCheck::all())
}

fn hg_draw_from<'a>(tc: &TestCase, pool: &'a [&'static str]) -> &'static str {
    let idx = tc.draw(
        hgen::integers::<usize>()
            .min_value(0)
            .max_value(pool.len() - 1),
    );
    pool[idx]
}

fn hg_draw_char(tc: &TestCase, pool: &[char]) -> char {
    let idx = tc.draw(
        hgen::integers::<usize>()
            .min_value(0)
            .max_value(pool.len() - 1),
    );
    pool[idx]
}

fn hg_draw_url_base_file(tc: &TestCase) -> String {
    let seed = hg_draw_from(tc, FILE_SEEDS);
    let mut s = String::from(seed);
    let len = tc.draw(hgen::integers::<usize>().min_value(0).max_value(6));
    for _ in 0..len {
        let c = tc.draw(hgen::integers::<u8>().min_value(33).max_value(126)) as char;
        s.push(c);
    }
    s
}

fn hg_draw_url_base_opaque(tc: &TestCase) -> String {
    let seed = hg_draw_from(tc, OPAQUE_SEEDS);
    let mut s = String::from(seed);
    let mode = tc.draw(hgen::integers::<u8>().min_value(0).max_value(3));
    let extra = tc.draw(hgen::integers::<usize>().min_value(0).max_value(4));
    match mode {
        0 => {}
        1 => {
            for _ in 0..extra {
                s.push(' ');
            }
        }
        2 => {
            if !s.contains('#') {
                s.push('#');
                for _ in 0..extra {
                    s.push('f');
                }
            }
        }
        _ => {
            if !s.contains('?') {
                s.push('?');
                for _ in 0..extra {
                    s.push('q');
                }
            }
        }
    }
    s
}

fn hg_draw_path_str(tc: &TestCase) -> String {
    let tok = hg_draw_from(tc, PATH_TOKENS);
    let mut s = String::from(tok);
    let len = tc.draw(hgen::integers::<usize>().min_value(0).max_value(3));
    for _ in 0..len {
        let c = tc.draw(hgen::integers::<u8>().min_value(32).max_value(126)) as char;
        s.push(c);
    }
    s
}

fn hg_draw_data_body(tc: &TestCase) -> String {
    let len = tc.draw(hgen::integers::<usize>().min_value(0).max_value(16));
    (0..len).map(|_| hg_draw_char(tc, DATA_BODY_CHARS)).collect()
}

fn run_hegel_property(property: &str) -> Outcome {
    if property == "All" {
        return run_all(run_hegel_property);
    }
    HG_COUNTER.store(0, Ordering::Relaxed);
    let t0 = Instant::now();
    let settings = hegel_settings();
    let run_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match property {
        "SetPathNoPanic" => {
            Hegel::new(|tc: TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let base = hg_draw_url_base_file(&tc);
                let path = hg_draw_path_str(&tc);
                let cex_base = base.clone();
                let cex_path = path.clone();
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_set_path_no_panic(base, path)
                }));
                match outcome {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => {
                        panic!("({:?} {:?})", cex_base, cex_path)
                    }
                }
            })
            .settings(settings.clone())
            .run();
        }
        "PopNoPanic" => {
            Hegel::new(|tc: TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let base = hg_draw_url_base_opaque(&tc);
                let cex = base.clone();
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_pop_no_panic(base)
                }));
                match outcome {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("({:?})", cex),
                }
            })
            .settings(settings.clone())
            .run();
        }
        "SetQueryPreservesPath" => {
            Hegel::new(|tc: TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let base = hg_draw_url_base_opaque(&tc);
                let cex = base.clone();
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_set_query_preserves_path(base)
                }));
                match outcome {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("({:?})", cex),
                }
            })
            .settings(settings.clone())
            .run();
        }
        "DataUrlDecodeLengthBound" => {
            Hegel::new(|tc: TestCase| {
                HG_COUNTER.fetch_add(1, Ordering::Relaxed);
                let body = hg_draw_data_body(&tc);
                let cex = body.clone();
                let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    property_data_url_decode_length_bound(body)
                }));
                match outcome {
                    Ok(PropertyResult::Pass) | Ok(PropertyResult::Discard) => {}
                    Ok(PropertyResult::Fail(_)) | Err(_) => panic!("({:?})", cex),
                }
            })
            .settings(settings.clone())
            .run();
        }
        _ => panic!("__unknown_property:{}", property),
    }));
    let elapsed_us = t0.elapsed().as_micros();
    let inputs = HG_COUNTER.load(Ordering::Relaxed);
    let metrics = Metrics { inputs, elapsed_us };
    let status = match run_result {
        Ok(()) => Ok(()),
        Err(e) => {
            let msg = if let Some(s) = e.downcast_ref::<String>() {
                s.clone()
            } else if let Some(s) = e.downcast_ref::<&str>() {
                s.to_string()
            } else {
                "hegel panicked with non-string payload".to_string()
            };
            if let Some(rest) = msg.strip_prefix("__unknown_property:") {
                return (
                    Err(format!("Unknown property for hegel: {rest}")),
                    Metrics::default(),
                );
            }
            Err(msg
                .strip_prefix("Property test failed: ")
                .unwrap_or(&msg)
                .to_string())
        }
    };
    (status, metrics)
}

// ---------- Dispatch ----------

fn run(tool: &str, property: &str) -> Outcome {
    match tool {
        "etna" => run_etna_property(property),
        "proptest" => run_proptest_property(property),
        "quickcheck" => run_quickcheck_property(property),
        "crabcheck" => run_crabcheck_property(property),
        "hegel" => run_hegel_property(property),
        _ => (Err(format!("Unknown tool: {tool}")), Metrics::default()),
    }
}

fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn emit_json(
    tool: &str,
    property: &str,
    status: &str,
    metrics: Metrics,
    counterexample: Option<&str>,
    error: Option<&str>,
) {
    let cex = counterexample.map_or("null".to_string(), json_str);
    let err = error.map_or("null".to_string(), json_str);
    println!(
        "{{\"status\":{},\"tests\":{},\"discards\":0,\"time\":{},\"counterexample\":{},\"error\":{},\"tool\":{},\"property\":{}}}",
        json_str(status),
        metrics.inputs,
        json_str(&format!("{}us", metrics.elapsed_us)),
        cex,
        err,
        json_str(tool),
        json_str(property),
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <tool> <property>", args[0]);
        eprintln!("Tools: etna | proptest | quickcheck | crabcheck | hegel");
        eprintln!("Properties: SetPathNoPanic | PopNoPanic | SetQueryPreservesPath | DataUrlDecodeLengthBound | All");
        std::process::exit(2);
    }
    let (tool, property) = (args[1].as_str(), args[2].as_str());

    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(tool, property)));
    std::panic::set_hook(previous_hook);

    let (result, metrics) = match caught {
        Ok(outcome) => outcome,
        Err(payload) => {
            let msg = if let Some(s) = payload.downcast_ref::<String>() {
                s.clone()
            } else if let Some(s) = payload.downcast_ref::<&str>() {
                s.to_string()
            } else {
                "panic with non-string payload".to_string()
            };
            emit_json(tool, property, "aborted", Metrics::default(), None, Some(&msg));
            return;
        }
    };

    match result {
        Ok(()) => emit_json(tool, property, "passed", metrics, None, None),
        Err(e) => emit_json(tool, property, "failed", metrics, Some(&e), None),
    }
}
