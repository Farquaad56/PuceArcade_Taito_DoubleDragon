#!/usr/bin/env python3
"""Génère crates/dd-cart/src/romsets_data.rs depuis ref/mame/ddragon.cpp (lu comme du texte).
Usage : python tools/gen_romsets.py          (écrit le fichier)
        python tools/gen_romsets.py --check  (échoue si le fichier diffère)"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "ref" / "mame" / "ddragon.cpp"
OUT = ROOT / "crates" / "dd-cart" / "src" / "romsets_data.rs"
SUPPORTED = ["ddragon", "ddragona", "ddragonu", "ddragonua", "ddragonub",
             "ddragonj", "ddragonja", "ddragonbl2"]
UNSUPPORTED = ["ddragonbl", "ddragonbla", "ddragon6809", "ddragon6809a", "ddragon6809b"]


def rom_blocks(text):
    return {m.group(1): m.group(2) for m in
            re.finditer(r"ROM_START\(\s*(\w+)\s*\)(.*?)ROM_END", text, re.S)}


def games(text):
    pat = re.compile(r'^GAME\(\s*\d+,\s*(\w+),\s*(\w+),.*?ROT0,\s*"([^"]*)",\s*"([^"]*)"', re.M)
    return {m.group(1): (m.group(2), m.group(3), m.group(4)) for m in pat.finditer(text)}


def regions(block, name):
    out = []
    for line in block.splitlines():
        line = line.split("//")[0].strip()
        if not line:
            continue
        if m := re.match(r'ROM_REGION\(\s*(0x[0-9a-fA-F]+),\s*"(\w+)"', line):
            out.append((m.group(2), int(m.group(1), 16), []))
        elif m := re.match(r'ROM_LOAD\(\s*"([^"]+)",\s*(0x[0-9a-fA-F]+),\s*(0x[0-9a-fA-F]+),'
                           r'\s*(?:BAD_DUMP\s+)?CRC\(([0-9a-f]+)\)', line):
            out[-1][2].append((m.group(1), int(m.group(2), 16), int(m.group(3), 16),
                               int(m.group(4), 16)))
        else:
            sys.exit(f"{name} : instruction non gérée : {line}")
    return [r for r in out if r[0] != "proms"]


def render(text):
    blocks, info = rom_blocks(text), games(text)
    lines = ["//! FICHIER GÉNÉRÉ par tools/gen_romsets.py — ne pas modifier.",
             "// license:BSD-3-Clause (données issues de MAME, src/mame/technos/ddragon.cpp)",
             "", "use crate::romset::{Region, Rom, RomSet};", "",
             "pub const SETS: &[RomSet] = &["]
    for name in SUPPORTED + UNSUPPORTED:
        parent, maker, title = info[name]
        parent = "None" if parent == "0" else f'Some("{parent}")'
        lines += ["    RomSet {", f'        name: "{name}",', f"        parent: {parent},",
                  f'        title: "{title}",', f'        maker: "{maker}",']
        if name in UNSUPPORTED:
            lines += ["        regions: &[],", "    },"]
            continue
        lines.append("        regions: &[")
        for rname, size, roms in regions(blocks[name], name):
            lines.append(f'            Region {{ name: "{rname}", size: 0x{size:05X}, roms: &[')
            for f, off, ln, crc in roms:
                lines.append(f'                Rom {{ file: "{f}", offset: 0x{off:05X}, '
                             f"len: 0x{ln:05X}, crc: 0x{crc:08X} }},")
            lines.append("            ] },")
        lines += ["        ],", "    },"]
    lines.append("];")
    return "\n".join(lines) + "\n"


def main():
    new = render(SRC.read_text(encoding="utf-8"))
    if "--check" in sys.argv:
        old = OUT.read_text(encoding="utf-8").replace("\r\n", "\n") if OUT.exists() else ""
        if old != new:
            sys.exit("romsets_data.rs n'est pas à jour (python tools/gen_romsets.py)")
        return
    OUT.write_text(new, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
