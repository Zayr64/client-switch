//! The current thread's priority and cores. Externs from `kernel/svc.h` and `kernel/thread.h`,
//! libnx 4.12.0.

/// Horizon priorities run 0x00 (most urgent) to 0x3F. 0x2C is the main thread's usual priority;
/// 0x3B on cores 0–2 (0x3F on core 3) enables preemption among equals (thread.h).
pub const PRIORITY_RANGE: core::ops::RangeInclusive<i32> = 0x00..=0x3F;

#[cfg(target_os = "horizon")]
mod ffi {
    extern "C" {
        pub fn threadGetCurHandle() -> u32;
        pub fn svcSetThreadPriority(handle: u32, priority: u32) -> u32;
        pub fn svcGetThreadCoreMask(preferred_core: *mut i32, affinity_mask: *mut u64, handle: u32) -> u32;
        pub fn svcGetInfo(out: *mut u64, id0: u32, handle: u32, id1: u64) -> u32;
    }
}

/// Sets the calling thread's priority, `0x00..=0x3F`, lower is more urgent. The process's
/// priority mask can refuse a value inside the range.
#[cfg(target_os = "horizon")]
pub fn set_current_priority(prio: i32) -> anyhow::Result<()> {
    anyhow::ensure!(
        PRIORITY_RANGE.contains(&prio),
        "set thread priority {prio:#x}: outside 0x00..=0x3f"
    );
    // SAFETY: the calling thread's own handle and a priority in range.
    let rc = unsafe { ffi::svcSetThreadPriority(ffi::threadGetCurHandle(), prio as u32) };
    if rc != 0 {
        return Err(crate::nx_error("set thread priority", rc));
    }
    Ok(())
}

/// The cores the calling thread may run on, one bit per core; 0 if the kernel refuses.
#[cfg(target_os = "horizon")]
pub fn core_mask() -> u64 {
    let (mut preferred, mut mask) = (0i32, 0u64);
    // SAFETY: both out-pointers are locals; the calling thread's own handle.
    let rc = unsafe { ffi::svcGetThreadCoreMask(&mut preferred, &mut mask, ffi::threadGetCurHandle()) };
    if rc == 0 {
        mask
    } else {
        0
    }
}

/// `InfoType_ThreadTickCount`: 25 from firmware 13.0.0, `0xF0000002` before it.
#[cfg(target_os = "horizon")]
const THREAD_TICKS: [u32; 2] = [25, 0xF000_0002];

/// The threads [`note_current`] has seen, by name and kernel handle.
#[cfg(target_os = "horizon")]
static NOTED: std::sync::Mutex<Vec<(String, u32)>> = std::sync::Mutex::new(Vec::new());

/// Notes the calling thread under `name`, so [`cpu_times`] reads its CPU time. Once a thread.
#[cfg(target_os = "horizon")]
pub fn note_current(name: &str) {
    // SAFETY: no arguments; the calling thread's own handle.
    let handle = unsafe { ffi::threadGetCurHandle() };
    let mut noted = NOTED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if !noted.iter().any(|(_, h)| *h == handle) {
        noted.push((name.to_owned(), handle));
    }
}

/// The CPU time each noted thread has used on every core since it started, in nanoseconds. A
/// thread that has ended drops out: the kernel no longer knows its handle.
#[cfg(target_os = "horizon")]
pub fn cpu_times() -> Vec<(String, u64)> {
    let mut noted = NOTED.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut times = Vec::with_capacity(noted.len());
    noted.retain(|(name, handle)| {
        let ticks = THREAD_TICKS.iter().find_map(|&id| {
            let mut out = 0u64;
            // SAFETY: `out` is a local; a stale handle is an error result, not a fault.
            let rc = unsafe { ffi::svcGetInfo(&mut out, id, *handle, u64::MAX) };
            (rc == 0).then_some(out)
        });
        if let Some(ticks) = ticks {
            times.push((name.clone(), crate::rt::ticks_to_ns(ticks)));
        }
        ticks.is_some()
    });
    times
}
