//! Starling's part of resource_source.rs, out of Sunrise's file (tools/starling/move_out.py): what Starling
//! adds there lives here, so a sync with Sunrise meets only the `mod` line.
#![allow(clippy::wildcard_imports)]

#[allow(unused_imports)]
use super::*;

impl ResourceSource {
    /// [`Self::read`], but a folder's file from its disk too when the folder's prepared data
    /// file lacks it: one put there after preparing (Starling's downloaded touch controls),
    /// which `read` reports missing without asking the disk.
    pub fn read_loose(&self, name: &str) -> io::Result<Vec<u8>> {
        match self.0.as_ref() {
            Storage::Directory(root) if stays_inside(name) => match self.read(name) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => fs::read(root.join(name)),
                read => read,
            },
            // Starling: through a merged list of packs (a server's or a chosen pack loaded,
            // `packs::resources`) to the layer the file is in, which asks its disk the same way:
            // the downloaded touch controls are listed from the game folder's disk, and read
            // only as `read` read them, the pack's GUI atlas lacked them and the controls drew
            // their stand-in art (the owner's report on CubeCraft, 2026-12-02).
            Storage::Index(files, ..) if stays_inside(name) => {
                match files.get(name).map(|r| &r.0) {
                    Some(ResourceStorage::File { source, name }) => source.read_loose(name),
                    _ => self.read(name),
                }
            }
            Storage::Prefix { source, prefix } if stays_inside(name) => {
                source.read_loose(&format!("{prefix}{name}"))
            }
            _ => self.read(name),
        }
    }
}
