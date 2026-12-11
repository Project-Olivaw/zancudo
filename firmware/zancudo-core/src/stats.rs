//! Bus timing as the firmware measures it: how long the feedback read took and how many servos
//! answered, over the last cycles. This is the measurement the bus timing derivation asks for.

/// Running numbers since the last [`BusStats::take`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BusStats {
    cycles: u32,
    sum_us: u64,
    /// Shortest feedback read, microseconds.
    pub min_us: u32,
    /// Longest feedback read, microseconds.
    pub max_us: u32,
    /// Cycles in which at least one servo did not answer.
    pub short_cycles: u32,
    /// Checksum failures.
    pub corrupt: u32,
    /// Cycles that overran the control period.
    pub overruns: u32,
}

impl Default for BusStats {
    fn default() -> Self {
        Self::new()
    }
}

impl BusStats {
    /// Empty.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cycles: 0,
            sum_us: 0,
            min_us: u32::MAX,
            max_us: 0,
            short_cycles: 0,
            corrupt: 0,
            overruns: 0,
        }
    }

    /// Record one cycle: the read time, how many answered of how many, checksum failures, and
    /// the whole cycle's time against the period.
    pub fn record(
        &mut self,
        read_us: u32,
        answered: usize,
        expected: usize,
        corrupt: u8,
        cycle_us: u32,
        period_us: u32,
    ) {
        self.cycles += 1;
        self.sum_us += u64::from(read_us);
        self.min_us = self.min_us.min(read_us);
        self.max_us = self.max_us.max(read_us);
        self.short_cycles += u32::from(answered < expected);
        self.corrupt += u32::from(corrupt);
        self.overruns += u32::from(cycle_us > period_us);
    }

    /// Cycles recorded.
    #[must_use]
    pub const fn cycles(&self) -> u32 {
        self.cycles
    }

    /// Mean feedback read time, microseconds.
    #[must_use]
    pub fn mean_us(&self) -> u32 {
        if self.cycles == 0 {
            0
        } else {
            (self.sum_us / u64::from(self.cycles)) as u32
        }
    }

    /// The numbers so far; counting starts again.
    #[must_use]
    pub fn take(&mut self) -> Self {
        core::mem::take(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_keeps_min_mean_max_and_the_bad_cycles() {
        let mut s = BusStats::new();
        assert_eq!(s.mean_us(), 0);
        s.record(5000, 12, 12, 0, 6000, 20_000);
        s.record(7000, 12, 12, 0, 8000, 20_000);
        s.record(12_000, 11, 12, 2, 21_000, 20_000);
        assert_eq!((s.min_us, s.mean_us(), s.max_us), (5000, 8000, 12_000));
        assert_eq!((s.short_cycles, s.corrupt, s.overruns, s.cycles()), (1, 2, 1, 3));
        let old = s.take();
        assert_eq!(old.cycles(), 3);
        assert_eq!(s.cycles(), 0);
    }
}
