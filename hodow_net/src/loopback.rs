//! The same checks against this machine's own loopback: the stack, the memory and the CPU, but no NIC.

use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::proto::Report;
use crate::{Options, Outcome, mbit_per_sec, seed_for, tcp, tcp_findings, udp, udp_findings};

const LOCALHOST: Ipv4Addr = Ipv4Addr::LOCALHOST;

pub fn tcp_test(options: &Options) -> io::Result<Outcome> {
    let listener = TcpListener::bind((LOCALHOST, 0))?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let connections = options.connections.max(1);
    let started = Instant::now();
    let mut failures = Vec::new();
    let (mut sent_total, mut received_total, mut bad_total, mut first_bad) = (0u64, 0u64, 0u64, None);
    std::thread::scope(|scope| {
        let senders: Vec<_> = (0..connections)
            .map(|index| {
                scope.spawn(move || -> io::Result<u64> {
                    let mut stream = TcpStream::connect((LOCALHOST, port))?;
                    let seed = seed_for(index as u64);
                    stream.write_all(&seed.to_le_bytes())?;
                    tcp::send_pattern(&mut stream, seed, options.secs)
                })
            })
            .collect();
        let mut receivers = Vec::new();
        while receivers.len() < connections {
            match listener.accept() {
                Ok((mut stream, _)) => receivers.push(scope.spawn(move || -> io::Result<Report> {
                    stream.set_nonblocking(false)?;
                    stream.set_read_timeout(Some(tcp::IO_TIMEOUT))?;
                    let mut seed = [0u8; 8];
                    stream.read_exact(&mut seed)?;
                    tcp::verify_stream(&mut stream, u64::from_le_bytes(seed))
                })),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    if senders.iter().all(std::thread::ScopedJoinHandle::is_finished) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(e) => {
                    failures.push(format!("accept: {e}"));
                    break;
                }
            }
        }
        for sender in senders {
            match sender
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("sender panicked")))
            {
                Ok(sent) => sent_total += sent,
                Err(e) => failures.push(format!("send: {e}")),
            }
        }
        for receiver in receivers {
            match receiver
                .join()
                .unwrap_or_else(|_| Err(io::Error::other("receiver panicked")))
            {
                Ok(report) => {
                    received_total += report.units;
                    bad_total += report.bad;
                    first_bad = first_bad.or(report.first_bad());
                }
                Err(e) => failures.push(format!("receive: {e}")),
            }
        }
    });
    let elapsed = started.elapsed().as_secs_f64();
    failures.extend(tcp_findings(
        sent_total,
        &Report {
            units: received_total,
            bad: bad_total,
            first_bad: first_bad.unwrap_or(crate::proto::NONE),
            ..Report::default()
        },
    ));
    Ok(Outcome::new(
        "tcp loopback",
        &failures,
        format!(
            "{connections} connection(s), {:.1} MB verified, {:.0} Mbit/s",
            received_total as f64 / 1e6,
            mbit_per_sec(received_total, elapsed)
        ),
    ))
}

pub fn udp_test(options: &Options) -> io::Result<Outcome> {
    let receiver_socket = UdpSocket::bind((LOCALHOST, 0))?;
    receiver_socket.set_read_timeout(Some(Duration::from_millis(100)))?;
    let target = SocketAddr::from((LOCALHOST, receiver_socket.local_addr()?.port()));
    let sender_socket = UdpSocket::bind((LOCALHOST, 0))?;
    let seed = seed_for(0);
    let done = AtomicBool::new(false);
    let (sent, report) = std::thread::scope(|scope| -> io::Result<(u64, Report)> {
        let receiver = scope.spawn(|| {
            let mut receiver = udp::Receiver::new(seed);
            let mut buf = vec![0u8; 70_000];
            loop {
                match receiver_socket.recv(&mut buf) {
                    Ok(n) => receiver.accept(&buf[..n]),
                    Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => {
                        if done.load(Ordering::Acquire) {
                            return receiver.report();
                        }
                    }
                    Err(_) => return receiver.report(),
                }
            }
        });
        let sent = udp::send(
            &sender_socket,
            target,
            seed,
            options.packet_size,
            options.udp_kbit,
            options.secs,
        );
        done.store(true, Ordering::Release);
        let report = receiver.join().map_err(|_| io::Error::other("receiver panicked"))?;
        Ok((sent?, report))
    })?;
    let (failures, summary) = udp_findings(sent, &report);
    Ok(Outcome::new("udp loopback", &failures, summary))
}
