//! Sauvegarde d'état : `save_state` et `load_state`. spec: docs/ARCHITECTURE.md §Sauvegarde d'état
//! Les ROM, la `GfxSet`, le tampon audio et le masque de couches ne sont pas sauvegardés.

use bincode::Options;
use dd_bus::{Hw, SoundHw};
use dd_common::clock;
use dd_hd6301::internal::Internal;
use dd_hd6301::regs::Core;
use dd_m6809::M6809;
use serde::{Deserialize, Serialize};

use crate::machine::Machine;

const VERSION: u32 = 1;
/// Borne les allocations lors de la lecture de données corrompues.
const LIMIT: u64 = 8 << 20;

#[derive(Serialize, Deserialize)]
struct State {
    version: u32,
    set: String,
    main: M6809,
    mcu_core: Core,
    mcu_io: Internal,
    sound: M6809,
    hw: Hw,
    snd: SoundHw,
    t_main: clock::Tick,
    t_sub: clock::Tick,
    t_sound: clock::Tick,
    next_line: clock::Tick,
    next_vck: clock::Tick,
    frames: u64,
    prev_sub_reset: bool,
    fb: Vec<u32>,
}

fn codec() -> impl Options {
    bincode::DefaultOptions::new()
        .with_limit(LIMIT)
        .reject_trailing_bytes()
}

fn same(what: &str, got: usize, want: usize) -> Result<(), String> {
    if got == want {
        Ok(())
    } else {
        Err(format!("état : {what} de {got} octets, {want} attendus"))
    }
}

impl State {
    /// Tout ce qui ferait planter la machine est vérifié avant l'application.
    fn validate(&self, m: &Machine) -> Result<(), String> {
        if self.version != VERSION {
            return Err(format!(
                "état : version {}, {VERSION} attendue",
                self.version
            ));
        }
        if self.set != m.game.set.name {
            return Err(format!(
                "état : jeu {}, machine {} (autre jeu)",
                self.set, m.game.set.name
            ));
        }
        same("RAM", self.hw.ram.len(), m.hw.ram.len())?;
        same("palette", self.hw.palette.len(), m.hw.palette.len())?;
        same(
            "palette_ext",
            self.hw.palette_ext.len(),
            m.hw.palette_ext.len(),
        )?;
        same("fg_ram", self.hw.fg_ram.len(), m.hw.fg_ram.len())?;
        same("com_ram", self.hw.com_ram.len(), m.hw.com_ram.len())?;
        same(
            "sprite_ram",
            self.hw.sprite_ram.len(),
            m.hw.sprite_ram.len(),
        )?;
        same("bg_ram", self.hw.bg_ram.len(), m.hw.bg_ram.len())?;
        same("RAM son", self.snd.ram.len(), m.snd.ram.len())?;
        same("image", self.fb.len(), m.fb.pixels.len())?;
        same("RAM MCU", self.mcu_io.ram.len(), m.mcu.io.ram.len())?;
        same("registres MCU", self.mcu_io.regs.len(), m.mcu.io.regs.len())?;
        Ok(())
    }
}

impl Machine {
    /// Sérialise l'état complet de la machine.
    pub fn save_state(&self) -> Vec<u8> {
        let st = State {
            version: VERSION,
            set: self.game.set.name.to_string(),
            main: self.main.clone(),
            mcu_core: self.mcu.core.clone(),
            mcu_io: self.mcu.io.clone(),
            sound: self.sound.clone(),
            hw: self.hw.clone(),
            snd: self.snd.clone(),
            t_main: self.t_main,
            t_sub: self.t_sub,
            t_sound: self.t_sound,
            next_line: self.next_line,
            next_vck: self.next_vck,
            frames: self.frames,
            prev_sub_reset: self.prev_sub_reset,
            fb: self.fb.pixels.clone(),
        };
        codec().serialize(&st).unwrap_or_default()
    }

    /// Restaure un état ; en cas d'erreur la machine reste inchangée.
    pub fn load_state(&mut self, b: &[u8]) -> Result<(), String> {
        let st: State = codec()
            .deserialize(b)
            .map_err(|e| format!("état illisible : {e}"))?;
        st.validate(self)?;
        self.main = st.main;
        self.mcu.core = st.mcu_core;
        self.mcu.io = st.mcu_io;
        self.sound = st.sound;
        self.hw = st.hw;
        self.snd = st.snd;
        self.t_main = st.t_main;
        self.t_sub = st.t_sub;
        self.t_sound = st.t_sound;
        self.next_line = st.next_line;
        self.next_vck = st.next_vck;
        self.frames = st.frames;
        self.prev_sub_reset = st.prev_sub_reset;
        self.fb.pixels = st.fb;
        Ok(())
    }
}
