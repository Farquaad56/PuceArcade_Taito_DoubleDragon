# Architecture — PuceArcade Taito Double Dragon
Cible : Double Dragon (Technos 1987, distribué par Taito), pilote MAME 0.287 `technos/ddragon.cpp`, configuration `ddragon`.

## Crates
| Crate | Rôle | Dépend de | Cartes |
|---|---|---|---|
| dd-common | horloges, image 256x240, ports, CRC (GELÉ, écrit) | — | — |
| dd-cart | romsets (données écrites), sources zip/dossier, régions, `dd.toml`, `Game` | common | T100-T102 |
| dd-m6809 | 6809 : CPU principal et CPU son | — | T200-T208 |
| dd-hd6301 | HD63701Y0 : cœur, mémoire interne, port 6, timer | — | T300-T306 |
| dd-ym2151 | YM2151 (copie du crate validé du CPS1) | common | T400 |
| dd-msm5205 | ADPCM | — | T401 |
| dd-bus | état partagé `Hw`/`SoundHw` et les trois bus | common, CPU, puces | T500-T504 |
| dd-gfx | décodage et rendu d'une ligne (fonctions pures) | common | T600-T603 |
| dd-core | machine, ordonnanceur, son, états, débogage | tous | T700-T705 |
| dd-testkit | comparaison avec les captures MAME | common | T706 |
| dd-gui | adaptateur `JammaBoard` / `BoardDriver`, programme | core, cart, puce-jamma(-gui) | T800-T803 |

dd-gfx ne dépend pas de dd-bus : la machine lui passe des tranches (`LineView`).
Le frontal (fenêtre, filtres, son, manettes, menus DIP, états, débogueur) vient de **PuceArcade_JammaGui_Crates**
(rev figée dans Cargo.toml) : ne rien réécrire de ce qu'il fournit.

## Interfaces entre crates (décidées ; les noms et signatures ne changent pas)
### dd-cart
`source::{FileSource, DirSource, ZipSource, ChainSource, sources_for}`, `regions::build_region(set, region, src, allow_bad_crc) -> Result<Vec<u8>, CartError>`,
`config::Config { roms_dir, saves_dir, mame, game, allow_bad_crc, dips: BTreeMap<String, Dips> }` (`parse`, `load`, `DEFAULT_PATH = "dd.toml"`),
`game::{Game, load_game(cfg, name) -> Result<Game, CartError>}` (champs : spec 05).

### CPU
dd-m6809 : spec 10 §API. dd-hd6301 : `Core` (spec 11) et
```rust
pub struct Mcu { pub core: Core, pub io: Internal }   // Internal : RAM, port 6, timer, registres ; sérialisable
impl Mcu {
    pub fn new() -> Self;
    pub fn reset<B: McuBus>(&mut self, rom: &[u8], bus: &mut B);
    pub fn step<B: McuBus>(&mut self, rom: &[u8], bus: &mut B) -> u32; // instruction + avance du timer
}
```
La ROM (16 Ko) n'est pas stockée dans `Mcu` : elle est passée à chaque appel.

### dd-bus
```rust
pub struct MainBus<'a> { pub hw: &'a mut Hw, pub rom: &'a [u8] }                 // impl dd_m6809::Bus
pub struct SubBus<'a>  { pub hw: &'a mut Hw }                                    // impl dd_hd6301::McuBus
pub struct SoundBus<'a>{ pub hw: &'a mut Hw, pub snd: &'a mut SoundHw, pub rom: &'a [u8] } // impl dd_m6809::Bus
pub fn adpcm_vck(snd: &mut SoundHw, rom: [&[u8]; 2]);                            // spec 03 §Événement VCK
```
`SoundHw` reçoit le champ `pub ym: dd_ym2151::clocked::ClockedYm2151` en T504 (si `PartialEq`/`Eq` ne sont pas
dérivables à cause du YM, retirer ces deux dérivations de `SoundHw` : autorisé).

### dd-gfx
```rust
pub struct GfxSet { pub chars: Vec<u8>, pub tiles: Vec<u8>, pub sprites: Vec<u8> } // un octet par pixel
impl GfxSet { pub fn decode(chars: &[u8], tiles: &[u8], sprites: &[u8]) -> GfxSet; }
pub struct LineView<'a> { pub palette: &'a [u8], pub palette_ext: &'a [u8], pub fg_ram: &'a [u8],
    pub bg_ram: &'a [u8], pub sprite_ram: &'a [u8], pub scroll_x: u16, pub scroll_y: u16, pub flip_screen: bool }
pub const LAYER_BG: u32 = 1; pub const LAYER_SPRITES: u32 = 2; pub const LAYER_FG: u32 = 4; pub const LAYER_ALL: u32 = 7;
pub fn render_line(gfx: &GfxSet, v: &LineView, y: usize, layers: u32, out: &mut [u32]); // out : 256 pixels
```

### dd-core
```rust
pub struct Machine { /* game, main: M6809, mcu: Mcu, sound: M6809, hw: Hw, snd: SoundHw, gfx, fb, temps */ }
impl Machine {
    pub fn new(game: Game) -> Machine;  pub fn reset(&mut self);
    pub fn run_frame(&mut self);        pub fn frame_count(&self) -> u64;
    pub fn framebuffer(&self) -> &Framebuffer;
    pub fn take_audio(&mut self, out: &mut Vec<f32>);   // ajoute à la fin
    pub fn set_inputs(&mut self, p: InputPorts);  pub fn set_dips(&mut self, d: Dips);  pub fn dips(&self) -> Dips;
    pub fn save_state(&self) -> Vec<u8>;  pub fn load_state(&mut self, b: &[u8]) -> Result<(), String>;
}
```
`testutil::synthetic_game(main: &[u8], sub: &[u8], sound: &[u8]) -> Game` (T700).

## Ordonnanceur (décidé)
Entrelacement à l'instruction près, base 12 MHz. Chaque CPU a son horloge locale `t_main`, `t_sub`, `t_sound`.
Prochain événement : ligne (multiple de `LINE`) ou VCK (multiple de `MSM_VCK`).
Boucle :
1. `t` = plus petite horloge des CPU actifs (le MCU suspendu ne compte pas).
2. Si un événement est à un instant <= `t` : le traiter (ligne avant VCK à instant égal), recommencer.
3. Sinon exécuter UNE étape du CPU en retard (égalité : principal, puis MCU, puis son) :
   recopier d'abord ses lignes depuis `hw` (`set_line` / `set_nmi`), appeler `step`, ajouter `cycles * *_CYCLE`.
4. Après une étape du CPU principal : si `hw.sub_reset` est passé de vrai à faux, `mcu.reset` ;
   si le MCU est suspendu, `t_sub = max(t_sub, t_main)`.
Lignes : principal : NMI = `main_nmi`, FIRQ = `main_firq`, IRQ = `main_irq` ; MCU : NMI = `sub_nmi` ;
son : IRQ = `sound_pending`, FIRQ = `snd.ym.irq()`, NMI jamais.
Son : avant une étape du CPU son, `snd.ym.advance_to(ym_clocks_at(t_sound))` ; avant un événement VCK, de même avec
l'instant de l'événement. Après chaque avance, mixer les échantillons de `take_samples()` (spec 03 §Mixage)
dans le tampon audio de la machine.
Tout est déterministe : pas d'horloge système, pas de threads, pas de flottant dans l'état (sauf le tampon audio).

## Sauvegarde d'état
`bincode` d'une structure `State { version: u32, set: String, main, mcu, sound, hw, snd, horloges, frame, fb }`.
Les ROM et la `GfxSet` ne sont pas sauvegardées. `load_state` refuse un autre jeu ou une autre version.

## Hors périmètre
Double Dragon II (carte différente : sous-CPU HD6309, Z80 son, OKI6295 — phase future), bootlegs à autre
sous-processeur, extensions HD6309 natives, délai de capture du MSM5205, filtres analogiques.
