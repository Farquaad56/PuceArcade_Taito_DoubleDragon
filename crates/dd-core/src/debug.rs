//! Accès de débogage : lectures sans effet de bord, pas à pas, masque de couches.

use crate::machine::Machine;

impl Machine {
    /// Lecture du CPU principal sans effet de bord (E/S : 0xFF).
    pub fn peek_main(&self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x0FFF => self.hw.ram[a],
            0x1000..=0x11FF => self.hw.palette[a - 0x1000],
            0x1200..=0x13FF => self.hw.palette_ext[a - 0x1200],
            0x1400..=0x17FF => 0x00,
            0x1800..=0x1FFF => self.hw.fg_ram[a - 0x1800],
            0x2000..=0x27FF if self.hw.sub_suspended() => self.hw.com_ram[a & 0x1FF],
            0x2800..=0x2FFF => self.hw.sprite_ram[a - 0x2800],
            0x3000..=0x37FF => self.hw.bg_ram[a - 0x3000],
            0x4000..=0x7FFF => {
                let off = usize::from(self.hw.rom_bank) * 0x4000 + (a - 0x4000);
                self.game.maincpu.get(0x10000 + off).copied().unwrap_or(0)
            }
            0x8000..=0xFFFF => self.game.maincpu.get(a).copied().unwrap_or(0),
            _ => 0xFF,
        }
    }

    /// Lecture du MCU sans effet de bord (registres et E/S : 0xFF).
    pub fn peek_sub(&self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0040..=0x013F => self.mcu.io.ram[a - 0x40],
            0x8000..=0x81FF => self.hw.com_ram[a - 0x8000],
            0xC000..=0xFFFF => self.game.sub.get(a - 0xC000).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    /// Lecture du CPU son sans effet de bord (E/S : 0xFF).
    pub fn peek_sound(&self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x0000..=0x0FFF => self.snd.ram[a],
            0x8000..=0xFFFF => self.game.soundcpu.get(a).copied().unwrap_or(0),
            _ => 0xFF,
        }
    }

    /// Avance l'ordonnanceur jusqu'à ce que le CPU demandé (0 principal, 1 MCU, 2 son) ait fait une étape.
    /// Un MCU suspendu ne fait rien.
    pub fn step_instruction(&mut self, cpu: usize) {
        let t = match cpu {
            0 => self.t_main,
            1 if !self.hw.sub_suspended() => self.t_sub,
            2 => self.t_sound,
            _ => return,
        };
        self.run_until(t + 1);
    }

    /// Premier problème des CPU : instruction non documentée ou MCU en piège (diagnostic).
    pub fn fault(&self) -> Option<String> {
        if let Some(i) = self.main.illegal {
            return Some(format!(
                "principal : opcode {:04X} en {:04X}",
                i.opcode, i.pc
            ));
        }
        if let Some(i) = self.sound.illegal {
            return Some(format!("son : opcode {:04X} en {:04X}", i.opcode, i.pc));
        }
        self.mcu
            .core
            .trapped
            .map(|pc| format!("MCU : piège en {pc:04X}"))
    }

    /// Masque (bit n = registre n) des registres internes du MCU touchés sans être gérés.
    pub fn mcu_unknown_regs(&self) -> u64 {
        self.mcu.io.unknown_regs
    }

    /// Registres d'un CPU (0 principal, 1 MCU, 2 son) : (pc, [(nom, valeur)]). Lecture seule.
    pub fn cpu_regs(&self, cpu: usize) -> Option<(u16, Vec<(&'static str, u32)>)> {
        let m6809 = |c: &dd_m6809::M6809| {
            (
                c.pc,
                vec![
                    ("A", u32::from(c.a)),
                    ("B", u32::from(c.b)),
                    ("DP", u32::from(c.dp)),
                    ("CC", u32::from(c.cc)),
                    ("X", u32::from(c.x)),
                    ("Y", u32::from(c.y)),
                    ("U", u32::from(c.u)),
                    ("S", u32::from(c.s)),
                ],
            )
        };
        match cpu {
            0 => Some(m6809(&self.main)),
            1 => {
                let c = &self.mcu.core;
                Some((
                    c.pc,
                    vec![
                        ("A", u32::from(c.a)),
                        ("B", u32::from(c.b)),
                        ("CC", u32::from(c.cc)),
                        ("X", u32::from(c.x)),
                        ("S", u32::from(c.s)),
                    ],
                ))
            }
            2 => Some(m6809(&self.sound)),
            _ => None,
        }
    }

    /// Couleur i (0..512) de la palette en 0x00RRGGBB.
    pub fn palette_rgb(&self, i: usize) -> u32 {
        let v = dd_gfx::view::LineView {
            palette: &self.hw.palette,
            palette_ext: &self.hw.palette_ext,
            fg_ram: &[],
            bg_ram: &[],
            sprite_ram: &[],
            scroll_x: 0,
            scroll_y: 0,
            flip_screen: false,
        };
        dd_gfx::palette::color(&v, i)
    }

    /// Groupes de registres matériels pour le débogueur : (groupe, [(nom, valeur)]).
    pub fn hw_registers(&self) -> Vec<(&'static str, Vec<(&'static str, String)>)> {
        let yn = |b: bool| if b { "oui" } else { "non" }.to_string();
        let hw = &self.hw;
        let adpcm = |i: usize| {
            let a = &self.snd.adpcm[i];
            format!(
                "pos {:04X} fin {:04X} {}",
                a.pos,
                a.end,
                if a.idle { "arrêté" } else { "joue" }
            )
        };
        vec![
            (
                "Vidéo",
                vec![
                    (
                        "Défilement X",
                        format!(
                            "{:03X}",
                            u16::from(hw.scroll_x_hi) << 8 | u16::from(hw.scroll_x_lo)
                        ),
                    ),
                    (
                        "Défilement Y",
                        format!(
                            "{:03X}",
                            u16::from(hw.scroll_y_hi) << 8 | u16::from(hw.scroll_y_lo)
                        ),
                    ),
                    ("Écran retourné", yn(hw.flip_screen)),
                    ("Banque ROM", hw.rom_bank.to_string()),
                ],
            ),
            (
                "MCU",
                vec![
                    ("Reset", yn(hw.sub_reset)),
                    ("Halt", yn(hw.sub_halt)),
                    ("Port 6", format!("{:02X}", hw.sub_port6)),
                    ("NMI MCU", yn(hw.sub_nmi)),
                    ("NMI principal", yn(hw.main_nmi)),
                    ("FIRQ principal", yn(hw.main_firq)),
                    ("IRQ principal", yn(hw.main_irq)),
                ],
            ),
            (
                "Son",
                vec![
                    ("Latch", format!("{:02X}", hw.sound_latch)),
                    ("IRQ en attente", yn(hw.sound_pending)),
                    ("ADPCM 1", adpcm(0)),
                    ("ADPCM 2", adpcm(1)),
                ],
            ),
        ]
    }

    /// Masque des couches affichées (LAYER_BG, LAYER_SPRITES, LAYER_FG).
    pub fn set_layer_mask(&mut self, mask: u32) {
        self.layer_mask = mask;
    }
}

#[cfg(test)]
mod tests {
    use crate::testutil::synthetic_game;
    use crate::Machine;

    const LOOP: &[u8] = &[0x20, 0xFE];
    /// Principal : INC $0010 ; BRA -5. Son : démarrage ADPCM.
    const COUNT: &[u8] = &[0x7C, 0x00, 0x10, 0x20, 0xFB];
    const SOUND_PLAY: &[u8] = &[
        0x86, 0x01, 0xB7, 0x38, 0x02, 0x86, 0x00, 0xB7, 0x38, 0x04, 0xB7, 0x38, 0x00, 0x20, 0xFE,
    ];

    fn machine() -> Machine {
        let mut game = synthetic_game(COUNT, LOOP, SOUND_PLAY);
        game.adpcm[0].fill(0x77);
        Machine::new(game)
    }

    fn frames(m: &mut Machine, n: usize) -> (Vec<u32>, Vec<f32>, u16, Vec<u8>) {
        let mut audio = Vec::new();
        for _ in 0..n {
            m.run_frame();
        }
        m.take_audio(&mut audio);
        (
            m.framebuffer().pixels.clone(),
            audio,
            m.main.pc,
            m.hw.ram.clone(),
        )
    }

    #[test]
    fn etat_sauve_puis_recharge_est_identique() {
        let mut m = machine();
        m.hw.palette[256] = 0x0F;
        frames(&mut m, 3);
        let saved = m.save_state();
        let a = frames(&mut m, 2);
        m.load_state(&saved).unwrap();
        let mut sink = Vec::new();
        m.take_audio(&mut sink);
        let b = frames(&mut m, 2);
        assert_eq!(a, b);
        assert!(a.3[0x10] != 0 && a.1.iter().any(|&s| s != 0.0));
    }

    #[test]
    fn donnees_invalides_refusees_machine_inchangee() {
        let mut m = machine();
        frames(&mut m, 1);
        let saved = m.save_state();
        let before = m.save_state();
        assert!(m.load_state(&saved[..saved.len() / 2]).is_err());
        assert!(m.load_state(&[]).is_err());
        let mut other = saved.clone();
        other[0] = other[0].wrapping_add(1); // version
        assert!(m.load_state(&other).is_err());
        let mut long = saved.clone();
        long.push(0);
        assert!(m.load_state(&long).is_err());
        assert_eq!(m.save_state(), before);
    }

    #[test]
    fn peek_sans_effet_de_bord() {
        let mut m = machine();
        m.hw.sound_latch = 0x42;
        m.hw.sound_pending = true;
        assert_eq!(m.peek_main(0x380E), 0xFF);
        assert_eq!((m.hw.sound_latch, m.hw.sound_pending), (0x42, true));
        assert_eq!(m.peek_sound(0x1000), 0xFF);
        assert!(m.hw.sound_pending);
        assert_eq!(m.peek_main(0x8000), 0x7C);
    }

    #[test]
    fn step_instruction_avance_d_une_instruction() {
        let mut game = synthetic_game(&[0x12, 0x12, 0x20, 0xFE], LOOP, LOOP);
        game.adpcm[0].fill(0);
        let mut m = Machine::new(game);
        assert_eq!(m.main.pc, 0x8000);
        m.step_instruction(0);
        assert_eq!(m.main.pc, 0x8001);
        m.step_instruction(0);
        assert_eq!(m.main.pc, 0x8002);
    }
}
