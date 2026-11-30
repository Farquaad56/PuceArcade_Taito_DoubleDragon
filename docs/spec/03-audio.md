# 03 — Carte son
Sources : ref/mame/ddragon.cpp (`ddragon_sound_map` lignes 571-579, ADPCM lignes 380-440), ref/mame/msm5205.cpp.

## Mémoire du CPU son (MC6809)
| Adresse | Lecture | Écriture |
|---|---|---|
| 0000-0FFF | RAM | RAM |
| 1000 | `sound_latch`, et `sound_pending = false` | ignoré |
| 1800 | état ADPCM : bit 0 = `adpcm[0].idle`, bit 1 = `adpcm[1].idle` | ignoré |
| 2800-2801 | `ym.read(a & 1)` | `ym.write(a & 1, data)` |
| 3800-3807 | non mappé | commande ADPCM |
| 8000-FFFF | `soundcpu[0x8000 + (a - 0x8000)]` | ignoré |
Non mappé : lecture 0x00.
Interruptions : IRQ = `hw.sound_pending` ; FIRQ = `ym.irq()`. Pas de NMI.

## Commandes ADPCM (écriture 3800 + off, off = 0..7)
`chip = off & 1` ; selon `off >> 1` :
- 0 : `idle = false`, `msm.reset = false`
- 1 : `end = (data & 0x7F) << 9`
- 2 : `pos = (data & 0x7F) << 9`
- 3 : `idle = true`, `msm.reset = true`

## Événement VCK (pour chaque puce 0 puis 1, toutes les 1536 ticks)
D'abord le pilote (`rom` = région adpcm1 ou adpcm2 de la puce) :
1. si `pos >= end` ou `pos >= rom.len()` : `idle = true`, `msm.reset = true` ;
2. sinon si `data == Some(b)` : `msm.data = b & 0x0F`, `data = None` ;
3. sinon : `b = rom[pos]`, `pos += 1`, `data = Some(b)`, `msm.data = b >> 4`.
Puis la puce (`Msm5205::clock`). L'ordre pilote puis puce est celui de MAME (`update_adpcm`).
À la mise sous tension : pos = end = 0, idle = true, data = None, msm.reset = false.

## MSM5205
- Décalage d'index : `[-1, -1, -1, -1, 2, 4, 6, 8][nibble & 7]`, index borné à 0..=48.
- `stepval = floor(16 * (11/10)^step)`, step = 0..=48. Calculer en entiers : table de 49 valeurs
  obtenue avec `(16.0 * 1.1f64.powi(step)).floor()` (valeur de contrôle : step 6 -> 28, step 12 -> 50, step 48 -> 1552).
- `diff = signe * (stepval*b2 + (stepval/2)*b1 + (stepval/4)*b0 + stepval/8)`, divisions entières,
  b2 b1 b0 = bits 2..0 du quartet, signe = -1 si bit 3.
- `clock()` : si `reset` : `signal = 0`, `step = 0` ; sinon `signal = clamp(signal + diff, -2048, 2047)` puis mise à jour de `step`.
- `output() -> i16` : `signal & !3` (convertisseur 10 bits).

## Mixage (mono)
Un échantillon de sortie par échantillon YM2151 (toutes les 64 horloges YM, `AUDIO_HZ` ≈ 55 930,39 Hz).
`s = 0.35 * (ym_g + ym_d) / 32768.0 + msm0.output() / 4096.0 + msm1.output() / 4096.0`, puis `clamp(-1.0, 1.0)` en f32.
`ym_g`, `ym_d` : valeurs de `take_samples()`. MSM : valeur courante au moment où l'échantillon YM est produit.
Avant d'appliquer un événement VCK, avancer le YM à `ym_clocks_at(instant_vck)` et mixer les échantillons produits.
