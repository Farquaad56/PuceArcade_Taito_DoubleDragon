//! Machine Double Dragon : structure, reset, accesseurs (carte T700).
//! spec: docs/spec/06-machine.md §Structure et reset

use dd_bus::{Hw, MainBus, SoundBus, SoundHw, SubBus};
use dd_cart::game::Game;
use dd_common::{clock, Dips, Framebuffer, InputPorts};
use dd_gfx::decode::GfxSet;
use dd_hd6301::internal::Internal;
use dd_hd6301::regs::Core;
use dd_m6809::M6809;

/// Microcontrôleur HD63701Y0 : cœur + mémoire interne (sans bus ni ROM stockés).
pub struct Mcu {
    pub core: Core,
    pub io: Internal,
}

impl Mcu {
    pub fn new() -> Self {
        Self {
            core: Core::new(),
            io: Internal::new(),
        }
    }

    /// Reset via un bus temporaire qui route vers la mémoire interne et l'externe.
    pub(crate) fn reset_with_bus<B: dd_hd6301::bus::McuBus>(&mut self, rom: &[u8], ext: &mut B) {
        // Créer une vue temporaire qui implémente Bus pour le cœur d'exécution
        let mut view = McuView {
            io: &mut self.io,
            rom,
            ext,
        };
        dd_hd6301::exec::reset(&mut self.core, &mut view);
    }
}

/// Vue privée du bus pour le reset/step du MCU.
pub(crate) struct McuView<'a, B: dd_hd6301::bus::McuBus> {
    pub(crate) io: &'a mut Internal,
    pub(crate) rom: &'a [u8],
    pub(crate) ext: &'a mut B,
}

impl<B: dd_hd6301::bus::McuBus> dd_hd6301::bus::Bus for McuView<'_, B> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0027 => {
                let reg = addr as usize;
                if reg == 0x16 {
                    return 0xFF;
                } // DDR6 write-only
                if reg == 0x17 {
                    let ddr = self.io.ddr6;
                    return (self.io.p6_data & ddr) | (!ddr);
                }
                if (0x08..=0x0C).contains(&reg) {
                    return self.io.timer.read(reg as u8);
                }
                if reg < 64 {
                    self.io.unknown_regs |= 1 << reg;
                }
                self.io.regs[reg]
            }
            0x0028..=0x003F => self.ext.ext_read(addr),
            0x0040..=0x013F => {
                let offset = (addr - 0x0040) as usize;
                self.io.ram[offset]
            }
            0x0140..=0xBFFF => self.ext.ext_read(addr),
            0xC000..=0xFFFF => {
                let offset = (addr - 0xC000) as usize;
                if offset < self.rom.len() {
                    self.rom[offset]
                } else {
                    0xFF
                }
            }
        }
    }

    fn write(&mut self, addr: u16, data: u8) {
        match addr {
            0x0000..=0x0027 => {
                let reg = addr as usize;
                if reg == 0x16 {
                    if self.io.ddr6 != data {
                        self.io.ddr6 = data;
                        self.ext.port6_out((self.io.p6_data & data) | (!data));
                    }
                    return;
                }
                if reg == 0x17 {
                    self.io.p6_data = data;
                    let ddr = self.io.ddr6;
                    self.ext.port6_out((data & ddr) | (!ddr));
                    return;
                }
                if (0x08..=0x0C).contains(&reg) {
                    self.io.timer.write(reg as u8, data);
                    return;
                }
                if reg < 64 {
                    self.io.unknown_regs |= 1 << reg;
                }
                self.io.regs[reg] = data;
            }
            0x0028..=0x003F => self.ext.ext_write(addr, data),
            0x0040..=0x013F => {
                let offset = (addr - 0x0040) as usize;
                self.io.ram[offset] = data;
            }
            0x0140..=0xBFFF => self.ext.ext_write(addr, data),
            0xC000..=0xFFFF => {} // ROM write ignored
        }
    }

    fn internal_irq(&mut self) -> Option<u16> {
        self.io.timer.irq()
    }
}

impl Default for Mcu {
    fn default() -> Self {
        Self::new()
    }
}

/// Machine complète : CPU, bus, matériel, horloges.
pub struct Machine {
    pub(crate) game: Game,
    pub(crate) main: M6809,
    pub(crate) mcu: Mcu,
    pub(crate) sound: M6809,
    pub(crate) hw: Hw,
    pub(crate) snd: SoundHw,
    #[allow(dead_code)] // utilisé par T701-T706 (rendu graphique)
    pub(crate) gfx: GfxSet,
    pub(crate) fb: Framebuffer,
    pub(crate) t_main: clock::Tick,
    pub(crate) t_sub: clock::Tick,
    pub(crate) t_sound: clock::Tick,
    pub(crate) next_line: clock::Tick,
    pub(crate) next_vck: clock::Tick,
    pub(crate) frames: u64,
    pub(crate) audio: Vec<f32>,
    #[allow(dead_code)] // utilisé par T701-T706 (masque de couches)
    pub(crate) layer_mask: u32,
    /// État précédent de sub_reset pour détecter la transition vrai->faux (T701).
    pub(crate) prev_sub_reset: bool,
    pub(crate) trace: crate::trace::Trace,
}

impl Machine {
    /// Crée la machine à partir d'un jeu chargé. Décode les graphiques puis reset.
    pub fn new(game: Game) -> Self {
        let gfx = GfxSet::decode(&game.chars, &game.tiles, &game.sprites);
        let mut m = Self {
            game,
            main: M6809::new(),
            mcu: Mcu::new(),
            sound: M6809::new(),
            hw: Hw::new(Dips::default()),
            snd: SoundHw::new(),
            gfx,
            fb: Framebuffer::new(),
            t_main: 0,
            t_sub: 0,
            t_sound: 0,
            next_line: 0,
            next_vck: clock::MSM_VCK,
            frames: 0,
            audio: Vec::new(),
            layer_mask: dd_gfx::view::LAYER_ALL,
            prev_sub_reset: false,
            trace: Default::default(),
        };
        m.reset();
        m
    }

    /// Reset comme à la mise sous tension : matériel neuf (dips/inputs conservés),
    /// CPU réinitialisés via leurs bus, horloges à zéro.
    pub fn reset(&mut self) {
        let dips = self.hw.dips;
        let inputs = self.hw.inputs;

        // Matériel neuf en gardant dips et inputs
        self.hw = Hw::new(dips);
        self.hw.inputs = inputs;
        self.snd = SoundHw::new();

        // CPU réinitialisés via leurs bus
        {
            let mut main_bus = MainBus::new(&mut self.hw, &self.game.maincpu);
            self.main.reset(&mut main_bus);
        }
        {
            let mut sub_bus = SubBus { hw: &mut self.hw };
            self.mcu.reset_with_bus(&self.game.sub, &mut sub_bus);
        }
        {
            let mut sound_bus = SoundBus::new(&mut self.hw, &mut self.snd, &self.game.soundcpu);
            self.sound.reset(&mut sound_bus);
        }

        // Horloges à zéro
        self.t_main = 0;
        self.t_sub = 0;
        self.t_sound = 0;
        self.next_line = 0;
        self.next_vck = clock::MSM_VCK;
        self.frames = 0;
        self.prev_sub_reset = false;
    }

    /// Nombre de frames exécutées.
    pub fn frame_count(&self) -> u64 {
        self.frames
    }

    /// Référence à la framebuffer (256x240).
    pub fn framebuffer(&self) -> &Framebuffer {
        &self.fb
    }

    /// Vide le tampon audio dans `out` et retourne le nombre d'échantillons.
    pub fn take_audio(&mut self, out: &mut Vec<f32>) -> usize {
        let n = self.audio.len();
        out.append(&mut self.audio);
        n
    }

    /// Définit les ports d'entrée.
    pub fn set_inputs(&mut self, p: InputPorts) {
        self.hw.inputs = p;
    }

    /// Ports d'entrée actuels (lecture seule, pour les tests et le débogage).
    pub fn inputs(&self) -> InputPorts {
        self.hw.inputs
    }

    /// Définit les DIP switches.
    pub fn set_dips(&mut self, d: Dips) {
        self.hw.dips = d;
    }

    /// Retourne les DIP switches actuels.
    pub fn dips(&self) -> Dips {
        self.hw.dips
    }
}
