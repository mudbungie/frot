//! The real resource-timing measurements (`bl-e707`, js.md §8) a [`Subfetch`]
//! records and `performance.getEntriesByType('resource')` reads.

use super::Subfetch;

/// A real measured subfetch (`bl-e707`), exposed to JS as a
/// `PerformanceResourceTiming` (js.md §8). Only a request that actually hit the
/// network is recorded — a cache hit re-serves a frozen response and a refusal
/// never dispatches, so neither is a new measurement (nor a network charge). frot
/// measures `start`/`duration` off the one §5 clock; every phase it does not
/// (DNS, TCP, TLS) is spec-legal `0` in the prelude, never a fabricated number.
pub(super) struct ResourceTiming {
    pub(super) name: String,
    pub(super) start_ns: u64,
    pub(super) dur_ns: u64,
    pub(super) initiator: &'static str,
    pub(super) status: u16,
    pub(super) content_type: String,
}

/// One resource entry's measured facts (`bl-c378`): times in ms on the run's
/// one clock, who asked, the status and `content-type` (empty if none sent).
pub struct Timing {
    pub name: String,
    pub start_ms: f64,
    pub dur_ms: f64,
    pub initiator: &'static str,
    pub status: u16,
    pub content_type: String,
}

impl Subfetch {
    /// The real resource-timing measurements recorded so far (`bl-e707`), what
    /// `performance.getEntriesByType` builds each entry from. Times are ms on the
    /// run's one clock (the `__frot_now` origin), so they cohere with
    /// `performance.now()`.
    pub fn timings(&self) -> Vec<Timing> {
        self.timings
            .iter()
            .map(|t| Timing {
                name: t.name.clone(),
                start_ms: t.start_ns as f64 / 1e6,
                dur_ms: t.dur_ns as f64 / 1e6,
                initiator: t.initiator,
                status: t.status,
                content_type: t.content_type.clone(),
            })
            .collect()
    }
}
