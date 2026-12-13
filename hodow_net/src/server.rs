//! `hodow net --listen`: the other end of a peer test. Serves any number of clients; one UDP test at a time.

use std::io::{self, Read};
use std::net::{SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, TryLockError};
use std::time::{Duration, Instant};

use crate::proto::{Header, Mode};
use crate::{tcp, udp};

const UDP_GRACE: Duration = Duration::from_secs(30);

/// Serves until `stop` is set. Everything notable goes to `log`.
pub fn run(bind: SocketAddr, stop: &AtomicBool, log: &(dyn Fn(String) + Sync)) -> io::Result<()> {
    let listener = TcpListener::bind(bind)?;
    listener.set_nonblocking(true)?;
    let udp_socket = UdpSocket::bind(listener.local_addr()?)?;
    udp_socket.set_read_timeout(Some(Duration::from_millis(100)))?;
    let udp_slot = Mutex::new(());
    log(format!("listening on {} (tcp and udp)", listener.local_addr()?));
    std::thread::scope(|scope| {
        let (udp_socket, udp_slot) = (&udp_socket, &udp_slot);
        while !stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, peer)) => {
                    scope.spawn(move || match serve_one(stream, peer, udp_socket, udp_slot) {
                        Ok(what) => log(format!("{peer}: {what}")),
                        Err(error) => log(format!("{peer}: {error}")),
                    });
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(50)),
                Err(e) => return Err(e),
            }
        }
        Ok(())
    })
}

fn serve_one(mut stream: TcpStream, peer: SocketAddr, udp_socket: &UdpSocket, slot: &Mutex<()>) -> io::Result<String> {
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let header = Header::read_from(&mut stream)?;
    match header.mode {
        Mode::TcpUpload => {
            let report = tcp::verify_stream(&mut stream, header.seed)?;
            report.write_to(&mut stream)?;
            Ok(format!("tcp upload, {} bytes, {} wrong", report.units, report.bad))
        }
        Mode::TcpDownload => {
            let sent = tcp::send_pattern(&mut stream, header.seed, u64::from(header.secs))?;
            Ok(format!("tcp download, {sent} bytes sent"))
        }
        Mode::Udp => {
            let _guard = match slot.try_lock() {
                Ok(guard) => guard,
                Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
                Err(TryLockError::WouldBlock) => {
                    io::Write::write_all(&mut stream, &[0])?;
                    return Ok("udp refused: another udp test is running".into());
                }
            };
            io::Write::write_all(&mut stream, &[1])?;
            let report = receive_udp(&mut stream, peer, udp_socket, header)?;
            report.write_to(&mut stream)?;
            Ok(format!("udp, {} datagrams, {} corrupted", report.units, report.bad))
        }
    }
}

/// Collects datagrams from `peer` until the client says on the control connection that it is done
fn receive_udp(
    stream: &mut TcpStream,
    peer: SocketAddr,
    udp_socket: &UdpSocket,
    header: Header,
) -> io::Result<crate::proto::Report> {
    stream.set_nonblocking(true)?;
    let mut receiver = udp::Receiver::new(header.seed);
    let mut buf = vec![0u8; 70_000];
    let give_up = Instant::now() + Duration::from_secs(u64::from(header.secs)) + UDP_GRACE;
    let mut drain = |receiver: &mut udp::Receiver| loop {
        match udp_socket.recv_from(&mut buf) {
            Ok((n, from)) if from.ip() == peer.ip() => receiver.accept(&buf[..n]),
            Ok(_) => {}
            Err(_) => return,
        }
    };
    loop {
        drain(&mut receiver);
        let mut end = [0u8; 1];
        match stream.read(&mut end) {
            Ok(_) => break,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
            Err(e) => return Err(e),
        }
        if Instant::now() > give_up {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the client never ended the udp test",
            ));
        }
    }
    drain(&mut receiver);
    stream.set_nonblocking(false)?;
    Ok(receiver.report())
}
