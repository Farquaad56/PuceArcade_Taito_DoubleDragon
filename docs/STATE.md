# État du projet (le codeur ajoute à la fin : fait / piège / suite)
## Fait
- Amont (Claude) : squelette du workspace qui compile, `dd-common`, données des romsets et des DIP, tables de cycles,
  structures gelées des CPU et du bus, specs, références, scripts, cartes.
- Essai fait en amont : la copie de `ref/cps1/crates/cps-ym2151` avec renommage `cps_common`/`cps_ym2151` -> `dd_*`
  passe tous ses tests (T400).
- Amont : bancs CPU tirés de MAME (`tests-data/m6809`, `tests-data/hd6301`, `tests/common/`), intégrés aux cartes.
## Fait (suite)
- T000 : gate verte, squelette compile sur la machine hôte, dd.toml créé (non commité).
- T100 : sources de fichiers implémentées (DirSource, ZipSource, ChainSource) avec nouvelle règle CRC spec 05.
- T101 : build_region implémentée (vérification taille, CRC, bornes ; allow_bad_crc ; set dans MissingFile).
- T102 : dd.toml et chargement d'un jeu complet (config adaptée, load_game, rom_present). Gate verte.
- T200 : cœur m6809 implémenté (reset, step, fetch, addressing imm/direct/étendu, LDA/LDB/STA/STB 8 bits). Tests MAME passés (11 opcodes × 25 cas = 275). Gate verte.
- T201 : adressage indexé complet m6809 + LEA instructions. Tous modes implémentés (offset 5-bit, auto-inc/dec, B/R, A/R, n8,R, n16,R, D,R, PCR, indirect). Tests MAME passés (8 opcodes × 25 cas = 200). Gate verte.
- T202 : ALU 8 bits m6809 implémentée (ADD ADC SUB SBC CMP AND BIT EOR OR, 72 opcodes). Tests MAME passés (72 × 25 = 1800 cas). Gate verte.
- T203 : RMW et inhérents 8 bits m6809 implémentés (NEG COM LSR ROR ASR ASL ROL DEC INC TST CLR JMP DAA SEX MUL ABX ORCC ANDCC, 64 opcodes). Tests MAME passés (64 × 25 = 1600 cas). Gate verte.
## Piège
- Aucun.
## Suite
- T204 (m6809 suivant).
- T204 : instructions 16 bits m6809 implémentées (ADDD, SUBD, CMPX/Y/D/U/S, LDX/Y/D/U/S, STX/Y/D/U/S). Tests MAME passés (63 opcodes × 25 cas = 1575). Gate verte.
- T205 : branchements courts et longs m6809 implémentés (BRA-BLE, LBRA, LBSR, BSR, JSR direct/indexed/extended, RTS). condition() pour les 16 conditions de branchement. push/pull stack functions. Tests MAME passés (38 opcodes × 25 cas = 950). Gate verte.
- T206 : pile m6809 implémentée (PSHS/PULS/PSHU/PULU, EXG, TFR). push_regs/pull_regs avec masque de registre. Règles TFR vs EXG pour CC/DP. NMI armée par TFR vers S uniquement. Tests MAME passés (6 opcodes × 25 cas = 150). Gate verte.
- T207 : interruptions m6809 implémentées (NMI/FIRQ/IRQ avec priorités, SWI/SWI2/SWI3, RTI, CWAI, SYNC). Tests MAME passés (4 opcodes × 25 cas = 100) + 15 tests unitaires. Gate verte.
- T208 : balayage complet des 268 opcodes documentés m6809 (sweep.rs) + programme de contrôle somme 1..10 (programs.rs). Tous les opcodes passent avec cycles corrects, aucun code illégal signalé à tort. Métrique metrics/m6809.json écrite. Gate verte.
- T300 : cœur hd63701 implémenté (reset, step, fetch, adressage imm/direct/indexé/étendu, LDA/LDB/STA/STB, LDD/STD, LDX/STX, LDS/STS). Tests MAME passés (35 opcodes × 40 cas = 1400) + 9 tests unitaires. Gate verte.
- T301 : ALU 8 et 16 bits hd63701 implémentée (SUB/CMP/SBC/AND/BIT/EOR/ADC/OR/ADD en 8 bits, SUBD/ADDD/CPX en 16 bits). Tests MAME passés (84 opcodes × 40 cas = 3360) + tests unitaires de drapeaux. Gate verte.
- T302 : opérations unaires et inhérentes hd63701 implémentées (NEG COM LSR ROR ASR ASL ROL DEC INC TST CLR sur A/B/indexé/étendu, NOP LSRD ASLD TAP TPA INX DEX CLV SEV CLC SEC CLI SEI SBA CBA TAB TBA XGDX DAA ABA + undoc 0x12/0x13). Tests MAME passés (74 opcodes × 40 cas = 2960) + tests unitaires. Gate verte.
- T303 (terminée par Claude après 2 échecs du codeur) : branchements, sauts, pile, interruptions, WAI/SLP, TRAP. Vecteurs 39 x 40 + tests/t_flow.rs. Gate verte.
- T304 : balayage complet des 256 opcodes HD63701 (sweep.rs) — 232 définis passent avec cycles corrects et aucun trap, 24 codes non définis déclenchent bien un trap. Métrique metrics/hd6301.json écrite. Gate verte.
  Piège : JSR 9D/AD/BD = direct/indexé/étendu, JMP 6E/7E = indexé/étendu. Un try_op ne lit aucun opérande avant d'avoir reconnu le code (bug d'ops_unary).
  Corrigé aussi : CLI (retard seulement si I valait 1), Z de ROL et DAA avec retenue, fichiers de T205-T207 et T302 jamais commités. Après chaque commit : `git status` sans fichier source restant.
- T305 : mémoire interne HD63701 implémentée (Internal + Mcu + View). RAM 256 octets, registres internes, port 6 avec DDR/P6 conformes à la spec, tracking unknown_regs. 7 tests unitaires passent. Gate verte.
- T306 : Timer 1 HD63701 implémenté (crates/dd-hd6301/src/timer.rs). Compteur 16 bits avec OCR, drapeaux OCF/TOF, effacements séquentiels conformes à la spec (lecture TCSR puis écriture OCR pour OCF, lecture TCSR puis lecture CH pour TOF), interruptions OCI (0xFFF4) et TOI (0xFFF2). Tests unitaires timer + test intégration MCU avec boucle 20 FE. Gate verte.
- T400 : YM2151 repris du CPS1 (copie cps-ym2151 -> dd-ym2151, renommage cps_common->dd_common). 66 tests verts (54 unit + 4 fuzz + 8 oracle), metrics/ym2151.json créée. Gate verte.
- T401 : MSM5205 ADPCM implémenté (stepval, diff, clock, output). 7 tests unitaires passent avec les valeurs de référence exactes. Gate verte.
- T500 : MainBus implémenté dans crates/dd-bus/src/main_bus.rs. RAM, palette, fg_ram, sprite_ram, bg_ram, ROM fixe et en banque (banques 0..=7), zones non mappées. 10 tests unitaires passent avec les valeurs exactes de la spec. Gate verte.
- T501 : E/S du bus principal implémentées dans crates/dd-bus/src/main_io.rs. Entrées P1/P2 (3800/3801), EXTRA (3802) avec logique vblank/sub_suspended, DIP DSW0/DSW1 (3803/3804), bankswitch (3808) avec scroll_x_hi/y_hi/flip_screen/sub_reset/sub_halt/rom_bank, défilement bas (3809/380A), acquittements NMI/FIRQ/IRQ/sound_latch/sub_nmi (380B-380F). 12 tests unitaires passent. Gate verte.
- T502 : bus MCU sprites implémenté (crates/dd-bus/src/sub_bus.rs). SubBus avec com_ram 0x8000-0x81FF, port6_out gérant sub_nmi et main_irq. 3 tests unitaires passent.
- T503 : lecteur ADPCM implémenté (crates/dd-bus/src/adpcm.rs). Commandes adpcm_command (offset 0..7, chip = offset & 1) et événement VCK adpcm_vck (pilote puis puce pour chaque channel). 10 tests unitaires passent avec les valeurs exactes de la spec. Gate verte.
- T504 : bus du CPU son implémenté (crates/dd-bus/src/sound_bus.rs). SoundBus avec RAM 0x0000-0x0FFF, latch 0x1000, état ADPCM 0x1800, YM2151 0x2800-0x2801, commandes ADPCM 0x3800-0x3807, ROM son 0x8000-0xFFFF. Champ ym ajouté à SoundHw (ClockedYm2151). 8 tests unitaires passent avec les valeurs exactes de la spec. Gate verte.
- T600 : décodage graphique implémenté (crates/dd-gfx/src/decode.rs). GfxSet::decode pour caractères 8x8 (PLAN={0,2,4,6}) et tuiles/sprites 16x16 (PLAN={H,H+4,0,4}, H=512 bits). Formule MAME : bit o = rom[o/8] & (0x80>>(o%8)). 3 tests unitaires passent avec les valeurs exactes de la spec. Gate verte.
- T601 : palette, fond et premier plan implémentés dans crates/dd-gfx/src/{palette,tilemap,view}.rs. color(v,index) pour la conversion palette->pixel 0x00RRGGBB. bg_line/fg_line avec défilement, flips X/Y, pen 0 transparent pour FG. 14 tests unitaires passent (valeurs exactes de la spec). Gate verte.
- T602 : sprites implémentés dans crates/dd-gfx/src/sprites.rs. sprite_tiles(entry, flip_screen) -> Option<Vec<SpriteTile>> décompose une entrée en tuiles avec code final et coordonnées. sprite_line(gfx, v, y, out) parcourt sprite_ram par blocs de 5 octets, dessine les tuiles intersectant la ligne Y (pen 0 transparent, découpage sans repli). 13 tests unitaires passent (valeurs exactes de la spec). Gate verte.
- T603 : composition de ligne implémentée dans crates/dd-gfx/src/line.rs. render_line(gfx, v, y, layers, out) compose fond/sprites/premier plan selon le masque de couches ; sans LAYER_BG remplit de noir. flip_screen : fond et premier plan calculés pour la ligne 239-y puis inversés horizontalement (tampon temporaire pour FG). Sprites gardent leur règle interne. 3 tests unitaires passent (priorité, layers=0, flip position). Gate verte.
- T700 : structure Machine implémentée dans crates/dd-core/src/machine.rs. Machine::new décode les graphiques puis reset ; reset réinitialise CPU via leurs bus en gardant dips/inputs. testutil::synthetic_game() crée un jeu de test sans ROM réelle (vecteurs reset corrects). 6 tests unitaires passent. Gate verte.
- T701 : ordonnanceur des trois CPU implémenté dans crates/dd-core/src/sched.rs. run_until(end) choisit le CPU en retard par horloge, gère les lignes d'interruption avant chaque étape, détecte la transition sub_reset 1->0 pour réinitialiser le MCU, et appelle line_event/vck_event au bon moment. 7 tests unitaires passent (exécution main/MCU/son, reset/halt MCU, déterminisme). Gate verte.
- T702 (terminée par Claude après 2 échecs du codeur) : line_event (rendu, VBLANK, NMI, FIRQ) dans video_events.rs, run_frame, frame_count. Gate verte.
  Piège : line_event reçoit (t / LINE) % LINES_PER_FRAME ; run_until traite aussi les événements <= end ; ne pas toucher au reset de dd-m6809 (I et F masqués).
- T703 (terminée par Claude) : mix, rattrapage du YM (sound_catch_up avant chaque pas du CPU son, au VCK et en fin de trame), VCK. Gate verte.
- T704 (terminée par Claude) : save_state/load_state (bincode, version+jeu+longueurs verifies), peek sans effet de bord, step_instruction; framebuffer sauve, audio et layer_mask non
- T705 (terminée par Claude) : trace 256 + boot.rs ROM reelle OK 1200 trames sans faute (27 couleurs). Corrige: NMI MCU sans front (sched set_nmi), sprites lisaient gfx.tiles au lieu de gfx.sprites, couleur sprite modulo 8. Piege: decor BG encore brouille (voir T706)
- T706 (terminée par Claude) : comparateur dd-testkit + test golden OK; captures MAME 120/300/600/900/1200. Tableau (trame/decalage/ratio): 120 -2 64.3%; 300 -2 74.7%; 600 -2 73.6%; 900 -2 74.0%; 1200 -1 79.4%. Ecarts a traiter en T900 (decor BG brouille)
- T900 (terminée par Claude) : Cause: decode_tiles utilisait H=512 et 1024 bits/tuile au lieu de H=moitie de la region et 512 bits/tuile (spec 04). Apres correction: golden 120/300/600/900/1200 = 0 pixel d'ecart avec MAME
- T800 (terminée par Claude) : map_inputs et board_info (dd-gui), tests exacts de la carte
- T801 (terminée par Claude) : DdBoard (JammaBoard): cycle de vie, video, audio, entrees, DIP, etats; accesseur Machine::inputs
- T802 (terminée par Claude) : DdDriver (13 sets, 8 pris en charge) + main.rs. Essai: dd-gui.exe release demarre, fenetre 'PuceArcade Double Dragon', filtres GPU Vulkan OK, vivant 8 s (affichage non verifie visuellement)
- T803 (terminée par Claude) : BoardDebug: 3 CPU, peek sans effet de bord, pas a pas, groupes Video/MCU/Son, palette 256x128, couches. Accesseurs lecture seule dans dd-core (cpu_regs, palette_rgb, hw_registers)
- T901 (terminée par Claude) : perf.rs: 1,38 ms/trame (cible 4), 0 echantillon sature, saves/audio.wav ecrit (ecoute a faire), PERF.md
- T902 (terminée par Claude) : 8 sets pris en charge: 600 trames OK, captures clone_<set>.png; flip_600.png (DSW0=0x7F) image tournee 180 deg, a comparer a MAME par l'utilisateur; tableau dans ROMS.md
