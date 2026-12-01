//! État matériel partagé entre les trois bus et la machine (sérialisable).
//! Les lignes d'interruption sont de simples booléens : la machine les recopie dans les CPU
//! avant chaque instruction.

use dd_common::{Dips, InputPorts};
use dd_msm5205::Msm5205;
use serde::{Deserialize, Serialize};

pub const MAIN_RAM: usize = 0x1000;
pub const PALETTE_ENTRIES: usize = 0x200;
pub const FG_RAM: usize = 0x800;
pub const COM_RAM: usize = 0x200;
pub const SPRITE_RAM: usize = 0x800;
pub const BG_RAM: usize = 0x800;
pub const SOUND_RAM: usize = 0x1000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hw {
    pub ram: Vec<u8>,
    /// Octet bas (R = b0..3, G = b4..7), 0x1000-0x11FF.
    pub palette: Vec<u8>,
    /// Octet haut (B = b0..3), 0x1200-0x13FF.
    pub palette_ext: Vec<u8>,
    pub fg_ram: Vec<u8>,
    pub com_ram: Vec<u8>,
    pub sprite_ram: Vec<u8>,
    pub bg_ram: Vec<u8>,

    pub scroll_x_lo: u8,
    pub scroll_y_lo: u8,
    /// 0 ou 1.
    pub scroll_x_hi: u8,
    pub scroll_y_hi: u8,
    pub flip_screen: bool,
    /// Banque ROM 0..=7 visible en 0x4000-0x7FFF.
    pub rom_bank: u8,
    /// RESET du MCU actif (maintenu en reset).
    pub sub_reset: bool,
    /// HALT du MCU actif.
    pub sub_halt: bool,
    /// Dernière valeur du port 6 du MCU.
    pub sub_port6: u8,

    pub sound_latch: u8,
    /// Latch écrit et pas encore lu : ligne IRQ du CPU son.
    pub sound_pending: bool,

    pub main_nmi: bool,
    pub main_firq: bool,
    pub main_irq: bool,
    pub sub_nmi: bool,

    pub vblank: bool,
    pub inputs: InputPorts,
    pub dips: Dips,
}

impl Hw {
    /// État à la mise sous tension : RAM à zéro, MCU ni en reset ni arrêté.
    pub fn new(dips: Dips) -> Self {
        Self {
            ram: vec![0; MAIN_RAM],
            palette: vec![0; PALETTE_ENTRIES],
            palette_ext: vec![0; PALETTE_ENTRIES],
            fg_ram: vec![0; FG_RAM],
            com_ram: vec![0; COM_RAM],
            sprite_ram: vec![0; SPRITE_RAM],
            bg_ram: vec![0; BG_RAM],
            scroll_x_lo: 0,
            scroll_y_lo: 0,
            scroll_x_hi: 0,
            scroll_y_hi: 0,
            flip_screen: false,
            rom_bank: 0,
            sub_reset: false,
            sub_halt: false,
            sub_port6: 0,
            sound_latch: 0,
            sound_pending: false,
            main_nmi: false,
            main_firq: false,
            main_irq: false,
            sub_nmi: false,
            vblank: false,
            inputs: InputPorts::default(),
            dips,
        }
    }

    /// Le MCU ne s'exécute pas : le bus partagé est libre pour le CPU principal.
    pub fn sub_suspended(&self) -> bool {
        self.sub_reset || self.sub_halt
    }
}

/// Lecteur d'échantillons d'un MSM5205 (logique de ddragon.cpp, pas dans la puce).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdpcmChannel {
    pub pos: u32,
    pub end: u32,
    pub idle: bool,
    /// Octet en cours : Some = le quartet bas reste à envoyer.
    pub data: Option<u8>,
}

impl Default for AdpcmChannel {
    fn default() -> Self {
        Self {
            pos: 0,
            end: 0,
            idle: true,
            data: None,
        }
    }
}

/// Carte son. Le YM2151 est ajouté par la carte T504 (champ `ym`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SoundHw {
    pub ram: Vec<u8>,
    pub msm: [Msm5205; 2],
    pub adpcm: [AdpcmChannel; 2],
    pub ym: dd_ym2151::clocked::ClockedYm2151,
}

impl SoundHw {
    pub fn new() -> Self {
        Self {
            ram: vec![0; SOUND_RAM],
            msm: Default::default(),
            adpcm: Default::default(),
            ym: dd_ym2151::clocked::ClockedYm2151::new(),
        }
    }
}

impl Default for SoundHw {
    fn default() -> Self {
        Self::new()
    }
}
