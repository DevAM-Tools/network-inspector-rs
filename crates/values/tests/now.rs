// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Card tests of reading the clock: the current timestamp against the system clock, from one thread and from eight at
//! once. They need the `std` feature, which adds `Timestamp::now`.
//!
//! Host effect: Contained — the tests only read the system clock; they never set it.

#![cfg(feature = "std")]

pub mod common;

use common::fixtures::TIME_A_NANOS;
use network_inspector_values::Timestamp;
use std::time::{SystemTime, UNIX_EPOCH};

// region: Helpers

/// One second in nanoseconds: the largest gap allowed between a timestamp reading and the system clock.
const ONE_SECOND_NANOS: i128 = 1_000_000_000;

/// Reads the system clock as nanoseconds since 1970-01-01T00:00:00Z, negative for a clock set before 1970.
fn clock_nanos() -> i128 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(after) => i128::try_from(after.as_nanos()).unwrap_or(i128::MAX),
        Err(before) => -i128::try_from(before.duration().as_nanos()).unwrap_or(i128::MAX),
    }
}

// endregion: Helpers

// region: Now

/// The current timestamp and the system clock, read one after the other, differ by less than one second, and the
/// timestamp lies after `time-a`.
// card: TEST-VALUES-TIME-NOW
#[test]
fn now_matches_system_clock_in_utc() {
    let now = Timestamp::now();
    let clock = clock_nanos();

    let gap = (clock - i128::from(now.as_nanos())).abs();

    assert!(gap < ONE_SECOND_NANOS, "gap {gap} ns");
    assert!(now > Timestamp::from_nanos(TIME_A_NANOS), "{now:?}");
}

/// Eight named threads, released together by a barrier, each read the current timestamp 1,000 times; every reading
/// lies within one second of the system clock read before and after the run.
///
/// Left out on WebAssembly, which has no threads there (decision record `docs/decisions/target-matrix.md`).
#[cfg(not(target_family = "wasm"))]
// card: TEST-VALUES-TIME-NOW-THREADS
#[test]
fn now_from_eight_threads_stays_within_the_clock() {
    // Inside the test, so WebAssembly, where the test is left out, has no unused constant.
    const THREADS: usize = 8;
    const READINGS_PER_THREAD: usize = 1_000;
    let barrier = std::sync::Barrier::new(THREADS);
    let before = clock_nanos();

    // Each thread keeps its own earliest and latest reading; nothing is shared but the barrier.
    let ranges: Vec<(i64, i64)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..THREADS)
            .map(|index| {
                let barrier = &barrier;
                std::thread::Builder::new()
                    .name(format!("now-reader-{index}"))
                    .spawn_scoped(scope, move || {
                        barrier.wait();
                        let mut earliest = i64::MAX;
                        let mut latest = i64::MIN;
                        for _ in 0..READINGS_PER_THREAD {
                            let reading = Timestamp::now().as_nanos();
                            earliest = earliest.min(reading);
                            latest = latest.max(reading);
                        }
                        (earliest, latest)
                    })
                    .unwrap()
            })
            .collect();
        handles.into_iter().map(|handle| handle.join().unwrap()).collect()
    });
    let after = clock_nanos();

    assert_eq!(ranges.len(), THREADS);
    for (index, (earliest, latest)) in ranges.into_iter().enumerate() {
        assert!(
            i128::from(earliest) > before - ONE_SECOND_NANOS && i128::from(latest) < after + ONE_SECOND_NANOS,
            "thread {index}: {earliest}..={latest} outside {before}..={after} ± 1 s"
        );
    }
}

// endregion: Now
