//! The memory cap (`js.md` §26.4): linear memories and tables are charged to
//! the same allowance as the engine heap.

use wasmi::errors::LimiterError;
use wasmi::ResourceLimiter;

/// Bytes one table slot is charged at — a reference in `wasmi`'s tables.
const SLOT: usize = 16;

/// The store's limiter: grants a memory or table (its creation, or a growth)
/// only while the total stays inside `cap`.
pub(super) struct Charge {
    used: usize,
    cap: usize,
}

impl Charge {
    pub(super) fn new(cap: usize) -> Self {
        Charge { used: 0, cap }
    }

    /// Bytes granted so far.
    pub(super) fn used(&self) -> usize {
        self.used
    }

    /// Grant a resource going from `current` to `desired` units of `unit`
    /// bytes, or refuse. `wasmi` asks before it checks the resource's own
    /// `maximum`, so that is checked here: what is granted then happens.
    fn take(
        &mut self,
        current: usize,
        desired: usize,
        maximum: Option<usize>,
        unit: usize,
    ) -> bool {
        let after = (self.used - current * unit).saturating_add(desired.saturating_mul(unit));
        let granted = maximum.is_none_or(|most| desired <= most) && after <= self.cap;
        if granted {
            self.used = after;
        }
        granted
    }
}

impl ResourceLimiter for Charge {
    fn memory_growing(
        &mut self,
        current: usize,
        desired: usize,
        maximum: Option<usize>,
    ) -> Result<bool, LimiterError> {
        Ok(self.take(current, desired, maximum, 1))
    }

    fn table_growing(
        &mut self,
        current: usize,
        desired: usize,
        maximum: Option<usize>,
    ) -> Result<bool, LimiterError> {
        Ok(self.take(current, desired, maximum, SLOT))
    }

    // Counts are not the bound: bytes are.
    fn instances(&self) -> usize {
        usize::MAX
    }

    fn tables(&self) -> usize {
        usize::MAX
    }

    fn memories(&self) -> usize {
        usize::MAX
    }
}
