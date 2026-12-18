//! Comparing a frame with its reference at one of three levels, chosen for a scene when it is designed.

use crate::image::{Image, Rgba8};

/// What an exact scene may differ by: the rounding of an 8-bit conversion
pub const EXACT_MAX_DELTA: u8 = 1;
/// The limits of zelazo decision 43: none above 64, under 0.1% above 24, under 1% above 4
pub const APPROX_MAX_DELTA: u8 = 64;
pub const APPROX_FRACTION_OVER_24: f64 = 0.001;
pub const APPROX_FRACTION_OVER_4: f64 = 0.01;
/// A pixel counts towards a blob when its largest channel difference is above this
pub const BLOB_PIXEL_DELTA: u8 = 24;
/// The default size of the largest connected differing area that fails a blob scene, as a fraction of the frame
pub const BLOB_MAX_FRACTION: f64 = 0.005;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Level {
    Exact,
    Approximate,
    Blob { max_fraction: f64 },
}

impl Level {
    pub const fn blob() -> Self {
        Self::Blob {
            max_fraction: BLOB_MAX_FRACTION,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diff {
    pub width: u32,
    pub height: u32,
    pub max_delta: u8,
    pub over_1: u64,
    pub over_4: u64,
    pub over_24: u64,
    pub over_64: u64,
    /// Pixels of the largest 4-connected area whose delta is above [`BLOB_PIXEL_DELTA`]
    pub largest_blob: u64,
    /// The first pixel (row by row) that differs by more than [`EXACT_MAX_DELTA`]
    pub first_bad: Option<(u32, u32)>,
}

fn delta(a: Rgba8, b: Rgba8) -> u8 {
    a.iter().zip(b).map(|(&a, b)| a.abs_diff(b)).max().unwrap_or(0)
}

pub fn deltas(got: &Image, reference: &Image) -> Vec<u8> {
    got.pixels
        .iter()
        .zip(&reference.pixels)
        .map(|(&a, &b)| delta(a, b))
        .collect()
}

pub fn compare(got: &Image, reference: &Image) -> Result<Diff, String> {
    if (got.width, got.height) != (reference.width, reference.height) {
        return Err(format!(
            "frame is {}x{}, reference {}x{}",
            got.width, got.height, reference.width, reference.height
        ));
    }
    let deltas = deltas(got, reference);
    let count = |limit: u8| deltas.iter().filter(|&&d| d > limit).count() as u64;
    let first_bad = deltas
        .iter()
        .position(|&d| d > EXACT_MAX_DELTA)
        .map(|i| (i as u32 % got.width, i as u32 / got.width));
    Ok(Diff {
        width: got.width,
        height: got.height,
        max_delta: deltas.iter().copied().max().unwrap_or(0),
        over_1: count(1),
        over_4: count(4),
        over_24: count(24),
        over_64: count(64),
        largest_blob: largest_blob(&deltas, got.width, got.height),
        first_bad,
    })
}

fn largest_blob(deltas: &[u8], width: u32, height: u32) -> u64 {
    let (width, height) = (width as usize, height as usize);
    let mut seen = vec![false; deltas.len()];
    let mut largest = 0;
    let mut stack = Vec::new();
    for start in 0..deltas.len() {
        if seen[start] || deltas[start] <= BLOB_PIXEL_DELTA {
            continue;
        }
        let mut size = 0;
        seen[start] = true;
        stack.push(start);
        while let Some(i) = stack.pop() {
            size += 1;
            let (x, y) = (i % width, i / width);
            let neighbours = [
                (x > 0).then(|| i - 1),
                (x + 1 < width).then(|| i + 1),
                (y > 0).then(|| i - width),
                (y + 1 < height).then(|| i + width),
            ];
            for n in neighbours.into_iter().flatten() {
                if !seen[n] && deltas[n] > BLOB_PIXEL_DELTA {
                    seen[n] = true;
                    stack.push(n);
                }
            }
        }
        largest = largest.max(size);
    }
    largest
}

impl Diff {
    pub fn pixels(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }

    fn fraction(&self, count: u64) -> f64 {
        count as f64 / self.pixels().max(1) as f64
    }

    /// `Ok` with a one-line summary, or `Err` with what is wrong
    pub fn judge(&self, level: Level) -> Result<String, String> {
        let summary = format!(
            "max delta {}, {} px over 1, {} over 4, {} over 24, {} over 64, largest blob {} px",
            self.max_delta, self.over_1, self.over_4, self.over_24, self.over_64, self.largest_blob
        );
        let failure = match level {
            Level::Exact => (self.max_delta > EXACT_MAX_DELTA).then(|| {
                let (x, y) = self.first_bad.unwrap_or_default();
                format!(
                    "{} px differ by more than {EXACT_MAX_DELTA}, the first at ({x}, {y})",
                    self.over_1
                )
            }),
            Level::Approximate => (self.max_delta > APPROX_MAX_DELTA
                || self.fraction(self.over_24) >= APPROX_FRACTION_OVER_24
                || self.fraction(self.over_4) >= APPROX_FRACTION_OVER_4)
                .then(|| "over the approximate limits".to_string()),
            Level::Blob { max_fraction } => (self.fraction(self.largest_blob) > max_fraction).then(|| {
                format!(
                    "a connected area of {} px ({:.2}% of the frame) differs by more than {BLOB_PIXEL_DELTA}",
                    self.largest_blob,
                    self.fraction(self.largest_blob) * 100.0
                )
            }),
        };
        failure.map_or(Ok(summary.clone()), |why| Err(format!("{why}; {summary}")))
    }
}

/// Where a frame differs, for a person: unchanged pixels dark, the rest red by how much.
pub fn diff_image(got: &Image, reference: &Image) -> Image {
    let pixels = deltas(got, reference)
        .into_iter()
        .map(|d| {
            if d <= EXACT_MAX_DELTA {
                [0, 0, 0, 255]
            } else {
                [d.saturating_mul(4).max(96), 0, 0, 255]
            }
        })
        .collect();
    Image {
        width: got.width,
        height: got.height,
        pixels,
    }
}
