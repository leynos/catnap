//! Fresh-consumer canary: run a short sleep the way the users' guide shows.
//!
//! It parses a duration operand and runs the runner against the real clock and a
//! sleeper whose logical second lasts a millisecond, then checks that progress was
//! written.
//!
//! The `fresh-consumer` check builds this program in a new workspace, against the
//! packaged crate, at the declared `rust-version` and with freshly resolved
//! dependencies, so it may use only the public API. It needs no network,
//! credential or fixture, and fails by not compiling or by a failed assertion.

use std::time::Duration;

use catnap::{RunConfig, StdMonotonicClock, ThreadLogicalSleeper, parse_sleep_duration, run_sleep};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let total = parse_sleep_duration(&["2".to_owned()])?;
    let clock = StdMonotonicClock;
    // One logical second lasts a millisecond, so the run is over at once.
    let mut sleeper = ThreadLogicalSleeper::new(Duration::from_millis(1))?;
    let config = RunConfig::new(total, "en-GB");
    let mut progress = Vec::new();

    run_sleep(&clock, &mut sleeper, &mut progress, &config)?;
    assert!(!progress.is_empty());
    Ok(())
}
