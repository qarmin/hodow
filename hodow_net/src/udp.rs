//! Paced UDP datagrams, each carrying its sequence number, a CRC of the payload and a payload derived from the sequence number.

use std::io;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crate::crc::crc32;
use crate::pattern::Pattern;
use crate::proto::{NONE, Report};

const HEADER: usize = 12;
pub const MIN_PACKET: usize = 64;
pub const MAX_PACKET: usize = 65_000;
const MAX_SEQUENCE: u64 = 1 << 28;
const ENOBUFS: i32 = 105;

fn payload_pattern(seed: u64, seq: u64) -> Pattern {
    Pattern::new(seed ^ seq.wrapping_mul(0xA24B_AED4_963E_E407))
}

pub fn build_datagram(seed: u64, seq: u64, size: usize, out: &mut Vec<u8>) {
    out.resize(size, 0);
    payload_pattern(seed, seq).fill(&mut out[HEADER..]);
    let crc = crc32(&out[HEADER..]);
    out[..8].copy_from_slice(&seq.to_le_bytes());
    out[8..HEADER].copy_from_slice(&crc.to_le_bytes());
}

/// Sends datagrams at `rate_kbit` for `secs` seconds. Returns how many left this machine.
pub fn send(socket: &UdpSocket, to: SocketAddr, seed: u64, size: usize, rate_kbit: u32, secs: u64) -> io::Result<u64> {
    let size = size.clamp(MIN_PACKET, MAX_PACKET);
    let bytes_per_sec = f64::from(rate_kbit.max(1)) * 125.0;
    let started = Instant::now();
    let deadline = Duration::from_secs(secs);
    let mut datagram = Vec::with_capacity(size);
    let mut sent = 0u64;
    loop {
        let elapsed = started.elapsed();
        if elapsed >= deadline {
            return Ok(sent);
        }
        let allowed = (bytes_per_sec * elapsed.as_secs_f64()) as u64 + size as u64;
        while sent * (size as u64) < allowed {
            build_datagram(seed, sent, size, &mut datagram);
            match socket.send_to(&datagram, to) {
                Ok(_) => sent += 1,
                Err(e) if e.kind() == io::ErrorKind::WouldBlock || e.raw_os_error() == Some(ENOBUFS) => break,
                Err(e) => return Err(e),
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

#[derive(Default)]
pub struct Receiver {
    seed: u64,
    seen: Vec<u64>,
    scratch: Vec<u8>,
    unique: u64,
    corrupt: u64,
    duplicates: u64,
    reordered: u64,
    highest: Option<u64>,
}

impl Receiver {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            ..Self::default()
        }
    }

    pub fn accept(&mut self, datagram: &[u8]) {
        let Some(seq) = self.check(datagram) else {
            self.corrupt += 1;
            return;
        };
        let (word, bit) = (usize::try_from(seq / 64).unwrap_or(usize::MAX), seq % 64);
        if self.seen.len() <= word {
            self.seen.resize(word + 1, 0);
        }
        if self.seen[word] >> bit & 1 == 1 {
            self.duplicates += 1;
            return;
        }
        self.seen[word] |= 1 << bit;
        self.unique += 1;
        match self.highest {
            Some(highest) if seq < highest => self.reordered += 1,
            _ => self.highest = Some(seq),
        }
    }

    /// The sequence number, when the datagram is intact
    fn check(&mut self, datagram: &[u8]) -> Option<u64> {
        let (head, payload) = datagram.split_at_checked(HEADER)?;
        let seq = u64::from_le_bytes(head[..8].try_into().ok()?);
        let crc = u32::from_le_bytes(head[8..].try_into().ok()?);
        if seq >= MAX_SEQUENCE || crc != crc32(payload) {
            return None;
        }
        self.scratch.resize(payload.len(), 0);
        payload_pattern(self.seed, seq).fill(&mut self.scratch);
        (self.scratch == payload).then_some(seq)
    }

    pub fn report(&self) -> Report {
        Report {
            units: self.unique,
            bad: self.corrupt,
            first_bad: NONE,
            duplicates: self.duplicates,
            reordered: self.reordered,
            highest: self.highest.map_or(0, |h| h + 1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn datagram(seed: u64, seq: u64) -> Vec<u8> {
        let mut out = Vec::new();
        build_datagram(seed, seq, 200, &mut out);
        out
    }

    #[test]
    fn counts_loss_duplicates_reordering_and_corruption() {
        let mut receiver = Receiver::new(5);
        for seq in [0, 1, 2, 4, 3, 3, 7] {
            receiver.accept(&datagram(5, seq));
        }
        let mut bad = datagram(5, 8);
        bad[100] ^= 1;
        receiver.accept(&bad);
        let report = receiver.report();
        assert_eq!(report.units, 6);
        assert_eq!(report.duplicates, 1);
        assert_eq!(report.reordered, 1);
        assert_eq!(report.bad, 1);
        assert_eq!(report.highest, 8);
    }

    #[test]
    fn another_seed_is_corruption() {
        let mut receiver = Receiver::new(1);
        receiver.accept(&datagram(2, 0));
        assert_eq!(receiver.report().bad, 1);
    }
}
