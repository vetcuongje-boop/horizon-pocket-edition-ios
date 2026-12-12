//! Horizon PE: the player's own mouse pointer.
//!
//! The virtual mouse's pointer is drawn as a shape (`android_control_ui::draw_pointer`). This
//! holds a `.png` the player picked instead: where it is and how big it was when it was read, so
//! the pointer can be drawn from it, at the settings' angle and scale, and so a broken or moved
//! file falls back to the drawn shape rather than to nothing.

use serde::{Deserialize, Serialize};

/// A pointer picture the player picked: the file, and the size it had when it was read (the
/// drawing code needs the aspect ratio without opening the file every frame).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Picture {
    /// The `.png`'s path, as the player picked it.
    pub path: String,
    /// Its width and height in pixels.
    #[serde(default)]
    pub size: [u32; 2],
}

impl Picture {
    /// The picture at `path`, its size read now; `None` when it is not a readable image.
    pub fn read(path: &str) -> Option<Self> {
        let data = std::fs::read(path).ok()?;
        let size = png_size(&data)?;
        Some(Self {
            path: path.to_owned(),
            size,
        })
    }

    /// Whether the file is still there.
    pub fn exists(&self) -> bool {
        std::path::Path::new(&self.path).is_file()
    }
}

/// The width and height a PNG's header carries: its `IHDR` chunk, which every PNG starts with.
/// No decoder is needed for that, and nothing of the image is trusted before the magic bytes.
pub fn png_size(data: &[u8]) -> Option<[u32; 2]> {
    const MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    if data.len() < 24 || data[..8] != MAGIC || &data[12..16] != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(data[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(data[20..24].try_into().ok()?);
    (width > 0 && height > 0).then_some([width, height])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pngs_header_names_its_size() {
        let mut data = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        data.extend_from_slice(&13u32.to_be_bytes()); // the IHDR length
        data.extend_from_slice(b"IHDR");
        data.extend_from_slice(&32u32.to_be_bytes());
        data.extend_from_slice(&48u32.to_be_bytes());
        assert_eq!(png_size(&data), Some([32, 48]));
    }

    #[test]
    fn anything_else_is_not_a_png() {
        assert_eq!(png_size(b""), None);
        assert_eq!(png_size(b"GIF89a"), None);
        assert_eq!(png_size(&[0u8; 64]), None);
        // The right magic, but no IHDR where it belongs.
        let mut data = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
        data.extend_from_slice(&[0u8; 32]);
        assert_eq!(png_size(&data), None);
    }
}
