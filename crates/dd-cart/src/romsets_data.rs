//! FICHIER GÉNÉRÉ par tools/gen_romsets.py — ne pas modifier.
// license:BSD-3-Clause (données issues de MAME, src/mame/technos/ddragon.cpp)

use crate::romset::{Region, Rom, RomSet};

pub const SETS: &[RomSet] = &[
    RomSet {
        name: "ddragon",
        parent: None,
        title: "Double Dragon (World set 1)",
        maker: "Technos Japan (Taito license)",
        regions: &[
            Region { name: "maincpu", size: 0x30000, roms: &[
                Rom { file: "21j-1.26", offset: 0x08000, len: 0x08000, crc: 0xAE714964 },
                Rom { file: "21j-2-3.25", offset: 0x10000, len: 0x08000, crc: 0x5779705E },
                Rom { file: "21a-3.24", offset: 0x18000, len: 0x08000, crc: 0xDBF24897 },
                Rom { file: "21j-4.23", offset: 0x20000, len: 0x08000, crc: 0x6C9F46FA },
            ] },
            Region { name: "sub", size: 0x04000, roms: &[
                Rom { file: "21jm-0.ic55", offset: 0x00000, len: 0x04000, crc: 0xF5232D03 },
            ] },
            Region { name: "soundcpu", size: 0x10000, roms: &[
                Rom { file: "21j-0-1", offset: 0x08000, len: 0x08000, crc: 0x9EFA95BB },
            ] },
            Region { name: "chars", size: 0x08000, roms: &[
                Rom { file: "21j-5", offset: 0x00000, len: 0x08000, crc: 0x7A8B8DB4 },
            ] },
            Region { name: "sprites", size: 0x80000, roms: &[
                Rom { file: "21j-a", offset: 0x00000, len: 0x10000, crc: 0x574FACE3 },
                Rom { file: "21j-b", offset: 0x10000, len: 0x10000, crc: 0x40507A76 },
                Rom { file: "21j-c", offset: 0x20000, len: 0x10000, crc: 0xBB0BC76F },
                Rom { file: "21j-d", offset: 0x30000, len: 0x10000, crc: 0xCB4F231B },
                Rom { file: "21j-e", offset: 0x40000, len: 0x10000, crc: 0xA0A0C261 },
                Rom { file: "21j-f", offset: 0x50000, len: 0x10000, crc: 0x6BA152F6 },
                Rom { file: "21j-g", offset: 0x60000, len: 0x10000, crc: 0x3220A0B6 },
                Rom { file: "21j-h", offset: 0x70000, len: 0x10000, crc: 0x65C7517D },
            ] },
            Region { name: "tiles", size: 0x40000, roms: &[
                Rom { file: "21j-8", offset: 0x00000, len: 0x10000, crc: 0x7C435887 },
                Rom { file: "21j-9", offset: 0x10000, len: 0x10000, crc: 0xC6640AED },
                Rom { file: "21j-i", offset: 0x20000, len: 0x10000, crc: 0x5EFFB0A0 },
                Rom { file: "21j-j", offset: 0x30000, len: 0x10000, crc: 0x5FB42E7C },
            ] },
            Region { name: "adpcm1", size: 0x10000, roms: &[
                Rom { file: "21j-6", offset: 0x00000, len: 0x10000, crc: 0x34755DE3 },
            ] },
            Region { name: "adpcm2", size: 0x10000, roms: &[
                Rom { file: "21j-7", offset: 0x00000, len: 0x10000, crc: 0x904DE6F8 },
            ] },
        ],
    },
    RomSet {
        name: "ddragona",
        parent: Some("ddragon"),
        title: "Double Dragon (World set 2)",
        maker: "Technos Japan (Taito license)",
        regions: &[
            Region { name: "maincpu", size: 0x30000, roms: &[
                Rom { file: "e1-1.26", offset: 0x08000, len: 0x08000, crc: 0x4B951643 },
                Rom { file: "21a-2-4.25", offset: 0x10000, len: 0x08000, crc: 0x5CD67657 },
                Rom { file: "21a-3.24", offset: 0x18000, len: 0x08000, crc: 0xDBF24897 },
                Rom { file: "e4-1.23", offset: 0x20000, len: 0x08000, crc: 0xB1E26935 },
            ] },
            Region { name: "sub", size: 0x04000, roms: &[
                Rom { file: "21jm-0.ic55", offset: 0x00000, len: 0x04000, crc: 0xF5232D03 },
            ] },
            Region { name: "soundcpu", size: 0x10000, roms: &[
                Rom { file: "21j-0-1", offset: 0x08000, len: 0x08000, crc: 0x9EFA95BB },
            ] },
            Region { name: "chars", size: 0x08000, roms: &[
                Rom { file: "21j-5", offset: 0x00000, len: 0x08000, crc: 0x7A8B8DB4 },
            ] },
            Region { name: "sprites", size: 0x80000, roms: &[
                Rom { file: "21j-a", offset: 0x00000, len: 0x10000, crc: 0x574FACE3 },
                Rom { file: "21j-b", offset: 0x10000, len: 0x10000, crc: 0x40507A76 },
                Rom { file: "21j-c", offset: 0x20000, len: 0x10000, crc: 0xBB0BC76F },
                Rom { file: "21j-d", offset: 0x30000, len: 0x10000, crc: 0xCB4F231B },
                Rom { file: "21j-e", offset: 0x40000, len: 0x10000, crc: 0xA0A0C261 },
                Rom { file: "21j-f", offset: 0x50000, len: 0x10000, crc: 0x6BA152F6 },
                Rom { file: "21j-g", offset: 0x60000, len: 0x10000, crc: 0x3220A0B6 },
                Rom { file: "21j-h", offset: 0x70000, len: 0x10000, crc: 0x65C7517D },
            ] },
            Region { name: "tiles", size: 0x40000, roms: &[
                Rom { file: "21j-8", offset: 0x00000, len: 0x10000, crc: 0x7C435887 },
                Rom { file: "21j-9", offset: 0x10000, len: 0x10000, crc: 0xC6640AED },
                Rom { file: "21j-i", offset: 0x20000, len: 0x10000, crc: 0x5EFFB0A0 },
                Rom { file: "21j-j", offset: 0x30000, len: 0x10000, crc: 0x5FB42E7C },
            ] },
            Region { name: "adpcm1", size: 0x10000, roms: &[
                Rom { file: "21j-6", offset: 0x00000, len: 0x10000, crc: 0x34755DE3 },
            ] },
            Region { name: "adpcm2", size: 0x10000, roms: &[
                Rom { file: "21j-7", offset: 0x00000, len: 0x10000, crc: 0x904DE6F8 },
            ] },
        ],
    },
    RomSet {
        name: "ddragonu",
        parent: Some("ddragon"),
        title: "Double Dragon (US set 1)",
        maker: "Technos Japan (Taito America license)",
        regions: &[
            Region { name: "maincpu", size: 0x30000, roms: &[
                Rom { file: "21a-1-5.26", offset: 0x08000, len: 0x08000, crc: 0xE24A6E11 },
                Rom { file: "21j-2-3.25", offset: 0x10000, len: 0x08000, crc: 0x5779705E },
                Rom { file: "21a-3.24", offset: 0x18000, len: 0x08000, crc: 0xDBF24897 },
                Rom { file: "21a-4.23", offset: 0x20000, len: 0x08000, crc: 0x6EA16072 },
            ] },
            Region { name: "sub", size: 0x04000, roms: &[
                Rom { file: "21jm-0.ic55", offset: 0x00000, len: 0x04000, crc: 0xF5232D03 },
            ] },
            Region { name: "soundcpu", size: 0x10000, roms: &[
                Rom { file: "21j-0-1", offset: 0x08000, len: 0x08000, crc: 0x9EFA95BB },
            ] },
            Region { name: "chars", size: 0x08000, roms: &[
                Rom { file: "21j-5", offset: 0x00000, len: 0x08000, crc: 0x7A8B8DB4 },
            ] },
            Region { name: "sprites", size: 0x80000, roms: &[
                Rom { file: "21j-a", offset: 0x00000, len: 0x10000, crc: 0x574FACE3 },
                Rom { file: "21j-b", offset: 0x10000, len: 0x10000, crc: 0x40507A76 },
                Rom { file: "21j-c", offset: 0x20000, len: 0x10000, crc: 0xBB0BC76F },
                Rom { file: "21j-d", offset: 0x30000, len: 0x10000, crc: 0xCB4F231B },
                Rom { file: "21j-e", offset: 0x40000, len: 0x10000, crc: 0xA0A0C261 },
                Rom { file: "21j-f", offset: 0x50000, len: 0x10000, crc: 0x6BA152F6 },
                Rom { file: "21j-g", offset: 0x60000, len: 0x10000, crc: 0x3220A0B6 },
                Rom { file: "21j-h", offset: 0x70000, len: 0x10000, crc: 0x65C7517D },
            ] },
            Region { name: "tiles", size: 0x40000, roms: &[
                Rom { file: "21j-8", offset: 0x00000, len: 0x10000, crc: 0x7C435887 },
                Rom { file: "21j-9", offset: 0x10000, len: 0x10000, crc: 0xC6640AED },
                Rom { file: "21j-i", offset: 0x20000, len: 0x10000, crc: 0x5EFFB0A0 },
                Rom { file: "21j-j", offset: 0x30000, len: 0x10000, crc: 0x5FB42E7C },
            ] },
            Region { name: "adpcm1", size: 0x10000, roms: &[
                Rom { file: "21j-6", offset: 0x00000, len: 0x10000, crc: 0x34755DE3 },
            ] },
            Region { name: "adpcm2", size: 0x10000, roms: &[
                Rom { file: "21j-7", offset: 0x00000, len: 0x10000, crc: 0x904DE6F8 },
            ] },
        ],
    },
    RomSet {
        name: "ddragonua",
        parent: Some("ddragon"),
        title: "Double Dragon (US set 2)",
        maker: "Technos Japan (Taito America license)",
        regions: &[
            Region { name: "maincpu", size: 0x30000, roms: &[
                Rom { file: "21a-1", offset: 0x08000, len: 0x08000, crc: 0x1D625008 },
                Rom { file: "21a-2_4", offset: 0x10000, len: 0x08000, crc: 0x5CD67657 },
                Rom { file: "21a-3", offset: 0x18000, len: 0x08000, crc: 0xDBF24897 },
                Rom { file: "21a-4_2", offset: 0x20000, len: 0x08000, crc: 0x9B019598 },
            ] },
            Region { name: "sub", size: 0x04000, roms: &[
                Rom { file: "21jm-0.ic55", offset: 0x00000, len: 0x04000, crc: 0xF5232D03 },
            ] },
            Region { name: "soundcpu", size: 0x10000, roms: &[
                Rom { file: "21j-0-1", offset: 0x08000, len: 0x08000, crc: 0x9EFA95BB },
            ] },
            Region { name: "chars", size: 0x08000, roms: &[
                Rom { file: "21j-5", offset: 0x00000, len: 0x08000, crc: 0x7A8B8DB4 },
            ] },
            Region { name: "sprites", size: 0x80000, roms: &[
                Rom { file: "21j-a", offset: 0x00000, len: 0x10000, crc: 0x574FACE3 },
                Rom { file: "21j-b", offset: 0x10000, len: 0x10000, crc: 0x40507A76 },
                Rom { file: "21j-c", offset: 0x20000, len: 0x10000, crc: 0xBB0BC76F },
                Rom { file: "21j-d", offset: 0x30000, len: 0x10000, crc: 0xCB4F231B },
                Rom { file: "21j-e", offset: 0x40000, len: 0x10000, crc: 0xA0A0C261 },
                Rom { file: "21j-f", offset: 0x50000, len: 0x10000, crc: 0x6BA152F6 },
                Rom { file: "21j-g", offset: 0x60000, len: 0x10000, crc: 0x3220A0B6 },
                Rom { file: "21j-h", offset: 0x70000, len: 0x10000, crc: 0x65C7517D },
            ] },
            Region { name: "tiles", size: 0x40000, roms: &[
                Rom { file: "21j-8", offset: 0x00000, len: 0x10000, crc: 0x7C435887 },
                Rom { file: "21j-9", offset: 0x10000, len: 0x10000, crc: 0xC6640AED },
                Rom { file: "21j-i", offset: 0x20000, len: 0x10000, crc: 0x5EFFB0A0 },
                Rom { file: "21j-j", offset: 0x30000, len: 0x10000, crc: 0x5FB42E7C },
            ] },
            Region { name: "adpcm1", size: 0x10000, roms: &[
                Rom { file: "21j-6", offset: 0x00000, len: 0x10000, crc: 0x34755DE3 },
            ] },
            Region { name: "adpcm2", size: 0x10000, roms: &[
                Rom { file: "21j-7", offset: 0x00000, len: 0x10000, crc: 0x904DE6F8 },
            ] },
        ],
    },
    RomSet {
        name: "ddragonub",
        parent: Some("ddragon"),
        title: "Double Dragon (US set 3)",
        maker: "Technos Japan (Taito America license)",
        regions: &[
            Region { name: "maincpu", size: 0x30000, roms: &[
                Rom { file: "21a-1_6.bin", offset: 0x08000, len: 0x08000, crc: 0xF354B0E1 },
                Rom { file: "21a-2_4", offset: 0x10000, len: 0x08000, crc: 0x5CD67657 },
                Rom { file: "21a-3", offset: 0x18000, len: 0x08000, crc: 0xDBF24897 },
                Rom { file: "21a-4_2", offset: 0x20000, len: 0x08000, crc: 0x9B019598 },
            ] },
            Region { name: "sub", size: 0x04000, roms: &[
                Rom { file: "21jm-0.ic55", offset: 0x00000, len: 0x04000, crc: 0xF5232D03 },
            ] },
            Region { name: "soundcpu", size: 0x10000, roms: &[
                Rom { file: "21j-0-1", offset: 0x08000, len: 0x08000, crc: 0x9EFA95BB },
            ] },
            Region { name: "chars", size: 0x08000, roms: &[
                Rom { file: "21j-5", offset: 0x00000, len: 0x08000, crc: 0x7A8B8DB4 },
            ] },
            Region { name: "sprites", size: 0x80000, roms: &[
                Rom { file: "21j-a", offset: 0x00000, len: 0x10000, crc: 0x574FACE3 },
                Rom { file: "21j-b", offset: 0x10000, len: 0x10000, crc: 0x40507A76 },
                Rom { file: "21j-c", offset: 0x20000, len: 0x10000, crc: 0xBB0BC76F },
                Rom { file: "21j-d", offset: 0x30000, len: 0x10000, crc: 0xCB4F231B },
                Rom { file: "21j-e", offset: 0x40000, len: 0x10000, crc: 0xA0A0C261 },
                Rom { file: "21j-f", offset: 0x50000, len: 0x10000, crc: 0x6BA152F6 },
                Rom { file: "21j-g", offset: 0x60000, len: 0x10000, crc: 0x3220A0B6 },
                Rom { file: "21j-h", offset: 0x70000, len: 0x10000, crc: 0x65C7517D },
            ] },
            Region { name: "tiles", size: 0x40000, roms: &[
                Rom { file: "21j-8", offset: 0x00000, len: 0x10000, crc: 0x7C435887 },
                Rom { file: "21j-9", offset: 0x10000, len: 0x10000, crc: 0xC6640AED },
                Rom { file: "21j-i", offset: 0x20000, len: 0x10000, crc: 0x5EFFB0A0 },
                Rom { file: "21j-j", offset: 0x30000, len: 0x10000, crc: 0x5FB42E7C },
            ] },
            Region { name: "adpcm1", size: 0x10000, roms: &[
                Rom { file: "21j-6", offset: 0x00000, len: 0x10000, crc: 0x34755DE3 },
            ] },
            Region { name: "adpcm2", size: 0x10000, roms: &[
                Rom { file: "21j-7", offset: 0x00000, len: 0x10000, crc: 0x904DE6F8 },
            ] },
        ],
    },
    RomSet {
        name: "ddragonj",
        parent: Some("ddragon"),
        title: "Double Dragon (Japan set 1)",
        maker: "Technos Japan",
        regions: &[
            Region { name: "maincpu", size: 0x30000, roms: &[
                Rom { file: "21j-1-5.26", offset: 0x08000, len: 0x08000, crc: 0x42045DFD },
                Rom { file: "21j-2-3.25", offset: 0x10000, len: 0x08000, crc: 0x5779705E },
                Rom { file: "21j-3.24", offset: 0x18000, len: 0x08000, crc: 0x3BDEA613 },
                Rom { file: "21j-4-1.23", offset: 0x20000, len: 0x08000, crc: 0x728F87B9 },
            ] },
            Region { name: "sub", size: 0x04000, roms: &[
                Rom { file: "21jm-0.ic55", offset: 0x00000, len: 0x04000, crc: 0xF5232D03 },
            ] },
            Region { name: "soundcpu", size: 0x10000, roms: &[
                Rom { file: "21j-0-1", offset: 0x08000, len: 0x08000, crc: 0x9EFA95BB },
            ] },
            Region { name: "chars", size: 0x08000, roms: &[
                Rom { file: "21j-5", offset: 0x00000, len: 0x08000, crc: 0x7A8B8DB4 },
            ] },
            Region { name: "sprites", size: 0x80000, roms: &[
                Rom { file: "21j-a", offset: 0x00000, len: 0x10000, crc: 0x574FACE3 },
                Rom { file: "21j-b", offset: 0x10000, len: 0x10000, crc: 0x40507A76 },
                Rom { file: "21j-c", offset: 0x20000, len: 0x10000, crc: 0xBB0BC76F },
                Rom { file: "21j-d", offset: 0x30000, len: 0x10000, crc: 0xCB4F231B },
                Rom { file: "21j-e", offset: 0x40000, len: 0x10000, crc: 0xA0A0C261 },
                Rom { file: "21j-f", offset: 0x50000, len: 0x10000, crc: 0x6BA152F6 },
                Rom { file: "21j-g", offset: 0x60000, len: 0x10000, crc: 0x3220A0B6 },
                Rom { file: "21j-h", offset: 0x70000, len: 0x10000, crc: 0x65C7517D },
            ] },
            Region { name: "tiles", size: 0x40000, roms: &[
                Rom { file: "21j-8", offset: 0x00000, len: 0x10000, crc: 0x7C435887 },
                Rom { file: "21j-9", offset: 0x10000, len: 0x10000, crc: 0xC6640AED },
                Rom { file: "21j-i", offset: 0x20000, len: 0x10000, crc: 0x5EFFB0A0 },
                Rom { file: "21j-j", offset: 0x30000, len: 0x10000, crc: 0x5FB42E7C },
            ] },
            Region { name: "adpcm1", size: 0x10000, roms: &[
                Rom { file: "21j-6", offset: 0x00000, len: 0x10000, crc: 0x34755DE3 },
            ] },
            Region { name: "adpcm2", size: 0x10000, roms: &[
                Rom { file: "21j-7", offset: 0x00000, len: 0x10000, crc: 0x904DE6F8 },
            ] },
        ],
    },
    RomSet {
        name: "ddragonja",
        parent: Some("ddragon"),
        title: "Double Dragon (Japan set 2)",
        maker: "Technos Japan",
        regions: &[
            Region { name: "maincpu", size: 0x30000, roms: &[
                Rom { file: "21j-1-8.26", offset: 0x08000, len: 0x08000, crc: 0x54C1EF98 },
                Rom { file: "21j-2-4.25", offset: 0x10000, len: 0x08000, crc: 0x5CD67657 },
                Rom { file: "21j-3.24", offset: 0x18000, len: 0x08000, crc: 0x3BDEA613 },
                Rom { file: "21j-4-2.23", offset: 0x20000, len: 0x08000, crc: 0x6312767D },
            ] },
            Region { name: "sub", size: 0x04000, roms: &[
                Rom { file: "21jm-0.ic55", offset: 0x00000, len: 0x04000, crc: 0xF5232D03 },
            ] },
            Region { name: "soundcpu", size: 0x10000, roms: &[
                Rom { file: "21j-0-1", offset: 0x08000, len: 0x08000, crc: 0x9EFA95BB },
            ] },
            Region { name: "chars", size: 0x08000, roms: &[
                Rom { file: "21j-5", offset: 0x00000, len: 0x08000, crc: 0x7A8B8DB4 },
            ] },
            Region { name: "sprites", size: 0x80000, roms: &[
                Rom { file: "21j-a", offset: 0x00000, len: 0x10000, crc: 0x574FACE3 },
                Rom { file: "21j-b", offset: 0x10000, len: 0x10000, crc: 0x40507A76 },
                Rom { file: "21j-c", offset: 0x20000, len: 0x10000, crc: 0xBB0BC76F },
                Rom { file: "21j-d", offset: 0x30000, len: 0x10000, crc: 0xCB4F231B },
                Rom { file: "21j-e", offset: 0x40000, len: 0x10000, crc: 0xA0A0C261 },
                Rom { file: "21j-f", offset: 0x50000, len: 0x10000, crc: 0x6BA152F6 },
                Rom { file: "21j-g", offset: 0x60000, len: 0x10000, crc: 0x3220A0B6 },
                Rom { file: "21j-h", offset: 0x70000, len: 0x10000, crc: 0x65C7517D },
            ] },
            Region { name: "tiles", size: 0x40000, roms: &[
                Rom { file: "21j-8", offset: 0x00000, len: 0x10000, crc: 0x7C435887 },
                Rom { file: "21j-9", offset: 0x10000, len: 0x10000, crc: 0xC6640AED },
                Rom { file: "21j-i", offset: 0x20000, len: 0x10000, crc: 0x5EFFB0A0 },
                Rom { file: "21j-j", offset: 0x30000, len: 0x10000, crc: 0x5FB42E7C },
            ] },
            Region { name: "adpcm1", size: 0x10000, roms: &[
                Rom { file: "21j-6", offset: 0x00000, len: 0x10000, crc: 0x34755DE3 },
            ] },
            Region { name: "adpcm2", size: 0x10000, roms: &[
                Rom { file: "21j-7", offset: 0x00000, len: 0x10000, crc: 0x904DE6F8 },
            ] },
        ],
    },
    RomSet {
        name: "ddragonbl2",
        parent: Some("ddragon"),
        title: "Double Dragon (bootleg)",
        maker: "bootleg",
        regions: &[
            Region { name: "maincpu", size: 0x30000, roms: &[
                Rom { file: "b2_4.bin", offset: 0x08000, len: 0x08000, crc: 0x668DFA19 },
                Rom { file: "b2_5.bin", offset: 0x10000, len: 0x08000, crc: 0x5779705E },
                Rom { file: "b2_6.bin", offset: 0x18000, len: 0x08000, crc: 0x3BDEA613 },
                Rom { file: "b2_7.bin", offset: 0x20000, len: 0x08000, crc: 0x728F87B9 },
            ] },
            Region { name: "sub", size: 0x04000, roms: &[
                Rom { file: "63701.bin", offset: 0x00000, len: 0x04000, crc: 0xF5232D03 },
            ] },
            Region { name: "soundcpu", size: 0x10000, roms: &[
                Rom { file: "b2_3.bin", offset: 0x08000, len: 0x08000, crc: 0x9EFA95BB },
            ] },
            Region { name: "chars", size: 0x08000, roms: &[
                Rom { file: "b2_8.bin", offset: 0x00000, len: 0x08000, crc: 0x7A8B8DB4 },
            ] },
            Region { name: "sprites", size: 0x80000, roms: &[
                Rom { file: "11.bin", offset: 0x00000, len: 0x10000, crc: 0x574FACE3 },
                Rom { file: "12.bin", offset: 0x10000, len: 0x10000, crc: 0x40507A76 },
                Rom { file: "13.bin", offset: 0x20000, len: 0x10000, crc: 0xC8B91E17 },
                Rom { file: "14.bin", offset: 0x30000, len: 0x10000, crc: 0xCB4F231B },
                Rom { file: "15.bin", offset: 0x40000, len: 0x10000, crc: 0xA0A0C261 },
                Rom { file: "16.bin", offset: 0x50000, len: 0x10000, crc: 0x6BA152F6 },
                Rom { file: "17.bin", offset: 0x60000, len: 0x10000, crc: 0x3220A0B6 },
                Rom { file: "18.bin", offset: 0x70000, len: 0x10000, crc: 0x65C7517D },
            ] },
            Region { name: "tiles", size: 0x40000, roms: &[
                Rom { file: "9.bin", offset: 0x00000, len: 0x10000, crc: 0x7C435887 },
                Rom { file: "10.bin", offset: 0x10000, len: 0x10000, crc: 0xC6640AED },
                Rom { file: "19.bin", offset: 0x20000, len: 0x10000, crc: 0x22D65DF2 },
                Rom { file: "20.bin", offset: 0x30000, len: 0x10000, crc: 0x5FB42E7C },
            ] },
            Region { name: "adpcm1", size: 0x10000, roms: &[
                Rom { file: "b2_1.bin", offset: 0x00000, len: 0x10000, crc: 0x34755DE3 },
            ] },
            Region { name: "adpcm2", size: 0x10000, roms: &[
                Rom { file: "2.bin", offset: 0x00000, len: 0x10000, crc: 0x904DE6F8 },
            ] },
        ],
    },
    RomSet {
        name: "ddragonbl",
        parent: Some("ddragon"),
        title: "Double Dragon (bootleg with HD6309)",
        maker: "bootleg",
        regions: &[],
    },
    RomSet {
        name: "ddragonbla",
        parent: Some("ddragon"),
        title: "Double Dragon (bootleg with MC6803)",
        maker: "bootleg",
        regions: &[],
    },
    RomSet {
        name: "ddragon6809",
        parent: Some("ddragon"),
        title: "Double Dragon (bootleg with 3xM6809, set 1)",
        maker: "bootleg",
        regions: &[],
    },
    RomSet {
        name: "ddragon6809a",
        parent: Some("ddragon"),
        title: "Double Dragon (bootleg with 3xM6809, set 2)",
        maker: "bootleg",
        regions: &[],
    },
    RomSet {
        name: "ddragon6809b",
        parent: Some("ddragon"),
        title: "Double Dragon (bootleg with 3xM6809, set 3)",
        maker: "bootleg",
        regions: &[],
    },
];
