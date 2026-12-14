<div align="center">

<img src="assets/icon.png" width="96" alt="ShortMaker">

# ShortMaker

**Coupez vos vidéos verticales pour Shorts, Reels et TikTok, retirez le son d'origine et ajoutez votre musique : toujours moins d'une minute, en qualité d'origine.**

[English](README.md) · [Tiếng Việt](README.vi.md) · [Русский](README.ru.md) · **Français** · [中文](README.zh.md) · [Italiano](README.it.md)

[![Release](https://img.shields.io/github/v/release/Friendzoner49/ShortMaker?label=release)](https://github.com/Friendzoner49/ShortMaker/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Friendzoner49/ShortMaker/total)](https://github.com/Friendzoner49/ShortMaker/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6)](#téléchargement)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Rust](https://img.shields.io/badge/built%20with-Rust-orange)](https://www.rust-lang.org)

<img src="docs/demo/music.gif" width="820" alt="Choix du passage musical dans ShortMaker">

</div>

## Sommaire

- [Fonctionnalités](#fonctionnalités)
- [Téléchargement](#téléchargement)
- [Utilisation](#utilisation)
- [Raccourcis clavier](#raccourcis-clavier)
- [Modes d'export](#modes-dexport)
- [FAQ](#faq)
- [Compiler depuis les sources](#compiler-depuis-les-sources)
- [Licence](#licence)

## Fonctionnalités

- **Couper la vidéo** en faisant glisser deux poignées sur la bande d'images. Durée maximale par défaut : **59,999 s** ; après l'export, ShortMaker mesure le fichier réel et recoupe si besoin, le résultat fait donc toujours moins de 60 s.
- **Assembler jusqu'à 3 vidéos** : maintenez Ctrl dans la boîte de dialogue pour choisir plusieurs clips, coupez chacun, changez leur ordre, et ShortMaker les assemble en un seul Short sous la limite.
- **Choisir le passage musical** sur la forme d'onde, comme dans l'éditeur musical d'Instagram. Zoomez pour un placement précis et cliquez n'importe où sur l'onde pour écouter à partir de ce point.
- **Télécharger la musique depuis un lien** avec [yt-dlp](https://github.com/yt-dlp/yt-dlp) intégré : meilleur flux audio disponible, extrait sans réencodage.
- **Deux modes d'export** : copie du flux sans perte (en quelques secondes) ou réencodage précis à l'image près avec NVIDIA NVENC, avec repli sur le processeur.
- **Conserve l'original** : résolution, cadence d'images (y compris la cadence variable des téléphones), couleur 10 bits et HDR (HLG/PQ).
- **Travail rapide** : double-clic pour choisir les fichiers, glisser-déposer depuis l'Explorateur, un clic sur **Làm video khác** (nouvelle vidéo) pour enchaîner. Raccourcis personnalisables.
- **Dossier commun** pour la musique téléchargée, les vidéos exportées et les fichiers temporaires.
- Petite application native (Rust + WebView2), sans installation, rien n'est envoyé en ligne.

> L'interface est pour l'instant en vietnamien. Les étapes ci-dessous donnent la traduction de chaque libellé.

## Téléchargement

**[⬇ Télécharger la dernière version](https://github.com/Friendzoner49/ShortMaker/releases/latest)** (fichier `ShortMaker-x.y.z-windows-x64.zip`, environ 100 Mo)

1. Décompressez tout le dossier où vous voulez, par exemple `D:\ShortMaker`. Gardez les dossiers `ffmpeg` et `yt-dlp` et le fichier `WebView2Loader.dll` à côté de `ShortMaker.exe`.
2. Lancez `ShortMaker.exe`. L'application n'est pas signée, Windows peut donc afficher *« Windows protected your PC »* : cliquez sur **More info** puis **Run anyway**.

**Configuration requise :** Windows 10 ou 11 64 bits avec Microsoft Edge WebView2 Runtime (déjà inclus dans Windows 11). Une carte NVIDIA est facultative et accélère seulement le mode précis.

## Utilisation

### 1. Choisir la vidéo et la musique

Double-cliquez sur le cadre vidéo à gauche pour choisir une vidéo verticale, puis double-cliquez sur la forme d'onde pour choisir un morceau (mp3, m4a, wav, flac, opus, webm…). Vous pouvez aussi glisser les fichiers depuis l'Explorateur, ou coller un lien YouTube et cliquer sur **Tải nhạc** (télécharger la musique).

Pour assembler des clips, maintenez Ctrl et choisissez jusqu'à 3 vidéos à la fois ; elles apparaissent en onglets au-dessus de la bande d'images (clic sur un onglet pour couper ce clip, ‹ › pour changer l'ordre, ✕ pour retirer, **+ Thêm video** pour en ajouter). La limite porte sur la durée totale. Les clips de même taille et format sont assemblés sans réencodage ; sinon ShortMaker les réencode à la plus grande taille, avec des bandes noires si le format diffère.

<img src="docs/demo/pick-files.gif" width="820" alt="Choix d'une vidéo et d'un morceau par double-clic">

### 2. Couper la vidéo

Faites glisser la poignée de gauche pour le début et celle de droite pour la fin, ou le milieu pour déplacer tout le segment. Vous pouvez aussi saisir les secondes dans **Bắt đầu** (début) et **Kết thúc** (fin). **Tối đa** (maximum) vaut 59,999 s par défaut.

<img src="docs/demo/trim-video.gif" width="820" alt="Déplacement des poignées sur la bande d'images">

### 3. Choisir le passage du morceau

Faites glisser la fenêtre colorée sur la forme d'onde. Zoomez avec **+ / −** ou Ctrl + molette, cliquez sur un point pour écouter à partir de là, et appuyez sur Espace pour mettre en pause exactement à l'endroit courant. Le son d'origine de la vidéo est toujours supprimé.

<img src="docs/demo/music.gif" width="820" alt="Zoom sur l'onde, déplacement de la fenêtre musicale et lecture depuis un point">

### 4. Exporter et enchaîner

Choisissez un mode d'export, cliquez sur **Xuất video** (exporter) et choisissez l'emplacement. À la fin, cliquez sur **Làm video khác** (nouvelle vidéo) pour tout effacer et recommencer. Le dossier, les raccourcis et la durée maximale sont conservés.

<img src="docs/demo/export.gif" width="820" alt="Export de la vidéo puis début d'une nouvelle">

## Raccourcis clavier

Tous les raccourcis se modifient dans **Phím tắt** (raccourcis) et sont enregistrés.

| Action | Par défaut |
|---|---|
| Choisir la vidéo / la musique | Double-clic sur la vidéo / l'onde, ou `Ctrl+O` / `Ctrl+M` |
| Lecture / pause (reste à l'endroit) | `Espace` |
| Réécouter le passage depuis le début | `R` |
| Zoom avant / arrière / tout le morceau | `=` / `-` / `0`, ou `Ctrl` + molette |
| Décaler le passage de 0,1 s / 1 s | `←` `→` / `Maj` + `←` `→` |
| Nouvelle vidéo (tout réinitialiser) | `F2` |

## Modes d'export

| Mode | Ce qu'il fait | Vitesse |
|---|---|---|
| **Giữ nguyên gốc** (garder l'original) | Copie le flux vidéo sans réencodage, qualité identique. Le début s'aligne sur l'image clé la plus proche (petits repères sous la bande). | Quelques secondes |
| **Cắt chính xác từng khung hình** (à l'image près) | Réencode avec NVIDIA NVENC (HEVC/H.264, `-cq 17–18`, preset p6) en très haute qualité, en gardant résolution, cadence et HDR. Sans carte NVIDIA, utilise x264/x265 sur le processeur. | Plus lent |

L'audio est encodé en AAC 256 kb/s, 48 kHz. Fondu d'entrée et de sortie en option.

## FAQ

**Le téléchargement YouTube échoue ou affiche « Chưa có Deno » (Deno manquant).** yt-dlp a besoin d'un moteur JavaScript pour YouTube. Installez Deno avec `winget install DenoLand.Deno`, puis relancez ShortMaker. Si YouTube a changé quelque chose, cliquez sur **Cập nhật yt-dlp** (mettre à jour yt-dlp).

**Une vidéo de moins d'une minute évite-t-elle les réclamations de droits d'auteur ?** Non. La durée n'a aucun effet sur Content ID. N'utilisez que de la musique dont vous avez les droits.

**Une vidéo de téléphone (HEVC) affiche « Đang tạo bản xem trước… ».** Windows ne peut pas prévisualiser le HEVC directement, ShortMaker crée donc une copie légère pour l'aperçu. L'export utilise toujours le fichier d'origine.

**Où sont les réglages et le journal ?** Réglages : `%LOCALAPPDATA%\ShortMaker\settings.json`. Journal : `%TEMP%\ShortMaker.log`.

## Compiler depuis les sources

### Sous Windows

1. Installez [Rust](https://rustup.rs) (chaîne MSVC par défaut).
2. `cargo build --release` produit `target\release\shortmaker.exe` (la version MSVC n'a pas besoin de `WebView2Loader.dll`).
3. Téléchargez une version Windows de ffmpeg (par exemple `ffmpeg-master-latest-win64-gpl-shared.zip` de BtbN/FFmpeg-Builds) et copiez `ffmpeg.exe`, `ffprobe.exe` et les `.dll` de `bin\` dans un dossier `ffmpeg\` à côté de l'exe.
4. Téléchargez [`yt-dlp.exe`](https://github.com/yt-dlp/yt-dlp/releases/latest) dans un dossier `yt-dlp\` à côté de l'exe.

### Compilation croisée depuis Linux

```bash
sudo apt install gcc-mingw-w64-x86-64 zip unzip
rustup target add x86_64-pc-windows-gnu
./scripts/package.sh   # télécharge ffmpeg et yt-dlp, crée dist/ShortMaker-<version>-windows-x64.zip
```

La version MinGW a besoin de `WebView2Loader.dll` à côté de l'exe ; le script le copie.

### Organisation du projet

```
src/
  main.rs     démarrage, recherche de ffmpeg, serveur local et fenêtre
  server.rs   serveur HTTP sur 127.0.0.1 uniquement, avec un jeton secret par lancement
  media.rs    ffprobe/ffmpeg : infos vidéo, images clés, miniatures, onde, export
  ytdl.rs     téléchargement audio et mise à jour avec yt-dlp
  ui.rs       fenêtre WebView2 (wry + tao), boîtes de dialogue (rfd), glisser-déposer
  util.rs     fonctions communes, réglages, dossiers
web/          interface (HTML/CSS/JS simples, intégrés à l'exe)
scripts/      empaquetage, icône
```

ffmpeg et yt-dlp ne sont pas stockés dans ce dépôt. Au lancement, ShortMaker cherche `ffmpeg.exe`, `ffprobe.exe` et `yt-dlp.exe` à côté de l'exe, dans `ffmpeg\`, `ffmpeg\bin\`, `yt-dlp\`, `bin\`, puis dans le `PATH`.

## Licence

Le code source de ShortMaker est publié sous [licence MIT](LICENSE).

L'archive de la version contient aussi des programmes tiers, lancés comme processus séparés :

- **FFmpeg** (version `gpl` de BtbN), sous licence **GPL v3**. La licence est dans `ffmpeg/LICENSE.txt` et l'emplacement des sources est indiqué dans [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
- **yt-dlp**, sous **Unlicense**. Le `yt-dlp.exe` fourni inclut Python et des bibliothèques sous leurs propres licences (voir `yt-dlp/LICENSE.txt`).

Le téléchargement de musique depuis YouTube doit respecter les conditions de YouTube et les droits des ayants droit.
