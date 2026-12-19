//! Result file format: one JSON document per benchmark run, written to `benchmarks/results/`.
//! A result without its metadata is discarded (PERFORMANCE_BUDGET statistical rules).

use crate::stats::{Direction, Summary};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

pub const SCHEMA: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchResult {
    pub schema: u32,
    pub tool: String,
    pub benchmark: String,
    pub meta: Meta,
    pub metrics: BTreeMap<String, Metric>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meta {
    /// What was measured, e.g. "Alacritty 0.15.1" or "MyTerm 0.1.0 (abc1234)". Supplied by the operator.
    pub subject: String,
    pub os: String,
    pub os_version: String,
    pub arch: String,
    pub cpu: String,
    pub unix_time: u64,
    pub commit: Option<String>,
    pub notes: Option<String>,
    /// Benchmark parameters (corpus kind, size, seed, runs, …), for reproducibility.
    pub params: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metric {
    pub unit: String,
    pub direction: Direction,
    pub summary: Summary,
    pub samples: Vec<f64>,
}

impl Meta {
    pub fn collect(subject: &str, commit: Option<String>, notes: Option<String>) -> Meta {
        let cpu = sysinfo::System::new()
            .map(|mut sys| {
                sys.refresh_cpu_all();
                sys.cpus()
                    .first()
                    .map(|c| c.brand().trim().to_string())
                    .unwrap_or_default()
            })
            .unwrap_or_default();
        Meta {
            subject: subject.to_string(),
            os: sysinfo::System::name()
                .ok()
                .unwrap_or_else(|| std::env::consts::OS.to_string()),
            os_version: sysinfo::System::os_version().unwrap_or_default(),
            arch: std::env::consts::ARCH.to_string(),
            cpu,
            unix_time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            commit,
            notes,
            params: BTreeMap::new(),
        }
    }
}
