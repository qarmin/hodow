//! `hodow net` - data integrity and throughput over loopback or against a peer, plus the NIC error counters.
//!
//! The checks themselves live in `hodow_net`; this turns their outcomes into findings of one run.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use hodow_common::{Finding, StepOutcome, Verdict};
use hodow_net::ifaces::{self, Interface};
use hodow_net::{Options, Outcome, Status};
use log::{error, info};

use crate::cli::NetArgs;
use crate::session::Session;

pub fn process_net(args: &NetArgs) {
    if let Some(bind) = &args.listen {
        listen(bind);
        return;
    }
    let options = Options {
        secs: args.secs.max(1),
        connections: args.connections.clamp(1, 64),
        packet_size: usize::try_from(args.packet_size).unwrap_or(1400),
        udp_kbit: args.udp_mbit.saturating_mul(1000),
    };
    let title = args.peer.as_ref().map_or_else(
        || "Network: loopback data integrity".to_string(),
        |peer| format!("Network: data integrity and throughput against {peer}"),
    );
    let session = Session::start("net", &title, &std::env::args().skip(1).collect::<Vec<_>>());
    let before = ifaces::interfaces();
    report_interfaces(&session, &before);

    let mut local_ip = None;
    let outcomes = match &args.peer {
        Some(peer) => run_peer(&session, peer, &options, &mut local_ip),
        None => run_loopback(&session, &options),
    };
    for outcome in &outcomes {
        emit(&session, finding_of(outcome));
    }
    if local_ip.is_some() {
        emit(&session, counter_finding(&before, local_ip));
    }
    session.finish(None);
}

/// Reports the finding and prints it, since nothing else shows a plain terminal run what it found
fn emit(session: &Session, finding: Finding) {
    let line = format!(
        "{:<13} {}{}",
        format!("{:?}", finding.verdict),
        finding.name,
        finding
            .detail
            .as_deref()
            .map_or_else(String::new, |detail| format!(" - {detail}"))
    );
    if finding.verdict.is_failure() {
        error!("{line}");
    } else {
        info!("{line}");
    }
    session.reporter().finding(finding);
}

fn verdict(status: Status) -> Verdict {
    match status {
        Status::Passed => Verdict::Passed,
        Status::Failed => Verdict::Failed,
    }
}

fn finding_of(outcome: &Outcome) -> Finding {
    Finding::new(outcome.name.clone(), verdict(outcome.status)).detail(outcome.detail.clone())
}

fn failed(name: &str, error: &std::io::Error) -> Outcome {
    Outcome {
        name: name.to_string(),
        status: Status::Failed,
        detail: error.to_string(),
    }
}

fn run_loopback(session: &Session, options: &Options) -> Vec<Outcome> {
    let mut step = session.reporter().step("Loopback").total(2).start();
    let mut outcomes = Vec::new();
    step.progress(0, Some("tcp"));
    outcomes.push(hodow_net::loopback::tcp_test(options).unwrap_or_else(|e| failed("tcp loopback", &e)));
    step.progress(1, Some("udp"));
    outcomes.push(hodow_net::loopback::udp_test(options).unwrap_or_else(|e| failed("udp loopback", &e)));
    step.finish(step_outcome(&outcomes));
    outcomes
}

fn run_peer(session: &Session, peer: &str, options: &Options, local_ip: &mut Option<IpAddr>) -> Vec<Outcome> {
    let mut step = session.reporter().step("Peer").total(3).start();
    let mut done = 0;
    let mut progress = |what: &str| {
        step.progress(done, Some(what));
        done += 1;
    };
    let outcomes = match hodow_net::peer::run(peer, options, &mut progress) {
        Ok(run) => {
            *local_ip = run.local_ip;
            run.outcomes
        }
        Err(error) => vec![failed("peer", &error)],
    };
    step.finish(step_outcome(&outcomes));
    outcomes
}

fn step_outcome(outcomes: &[Outcome]) -> StepOutcome {
    if outcomes.iter().any(|o| o.status == Status::Failed) {
        StepOutcome::Failed
    } else {
        StepOutcome::Done
    }
}

fn report_interfaces(session: &Session, interfaces: &[Interface]) {
    let physical: Vec<&Interface> = interfaces.iter().filter(|i| i.physical).collect();
    if physical.is_empty() {
        emit(
            session,
            Finding::new("network interfaces", Verdict::NotSupported)
                .detail("no NIC found in /sys/class/net (virtual interfaces only, or not Linux)"),
        );
        return;
    }
    for interface in physical {
        let name = format!("interface {}", interface.name);
        let linked = interface.carrier != Some(false) && interface.operstate.as_deref() != Some("down");
        let detail = format!("{}{}", interface.describe(), driver_note(&interface.name));
        let finding = if linked {
            Finding::new(name, Verdict::Passed)
        } else {
            Finding::new(name, Verdict::Skipped)
        };
        emit(session, finding.detail(detail));
    }
}

#[cfg(target_os = "linux")]
fn driver_note(interface: &str) -> String {
    use hodow_net::ethtool;
    let Some(info) = ethtool::driver_info(interface) else {
        return String::new();
    };
    let mut note = format!(", ethtool: {} {}", info.driver, info.version);
    if !info.firmware.is_empty() {
        note.push_str(&format!(", firmware {}", info.firmware));
    }
    if !info.bus.is_empty() {
        note.push_str(&format!(", {}", info.bus));
    }
    if ethtool::link_detected(interface) == Some(false) {
        note.push_str(", the driver reports no link");
    }
    note
}

#[cfg(not(target_os = "linux"))]
fn driver_note(_interface: &str) -> String {
    String::new()
}

/// Error counters of the NIC that carried the peer traffic (every NIC when it cannot be told), before the run against now
fn counter_finding(before: &[Interface], local_ip: Option<IpAddr>) -> Finding {
    let used = local_ip.and_then(ifaces::interface_of);
    let after = ifaces::interfaces();
    let watched = |interface: &&Interface| match &used {
        Some(name) => *name == interface.name,
        None => interface.physical,
    };
    let before: Vec<Interface> = before.iter().filter(watched).cloned().collect();
    let after: Vec<Interface> = after.iter().filter(watched).cloned().collect();
    let scope = used.unwrap_or_else(|| "every NIC".to_string());
    if after.iter().all(|interface| interface.counters.is_empty()) {
        return Finding::new("nic error counters", Verdict::NotSupported)
            .detail(format!("{scope}: the kernel exposes no statistics for it"));
    }
    let grown = ifaces::counter_growth(&before, &after);
    if grown.is_empty() {
        Finding::new("nic error counters", Verdict::Passed)
            .detail(format!("{scope}: no error counter grew during the run"))
    } else {
        let list: Vec<String> = grown
            .iter()
            .map(|(interface, counter, delta)| format!("{interface} {counter} +{delta}"))
            .collect();
        Finding::new("nic error counters", Verdict::Failed).detail(format!("{scope}: {}", list.join(", ")))
    }
}

fn listen(bind: &str) {
    let address: SocketAddr = match bind.parse() {
        Ok(address) => address,
        Err(e) => {
            error!("--listen {bind}: {e} (expected ADDR:PORT, e.g. 0.0.0.0:7979)");
            std::process::exit(2);
        }
    };
    let stop = Arc::new(AtomicBool::new(false));
    {
        let stop = stop.clone();
        let _ = ctrlc::set_handler(move || stop.store(true, Ordering::Relaxed));
    }
    info!(
        "Waiting for `hodow net --peer <this machine>:{}`; Ctrl+C stops",
        address.port()
    );
    let log = |line: String| info!("{line}");
    if let Err(e) = hodow_net::server::run(address, &stop, &log) {
        error!("cannot serve on {address}: {e}");
        std::process::exit(1);
    }
    std::thread::sleep(Duration::from_millis(100));
}
