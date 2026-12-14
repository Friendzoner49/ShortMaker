<div align="center">

<img src="assets/icon.png" width="96" alt="ShortMaker">

# ShortMaker

**Taglia i video verticali per Shorts, Reels e TikTok, togli l'audio originale e aggiungi la tua musica: sempre sotto un minuto e nella qualità originale.**

[English](README.md) · [Tiếng Việt](README.vi.md) · [Русский](README.ru.md) · [Français](README.fr.md) · [中文](README.zh.md) · **Italiano**

[![Release](https://img.shields.io/github/v/release/Friendzoner49/ShortMaker?label=release)](https://github.com/Friendzoner49/ShortMaker/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Friendzoner49/ShortMaker/total)](https://github.com/Friendzoner49/ShortMaker/releases)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6)](#download)
[![License: MIT](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Rust](https://img.shields.io/badge/built%20with-Rust-orange)](https://www.rust-lang.org)

<img src="docs/demo/music.gif" width="820" alt="Scelta del tratto musicale in ShortMaker">

</div>

## Indice

- [Funzionalità](#funzionalità)
- [Download](#download)
- [Come si usa](#come-si-usa)
- [Scorciatoie da tastiera](#scorciatoie-da-tastiera)
- [Modalità di esportazione](#modalità-di-esportazione)
- [Domande frequenti](#domande-frequenti)
- [Compilare dai sorgenti](#compilare-dai-sorgenti)
- [Licenza](#licenza)

## Funzionalità

- **Taglia il video** trascinando due maniglie sulla striscia dei fotogrammi. Durata massima predefinita: **59,999 s**; dopo l'esportazione ShortMaker misura il file reale e lo accorcia se serve, quindi il risultato è sempre sotto i 60 s.
- **Unisci fino a 3 video**: tieni premuto Ctrl nella finestra di scelta per selezionare più clip, taglia ognuna, cambia l'ordine e ShortMaker le unisce in un solo Short entro il limite.
- **Scegli il tratto musicale** sulla forma d'onda, come nell'editor musicale di Instagram. Ingrandisci per un posizionamento preciso e fai clic in un punto qualsiasi dell'onda per ascoltare da lì.
- **Scarica musica da un link** con [yt-dlp](https://github.com/yt-dlp/yt-dlp) incluso: il miglior flusso audio disponibile, estratto senza ricodifica.
- **Due modalità di esportazione**: copia del flusso senza perdita (in pochi secondi) oppure ricodifica precisa al fotogramma con NVIDIA NVENC, con ripiego sulla CPU.
- **Mantiene l'originale**: risoluzione, frequenza dei fotogrammi (anche variabile, dai telefoni), colore a 10 bit e HDR (HLG/PQ).
- **Lavoro veloce**: doppio clic per scegliere i file, trascinamento da Esplora file, un clic su **Làm video khác** (nuovo video) per passare al successivo. Scorciatoie personalizzabili.
- **Cartella comune** per la musica scaricata, i video esportati e i file temporanei.
- Piccola app nativa (Rust + WebView2), senza installazione, non invia nulla in rete.

> Per ora l'interfaccia è in vietnamita. I passaggi qui sotto riportano la traduzione di ogni etichetta.

## Download

**[⬇ Scarica l'ultima versione](https://github.com/Friendzoner49/ShortMaker/releases/latest)** (file `ShortMaker-x.y.z-windows-x64.zip`, circa 100 MB)

1. Estrai l'intera cartella dove vuoi, per esempio `D:\ShortMaker`. Le cartelle `ffmpeg` e `yt-dlp` e il file `WebView2Loader.dll` devono restare accanto a `ShortMaker.exe`.
2. Avvia `ShortMaker.exe`. L'app non è firmata, quindi Windows può mostrare *"Windows protected your PC"*: fai clic su **More info** e poi su **Run anyway**.

**Requisiti:** Windows 10 o 11 a 64 bit con Microsoft Edge WebView2 Runtime (già presente in Windows 11). Una scheda NVIDIA è facoltativa e serve solo a velocizzare la modalità precisa.

## Come si usa

### 1. Scegli il video e la musica

Fai doppio clic sul riquadro video a sinistra per scegliere un video verticale, poi doppio clic sulla forma d'onda per scegliere un brano (mp3, m4a, wav, flac, opus, webm…). Puoi anche trascinare i file da Esplora file, oppure incollare un link YouTube e fare clic su **Tải nhạc** (scarica musica).

Per unire le clip, tieni premuto Ctrl e scegli fino a 3 video insieme; compaiono come schede sopra la striscia dei fotogrammi (clic su una scheda per tagliare quella clip, ‹ › per cambiare l'ordine, ✕ per toglierla, **+ Thêm video** per aggiungerne una). Il limite vale per la durata totale. Le clip con stesse dimensioni e formato vengono unite senza ricodifica; altrimenti ShortMaker le ricodifica alla dimensione maggiore, con bande nere dove il formato è diverso.

<img src="docs/demo/pick-files.gif" width="820" alt="Scelta di un video e di un brano con doppio clic">

### 2. Taglia il video

Trascina la maniglia sinistra per l'inizio e quella destra per la fine, oppure la parte centrale per spostare l'intero segmento. Puoi anche scrivere i secondi in **Bắt đầu** (inizio) e **Kết thúc** (fine). **Tối đa** (massimo) è 59,999 s per impostazione predefinita.

<img src="docs/demo/trim-video.gif" width="820" alt="Trascinamento delle maniglie sulla striscia dei fotogrammi">

### 3. Scegli la parte del brano

Trascina la finestra colorata sulla forma d'onda. Ingrandisci con **+ / −** o Ctrl + rotellina, fai clic su un punto per ascoltare da lì e premi Spazio per mettere in pausa esattamente dove sei. L'audio originale del video viene sempre rimosso.

<img src="docs/demo/music.gif" width="820" alt="Zoom sull'onda, spostamento della finestra musicale e riproduzione da un punto">

### 4. Esporta e passa al video successivo

Scegli una modalità di esportazione, fai clic su **Xuất video** (esporta) e scegli dove salvare. Al termine, fai clic su **Làm video khác** (nuovo video) per azzerare tutto e ricominciare. Cartella, scorciatoie e durata massima restano invariate.

<img src="docs/demo/export.gif" width="820" alt="Esportazione del video e inizio di uno nuovo">

## Scorciatoie da tastiera

Tutte le scorciatoie si modificano in **Phím tắt** (scorciatoie) e vengono salvate.

| Azione | Predefinita |
|---|---|
| Scegli video / musica | Doppio clic sul video / sull'onda, oppure `Ctrl+O` / `Ctrl+M` |
| Riproduci / pausa (resta dove si è fermato) | `Spazio` |
| Riascolta il tratto dall'inizio | `R` |
| Ingrandisci / riduci / tutto il brano | `=` / `-` / `0`, oppure `Ctrl` + rotellina |
| Sposta il tratto di 0,1 s / 1 s | `←` `→` / `Maiusc` + `←` `→` |
| Nuovo video (azzera tutto) | `F2` |

## Modalità di esportazione

| Modalità | Cosa fa | Velocità |
|---|---|---|
| **Giữ nguyên gốc** (mantieni l'originale) | Copia il flusso video senza ricodifica, qualità identica. L'inizio si allinea al fotogramma chiave più vicino (piccoli segni sotto la striscia). | Pochi secondi |
| **Cắt chính xác từng khung hình** (preciso al fotogramma) | Ricodifica con NVIDIA NVENC (HEVC/H.264, `-cq 17–18`, preset p6) in qualità molto alta, mantenendo risoluzione, fps e HDR. Senza scheda NVIDIA usa x264/x265 sulla CPU. | Più lenta |

L'audio è codificato in AAC 256 kbps, 48 kHz. Dissolvenza in entrata e in uscita facoltative.

## Domande frequenti

**Il download da YouTube non funziona o compare "Chưa có Deno" (Deno mancante).** yt-dlp ha bisogno di un motore JavaScript per YouTube. Installa Deno con `winget install DenoLand.Deno` e riavvia ShortMaker. Se YouTube è cambiato, fai clic su **Cập nhật yt-dlp** (aggiorna yt-dlp).

**Un video sotto il minuto evita i reclami per copyright?** No. La durata non influisce su Content ID. Usa solo musica di cui hai i diritti.

**Un video del telefono (HEVC) mostra "Đang tạo bản xem trước…".** Windows non riesce a mostrare l'HEVC direttamente, quindi ShortMaker crea una copia leggera per l'anteprima. L'esportazione usa comunque il file originale.

**Dove sono le impostazioni e il registro?** Impostazioni: `%LOCALAPPDATA%\ShortMaker\settings.json`. Registro: `%TEMP%\ShortMaker.log`.

## Compilare dai sorgenti

### Su Windows

1. Installa [Rust](https://rustup.rs) (toolchain MSVC predefinita).
2. `cargo build --release` produce `target\release\shortmaker.exe` (la build MSVC non richiede `WebView2Loader.dll`).
3. Scarica una build di ffmpeg per Windows (per esempio `ffmpeg-master-latest-win64-gpl-shared.zip` da BtbN/FFmpeg-Builds) e copia `ffmpeg.exe`, `ffprobe.exe` e i file `.dll` di `bin\` in una cartella `ffmpeg\` accanto all'exe.
4. Scarica [`yt-dlp.exe`](https://github.com/yt-dlp/yt-dlp/releases/latest) in una cartella `yt-dlp\` accanto all'exe.

### Compilazione incrociata da Linux

```bash
sudo apt install gcc-mingw-w64-x86-64 zip unzip
rustup target add x86_64-pc-windows-gnu
./scripts/package.sh   # scarica ffmpeg e yt-dlp, crea dist/ShortMaker-<version>-windows-x64.zip
```

La build MinGW richiede `WebView2Loader.dll` accanto all'exe; lo script lo copia.

### Struttura del progetto

```
src/
  main.rs     avvio, ricerca di ffmpeg, server locale e finestra
  server.rs   server HTTP solo su 127.0.0.1, con un token segreto per ogni avvio
  media.rs    ffprobe/ffmpeg: info video, fotogrammi chiave, miniature, onda, esportazione
  ytdl.rs     download audio e aggiornamento con yt-dlp
  ui.rs       finestra WebView2 (wry + tao), finestre di dialogo (rfd), trascinamento
  util.rs     funzioni comuni, impostazioni, cartelle
web/          interfaccia (HTML/CSS/JS semplici, incorporati nell'exe)
scripts/      pacchettizzazione, icona
```

ffmpeg e yt-dlp non sono conservati in questo repository. All'avvio ShortMaker cerca `ffmpeg.exe`, `ffprobe.exe` e `yt-dlp.exe` accanto all'exe, in `ffmpeg\`, `ffmpeg\bin\`, `yt-dlp\`, `bin\` e infine nel `PATH`.

## Licenza

Il codice sorgente di ShortMaker è distribuito con [licenza MIT](LICENSE).

L'archivio della release contiene anche programmi di terze parti, eseguiti come processi separati:

- **FFmpeg** (build `gpl` di BtbN), con licenza **GPL v3**. La licenza è in `ffmpeg/LICENSE.txt` e la posizione dei sorgenti è indicata in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
- **yt-dlp**, rilasciato con **Unlicense**. Il `yt-dlp.exe` incluso contiene Python e librerie con licenze proprie (vedi `yt-dlp/LICENSE.txt`).

Scaricare musica da YouTube deve rispettare i termini di YouTube e i diritti dei titolari della musica.
