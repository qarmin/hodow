//! The rendering benchmark's shared part: scenes with a known right answer, the CPU reference that draws them, the
//! comparison with a frame a graphics API drew, and the backends that draw them.

pub mod bench;
pub mod diff;
pub mod image;
pub mod reference;
pub mod scene;
pub mod scenes;
pub mod verify;

#[cfg(feature = "gl")]
pub mod gl;

#[cfg(test)]
mod tests;
