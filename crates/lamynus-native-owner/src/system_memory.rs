// SPDX-License-Identifier: LGPL-2.1-or-later
/// A point-in-time physical-memory sample, excluding swap and dedicated VRAM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalMemory {
    pub total_bytes: u64,
    pub available_bytes: u64,
}

pub use lamynus_core::budget::memory::CommitMemory;

/// How long one system memory sample is reused. Admission checks run per curve and per
/// sample point while a body's display is built; on Windows `GetPerformanceInfo` walks every
/// process and costs milliseconds, which made one builder Enter take minutes. A sample this
/// young is as good as a fresh one for the safety margins the policy keeps.
#[cfg(any(windows, target_os = "linux"))]
const SAMPLE_REUSE: std::time::Duration = std::time::Duration::from_millis(25);

#[cfg(any(windows, target_os = "linux"))]
fn reuse_sample<T: Copy>(slot: &std::sync::Mutex<Option<(std::time::Instant, T)>>, fresh: impl FnOnce() -> Option<T>) -> Option<T> {
    let now = std::time::Instant::now();
    if let Some((at, value)) = *slot.lock().unwrap_or_else(|e| e.into_inner())
        && now.duration_since(at) < SAMPLE_REUSE {
        return Some(value);
    }
    let value = fresh()?;
    *slot.lock().unwrap_or_else(|e| e.into_inner()) = Some((now, value));
    Some(value)
}

#[cfg(windows)]
fn commit_from_pages(limit: usize, used: usize, page_size: usize) -> Option<CommitMemory> {
    if limit == 0 || used > limit || page_size == 0 { return None; }
    let page_size = u64::try_from(page_size).ok()?;
    Some(CommitMemory {
        limit_bytes: u64::try_from(limit).ok()?.checked_mul(page_size)?,
        used_bytes: u64::try_from(used).ok()?.checked_mul(page_size)?,
    })
}

/// System commit in bytes; the Windows fields are page counts, not bytes.
/// https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-performance_information
#[cfg(windows)]
pub fn commit_memory() -> Option<CommitMemory> {
    static LAST: std::sync::Mutex<Option<(std::time::Instant, CommitMemory)>> = std::sync::Mutex::new(None);
    reuse_sample(&LAST, commit_memory_now)
}

#[cfg(windows)]
fn commit_memory_now() -> Option<CommitMemory> {
    use windows_sys::Win32::System::ProcessStatus::{K32GetPerformanceInfo, PERFORMANCE_INFORMATION};
    let size = std::mem::size_of::<PERFORMANCE_INFORMATION>() as u32;
    let mut info = PERFORMANCE_INFORMATION { cb: size, ..Default::default() };
    // SAFETY: initialized writable structure and matching size; Windows retains
    // no pointer. Policy and byte arithmetic stay in safe Rust.
    if unsafe { K32GetPerformanceInfo(&mut info, size) } == 0 { return None; }
    commit_from_pages(info.CommitLimit, info.CommitTotal, info.PageSize)
}

#[cfg(not(windows))]
pub fn commit_memory() -> Option<CommitMemory> { None }

/// Process-wide diagnostics; peak values include all earlier work in this process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessMemory {
    pub working_set_bytes: u64,
    pub peak_working_set_bytes: u64,
    pub private_bytes: u64,
    pub peak_pagefile_bytes: u64,
}

#[cfg(windows)]
pub fn process_memory() -> Option<ProcessMemory> {
    use windows_sys::Win32::System::{ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX}, Threading::GetCurrentProcess};
    let mut info = PROCESS_MEMORY_COUNTERS_EX { cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
    // SAFETY: the pseudo-handle is valid for this process and Windows writes only
    // into the correctly sized EX structure for the duration of the call.
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), (&mut info as *mut PROCESS_MEMORY_COUNTERS_EX).cast::<PROCESS_MEMORY_COUNTERS>(), info.cb) };
    (ok != 0).then_some(ProcessMemory {
        working_set_bytes: info.WorkingSetSize as u64,
        peak_working_set_bytes: info.PeakWorkingSetSize as u64,
        private_bytes: info.PrivateUsage as u64,
        peak_pagefile_bytes: info.PeakPagefileUsage as u64,
    })
}

#[cfg(not(windows))]
pub fn process_memory() -> Option<ProcessMemory> { None }

#[cfg(any(windows, target_os = "linux"))]
pub fn physical_memory() -> Option<PhysicalMemory> {
    static LAST: std::sync::Mutex<Option<(std::time::Instant, PhysicalMemory)>> = std::sync::Mutex::new(None);
    reuse_sample(&LAST, physical_memory_now)
}

#[cfg(windows)]
fn physical_memory_now() -> Option<PhysicalMemory> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: Windows receives an initialized, correctly sized writable structure;
    // it retains no pointer. Platform access is isolated in the native owner.
    let ok = unsafe { GlobalMemoryStatusEx(&mut status) };
    (ok != 0 && status.ullTotalPhys > 0 && status.ullAvailPhys <= status.ullTotalPhys)
        .then_some(PhysicalMemory { total_bytes: status.ullTotalPhys, available_bytes: status.ullAvailPhys })
}

/// Linux: `MemTotal` and `MemAvailable` from `/proc/meminfo` (kB), the kernel's own estimate
/// of memory available to new work without swapping.
#[cfg(target_os = "linux")]
fn physical_memory_now() -> Option<PhysicalMemory> {
    meminfo(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

#[cfg(any(target_os = "linux", test))]
fn meminfo(text: &str) -> Option<PhysicalMemory> {
    let field = |name: &str| -> Option<u64> {
        let line = text.lines().find(|l| l.starts_with(name))?;
        let mut parts = line[name.len()..].split_whitespace();
        let value: u64 = parts.next()?.parse().ok()?;
        (parts.next()? == "kB").then_some(value)?.checked_mul(1024)
    };
    let (total, available) = (field("MemTotal:")?, field("MemAvailable:")?);
    (total > 0 && available <= total).then_some(PhysicalMemory { total_bytes: total, available_bytes: available })
}

#[cfg(target_os = "macos")]
pub fn physical_memory() -> Option<PhysicalMemory> {
    use std::mem::{MaybeUninit, offset_of, size_of};

    unsafe extern "C" {
        fn mach_port_deallocate(task: libc::mach_port_t, name: libc::mach_port_t) -> libc::kern_return_t;
    }

    let mut total = 0u64;
    let mut size = size_of::<u64>();
    let mut stats = MaybeUninit::<libc::vm_statistics64>::zeroed();
    let mut count = libc::HOST_VM_INFO64_COUNT;
    // SAFETY: sysctl writes at most the supplied byte count to total. Mach
    // receives aligned storage with its count in integer_t units. Release the
    // host send right after the call, including when the query fails.
    #[allow(deprecated)]
    let page_size = unsafe {
        if libc::sysctlbyname(c"hw.memsize".as_ptr(), (&mut total as *mut u64).cast(),
            &mut size, std::ptr::null_mut(), 0) != 0 || size != size_of::<u64>() || total == 0
        {
            return None;
        }
        let host = libc::mach_host_self();
        let status = libc::host_statistics64(host, libc::HOST_VM_INFO64, stats.as_mut_ptr().cast(), &mut count);
        mach_port_deallocate(libc::mach_task_self(), host);
        let required_bytes = offset_of!(libc::vm_statistics64, external_page_count) + size_of::<libc::natural_t>();
        if status != libc::KERN_SUCCESS || (count as usize) * size_of::<libc::integer_t>() < required_bytes {
            return None;
        }
        let page_size = libc::sysconf(libc::_SC_PAGESIZE);
        (page_size > 0).then_some(page_size as u64)?
    };
    // SAFETY: zeroed integer storage with the required stats fields filled.
    let stats = unsafe { stats.assume_init() };
    // Free already includes speculative pages. Account for pageable file-backed
    // memory without counting speculative pages twice or including anonymous memory.
    let free = u64::from(stats.free_count);
    let file_backed = u64::from(stats.external_page_count.saturating_sub(stats.speculative_count));
    let available = (free + file_backed).checked_mul(page_size)?.min(total);
    Some(PhysicalMemory { total_bytes: total, available_bytes: available })
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn physical_memory() -> Option<PhysicalMemory> {
    None
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn macos_reports_physical_memory() {
    let sample = physical_memory().expect("physical memory sample");
    assert!(sample.total_bytes >= 1024 * 1024);
    assert!(sample.available_bytes <= sample.total_bytes);
}

#[cfg(test)]
mod meminfo_tests {
    #[test]
    fn reads_total_and_available_in_bytes() {
        let m = super::meminfo("MemTotal:  8000 kB\nMemFree: 10 kB\nMemAvailable:   6000 kB\n").unwrap();
        assert_eq!((m.total_bytes, m.available_bytes), (8000 * 1024, 6000 * 1024));
        assert!(super::meminfo("MemTotal: 10 kB\nMemAvailable: 20 kB\n").is_none());
        assert!(super::meminfo("MemTotal: 10 kB\n").is_none());
        assert!(super::meminfo("MemTotal: x kB\nMemAvailable: 1 kB\n").is_none());
    }
}

/// Physical RAM capacity, not available RAM, swap or GPU memory.
pub fn physical_memory_bytes() -> Option<u64> {
    physical_memory().map(|sample| sample.total_bytes)
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn system_commit_reports_valid_byte_counts() {
        let sample = super::commit_memory().expect("system commit sample");
        assert!(sample.limit_bytes > 0 && sample.used_bytes <= sample.limit_bytes);
    }

    #[test]
    fn commit_page_conversion_checks_units_ranges_and_overflow() {
        assert_eq!(super::commit_from_pages(100, 40, 4096), Some(super::CommitMemory {
            limit_bytes: 409600, used_bytes: 163840,
        }));
        assert!(super::commit_from_pages(0, 0, 4096).is_none());
        assert!(super::commit_from_pages(100, 101, 4096).is_none());
        assert!(super::commit_from_pages(100, 40, 0).is_none());
        assert!(super::commit_from_pages(usize::MAX, 0, usize::MAX).is_none());
    }
    #[test]
    fn windows_reports_physical_capacity() {
        assert!(super::physical_memory_bytes().is_some_and(|bytes| bytes >= 1024 * 1024));
    }

    #[test]
    fn windows_reports_valid_available_ram() {
        let sample = super::physical_memory().expect("physical memory sample");
        assert!(sample.total_bytes >= 1024 * 1024);
        assert!(sample.available_bytes <= sample.total_bytes);
    }

    #[test]
    fn process_memory_reports_current_and_peak_values() {
        let memory = super::process_memory().expect("process memory sample");
        assert!(memory.working_set_bytes > 0 && memory.private_bytes > 0);
        assert!(memory.peak_working_set_bytes >= memory.working_set_bytes);
        assert!(memory.peak_pagefile_bytes >= memory.private_bytes);
    }
}
