//! Runtime resource detection and adaptive API/indexing limits.

use std::sync::OnceLock;

use serde::Serialize;
use sysinfo::System;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum HardwareTier {
    Low,
    Mid,
    High,
}

/// Adaptive limits derived from CPU and RAM available on this machine.
#[derive(Debug, Clone, Serialize)]
pub struct HardwareLimits {
    pub logical_cpus: usize,
    pub total_memory_mb: u64,
    pub tier: HardwareTier,
    pub index_threads: usize,
    pub max_file_bytes: u64,
    pub max_regex_files: usize,
    pub max_regex_file_bytes: u64,
    pub max_regex_matches: usize,
    pub index_validate_samples: usize,
    pub index_validate_max_checks: usize,
    pub sqlite_cache_size_kb: i32,
    pub sqlite_mmap_bytes: i64,
    pub max_context_chunks: usize,
}

static LIMITS: OnceLock<HardwareLimits> = OnceLock::new();

/// Detect hardware once and return cached adaptive limits for this process.
pub fn hardware_limits() -> &'static HardwareLimits {
    LIMITS.get_or_init(detect)
}

fn detect() -> HardwareLimits {
    let logical_cpus = std::thread::available_parallelism()
        .map(|p| p.get())
        .unwrap_or(2)
        .max(1);

    let total_memory_mb = detect_total_memory_mb().max(512);
    let tier = tier_from(logical_cpus, total_memory_mb);

    HardwareLimits {
        logical_cpus,
        total_memory_mb,
        tier,
        index_threads: index_threads_for(tier, logical_cpus),
        max_file_bytes: max_file_bytes_for(tier),
        max_regex_files: max_regex_files_for(tier),
        max_regex_file_bytes: max_regex_file_bytes_for(tier),
        max_regex_matches: max_regex_matches_for(tier),
        index_validate_samples: index_validate_samples_for(tier),
        index_validate_max_checks: index_validate_max_checks_for(tier),
        sqlite_cache_size_kb: sqlite_cache_size_kb_for(tier),
        sqlite_mmap_bytes: sqlite_mmap_bytes_for(tier),
        max_context_chunks: max_context_chunks_for(tier),
    }
}

fn detect_total_memory_mb() -> u64 {
    let mut sys = System::new();
    sys.refresh_memory();
    let bytes = sys.total_memory();
    if bytes == 0 {
        return 8_192;
    }
    bytes / (1024 * 1024)
}

fn tier_from(logical_cpus: usize, total_memory_mb: u64) -> HardwareTier {
    let cpu_tier = if logical_cpus <= 2 {
        HardwareTier::Low
    } else if logical_cpus <= 6 {
        HardwareTier::Mid
    } else {
        HardwareTier::High
    };
    let mem_tier = if total_memory_mb < 6_144 {
        HardwareTier::Low
    } else if total_memory_mb < 16_384 {
        HardwareTier::Mid
    } else {
        HardwareTier::High
    };
    cpu_tier.min(mem_tier)
}

fn env_usize(name: &str) -> Option<usize> {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|&n| n > 0)
}

fn env_u64(name: &str) -> Option<u64> {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|&n| n > 0)
}

fn index_threads_for(tier: HardwareTier, logical_cpus: usize) -> usize {
    if let Some(n) = env_usize("RELIQ_INDEX_THREADS") {
        return n;
    }
    match tier {
        HardwareTier::Low => (logical_cpus / 2).max(1).min(2),
        HardwareTier::Mid => logical_cpus.saturating_sub(1).clamp(2, 4),
        HardwareTier::High => logical_cpus.saturating_sub(1).clamp(3, 8),
    }
}

fn max_file_bytes_for(tier: HardwareTier) -> u64 {
    if let Some(mb) = env_u64("RELIQ_MAX_FILE_MB") {
        return mb * 1024 * 1024;
    }
    match tier {
        HardwareTier::Low => 2 * 1024 * 1024,
        HardwareTier::Mid => 8 * 1024 * 1024,
        HardwareTier::High => 16 * 1024 * 1024,
    }
}

fn max_regex_files_for(tier: HardwareTier) -> usize {
    if let Some(n) = env_usize("RELIQ_MAX_REGEX_FILES") {
        return n;
    }
    match tier {
        HardwareTier::Low => 40,
        HardwareTier::Mid => 120,
        HardwareTier::High => 300,
    }
}

fn max_regex_file_bytes_for(tier: HardwareTier) -> u64 {
    if let Some(kb) = env_u64("RELIQ_MAX_REGEX_FILE_KB") {
        return kb * 1024;
    }
    match tier {
        HardwareTier::Low => 128 * 1024,
        HardwareTier::Mid => 512 * 1024,
        HardwareTier::High => 2 * 1024 * 1024,
    }
}

fn max_regex_matches_for(tier: HardwareTier) -> usize {
    match tier {
        HardwareTier::Low => 12,
        HardwareTier::Mid => 25,
        HardwareTier::High => 40,
    }
}

fn index_validate_samples_for(tier: HardwareTier) -> usize {
    match tier {
        HardwareTier::Low => 24,
        HardwareTier::Mid => 48,
        HardwareTier::High => 96,
    }
}

fn index_validate_max_checks_for(tier: HardwareTier) -> usize {
    match tier {
        HardwareTier::Low => 80,
        HardwareTier::Mid => 200,
        HardwareTier::High => 400,
    }
}

fn sqlite_cache_size_kb_for(tier: HardwareTier) -> i32 {
    match tier {
        HardwareTier::Low => -16_384,
        HardwareTier::Mid => -64_000,
        HardwareTier::High => -131_072,
    }
}

fn sqlite_mmap_bytes_for(tier: HardwareTier) -> i64 {
    match tier {
        HardwareTier::Low => 64 * 1024 * 1024,
        HardwareTier::Mid => 256 * 1024 * 1024,
        HardwareTier::High => 512 * 1024 * 1024,
    }
}

fn max_context_chunks_for(tier: HardwareTier) -> usize {
    match tier {
        HardwareTier::Low => 6,
        HardwareTier::Mid => 12,
        HardwareTier::High => 20,
    }
}

/// Human-readable truncation note for file API responses.
pub fn file_truncation_notice(max_bytes: u64) -> String {
    let mb = max_bytes as f64 / (1024.0 * 1024.0);
    if mb >= 1.0 {
        format!("\n\n… [truncated — file exceeds {mb:.0} MiB API limit] …")
    } else {
        let kb = max_bytes as f64 / 1024.0;
        format!("\n\n… [truncated — file exceeds {kb:.0} KiB API limit] …")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits_for(cpus: usize, mem_mb: u64) -> HardwareLimits {
        let tier = tier_from(cpus, mem_mb);
        HardwareLimits {
            logical_cpus: cpus,
            total_memory_mb: mem_mb,
            tier,
            index_threads: index_threads_for(tier, cpus),
            max_file_bytes: max_file_bytes_for(tier),
            max_regex_files: max_regex_files_for(tier),
            max_regex_file_bytes: max_regex_file_bytes_for(tier),
            max_regex_matches: max_regex_matches_for(tier),
            index_validate_samples: index_validate_samples_for(tier),
            index_validate_max_checks: index_validate_max_checks_for(tier),
            sqlite_cache_size_kb: sqlite_cache_size_kb_for(tier),
            sqlite_mmap_bytes: sqlite_mmap_bytes_for(tier),
            max_context_chunks: max_context_chunks_for(tier),
        }
    }

    #[test]
    fn low_tier_has_tighter_caps_than_high() {
        let low = limits_for(2, 4_096);
        let high = limits_for(16, 32_768);
        assert!(low.index_threads <= high.index_threads);
        assert!(low.max_file_bytes < high.max_file_bytes);
        assert!(low.max_regex_files < high.max_regex_files);
        assert!(low.sqlite_mmap_bytes < high.sqlite_mmap_bytes);
    }

    #[test]
    fn tier_uses_more_conservative_of_cpu_and_ram() {
        assert_eq!(tier_from(16, 4_096), HardwareTier::Low);
        assert_eq!(tier_from(2, 32_768), HardwareTier::Low);
        assert_eq!(tier_from(8, 16_384), HardwareTier::High);
    }

    #[test]
    fn detect_returns_sane_defaults() {
        let limits = hardware_limits();
        assert!(limits.logical_cpus >= 1);
        assert!(limits.index_threads >= 1);
        assert!(limits.max_file_bytes >= 1024 * 1024);
    }
}
