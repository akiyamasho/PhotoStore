//! File validity uses a fixed ceiling. Admission for new work depends on the host.
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Aggregate encoded image bytes per recording, excluding action labels.
pub const MAX_RECORDING_BYTES: usize = 2usize << 30;
const FALLBACK: usize = 256 << 20;

/// Leave room for the document, history, temporary codec buffers and other apps.
/// Use a short-lived sample so a long drawing session follows memory pressure
/// without running an OS memory probe on every brush stroke.
pub fn recording_budget_bytes() -> usize {
    #[cfg(target_arch = "wasm32")]
    return FALLBACK;

    #[cfg(not(target_arch = "wasm32"))]
    {
        static SAMPLE: Mutex<Option<(Instant, usize)>> = Mutex::new(None);
        let mut sample = SAMPLE.lock().unwrap_or_else(|err| err.into_inner());
        if let Some((at, budget)) = *sample
            && at.elapsed() < Duration::from_secs(3)
        {
            return budget;
        }
        let bytes = host_memory().map_or(FALLBACK, |(ram, available)| (MAX_RECORDING_BYTES as u64).min(ram / 16).min(available / 5) as usize);
        *sample = Some((Instant::now(), bytes));
        bytes
    }
}

#[cfg(target_os = "macos")]
fn host_memory() -> Option<(u64, u64)> {
    use std::process::Command;
    use std::sync::OnceLock;

    static PHYSICAL: OnceLock<Option<u64>> = OnceLock::new();
    let ram = (*PHYSICAL.get_or_init(|| {
        let out = Command::new("/usr/sbin/sysctl").args(["-n", "hw.memsize"]).output().ok()?;
        String::from_utf8(out.stdout).ok()?.trim().parse().ok()
    }))?;
    let out = Command::new("/usr/bin/vm_stat").env("LC_ALL", "C").output().ok()?;
    let report = String::from_utf8(out.stdout).ok()?;
    let size = report.lines().next()?.split_once("page size of ")?.1.split_whitespace().next()?.parse::<u64>().ok()?;
    let pages = |key: &str| -> Option<u64> { report.lines().find_map(|row| row.strip_prefix(key))?.trim().trim_end_matches('.').parse().ok() };
    // Inactive and speculative pages overlap file-backed pages. Only count
    // reclaimable cache once. Never count compressed pages or swap space.
    let reclaimable = pages("Pages inactive:")?.checked_add(pages("Pages speculative:")?)?.min(pages("File-backed pages:")?);
    let available = pages("Pages free:")?.checked_add(reclaimable)?.checked_mul(size)?;
    Some((ram, available))
}

#[cfg(target_os = "linux")]
fn host_memory() -> Option<(u64, u64)> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let bytes =
        |key: &str| -> Option<u64> { info.lines().find_map(|l| l.strip_prefix(key))?.split_whitespace().next()?.parse::<u64>().ok()?.checked_mul(1024) };
    let mut ram = bytes("MemTotal:")?;
    let mut available = bytes("MemAvailable:")?;
    let cgroup = |file| std::fs::read_to_string(file).ok()?.trim().parse::<u64>().ok();
    if let (Some(limit), Some(used)) = (cgroup("/sys/fs/cgroup/memory.max"), cgroup("/sys/fs/cgroup/memory.current")) {
        ram = ram.min(limit);
        available = available.min(limit.saturating_sub(used));
    }
    Some((ram, available))
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_arch = "wasm32")))]
fn host_memory() -> Option<(u64, u64)> {
    None
}
