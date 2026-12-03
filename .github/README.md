# Pooldidas

**Pooldidas**, c'est la version de tous les jours de Pooldead de **[Leonida Continued (ProjectLeonida/mandy)](https://github.com/ProjectLeonida/mandy)**.
Ce projet fait tourner sur un PC Windows la version **Xbox Series de Grand Theft Auto VI (1.0.2.1)**, à partir de **ta propre copie** du jeu.

Pooldidas reprend tout Leonida Continued (le jeu recompilé, le moteur Direct3D 12 et ses options), et ajoute un **menu F4** plus complet.
La documentation d'origine, en anglais, est dans le [README de Leonida](../README.md).

> [!IMPORTANT]
> **Aucun fichier du jeu n'est fourni ici** : ni le jeu, ni de clé, ni d'exécutable, ni de capture. Il te faut **ta propre copie**
> de GTA VI pour Xbox Series, **version 1.0.2.1**, avec ses fichiers déjà lisibles sur ton disque. Ce projet n'explique pas comment
> les obtenir, et il ne contourne aucune protection.

## Ce qu'il y a en plus : le menu F4

Le menu s'ouvre avec **F4** en jeu.

- **Joueur** : santé et armure, invincible, invisible, course rapide, nage rapide, endurance, **jamais recherché** (la police
  t'ignore), effacer le niveau de recherche.
- **Argent** : remplit l'argent que tu as sur toi jusqu'au plafond du jeu (20 000 $). Il faut déjà avoir au moins 1 $ sur
  toi, et l'argent peut mettre une dizaine de secondes à arriver.
- **Véhicule** : réparer, nettoyer, remettre sur ses roues, véhicule indestructible (la carrosserie ne se déforme pas),
  accélération, pneus pare-balles, phares incassables, nouvelle couleur.
- **Faire apparaître un véhicule** : **315 modèles** rangés par groupe et par catégorie, posés au sol à côté de toi. Le
  **traceur GPS est retiré tout seul** quand tu montes dans le véhicule, et un bouton permet aussi de le retirer à la main.
- **Téléportation** : vers le point de la carte, ou 10 m devant toi (repris de la PR #3009 de Phlanka).
- **Armes et monde** : munitions infinies, sans recharger, heure, météo, vitesse du jeu.
- **Essais** : « pas de circulation » vide les routes autour de toi (les piétons restent). Ces options sont encore expérimentales.

Certaines options ont été vues en jeu, d'autres ne l'ont pas encore été : si quelque chose ne marche pas, c'est normal à ce stade.

## Les réglages de performance

Ce sont les options du lanceur de Leonida (`scripts\play-d3d12.ps1`) :

- par défaut, le jeu tourne comme sur une Xbox Series X, avec une résolution qui s'adapte entre 1080 et 1440 lignes ;
- **DLSS** et **génération d'images DLSS** (`-Dlss`, `-FrameGen`) sur les cartes NVIDIA. Les fichiers de NVIDIA ne sont pas
  fournis : `d3d12\Get-NVIDIA-DLSS.cmd` les télécharge une fois chez NVIDIA ;
- `-SeriesS` pour le profil plus léger de la Series S, `-Lowest` pour la résolution la plus basse, et **FSR 3** (`-FsrFrameGen`)
  pour les cartes sans génération d'images DLSS ;
- en jeu : **F1** pour les réglages (génération d'images, limite de fps, préréglage DLSS) et **F3** pour afficher les chiffres.

## Comment le lancer

Il te faut Windows 10 ou 11 (64 bits), un processeur avec AVX2 et une carte graphique Direct3D 12 récente (NVIDIA ou AMD ;
DLSS demande une NVIDIA RTX).

**À installer une seule fois :**
1. **[Rust](https://rustup.rs/)** : lance `rustup-init.exe` et garde les choix par défaut.
2. **Visual Studio 2022 Build Tools** (gratuit, chez Microsoft), en cochant **« Développement Desktop en C++ »**.

**Ensuite :**
1. Télécharge ce projet : bouton vert **Code → Download ZIP**, puis décompresse-le dans un chemin court, par exemple `C:\Pooldidas`.
2. **Carte NVIDIA :** double-clique une fois sur `d3d12\Get-NVIDIA-DLSS.cmd` (fichiers DLSS, environ 70 Mo, chez NVIDIA).
3. **Windows 10 seulement :** double-clique une fois sur `d3d12\Get-D3D12.cmd`.
4. Double-clique sur **`Jouer-Pooldidas.cmd`**. La première fois, choisis le dossier de **ta** copie du jeu (celui qui
   contient `game_scarlett_master.exe`) : il est retenu pour les fois suivantes. Le menu F4 est actif.

Le premier lancement compile le projet et traduit les shaders : ça prend plusieurs minutes, les suivants sont rapides.
Pour choisir un autre dossier du jeu : `Jouer-Pooldidas.cmd -Changer`. Les options du lanceur de Leonida passent aussi,
par exemple `Jouer-Pooldidas.cmd -SeriesS`.

`Launcher.bat` (le lanceur de Leonida) marche aussi, mais sans les actions du menu F4.

## Crédits

- **[ProjectLeonida/mandy](https://github.com/ProjectLeonida/mandy)** (Leonida Continued) et tous ses contributeurs : tout le
  travail de base vient d'eux (voir la section *Credits* de leur README).
- **Phlanka** : téléportation et apparition de véhicules (PR #3009 de mandy).
- Noms des fonctions du jeu : *GTA VI NativeDB from ScriptHook VI* (licence CC BY 4.0).
- Menu F4 et ajouts : **Pooldead**, avec l'aide de Claude Code (IA).

## Licence

Comme Leonida Continued, Pooldidas est sous **GNU GPL v3** (fichier [LICENSE](../LICENSE)), sans changement.
Fichiers modifiés par Pooldead par rapport à Leonida Continued (novembre-décembre 2026), le détail est dans l'historique git :
`d3d12/apps/leonida/src/` (`game_actions.rs`, `game_actions/effects.rs`, `main.rs`, `run.rs`, `vehicle_spawn.rs`, `warp.rs`)
et `d3d12/crates/leonida-menu/src/` (`lib.rs`, `tree.rs`, `vehicles.rs`). Ajoutés : ce fichier, `Jouer-Pooldidas.cmd`
et `scripts/jouer-pooldidas.ps1`.

Pooldidas n'est lié ni à Rockstar Games ni à Take-Two Interactive.
