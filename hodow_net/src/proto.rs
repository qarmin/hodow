//! What a `hodow net` client and a `hodow net --listen` server say to each other over the TCP control connection.

use std::io::{self, Read, Write};

const MAGIC: &[u8; 8] = b"HODOWNET";
const VERSION: u8 = 1;
pub const HEADER_LEN: usize = 32;
pub const REPORT_LEN: usize = 48;
pub const NONE: u64 = u64::MAX;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The client streams the pattern, the server verifies it and answers with a `Report`
    TcpUpload,
    /// The server streams the pattern, the client verifies it
    TcpDownload,
    /// The client sends datagrams to the server's UDP port, then asks for the `Report`
    Udp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    pub mode: Mode,
    pub secs: u32,
    pub seed: u64,
    pub packet_size: u32,
}

impl Header {
    pub fn encode(&self) -> [u8; HEADER_LEN] {
        let mut out = [0u8; HEADER_LEN];
        out[..8].copy_from_slice(MAGIC);
        out[8] = VERSION;
        out[9] = match self.mode {
            Mode::TcpUpload => 0,
            Mode::TcpDownload => 1,
            Mode::Udp => 2,
        };
        out[12..16].copy_from_slice(&self.secs.to_le_bytes());
        out[16..24].copy_from_slice(&self.seed.to_le_bytes());
        out[24..28].copy_from_slice(&self.packet_size.to_le_bytes());
        out
    }

    pub fn decode(bytes: &[u8; HEADER_LEN]) -> io::Result<Self> {
        let bad = |what: &str| io::Error::new(io::ErrorKind::InvalidData, what.to_string());
        if &bytes[..8] != MAGIC {
            return Err(bad("not a hodow net peer (wrong magic)"));
        }
        if bytes[8] != VERSION {
            return Err(bad("the peer speaks another protocol version"));
        }
        let mode = match bytes[9] {
            0 => Mode::TcpUpload,
            1 => Mode::TcpDownload,
            2 => Mode::Udp,
            _ => return Err(bad("unknown test mode")),
        };
        let word = |range: std::ops::Range<usize>| -> [u8; 8] {
            let mut out = [0u8; 8];
            out[..range.len()].copy_from_slice(&bytes[range]);
            out
        };
        Ok(Self {
            mode,
            secs: u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]),
            seed: u64::from_le_bytes(word(16..24)),
            packet_size: u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]),
        })
    }

    pub fn write_to(&self, out: &mut impl Write) -> io::Result<()> {
        out.write_all(&self.encode())
    }

    pub fn read_from(input: &mut impl Read) -> io::Result<Self> {
        let mut bytes = [0u8; HEADER_LEN];
        input.read_exact(&mut bytes)?;
        Self::decode(&bytes)
    }
}

/// What the receiving side saw. `units` is bytes for TCP and distinct datagrams for UDP.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Report {
    pub units: u64,
    pub bad: u64,
    pub first_bad: u64,
    pub duplicates: u64,
    pub reordered: u64,
    /// Highest sequence number seen plus one (UDP): how many datagrams there should have been at least
    pub highest: u64,
}

impl Report {
    pub fn first_bad(&self) -> Option<u64> {
        (self.first_bad != NONE).then_some(self.first_bad)
    }

    fn fields(&self) -> [u64; 6] {
        [
            self.units,
            self.bad,
            self.first_bad,
            self.duplicates,
            self.reordered,
            self.highest,
        ]
    }

    pub fn write_to(&self, out: &mut impl Write) -> io::Result<()> {
        let mut bytes = [0u8; REPORT_LEN];
        for (slot, value) in bytes.chunks_exact_mut(8).zip(self.fields()) {
            slot.copy_from_slice(&value.to_le_bytes());
        }
        out.write_all(&bytes)
    }

    pub fn read_from(input: &mut impl Read) -> io::Result<Self> {
        let mut bytes = [0u8; REPORT_LEN];
        input.read_exact(&mut bytes)?;
        let mut fields = [0u64; 6];
        for (field, slot) in fields.iter_mut().zip(bytes.chunks_exact(8)) {
            let mut word = [0u8; 8];
            word.copy_from_slice(slot);
            *field = u64::from_le_bytes(word);
        }
        let [units, bad, first_bad, duplicates, reordered, highest] = fields;
        Ok(Self {
            units,
            bad,
            first_bad,
            duplicates,
            reordered,
            highest,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_round_trips() {
        let header = Header {
            mode: Mode::Udp,
            secs: 9,
            seed: 0xDEAD_BEEF_0123,
            packet_size: 1400,
        };
        assert_eq!(Header::decode(&header.encode()).unwrap(), header);
    }

    #[test]
    fn foreign_traffic_is_refused() {
        Header::decode(&[0x41; HEADER_LEN]).unwrap_err();
    }

    #[test]
    fn report_round_trips() {
        let report = Report {
            units: 1,
            bad: 2,
            first_bad: NONE,
            duplicates: 4,
            reordered: 5,
            highest: 6,
        };
        let mut wire = Vec::new();
        report.write_to(&mut wire).unwrap();
        assert_eq!(wire.len(), REPORT_LEN);
        assert_eq!(Report::read_from(&mut wire.as_slice()).unwrap(), report);
    }
}
