//! Construction des régions mémoire à partir des instructions de chargement.
//! spec: docs/spec/05-romsets.md §Construction
#![forbid(unsafe_code)]

use crate::error::CartError;
use crate::romset::Region;
use crate::source::FileSource;
use dd_common::crc::crc32;

/// Construit une région mémoire en suivant les instructions de chargement.
pub fn build_region(
    set: &str,
    region: &Region,
    src: &dyn FileSource,
    allow_bad_crc: bool,
) -> Result<Vec<u8>, CartError> {
    let mut buf = vec![0; region.size as usize];

    for rom in region.roms {
        let data = match src.fetch(rom.file, rom.crc) {
            Ok(d) => d,
            Err(CartError::MissingFile { .. }) => {
                return Err(CartError::MissingFile {
                    set: set.to_string(),
                    file: rom.file.to_string(),
                    crc: rom.crc,
                });
            }
            Err(e) => return Err(e),
        };

        if data.len() != rom.len as usize {
            return Err(CartError::BadSize {
                file: rom.file.to_string(),
                expected: rom.len as usize,
                got: data.len(),
            });
        }

        let actual_crc = crc32(&data);
        if !allow_bad_crc && actual_crc != rom.crc {
            return Err(CartError::BadCrc {
                file: rom.file.to_string(),
                expected: rom.crc,
                got: actual_crc,
            });
        }

        let offset = rom.offset as usize;
        let len = rom.len as usize;
        if offset + len > buf.len() {
            return Err(CartError::OutOfRegion {
                file: rom.file.to_string(),
            });
        }

        buf[offset..offset + len].copy_from_slice(&data);
    }

    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::romset::Rom;
    use crate::source::{ChainSource, DirSource};
    use std::fs;
    use tempfile::TempDir;

    fn make_source(data: &[u8]) -> (ChainSource, TempDir) {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("test.bin"), data).unwrap();
        let src = ChainSource {
            sources: vec![Box::new(DirSource {
                dir: tmp.path().to_path_buf(),
            })],
        };
        (src, tmp)
    }

    #[test]
    fn basic_region_build() {
        let data = [0xA, 0xB];
        let crc = crc32(&data);
        let roms: &'static [Rom] = Box::leak(Box::new([Rom {
            file: "test.bin",
            offset: 4,
            len: 2,
            crc,
        }]));
        let region = Region {
            name: "test",
            size: 8,
            roms,
        };

        let (src, _tmp) = make_source(&data);
        let result = build_region("ddragon", &region, &src, false).unwrap();
        assert_eq!(result, vec![0, 0, 0, 0, 0xA, 0xB, 0, 0]);
    }

    #[test]
    fn bad_size() {
        let roms: &'static [Rom] = Box::leak(Box::new([Rom {
            file: "test.bin",
            offset: 0,
            len: 3,
            crc: 0,
        }]));
        let region = Region {
            name: "test",
            size: 8,
            roms,
        };

        let (src, _tmp) = make_source(&[1, 2]);
        let result = build_region("ddragon", &region, &src, true);
        assert!(matches!(result, Err(CartError::BadSize { .. })));
    }

    #[test]
    fn out_of_region() {
        let roms: &'static [Rom] = Box::leak(Box::new([Rom {
            file: "test.bin",
            offset: 7,
            len: 2,
            crc: 0,
        }]));
        let region = Region {
            name: "test",
            size: 8,
            roms,
        };

        let (src, _tmp) = make_source(&[1, 2]);
        let result = build_region("ddragon", &region, &src, true);
        assert!(matches!(result, Err(CartError::OutOfRegion { .. })));
    }

    #[test]
    fn bad_crc() {
        let data = [0xA, 0xB];
        let roms: &'static [Rom] = Box::leak(Box::new([Rom {
            file: "test.bin",
            offset: 0,
            len: 2,
            crc: 0xDEADBEEF, // wrong CRC
        }]));
        let region = Region {
            name: "test",
            size: 8,
            roms,
        };

        let (src, _tmp) = make_source(&data);
        let result = build_region("ddragon", &region, &src, false);
        assert!(matches!(result, Err(CartError::BadCrc { .. })));
    }

    #[test]
    fn allow_bad_crc() {
        let data = [0xA, 0xB];
        let roms: &'static [Rom] = Box::leak(Box::new([Rom {
            file: "test.bin",
            offset: 0,
            len: 2,
            crc: 0xDEADBEEF, // wrong CRC but allowed
        }]));
        let region = Region {
            name: "test",
            size: 8,
            roms,
        };

        let (src, _tmp) = make_source(&data);
        let result = build_region("ddragon", &region, &src, true).unwrap();
        assert_eq!(result[0..2], [0xA, 0xB]);
    }

    #[test]
    fn missing_file_has_set_name() {
        let roms: &'static [Rom] = Box::leak(Box::new([Rom {
            file: "missing.bin",
            offset: 0,
            len: 2,
            crc: 0,
        }]));
        let region = Region {
            name: "test",
            size: 8,
            roms,
        };

        let (src, _tmp) = make_source(&[1, 2]); // different file exists
        let result = build_region("ddragon", &region, &src, true);
        match result {
            Err(CartError::MissingFile { set, .. }) => assert_eq!(set, "ddragon"),
            _ => panic!("expected MissingFile error"),
        }
    }
}
