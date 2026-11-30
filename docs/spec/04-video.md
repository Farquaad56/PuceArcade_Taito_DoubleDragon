# 04 — Vidéo
Source : ref/mame/ddragon_v.cpp (232 lignes, à lire en entier).

## Image
256 x 240. Ordre des couches, ligne par ligne : fond (opaque), sprites, premier plan.

## Palette (512 couleurs, xBGR_444)
Couleur i : `lo = palette[i]`, `hi = palette_ext[i]` ; R = lo & 15, G = lo >> 4, B = hi & 15 ;
chaque composante sur 8 bits = v * 0x11 ; pixel = 0x00RRGGBB.
Chaque couche a 8 palettes de 16 couleurs. Index = base + `(couleur % 8) * 16 + pen`, avec base : caractères 0,
sprites 128, fond 256. La couleur sprite vaut 0..15 : le modulo 8 est obligatoire.

## Décodage graphique
Numérotation MAME : le bit d'offset `o` est `rom[o / 8] & (0x80 >> (o % 8)) != 0`.
Pour une tuile `n`, pixel (x, y) : `base = n * TAILLE_BITS` ; le plan p (p = 0 est le bit de POIDS FORT du pen 4 bits)
lit le bit `base + PLAN[p] + XOFF[x] + YOFF[y]`.
- Caractères 8x8 (région `chars`, 0x8000 octets, 1024 tuiles) : PLAN = {0, 2, 4, 6} ;
  XOFF = {1, 0, 65, 64, 129, 128, 193, 192} ; YOFF = y * 8 ; TAILLE_BITS = 256.
- Tuiles et sprites 16x16 (`tiles` 0x40000 -> 2048 tuiles ; `sprites` 0x80000 -> 4096) :
  H = taille de la région en bits / 2 ; PLAN = {H+0, H+4, 0, 4} ;
  XOFF = {3,2,1,0, 131,130,129,128, 259,258,257,256, 387,386,385,384} ; YOFF = y * 8 ; TAILLE_BITS = 512.
Décoder une fois au chargement en un octet par pixel (valeur 0..15).

## Fond (512 x 512, tuiles 16x16, 32 x 32 cases)
Case (col, row) -> index `m = (col & 15) | ((row & 15) << 4) | ((col & 16) << 4) | ((row & 16) << 5)`.
`attr = bg_ram[2m]`, `code = bg_ram[2m+1] | ((attr & 7) << 8)`, couleur = (attr >> 3) & 7,
flip X = attr bit 6, flip Y = attr bit 7.
Pixel écran (x, y) : `sx = (x + scroll_x) & 511`, `sy = (y + 8 + scroll_y) & 511`,
avec `scroll_x = scroll_x_hi << 8 | scroll_x_lo` (idem y). Tous les pens sont opaques.

## Premier plan (256 x 256, caractères 8x8, 32 x 32 cases, rangées d'abord)
`m = row * 32 + col`, `attr = fg_ram[2m]`, `code = fg_ram[2m+1] | ((attr & 7) << 8)`, couleur = attr >> 5.
Code limité à 1024 tuiles : `code % 1024`. Pas de défilement : `sx = x`, `sy = (y + 8) & 255`. Pen 0 transparent.

## Sprites
Parcourir `sprite_ram` par blocs de 5 octets, du début vers la fin (les suivants recouvrent les précédents) ;
ignorer un bloc incomplet en fin de RAM (index i + 4 >= 0x800). `s = bloc` :
- visible si `s[1] & 0x80` ;
- `sx = 240 - s[4] + ((s[1] & 2) << 7)`, `sy = 232 - s[0] + ((s[1] & 1) << 8)` (entiers signés) ;
- `size = (s[1] >> 4) & 3`, flip X = s[1] & 8, flip Y = s[1] & 4 ;
- couleur = s[2] >> 4, `code = s[3] | ((s[2] & 0x0F) << 8)` ;
- dx = dy = -16 ; si `flip_screen` : sx = 240 - sx, sy = 224 - sy, inverser les deux flips, dx = dy = +16 ;
- `code &= !size` ; dessiner les tuiles (décalage de code, x, y) :
  - size 0 : (0, sx, sy)
  - size 1 : (0, sx, sy+dy), (1, sx, sy)
  - size 2 : (0, sx+dx, sy), (2, sx, sy)
  - size 3 : (0, sx+dx, sy+dy), (1, sx+dx, sy), (2, sx, sy+dy), (3, sx, sy)
Code réel = `(code + décalage) % 4096`. Pen 0 transparent. Découpage à 0..256 x 0..240, sans repli.

## Écran retourné (`flip_screen`)
Fond et premier plan : le pixel (x, y) prend la valeur que le pixel (255 - x, 239 - y) aurait sans retournement.
Les sprites ont leur propre règle ci-dessus. (Cas du mode cocktail : à confirmer par capture MAME, carte T902.)
