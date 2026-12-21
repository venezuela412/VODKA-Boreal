//! Deadline waits adapted from skuza-oss/vodka v0.9.0-rc.4 (2c103816),
//! crates/larp-gpu/src/frame.rs, GPL-3.0-or-later. Keep the RDNA event clock.
//! Each thread can reuse one high-resolution timer. If unavailable, keep
//! the original sleep/spin path and the original deadline.
use std::time::{Duration, Instant};

const TIMER_MARGIN: Duration = Duration::from_micros(600);
const SPIN_MARGIN: Duration = Duration::from_micros(1500);

/// Relative due time in negative 100 ns units and a finite timeout in ms.
/// Never pass a zero (absolute) due time or INFINITE to the OS.
#[cfg(any(windows, test))]
fn timer_request(coarse: Duration) -> Option<(i64, u32)> {
    let ticks = i64::try_from(coarse.as_nanos().div_ceil(100)).ok()?;
    // A hang backstop only. Coalesced kernel ticks can outlast a short guard.
    let timeout = u32::try_from(coarse.as_millis()).ok()?.checked_add(50)?;
    (ticks != 0 && timeout != u32::MAX).then_some((-ticks, timeout))
}

#[cfg(windows)]
mod waitable {
    use super::*;
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::Foundation::{WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT};
    use windows_sys::Win32::System::Threading::{
        CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateWaitableTimerExW, SYNCHRONIZATION_SYNCHRONIZE,
        SetWaitableTimer, TIMER_MODIFY_STATE, WaitForSingleObject,
    };

    // The standard library already tries a high-resolution timer on
    // Windows. Here each caller reuses its own handle and a shorter tail.
    // A shared timer could reset another thread's pending frame event.
    thread_local! {
        static TIMER: Option<OwnedHandle> = open();
    }

    pub(super) fn enabled() -> bool {
        static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        crate::perf_flags::env_bool(
            &ENABLED,
            "LARP_FRAME_WAITABLE_TIMER",
            "per-thread frame timers",
        )
    }

    fn open() -> Option<OwnedHandle> {
        // SAFETY: unnamed, auto-reset timer with default security attributes.
        let raw = unsafe {
            CreateWaitableTimerExW(
                std::ptr::null(),
                std::ptr::null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE,
            )
        };
        if raw.is_null() {
            return None;
        }
        // SAFETY: this fresh handle has a single owner and closes at TLS teardown.
        Some(unsafe { OwnedHandle::from_raw_handle(raw) })
    }

    pub(super) fn sleep_until(wake: Instant) -> bool {
        let result = TIMER
            .try_with(|timer| {
                let Some(timer) = timer else {
                    return WAIT_FAILED;
                };
                // Creation or preemption can use up the entire coarse wait.
                let coarse = wake.saturating_duration_since(Instant::now());
                if coarse.is_zero() {
                    return WAIT_OBJECT_0;
                }
                let Some((due, timeout)) = timer_request(coarse) else {
                    return WAIT_FAILED;
                };
                let handle = timer.as_raw_handle();
                // SAFETY: the timer stays live and private to this thread. The
                // kernel copies due synchronously. No callback or repeat period.
                unsafe {
                    if SetWaitableTimer(handle, &due, 0, None, std::ptr::null(), 0) == 0 {
                        return WAIT_FAILED;
                    }
                    WaitForSingleObject(handle, timeout)
                }
            })
            .unwrap_or(WAIT_FAILED);
        if result == WAIT_TIMEOUT {
            static TIMEOUT_WARN: std::sync::Once = std::sync::Once::new();
            TIMEOUT_WARN.call_once(|| {
                tracing::warn!("frame pacing: waitable timer guard timed out, using the usual wait")
            });
        } else if result != WAIT_OBJECT_0 {
            static WARN: std::sync::Once = std::sync::Once::new();
            WARN.call_once(|| {
                tracing::warn!(
                    "frame pacing: waitable timer unavailable or failed, using the usual wait"
                )
            });
        }
        result == WAIT_OBJECT_0
    }

    #[test]
    fn timers_are_reused_but_never_shared_between_callers() {
        fn id() -> Option<usize> {
            TIMER.with(|t| t.as_ref().map(|h| h.as_raw_handle() as usize))
        }
        let first = id();
        assert_eq!(first, id());
        let other = std::thread::spawn(id).join().unwrap();
        if let (Some(first), Some(other)) = (first, other) {
            assert_ne!(first, other);
        }
    }
}

/// Splits a wait duration into `(coarse_sleep, spin_tail)`: sleeps up to
/// [`SPIN_MARGIN`] before the deadline and spins the remaining tail.
fn sleep_spin_split(wait: Duration) -> (Duration, Duration) {
    if wait.is_zero() {
        return (Duration::ZERO, Duration::ZERO);
    }
    if wait > SPIN_MARGIN {
        (wait - SPIN_MARGIN, SPIN_MARGIN)
    } else {
        (Duration::ZERO, wait)
    }
}

/// Decide how much ordinary sleep remains after trying the timer. A failed
/// timer may already have consumed part or all of the wait.
fn coarse_wait(
    deadline: Instant,
    mut now: impl FnMut() -> Instant,
    timer: Option<impl FnOnce(Instant) -> bool>,
) -> Duration {
    let mut start = now();
    if let Some(wait) = timer {
        if deadline.saturating_duration_since(start) <= TIMER_MARGIN
            || wait(deadline - TIMER_MARGIN)
        {
            return Duration::ZERO;
        }
        start = now();
    }
    sleep_spin_split(deadline.saturating_duration_since(start)).0
}

pub(super) fn sleep_then_spin(wait: Duration) {
    if wait.is_zero() {
        return;
    }
    let Some(deadline) = Instant::now().checked_add(wait) else {
        return;
    };
    #[cfg(windows)]
    let timer = waitable::enabled().then_some(waitable::sleep_until);
    #[cfg(not(windows))]
    let timer = None::<fn(Instant) -> bool>;
    let coarse = coarse_wait(deadline, Instant::now, timer);
    if !coarse.is_zero() {
        std::thread::sleep(coarse);
    }
    while Instant::now() < deadline {
        std::hint::spin_loop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SIXTIETH: Duration = Duration::from_micros(16_667);

    #[test]
    fn bounded_relative_timer_requests() {
        assert_eq!(timer_request(Duration::ZERO), None);
        assert_eq!(timer_request(Duration::from_nanos(101)), Some((-2, 50)));
        assert_eq!(
            timer_request(Duration::from_micros(22_222)),
            Some((-222_220, 72))
        );
        assert_eq!(
            timer_request(Duration::from_millis(u64::from(u32::MAX) - 50)),
            None
        );
        assert_eq!(timer_request(Duration::MAX), None);
    }

    #[test]
    fn timer_uses_short_tail_and_failure_never_restarts_the_wait() {
        let began = Instant::now();
        for us in [16_667, 22_222] {
            let end = began + Duration::from_micros(us);
            assert_eq!(
                coarse_wait(
                    end,
                    || began,
                    Some(|wake| {
                        assert_eq!(wake, end - Duration::from_micros(600));
                        true
                    })
                ),
                Duration::ZERO
            );
            for spent in [0, 3_000, us + 500] {
                let mut times = [began, began + Duration::from_micros(spent)].into_iter();
                assert_eq!(
                    coarse_wait(end, || times.next().unwrap(), Some(|_| false)),
                    Duration::from_micros(us.saturating_sub(spent + 1500))
                );
            }
        }
        for end in [began, began + TIMER_MARGIN] {
            assert_eq!(
                coarse_wait(end, || began, Some(|_| panic!("short wait"))),
                Duration::ZERO
            );
        }
    }

    #[test]
    fn sleep_spin_split_keeps_zero_overhead_and_caps_spin_tail_at_1500us() {
        assert_eq!(
            sleep_spin_split(Duration::ZERO),
            (Duration::ZERO, Duration::ZERO)
        );
        assert_eq!(
            sleep_spin_split(Duration::from_micros(500)),
            (Duration::ZERO, Duration::from_micros(500))
        );
        assert_eq!(
            sleep_spin_split(Duration::from_micros(1500)),
            (Duration::ZERO, Duration::from_micros(1500))
        );
        assert_eq!(
            sleep_spin_split(Duration::from_micros(1501)),
            (Duration::from_micros(1), Duration::from_micros(1500))
        );
        assert_eq!(
            sleep_spin_split(SIXTIETH),
            (
                Duration::from_micros(16_667 - 1500),
                Duration::from_micros(1500)
            )
        );

        let t0 = Instant::now();
        sleep_then_spin(Duration::ZERO);
        assert!(t0.elapsed() < Duration::from_millis(5));

        sleep_then_spin(Duration::MAX);
    }
}
