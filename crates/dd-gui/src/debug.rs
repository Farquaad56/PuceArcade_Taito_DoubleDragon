//! `BoardDebug` de la carte Double Dragon : CPU, mémoire, pas à pas, registres, images, couches. spec: tasks/T803.md

use puce_jamma::debug::{BoardDebug, CpuView, DebugImage};

use crate::board::DdBoard;
use crate::debug_video;

const CPU_NAMES: [&str; 3] = ["HD6309E (principal)", "HD63701 (sprites)", "MC6809 (son)"];

impl BoardDebug for DdBoard {
    fn cpus(&self) -> Vec<CpuView> {
        (0..3)
            .filter_map(|i| {
                let (pc, regs) = self.machine.cpu_regs(i)?;
                let mut registers: Vec<(String, u32)> =
                    regs.into_iter().map(|(n, v)| (n.to_string(), v)).collect();
                registers.push(("PC".into(), u32::from(pc)));
                Some(CpuView {
                    name: CPU_NAMES[i].into(),
                    pc: u32::from(pc),
                    registers,
                    address_bits: 16,
                })
            })
            .collect()
    }

    fn peek(&self, cpu: usize, addr: u32) -> u8 {
        let Ok(a) = u16::try_from(addr) else {
            return 0xFF;
        };
        match cpu {
            0 => self.machine.peek_main(a),
            1 => self.machine.peek_sub(a),
            2 => self.machine.peek_sound(a),
            _ => 0xFF,
        }
    }

    fn step_instruction(&mut self, cpu: usize) {
        self.machine.step_instruction(cpu);
    }

    fn registers(&self) -> Vec<(String, Vec<(String, String)>)> {
        self.machine
            .hw_registers()
            .into_iter()
            .map(|(g, regs)| {
                (
                    g.to_string(),
                    regs.into_iter().map(|(n, v)| (n.to_string(), v)).collect(),
                )
            })
            .collect()
    }

    fn images(&self) -> Vec<DebugImage> {
        vec![debug_video::palette_image(&self.machine)]
    }

    fn layer_names(&self) -> Vec<String> {
        debug_video::LAYER_NAMES
            .iter()
            .map(|s| (*s).into())
            .collect()
    }

    fn set_layer_mask(&mut self, mask: u32) {
        self.machine.set_layer_mask(mask & 7);
    }
}

#[cfg(test)]
mod tests {
    use crate::board::tests::synthetic_board;
    use puce_jamma::board::JammaBoard;
    use puce_jamma::debug::BoardDebug;

    #[test]
    fn cpu_memoire_et_pas_a_pas() {
        let mut b = synthetic_board();
        let c = b.cpus();
        assert_eq!(c.len(), 3);
        assert_eq!(c[0].name, "HD6309E (principal)");
        assert_eq!(c[1].name, "HD63701 (sprites)");
        assert_eq!(c[2].name, "MC6809 (son)");
        assert_eq!((c[0].pc, c[1].pc, c[2].pc), (0x8000, 0xC000, 0x8000));
        assert_eq!(b.peek(0, 0x8000), 0x20);
        assert_eq!(b.peek(1, 0xC000), 0x20);
        assert_eq!(b.peek(9, 0), 0xFF);
        assert!(b.debug().is_some());
    }

    #[test]
    fn pas_a_pas_avance_le_pc() {
        let mut game = dd_core::testutil::synthetic_game(
            &[0x12, 0x12, 0x20, 0xFE],
            &[0x20, 0xFE],
            &[0x20, 0xFE],
        );
        game.adpcm[0].fill(0);
        let mut b = crate::board::DdBoard::new(game);
        assert_eq!(b.cpus()[0].pc, 0x8000);
        b.step_instruction(0);
        assert_eq!(b.cpus()[0].pc, 0x8001);
    }

    #[test]
    fn registres_images_couches() {
        let mut b = synthetic_board();
        let regs = b.registers();
        let names: Vec<&str> = regs.iter().map(|(g, _)| g.as_str()).collect();
        assert_eq!(names, ["Vidéo", "MCU", "Son"]);
        let img = b.images();
        assert_eq!(img.len(), 1);
        assert_eq!(
            (img[0].width, img[0].height, img[0].pixels.len()),
            (256, 128, 256 * 128)
        );
        assert_eq!(b.layer_names(), ["Fond", "Sprites", "Texte"]);
        b.set_layer_mask(0);
        b.run_frame();
        assert!(b.video().pixels.iter().all(|&p| p == 0));
    }
}
