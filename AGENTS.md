# AGENTS.md — règles pour le LLM codeur (modèle local, contexte 135k)
Projet : **PuceArcade Taito Double Dragon**, émulateur arcade en Rust. Référence : MAME 0.287 (`ddragon`).
Hôte : Windows / PowerShell. Profil Hermes : `rust-dev`. Aucune ROM dans le dépôt.

## Principe : Claude a réfléchi, tu appliques
Architecture, algorithmes, constantes, interfaces, valeurs de test et commandes d'acceptation sont dans les cartes,
`docs/ARCHITECTURE.md` et `docs/spec/`. Tu ne conçois rien.

## Boucle de travail
1. Lire la fin de `docs/STATE.md` (15 dernières lignes) puis UNE carte `tasks/Txxx.md`. Lire seulement sa section « À lire ».
2. Première sous-tâche non cochée. Test d'abord (il doit échouer), puis code.
3. Test ciblé, puis `powershell scripts/gate.ps1`.
4. Cocher la sous-tâche, commit `Txxx.n: message`.
5. Fin de carte : STATE.md (fait / piège / suite, 5 lignes au plus), `tasks/board.json` -> `done`.

## Budget de contexte (135k)
- Une carte = une session neuve. L'en-tête donne le budget estimé (cible ≤ 60k).
- À 90k : finir la sous-tâche en cours, écrire STATE.md, s'arrêter.
- Fichier > 400 lignes : JAMAIS en entier. Lire les plages données par la carte :
  `Get-Content f | Select-Object -Skip (A-1) -First (B-A+1)`.
  Pour trouver une fonction MAME : `Select-String -Path ref/mame/6800ops.hxx -Pattern 'OP_HANDLER\( aim_ix \)' -Context 0,14`.
- Jamais en entier : `ref/mame/ddragon.cpp` (2470 lignes), `m6801.cpp`, `6800ops.hxx`.
- Au plus 3 fichiers source complets ouverts. Sorties filtrées : `cargo test -p <crate> <module> 2>&1 | Select-Object -Last 40`.

## Références
`docs/spec/` fait foi ; `ref/mame/` sert à lever un détail. Si les deux se contredisent : `docs/QUESTIONS.md`,
carte `blocked`. `ref/puce-jamma/` : contrat du frontal. `ref/cps1/`, `ref/s16/` : modules à copier ou à imiter.

## Code
- Un crate par carte (sauf indication). Fichiers ≤ 400 lignes, fonctions ≤ 60 lignes.
- Fichiers GELÉS (ne pas modifier) : `dd-common`, `dd-cart/src/{romset,romsets_data,dips}.rs`,
  `dd-m6809/src/{bus,regs,tables}.rs`, `dd-hd6301/src/{bus,regs,tables}.rs`, `dd-bus/src/hw.rs` (sauf T404),
  la structure `Msm5205`. Les `Cargo.toml` aussi, sauf si la carte le demande.
- Copie d'un fichier de `ref/` : par COMMANDE (`Copy-Item`), puis éditions ciblées. Ne jamais le retaper.
- Fichier porté de MAME : en-tête `// license:BSD-3-Clause` et `// copyright-holders:` de la source.
- `#![forbid(unsafe_code)]`, pas d'`unwrap` hors tests, déterminisme (pas d'horloge système, pas de threads
  dans le cœur), `serde` dès l'écriture pour tout état (tableaux de plus de 32 éléments : `Vec`).
- Après création d'un module : ajouter `mod` dans lib.rs et VÉRIFIER que ses tests apparaissent dans cargo test.

## CPU : règles
- Un test CPU construit un bus plat (`struct Ram(Vec<u8>)`, 64 Ko), pose les octets du programme, règle les
  registres à la main, appelle `step` et vérifie registres, CC, mémoire ET durée rendue.
- Juges : `tests-data/m6809/` et `tests-data/hd6301/` (cas tirés de MAME : registres, octets écrits, durée), lus par
  `tests/common/` (GELÉ). La carte donne le fichier `tests/v_txxx.rs` à créer : ne jamais en retirer un code.
- Ne jamais lancer ni modifier `tools/oracle/`.
- Les durées de base viennent de `tables`. Ne jamais corriger une table ; en cas de doute : QUESTIONS.md.
- Interdit : `#[allow(unreachable_patterns)]` ou tout `allow` qui masque un avertissement de `match`.

## Anti-boucle
3 essais au plus sur le même échec, puis réduire le cas, noter dans STATE.md « Blocage », carte `blocked`.
Un échec du gate n'est jamais « préexistant ».
Un test de plus de 60 s sans ROM est un bug (boucle sans fin) : ne pas attendre ni relancer ; lancer avec
`-- --test-threads=1` pour trouver son nom, puis corriger.

## Interdits
`git push`, `git reset --hard`, `git rebase` ; modifier `puce-jamma*`, `ref/`, les fichiers générés ou les données
de test ; désactiver ou affaiblir un test ; commit de ROM, capture ou sauvegarde ;
web pendant le développement (information manquante -> `docs/QUESTIONS.md`).
