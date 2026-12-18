//! An RGBA8 frame; row 0 is the top, as in every file format. Backends that read bottom-up flip before they hand one over.

pub type Rgba8 = [u8; 4];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Rgba8>,
}

impl Image {
    pub fn new(width: u32, height: u32, fill: Rgba8) -> Self {
        Self {
            width,
            height,
            pixels: vec![fill; width as usize * height as usize],
        }
    }

    /// `rgba` is tightly packed rows, top row first.
    pub fn from_rgba_bytes(width: u32, height: u32, rgba: &[u8]) -> Option<Self> {
        if rgba.len() != width as usize * height as usize * 4 {
            return None;
        }
        let pixels = rgba.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect();
        Some(Self { width, height, pixels })
    }

    pub fn index(&self, x: u32, y: u32) -> usize {
        y as usize * self.width as usize + x as usize
    }

    pub fn get(&self, x: u32, y: u32) -> Rgba8 {
        self.pixels[self.index(x, y)]
    }

    pub fn set(&mut self, x: u32, y: u32, value: Rgba8) {
        let i = self.index(x, y);
        self.pixels[i] = value;
    }

    pub fn flipped_vertically(&self) -> Self {
        let row = self.width as usize;
        let pixels = self.pixels.chunks_exact(row).rev().flatten().copied().collect();
        Self {
            width: self.width,
            height: self.height,
            pixels,
        }
    }

    pub fn to_rgba_bytes(&self) -> Vec<u8> {
        self.pixels.iter().flatten().copied().collect()
    }
}

/// Writes the frame as a PNG, which is what the dashboard shows.
pub fn write_png(path: &std::path::Path, image: &Image) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer
        .write_image_data(&image.to_rgba_bytes())
        .map_err(|e| e.to_string())
}
