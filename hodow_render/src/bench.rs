//! Timing a prepared scene frame after frame, with the frames checked on the side: a number is only worth reading from a
//! driver that draws the right picture, and one that gets worse after a minute (heat, load) shows it in the checks.

use std::time::{Duration, Instant};

use crate::diff::{self, Level};
use crate::image::Image;
use crate::reference;
use crate::scene::Scene;
use crate::verify::{Backend, FrameTime};

/// A frame longer than this many medians is a stutter
const STUTTER_FACTOR: u32 = 3;
const WARMUP_FRAMES: u32 = 5;
/// How many pictures of wrong frames are kept; the count of wrong frames is not limited
const KEPT_FAILURES: usize = 3;

#[derive(Clone, Copy, Debug)]
pub enum Stop {
    Frames(u32),
    After(Duration),
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub stop: Stop,
    /// Read back and judge every this many frames, outside the timed part; 0 never
    pub verify_every: u32,
}

#[derive(Clone, Debug)]
pub struct Stats {
    pub frames: u32,
    pub median: Duration,
    pub p95: Duration,
    pub p99: Duration,
    pub max: Duration,
    pub stutters: u32,
}

impl Stats {
    pub fn of(times: &[Duration]) -> Self {
        let mut sorted = times.to_vec();
        sorted.sort_unstable();
        let at = |fraction: f64| {
            sorted
                .get(((sorted.len() as f64 * fraction) as usize).min(sorted.len().saturating_sub(1)))
                .copied()
                .unwrap_or_default()
        };
        let median = at(0.5);
        Self {
            frames: sorted.len() as u32,
            median,
            p95: at(0.95),
            p99: at(0.99),
            max: sorted.last().copied().unwrap_or_default(),
            stutters: sorted.iter().filter(|&&t| t > median * STUTTER_FACTOR).count() as u32,
        }
    }

    pub fn fps(&self) -> f64 {
        1.0 / self.median.as_secs_f64().max(f64::MIN_POSITIVE)
    }
}

pub struct WrongFrame {
    pub frame: u32,
    pub why: String,
    pub picture: Option<Image>,
}

pub struct Report {
    pub cpu: Stats,
    pub gpu: Option<Stats>,
    pub upload: Duration,
    pub readback: Duration,
    pub verified: u32,
    pub wrong: Vec<WrongFrame>,
    pub wrong_count: u32,
    pub reference: Image,
}

fn ms(d: Duration) -> String {
    format!("{:.2} ms", d.as_secs_f64() * 1000.0)
}

impl Report {
    pub fn passed(&self) -> bool {
        self.wrong_count == 0
    }

    pub fn summary(&self) -> String {
        let cpu = &self.cpu;
        let gpu = self.gpu.as_ref().map_or_else(
            || "GPU time n/a".to_string(),
            |g| format!("GPU median {}", ms(g.median)),
        );
        let wrong = self
            .wrong
            .first()
            .map_or_else(String::new, |w| format!("; first wrong frame {}: {}", w.frame, w.why));
        format!(
            "{} frames, median {} ({:.0} fps), p95 {}, p99 {}, max {}, {} stutters; {gpu}; upload {}, readback {}; {} frames checked, {} wrong{wrong}",
            cpu.frames,
            ms(cpu.median),
            cpu.fps(),
            ms(cpu.p95),
            ms(cpu.p99),
            ms(cpu.max),
            cpu.stutters,
            ms(self.upload),
            ms(self.readback),
            self.verified,
            self.wrong_count,
        )
    }
}

pub fn run(backend: &dyn Backend, scene: &Scene, level: Level, options: &Options) -> Result<Report, String> {
    let reference = reference::render(scene);
    let started = Instant::now();
    let mut prepared = backend.prepare(scene)?;
    let upload = started.elapsed();
    for _ in 0..WARMUP_FRAMES {
        prepared.draw_frame()?;
    }
    let (mut cpu, mut gpu) = (Vec::new(), Vec::new());
    let (mut wrong, mut wrong_count, mut verified, mut readback) = (Vec::new(), 0, 0, Duration::ZERO);
    let begin = Instant::now();
    let mut frame = 0_u32;
    loop {
        match options.stop {
            Stop::Frames(n) if frame >= n => break,
            Stop::After(limit) if begin.elapsed() >= limit => break,
            _ => {}
        }
        let FrameTime {
            cpu: took,
            gpu: gpu_took,
        } = prepared.draw_frame()?;
        cpu.push(took);
        gpu.extend(gpu_took);
        frame += 1;
        if options.verify_every > 0 && frame % options.verify_every == 0 {
            let read_started = Instant::now();
            let picture = prepared.read()?;
            readback = readback.max(read_started.elapsed());
            verified += 1;
            if let Err(why) = diff::compare(&picture, &reference).and_then(|d| d.judge(level)) {
                wrong_count += 1;
                if wrong.len() < KEPT_FAILURES {
                    wrong.push(WrongFrame {
                        frame,
                        why,
                        picture: Some(picture),
                    });
                }
            }
        }
    }
    Ok(Report {
        cpu: Stats::of(&cpu),
        gpu: (!gpu.is_empty()).then(|| Stats::of(&gpu)),
        upload,
        readback,
        verified,
        wrong,
        wrong_count,
        reference,
    })
}
