//! Fresh-consumer canary: run a short sleep the way the users' guide shows.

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
