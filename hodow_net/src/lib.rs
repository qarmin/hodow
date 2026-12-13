//! Network checks: every byte and datagram is regenerated and compared on the receiving side, over loopback or between two machines
//! (`hodow net --listen` on one, `hodow net --peer` on the other), next to the kernel's error counters for the NICs involved.
//! Only `std::net` is needed; the NIC details come from `/sys` and one ioctl on Linux.

pub mod crc;
#[cfg(target_os = "linux")]
pub mod ethtool;
pub mod ifaces;
pub mod loopback;
pub mod pattern;
pub mod peer;
pub mod proto;
pub mod server;
pub mod tcp;
pub mod udp;

use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Passed,
    Failed,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub name: String,
    pub status: Status,
    pub detail: String,
}

impl Outcome {
    pub fn new(name: &str, failures: &[String], summary: String) -> Self {
        if failures.is_empty() {
            Self {
                name: name.into(),
                status: Status::Passed,
                detail: summary,
            }
        } else {
            Self {
                name: name.into(),
                status: Status::Failed,
                detail: format!("{}; {summary}", failures.join("; ")),
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub secs: u64,
    pub connections: usize,
    pub packet_size: usize,
    pub udp_kbit: u32,
}

/// More lost datagrams than this share of what was sent fails a UDP test
pub const MAX_UDP_LOSS: f64 = 0.005;

pub fn mbit_per_sec(bytes: u64, secs: f64) -> f64 {
    if secs > 0.0 {
        bytes as f64 * 8.0 / 1e6 / secs
    } else {
        0.0
    }
}

fn seed_for(index: u64) -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos() as u64);
    nanos ^ index.wrapping_add(1).wrapping_mul(0x1234_5678_9ABC_DEF1)
}

/// What a UDP receiver's report says, against how many datagrams the sender put on the wire
fn udp_findings(sent: u64, report: &proto::Report) -> (Vec<String>, String) {
    let lost = sent.saturating_sub(report.units);
    let loss = if sent > 0 { lost as f64 / sent as f64 } else { 0.0 };
    let mut failures = Vec::new();
    if report.bad > 0 {
        failures.push(format!("{} corrupted datagram(s)", report.bad));
    }
    if loss > MAX_UDP_LOSS {
        failures.push(format!("{:.2}% lost", loss * 100.0));
    }
    let summary = format!(
        "{sent} sent, {} received, {lost} lost ({:.3}%), {} corrupted, {} duplicated, {} reordered",
        report.units,
        loss * 100.0,
        report.bad,
        report.duplicates,
        report.reordered
    );
    (failures, summary)
}

fn tcp_findings(sent: u64, report: &proto::Report) -> Vec<String> {
    let mut failures = Vec::new();
    if report.bad > 0 {
        failures.push(format!(
            "{} wrong byte(s), the first at offset {}",
            report.bad,
            report.first_bad().unwrap_or(0)
        ));
    }
    if sent != report.units {
        failures.push(format!("{sent} bytes sent but {} received", report.units));
    }
    failures
}
