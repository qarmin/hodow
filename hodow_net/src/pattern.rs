//! The byte stream every test sends: a seeded xorshift64* sequence, so the receiver regenerates it instead of trusting a checksum.

pub struct Pattern {
    state: u64,
    word: [u8; 8],
    used: usize,
}

impl Pattern {
    pub fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
            word: [0; 8],
            used: 8,
        }
    }

    fn next_word(&mut self) -> [u8; 8] {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D).to_le_bytes()
    }

    pub fn fill(&mut self, buf: &mut [u8]) {
        let mut at = 0;
        while at < buf.len() && self.used < 8 {
            buf[at] = self.word[self.used];
            self.used += 1;
            at += 1;
        }
        let mut chunks = buf[at..].chunks_exact_mut(8);
        for chunk in &mut chunks {
            chunk.copy_from_slice(&self.next_word());
        }
        for byte in chunks.into_remainder() {
            if self.used == 8 {
                self.word = self.next_word();
                self.used = 0;
            }
            *byte = self.word[self.used];
            self.used += 1;
        }
    }
}

/// Compares a received stream against the pattern it should be, counting wrong bytes and remembering where the first one was.
pub struct Verifier {
    expected: Pattern,
    scratch: Vec<u8>,
    offset: u64,
    pub bad_bytes: u64,
    pub first_bad: Option<u64>,
}

impl Verifier {
    pub fn new(seed: u64) -> Self {
        Self {
            expected: Pattern::new(seed),
            scratch: Vec::new(),
            offset: 0,
            bad_bytes: 0,
            first_bad: None,
        }
    }

    pub fn feed(&mut self, data: &[u8]) {
        self.scratch.resize(data.len(), 0);
        self.expected.fill(&mut self.scratch);
        if data != self.scratch.as_slice() {
            for (index, (got, want)) in data.iter().zip(&self.scratch).enumerate() {
                if got != want {
                    self.bad_bytes += 1;
                    self.first_bad.get_or_insert(self.offset + index as u64);
                }
            }
        }
        self.offset += data.len() as u64;
    }

    pub fn bytes(&self) -> u64 {
        self.offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_does_not_depend_on_chunking() {
        let mut whole = vec![0u8; 1000];
        Pattern::new(7).fill(&mut whole);
        let mut pieces = vec![0u8; 1000];
        let mut pattern = Pattern::new(7);
        let mut at = 0;
        for size in [1, 3, 8, 13, 64, 5, 900, 6] {
            pattern.fill(&mut pieces[at..at + size]);
            at += size;
        }
        assert_eq!(at, 1000);
        assert_eq!(whole, pieces);
    }

    #[test]
    fn verifier_finds_a_flipped_bit() {
        let mut data = vec![0u8; 5000];
        Pattern::new(3).fill(&mut data);
        data[4321] ^= 0x10;
        let mut verifier = Verifier::new(3);
        verifier.feed(&data[..100]);
        verifier.feed(&data[100..]);
        assert_eq!(verifier.bad_bytes, 1);
        assert_eq!(verifier.first_bad, Some(4321));
        assert_eq!(verifier.bytes(), 5000);
    }

    #[test]
    fn different_seeds_differ() {
        let (mut a, mut b) = (vec![0u8; 64], vec![0u8; 64]);
        Pattern::new(1).fill(&mut a);
        Pattern::new(2).fill(&mut b);
        assert_ne!(a, b);
    }
}
