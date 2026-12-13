//! The client half of a test between two machines.

use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

use crate::proto::{Header, Mode, Report};
use crate::{Options, Outcome, mbit_per_sec, seed_for, tcp, tcp_findings, udp, udp_findings};

pub struct PeerRun {
    pub outcomes: Vec<Outcome>,
    /// The local address the traffic left from, to find the NIC that carried it
    pub local_ip: Option<IpAddr>,
}

fn connect(addr: SocketAddr) -> io::Result<TcpStream> {
    let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))?;
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(tcp::IO_TIMEOUT))?;
    Ok(stream)
}

fn resolve(addr: &str) -> io::Result<SocketAddr> {
    addr.to_socket_addrs()?
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("{addr} does not resolve")))
}

pub fn run(addr: &str, options: &Options, progress: &mut dyn FnMut(&str)) -> io::Result<PeerRun> {
    let peer = resolve(addr)?;
    let first = connect(peer).map_err(|e| io::Error::new(e.kind(), format!("cannot reach {peer}: {e}")))?;
    let local_ip = first.local_addr().ok().map(|a| a.ip());
    drop(first);
    let mut outcomes = Vec::new();
    progress("tcp upload");
    outcomes.push(tcp_upload(peer, options));
    progress("tcp download");
    outcomes.push(tcp_download(peer, options));
    progress("udp");
    outcomes.push(udp_test(peer, options)?);
    Ok(PeerRun { outcomes, local_ip })
}

fn header(mode: Mode, seed: u64, options: &Options) -> Header {
    Header {
        mode,
        secs: u32::try_from(options.secs).unwrap_or(u32::MAX),
        seed,
        packet_size: u32::try_from(options.packet_size).unwrap_or(1400),
    }
}

fn tcp_upload(peer: SocketAddr, options: &Options) -> Outcome {
    let connections = options.connections.max(1);
    let started = Instant::now();
    let mut failures = Vec::new();
    let mut total = 0u64;
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..connections)
            .map(|index| {
                scope.spawn(move || -> io::Result<(u64, Report)> {
                    let mut stream = connect(peer)?;
                    let seed = seed_for(index as u64);
                    header(Mode::TcpUpload, seed, options).write_to(&mut stream)?;
                    let sent = tcp::send_pattern(&mut stream, seed, options.secs)?;
                    Ok((sent, Report::read_from(&mut stream)?))
                })
            })
            .collect();
        for handle in handles {
            match handle
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("worker panicked")))
            {
                Ok((sent, report)) => {
                    failures.extend(tcp_findings(sent, &report));
                    total += report.units;
                }
                Err(e) => failures.push(e.to_string()),
            }
        }
    });
    let elapsed = started.elapsed().as_secs_f64();
    Outcome::new(
        "peer tcp upload",
        &failures,
        format!(
            "{connections} connection(s), {:.1} MB verified by the peer, {:.0} Mbit/s",
            total as f64 / 1e6,
            mbit_per_sec(total, elapsed)
        ),
    )
}

fn tcp_download(peer: SocketAddr, options: &Options) -> Outcome {
    let connections = options.connections.max(1);
    let started = Instant::now();
    let mut failures = Vec::new();
    let mut total = 0u64;
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..connections)
            .map(|index| {
                scope.spawn(move || -> io::Result<Report> {
                    let mut stream = connect(peer)?;
                    let seed = seed_for(index as u64);
                    header(Mode::TcpDownload, seed, options).write_to(&mut stream)?;
                    tcp::verify_stream(&mut stream, seed)
                })
            })
            .collect();
        for handle in handles {
            match handle
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("worker panicked")))
            {
                Ok(report) => {
                    failures.extend(tcp_findings(report.units, &report));
                    if report.units == 0 {
                        failures.push("no data arrived".into());
                    }
                    total += report.units;
                }
                Err(e) => failures.push(e.to_string()),
            }
        }
    });
    let elapsed = started.elapsed().as_secs_f64();
    Outcome::new(
        "peer tcp download",
        &failures,
        format!(
            "{connections} connection(s), {:.1} MB verified here, {:.0} Mbit/s",
            total as f64 / 1e6,
            mbit_per_sec(total, elapsed)
        ),
    )
}

fn udp_test(peer: SocketAddr, options: &Options) -> io::Result<Outcome> {
    let mut control = connect(peer)?;
    let seed = seed_for(0);
    header(Mode::Udp, seed, options).write_to(&mut control)?;
    let mut ready = [0u8; 1];
    control.read_exact(&mut ready)?;
    if ready[0] != 1 {
        return Ok(Outcome::new(
            "peer udp",
            &["the peer is busy with another udp test".to_string()],
            String::new(),
        ));
    }
    let bind: SocketAddr = if peer.is_ipv4() {
        ([0, 0, 0, 0], 0).into()
    } else {
        ([0u16; 8], 0).into()
    };
    let socket = UdpSocket::bind(bind)?;
    let sent = udp::send(&socket, peer, seed, options.packet_size, options.udp_kbit, options.secs)?;
    std::thread::sleep(Duration::from_millis(300));
    control.write_all(&[1])?;
    let report = Report::read_from(&mut control)?;
    let (failures, summary) = udp_findings(sent, &report);
    Ok(Outcome::new("peer udp", &failures, summary))
}
