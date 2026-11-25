//! Bulk TCP with every byte verified.

use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::time::{Duration, Instant};

use crate::pattern::{Pattern, Verifier};
use crate::proto::{NONE, Report};

const CHUNK: usize = 256 * 1024;
pub const IO_TIMEOUT: Duration = Duration::from_secs(15);

/// Streams the pattern for `secs` seconds, then closes the sending half. Returns the bytes written.
pub fn send_pattern(stream: &mut TcpStream, seed: u64, secs: u64) -> io::Result<u64> {
    stream.set_write_timeout(Some(IO_TIMEOUT))?;
    let mut pattern = Pattern::new(seed);
    let mut buf = vec![0u8; CHUNK];
    let deadline = Instant::now() + Duration::from_secs(secs);
    let mut sent = 0u64;
    while Instant::now() < deadline {
        pattern.fill(&mut buf);
        stream.write_all(&buf)?;
        sent += CHUNK as u64;
    }
    stream.shutdown(Shutdown::Write)?;
    Ok(sent)
}

/// Reads until the sender closes, comparing every byte with the pattern for `seed`.
pub fn verify_stream(stream: &mut TcpStream, seed: u64) -> io::Result<Report> {
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    let mut verifier = Verifier::new(seed);
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = stream.read(&mut buf)?;
        if n == 0 {
            break;
        }
        verifier.feed(&buf[..n]);
    }
    Ok(Report {
        units: verifier.bytes(),
        bad: verifier.bad_bytes,
        first_bad: verifier.first_bad.unwrap_or(NONE),
        ..Report::default()
    })
}
