"use strict";
// ShortMaker: giao diện chọn đoạn video, đoạn nhạc và xuất.

const TOKEN = new URLSearchParams(location.search).get("t") || "";
const $ = (id) => document.getElementById(id);
const MIN_LEN = 0.5;
const WAVE_EMPTY = "Nhấn đúp để chọn bài nhạc (mp3, m4a, wav, flac, opus…), kéo thả tệp, hoặc dán link ở trên";
// Sát 1 phút nhưng luôn dưới 60,000 giây; khi xuất app còn đo lại tệp thật và cắt bớt nếu cần.
const MAX_LIMIT = 59.999;
const VIDEO_EXT = ["mp4", "mov", "m4v", "mkv", "avi", "3gp", "mts", "m2ts", "ts", "wmv", "flv"];
const AUDIO_EXT = ["mp3", "m4a", "aac", "wav", "flac", "ogg", "opus", "oga", "wma", "aiff", "aif", "alac", "mka", "amr", "ac3", "webm"];

const S = {
  env: { ffmpeg: true, nvenc: false, dialogs: true },
  v: null, a: null, peaks: null, aDur: 0,
  kfs: [], kfReady: false,
  vStart: 0, vEnd: 0, mStart: 0, maxDur: MAX_LIMIT,
  mode: "copy", playing: false, playPos: 0,
  vProxy: false, aProxy: false, exporting: false,
};

const video = $("video");
const audio = $("audio");

// ---------- tiện ích ----------
async function api(path, body) {
  const url = path + (path.includes("?") ? "&" : "?") + "t=" + TOKEN;
  const opt = body === undefined ? {} : { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) };
  const r = await fetch(url, opt);
  const j = await r.json().catch(() => ({}));
  if (!r.ok) throw new Error(j.error || "Lỗi " + r.status);
  return j;
}
const media = (kind, id, proxy) => `/media/${kind}?t=${TOKEN}&id=${id}${proxy ? "&proxy=1" : ""}`;
const clamp = (v, a, b) => Math.min(Math.max(v, a), b);
function fmt(t) {
  if (!isFinite(t) || t < 0) t = 0;
  t = Math.floor(t * 10 + 1e-6) / 10; // cắt bớt, không làm tròn lên (59,999 hiện 0:59,9)
  const m = Math.floor(t / 60);
  const s = t - m * 60;
  return `${m}:${s.toFixed(1).padStart(4, "0")}`.replace(".", ",");
}
const num = (v, d = 1) => v.toFixed(d).replace(".", ",");
const extOf = (p) => (p.split(/[\\/]/).pop().split(".").pop() || "").toLowerCase();
let toastTimer;
function toast(msg, ms = 4500) {
  const t = $("toast");
  t.textContent = msg;
  t.classList.remove("hidden");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => t.classList.add("hidden"), ms);
}
function overlay(text, soft) {
  $("overlay").classList.toggle("soft", !!soft);
  $("phone").classList.toggle("loading", !!text);
  if (text) { $("overlayText").textContent = text; $("overlay").classList.remove("hidden"); }
  else $("overlay").classList.add("hidden");
}
const selLen = () => (S.v ? S.vEnd - S.vStart : S.maxDur);

// ---------- khởi động ----------
async function init() {
  try {
    S.env = await api("/api/env");
  } catch (e) { /* bỏ qua */ }
  if (!S.env.ffmpeg) {
    const b = $("banner");
    b.textContent = "Không tìm thấy ffmpeg. Hãy giải nén đủ thư mục “ffmpeg” nằm cạnh ShortMaker.exe rồi mở lại.";
    b.classList.remove("hidden");
  }
  $("encTag").textContent = S.env.nvenc ? "Card NVIDIA (NVENC)" : "CPU";
  loadSettings();
  loadWorkDir();
  loadYtInfo();
  setInterval(() => api("/api/ping").catch(() => {}), 20000);
  api("/api/ping").catch(() => {});
  render();
}

// ---------- chọn tệp ----------
async function pick(kind) {
  if (!S.env.dialogs) {
    const p = prompt(kind === "video" ? "Đường dẫn video:" : "Đường dẫn bài nhạc:");
    return p || "";
  }
  try { return (await api("/api/pick", { kind })).path; }
  catch (e) { toast(e.message); return ""; }
}
async function chooseVideo() { pause(); const p = await pick("video"); if (p) loadVideo(p); }
async function chooseAudio() { pause(); const p = await pick("audio"); if (p) loadAudio(p); }
// Nhấn đúp vào khung hình để chọn video, vào dải nhạc để chọn nhạc.
// Mở hộp chọn ngay ở lần nhấn chuột thứ hai (như Explorer), không đợi nhả chuột.
let lastPickAt = 0;
function pickVideoNow(e) {
  e.preventDefault();
  clearTimeout(clickTimer);
  if (performance.now() - lastPickAt < 600) return;
  lastPickAt = performance.now();
  chooseVideo();
}
$("phone").addEventListener("mousedown", (e) => { if (e.button === 0 && e.detail === 2) pickVideoNow(e); });
$("phone").addEventListener("dblclick", pickVideoNow);
$("waveWrap").addEventListener("dblclick", (e) => { e.preventDefault(); chooseAudio(); });

// Kéo thả tệp từ Explorer (cửa sổ ứng dụng gửi đường dẫn vào đây).
window.onNativeDrag = (on) => $("dropOverlay").classList.toggle("hidden", !on);
window.onNativeDrop = (paths) => {
  $("dropOverlay").classList.add("hidden");
  let vids = paths.filter((p) => VIDEO_EXT.includes(extOf(p)));
  let auds = paths.filter((p) => AUDIO_EXT.includes(extOf(p)) && !vids.includes(p));
  const others = paths.filter((p) => !vids.includes(p) && !auds.includes(p));
  // .mp4 thả riêng lẻ khi đã có video mà chưa có nhạc: coi như nhạc (ví dụ nhạc tải từ YouTube dạng mp4)
  if (vids.length === 1 && !auds.length && S.v && !S.a && paths.length === 1 && extOf(vids[0]) === "mp4") {
    auds = vids; vids = [];
  }
  if (vids[0]) loadVideo(vids[0]);
  if (auds[0]) loadAudio(auds[0]);
  if (!vids.length && !auds.length && others.length) toast("Không nhận ra loại tệp này. Hãy nhấn đúp vào khung hình hoặc dải nhạc để chọn tệp.");
};
// Không cho kéo ảnh nhỏ, nút hay dải hình như trang web; vẫn kéo được chữ đang bôi đen.
window.addEventListener("dragstart", (e) => {
  const sel = window.getSelection();
  if (e.target.nodeType === 3 || (sel && !sel.isCollapsed && sel.containsNode(e.target, true))) return;
  e.preventDefault();
});
// Chặn trình duyệt tự mở tệp khi thả.
["dragover", "drop"].forEach((ev) => window.addEventListener(ev, (e) => e.preventDefault()));

// ---------- video ----------
let vGen = 0;
async function loadVideo(path) {
  pause();
  overlay("Đang đọc video…");
  try {
    const info = await api("/api/open-video", { path });
    S.v = info; S.kfs = []; S.kfReady = false; S.vProxy = false;
    S.vStart = 0; S.vEnd = Math.min(info.duration, S.maxDur); S.playPos = 0;
    $("emptyVideo").classList.add("hidden");
    $("trim").classList.remove("disabled");
    $("inStart").disabled = $("inEnd").disabled = false;
    renderVideoInfo();
    // Hiện ngay khung hình đầu (ảnh nhỏ do ffmpeg cắt) trong lúc trình xem mở tệp.
    video.poster = `/api/thumb?t=${TOKEN}&id=${info.id}&h=720&at=0`;
    setVideoSrc(false);
    buildThumbs();
    pollKeyframes(info.id);
    fitMusic();
    render();
  } catch (e) {
    overlay(null);
    toast(e.message, 7000);
  }
}

// Trình xem có giải được codec này không (HEVC thường cần tiện ích riêng trên Windows).
function canPreview(v) {
  const c = (v.codec || "").toLowerCase();
  if (c !== "hevc" && c !== "h265") return true;
  const t = v.tenBit ? 'video/mp4; codecs="hvc1.2.4.L153.B0"' : 'video/mp4; codecs="hvc1.1.6.L153.B0"';
  return video.canPlayType(t) !== "";
}

function setVideoSrc(proxy) {
  if (!proxy && !canPreview(S.v)) { ++vGen; return makeVideoProxy(); }
  const gen = ++vGen;
  let ok = false;
  const fail = () => {
    if (ok || gen !== vGen) return;
    ok = true;
    if (proxy) { overlay(null); toast("Không xem trước được video này, nhưng vẫn có thể xuất."); return; }
    makeVideoProxy();
  };
  video.onloadeddata = () => {
    if (gen !== vGen) return;
    if (!video.videoWidth) return fail();
    ok = true;
    overlay(null);
    video.currentTime = S.vStart;
  };
  video.onloadedmetadata = () => { if (gen === vGen && !video.videoWidth) fail(); };
  video.onerror = fail;
  overlay(proxy ? "Đang mở bản xem trước…" : "Đang mở video…", true);
  video.src = media("video", S.v.id, proxy);
  video.load();
  // Không đọc nổi phần đầu tệp sau 3 giây thì chuyển ngay sang bản xem trước.
  if (!proxy) setTimeout(() => { if (!ok && gen === vGen && video.readyState < 1) fail(); }, 3000);
  setTimeout(() => { if (!ok && gen === vGen && video.readyState < 2) fail(); }, proxy ? 20000 : 8000);
}

async function makeVideoProxy() {
  const id = S.v.id;
  overlay("Đang tạo bản xem trước cho video HEVC… File xuất ra vẫn dùng video gốc.", true);
  try {
    await api("/api/proxy?kind=video", {});
    if (!S.v || S.v.id !== id) return;
    S.vProxy = true;
    setVideoSrc(true);
  } catch (e) {
    overlay(null);
    toast(e.message, 7000);
  }
}

function renderVideoInfo() {
  const v = S.v;
  $("videoName").textContent = v.name;
  $("videoName").title = v.path;
  const rot = Math.abs(v.rotation) % 180 === 90;
  const w = rot ? v.height : v.width, h = rot ? v.width : v.height;
  const chips = [];
  chips.push([`${w}×${h}`]);
  chips.push([`${num(v.fps, v.fps % 1 ? 2 : 0)} fps${v.vfr ? " (thay đổi)" : ""}`]);
  chips.push([`${(v.codec || "").toUpperCase()}${v.tenBit ? " 10-bit" : ""}`]);
  if (v.hdr) chips.push(["HDR"]);
  if (v.bitrate) chips.push([`${num(v.bitrate / 1e6, 1)} Mbps`]);
  chips.push([`dài ${fmt(v.duration)}`]);
  if (w > h) chips.push(["Video đang nằm ngang", "warn"]);
  $("videoChips").innerHTML = chips.map(([t, c]) => `<span class="chip ${c || ""}">${t}</span>`).join("");
}

function videoAspect() {
  const v = S.v;
  if (!v || !v.width || !v.height) return 9 / 16;
  const rot = Math.abs(v.rotation) % 180 === 90;
  return rot ? v.height / v.width : v.width / v.height;
}

let thumbTimer, thumbGen = 0;
// Ảnh thu nhỏ tải vài ảnh một lúc, để các lệnh khác (mở video, chọn tệp) không phải xếp hàng chờ.
function buildThumbs() {
  clearTimeout(thumbTimer);
  const gen = ++thumbGen;
  $("thumbs").innerHTML = "";
  thumbTimer = setTimeout(() => {
    const box = $("thumbs");
    if (!S.v || gen !== thumbGen) return;
    const H = box.clientHeight || 72;
    const count = clamp(Math.ceil(box.clientWidth / (H * videoAspect())), 4, 40);
    const d = S.v.duration, id = S.v.id;
    const imgs = [];
    for (let i = 0; i < count; i++) {
      const img = new Image();
      img.dataset.src = `/api/thumb?t=${TOKEN}&id=${id}&h=${Math.round(H * 2)}&at=${Math.min(d - 0.05, ((i + 0.5) / count) * d).toFixed(3)}`;
      box.appendChild(img);
      imgs.push(img);
    }
    let next = 0;
    const one = () => {
      if (gen !== thumbGen || next >= imgs.length) return;
      const img = imgs[next++];
      img.onload = () => { img.classList.add("ok"); one(); };
      img.onerror = () => one();
      img.src = img.dataset.src;
    };
    for (let k = 0; k < 3; k++) one();
  }, 120);
}
function stopThumbs() {
  clearTimeout(thumbTimer);
  thumbGen++;
  for (const img of $("thumbs").querySelectorAll("img")) { img.onload = img.onerror = null; img.removeAttribute("src"); }
  $("thumbs").innerHTML = "";
}

async function pollKeyframes(id) {
  for (let i = 0; i < 600; i++) {
    if (!S.v || S.v.id !== id) return;
    try {
      const r = await api("/api/keyframes");
      if (r.ready) {
        if (!S.v || S.v.id !== id) return;
        S.kfs = r.keyframes || [];
        S.kfReady = true;
        drawKeyframes();
        if (S.mode === "copy") setStart(S.vStart);
        render();
        return;
      }
    } catch (e) { /* thử lại */ }
    await new Promise((r) => setTimeout(r, 400));
  }
}

function drawKeyframes() {
  const box = $("kfTicks");
  box.innerHTML = "";
  if (!S.v || !S.kfReady || S.kfs.length > 1500) return;
  const d = S.v.duration;
  box.innerHTML = S.kfs.map((t) => `<i style="left:${((t / d) * 100).toFixed(3)}%"></i>`).join("");
}

// Khớp vào keyframe gần nhất (chỉ ở chế độ giữ nguyên gốc).
function snap(t) {
  if (S.mode !== "copy" || !S.kfReady || !S.kfs.length) return t;
  const k = S.kfs;
  let lo = 0, hi = k.length - 1;
  while (lo < hi) { const m = (lo + hi) >> 1; if (k[m] < t) lo = m + 1; else hi = m; }
  let best = k[lo];
  if (lo > 0 && Math.abs(k[lo - 1] - t) <= Math.abs(best - t)) best = k[lo - 1];
  return Math.max(0, best);
}

function setStart(t) {
  const d = S.v.duration;
  S.vStart = snap(clamp(t, 0, Math.max(0, d - MIN_LEN)));
  if (S.vEnd - S.vStart > S.maxDur) S.vEnd = S.vStart + S.maxDur;
  if (S.vEnd < S.vStart + MIN_LEN) S.vEnd = Math.min(d, S.vStart + MIN_LEN);
}
function setEnd(t) {
  const d = S.v.duration;
  S.vEnd = clamp(t, S.vStart + MIN_LEN, Math.min(d, S.vStart + S.maxDur));
}
function moveSel(s, len) {
  const d = S.v.duration;
  s = snap(clamp(s, 0, Math.max(0, d - len)));
  S.vStart = s;
  S.vEnd = Math.min(d, s + len);
}

// Kéo trên dải hình
let drag = null;
const trim = $("trim");
trim.addEventListener("pointerdown", (e) => {
  if (!S.v || e.button !== 0) return;
  e.preventDefault();
  const rect = trim.getBoundingClientRect();
  const d = S.v.duration;
  const t = ((e.clientX - rect.left) / rect.width) * d;
  let mode;
  if (e.target.classList.contains("l")) mode = "l";
  else if (e.target.classList.contains("r")) mode = "r";
  else {
    mode = "m";
    if (t < S.vStart || t > S.vEnd) moveSel(t, S.vEnd - S.vStart);
  }
  drag = { mode, x0: e.clientX, s0: S.vStart, e0: S.vEnd, w: rect.width, wasPlaying: S.playing };
  pause();
  previewAt(mode === "r" ? S.vEnd - 0.03 : S.vStart);
  render();
});
window.addEventListener("pointermove", (e) => {
  if (!drag) return;
  const dt = ((e.clientX - drag.x0) / drag.w) * S.v.duration;
  if (drag.mode === "l") setStart(drag.s0 + dt);
  else if (drag.mode === "r") setEnd(drag.e0 + dt);
  else moveSel(drag.s0 + dt, drag.e0 - drag.s0);
  previewAt(drag.mode === "r" ? S.vEnd - 0.03 : S.vStart);
  fitMusic();
  render();
});
const endDrag = () => {
  if (!drag) return;
  const was = drag.wasPlaying;
  drag = null;
  fitMusic();
  render();
  if (was) play(true);
};
window.addEventListener("pointerup", endDrag);
window.addEventListener("pointercancel", endDrag);
window.addEventListener("blur", endDrag);

// Tua khung hình xem trước, gộp các lần tua liên tiếp.
let pendingSeek = null;
function previewAt(t) {
  if (!S.v || !video.src) return;
  if (video.seeking) { pendingSeek = t; return; }
  video.currentTime = Math.max(0, t);
  S.playPos = 0;
}
video.addEventListener("seeked", () => {
  if (pendingSeek !== null) { const t = pendingSeek; pendingSeek = null; video.currentTime = t; }
});

// Nhập số trực tiếp
function readNum(el) { return parseFloat(String(el.value).replace(",", ".")); }
$("inStart").addEventListener("change", () => {
  const v = readNum($("inStart"));
  if (S.v && isFinite(v)) { setStart(v); previewAt(S.vStart); fitMusic(); }
  render(true);
});
$("inEnd").addEventListener("change", () => {
  const v = readNum($("inEnd"));
  if (S.v && isFinite(v)) { setEnd(v); previewAt(S.vEnd - 0.03); fitMusic(); }
  render(true);
});
$("inMax").addEventListener("change", () => {
  let v = readNum($("inMax"));
  if (!isFinite(v)) v = MAX_LIMIT;
  S.maxDur = clamp(Math.floor(v * 1000) / 1000, 1, MAX_LIMIT);
  api("/api/settings", { maxDur: S.maxDur }).catch(() => {});
  if (S.v && S.vEnd - S.vStart > S.maxDur) S.vEnd = S.vStart + S.maxDur;
  fitMusic();
  render(true);
});

// ---------- nhạc ----------
async function loadAudio(path) {
  pause();
  try {
    const info = await api("/api/open-audio", { path });
    S.a = info; S.peaks = null; S.aProxy = false; S.aDur = info.duration; S.mStart = 0; S.playPos = 0;
    Z.zoom = 1; Z.view0 = 0;
    $("audioName").textContent = info.name;
    $("audioName").title = info.path;
    $("waveEmpty").textContent = "Đang vẽ dạng sóng…";
    $("waveEmpty").classList.remove("hidden");
    setAudioSrc(false);
    render();
    // Đủ chi tiết để phóng to (khoảng 20 mili giây một vạch).
    const n = clamp(Math.round((info.duration || 0) * 50), 400, 30000);
    const w = await api(`/api/waveform?n=${n}`);
    if (!S.a || S.a.id !== info.id) return;
    S.peaks = w.peaks;
    if (w.duration > 0) S.aDur = w.duration;
    $("waveEmpty").classList.add("hidden");
    fitMusic();
    render();
  } catch (e) {
    $("waveEmpty").textContent = WAVE_EMPTY;
    toast(e.message, 7000);
  }
}

let aGen = 0;
function setAudioSrc(proxy) {
  const gen = ++aGen;
  let ok = false;
  const fail = async () => {
    if (ok || gen !== aGen || proxy) return;
    ok = true;
    const id = S.a.id;
    try {
      await api("/api/proxy?kind=audio", {});
      if (S.a && S.a.id === id) { S.aProxy = true; setAudioSrc(true); }
    } catch (e) { toast(e.message); }
  };
  audio.oncanplay = () => { if (gen === aGen) ok = true; };
  audio.onerror = fail;
  audio.src = media("audio", S.a.id, proxy);
  audio.load();
  setTimeout(() => { if (!ok && gen === aGen && audio.readyState < 2) fail(); }, 6000);
}

// Giữ đoạn nhạc nằm trong bài khi độ dài đoạn video thay đổi.
function fitMusic() {
  if (!S.a) return;
  const len = selLen();
  S.mStart = clamp(S.mStart, 0, Math.max(0, S.aDur - len));
}

const canvas = $("wave");
const cx = canvas.getContext("2d");

// ----- khung nhìn dải nhạc (phóng to / thu nhỏ) -----
// Z.view0: giây ở mép trái; độ dài đang thấy = aDur / zoom.
const Z = { zoom: 1, view0: 0 };
const MIN_SPAN = 2; // phóng to tối đa: thấy 2 giây trên cả dải
const maxZoom = () => Math.max(1, S.aDur / MIN_SPAN);
const span = () => S.aDur / Z.zoom;
const mLen = () => Math.min(selLen(), S.aDur);
function clampView() {
  Z.zoom = clamp(Z.zoom, 1, maxZoom());
  Z.view0 = clamp(Z.view0, 0, Math.max(0, S.aDur - span()));
}
const tToX = (t, W) => ((t - Z.view0) / span()) * W;
const xToT = (x, W) => Z.view0 + (x / W) * span();
// Giữ khung nhạc trong tầm nhìn (khi xê dịch bằng phím hay kéo sát mép).
function keepInView() {
  if (!S.aDur) return;
  const sp = span(), len = mLen(), pad = Math.min(sp * 0.08, 1.5);
  if (len + 2 * pad >= sp) Z.view0 = S.mStart + len / 2 - sp / 2;
  else if (S.mStart < Z.view0 + pad) Z.view0 = S.mStart - pad;
  else if (S.mStart + len > Z.view0 + sp - pad) Z.view0 = S.mStart + len - sp + pad;
  clampView();
}
function setZoom(z, anchorT, anchorFrac) {
  if (!S.peaks || !S.aDur) return;
  if (anchorT === undefined) { anchorT = S.mStart + mLen() / 2; anchorFrac = 0.5; }
  Z.zoom = clamp(z, 1, maxZoom());
  Z.view0 = anchorT - anchorFrac * span();
  clampView();
  render();
}
const zoomBy = (f, t, frac) => setZoom(Z.zoom * f, t, frac);
function zoomFit() { setZoom(1); }

function windowPx(W) {
  const x0 = tToX(S.mStart, W);
  const ww = Math.max(10, (mLen() / span()) * W);
  return [x0, ww];
}

// Khoảng chia vạch thời gian vừa mắt.
function niceStep(sp, W) {
  const target = sp / Math.max(2, W / 110);
  const steps = [0.1, 0.2, 0.5, 1, 2, 5, 10, 15, 30, 60, 120, 300, 600];
  return steps.find((s) => s >= target) || 600;
}
function fmtTick(t, step) {
  const m = Math.floor(t / 60), s = t - m * 60;
  const d = step < 1 ? 1 : 0;
  return `${m}:${s.toFixed(d).padStart(d ? 4 : 2, "0")}`.replace(".", ",");
}

function drawWave() {
  const dpr = window.devicePixelRatio || 1;
  const W = Math.round(canvas.clientWidth * dpr), H = Math.round(canvas.clientHeight * dpr);
  if (canvas.width !== W || canvas.height !== H) { canvas.width = W; canvas.height = H; }
  cx.clearRect(0, 0, W, H);
  renderZoomUi();
  if (!S.peaks || !S.aDur) return;
  clampView();
  const [x0, ww] = windowPx(W);
  const bw = 3 * dpr, gap = 2 * dpr, step = bw + gap;
  const bars = Math.floor(W / step);
  const n = S.peaks.length;
  const sp = span();
  const showCur = S.playing || S.playPos > 0.001;
  const playedX = showCur ? x0 + clamp(S.playPos / mLen(), 0, 1) * ww : -1;
  const grad = cx.createLinearGradient(x0, 0, x0 + ww, 0);
  grad.addColorStop(0, "#feda75"); grad.addColorStop(0.35, "#fa7e1e");
  grad.addColorStop(0.65, "#d62976"); grad.addColorStop(1, "#962fbf");
  const off = (W - bars * step) / 2;
  for (let i = 0; i < bars; i++) {
    const t0 = Z.view0 + (i / bars) * sp, t1 = Z.view0 + ((i + 1) / bars) * sp;
    const a = Math.floor((t0 / S.aDur) * n), b = Math.max(a + 1, Math.floor((t1 / S.aDur) * n));
    let p = 0;
    for (let j = a; j < b && j < n; j++) p = Math.max(p, S.peaks[j]);
    const h = Math.max(3 * dpr, p * H * 0.6);
    const x = i * step + off;
    const inside = x + bw > x0 && x < x0 + ww;
    cx.fillStyle = inside ? (x < playedX ? grad : "#ffffff") : "rgba(255,255,255,0.28)";
    roundRect(x, (H - h) / 2, bw, h, bw / 2);
    cx.fill();
  }
  // thước thời gian
  const ts = niceStep(sp, W / dpr);
  cx.font = `${10 * dpr}px Segoe UI, sans-serif`;
  cx.textBaseline = "top";
  for (let t = Math.ceil(Z.view0 / ts) * ts; t <= Z.view0 + sp + 1e-6; t += ts) {
    const x = Math.round(tToX(t, W)) + 0.5;
    cx.fillStyle = "rgba(255,255,255,0.35)";
    cx.fillRect(x, H - 6 * dpr, 1, 6 * dpr);
    cx.fillStyle = "rgba(255,255,255,0.45)";
    if (x + 3 * dpr < W - 30 * dpr) cx.fillText(fmtTick(t, ts), x + 3 * dpr, 3 * dpr);
  }
  // khung chọn kiểu Instagram
  if (x0 + ww > 0 && x0 < W) {
    cx.lineWidth = 3 * dpr;
    cx.strokeStyle = grad;
    roundRect(x0 + 1.5 * dpr, 14 * dpr, ww - 3 * dpr, H - 26 * dpr, 10 * dpr);
    cx.stroke();
    cx.fillStyle = grad;
    roundRect(x0, 14 * dpr, 6 * dpr, H - 26 * dpr, 3 * dpr);
    cx.fill();
  }
  if (playedX >= 0) {
    cx.fillStyle = "#fff";
    cx.fillRect(Math.round(playedX), 14 * dpr, Math.max(1, dpr), H - 26 * dpr);
  }
}
function roundRect(x, y, w, h, r) {
  r = Math.max(0, Math.min(r, w / 2, h / 2));
  cx.beginPath();
  cx.moveTo(x + r, y);
  cx.arcTo(x + w, y, x + w, y + h, r);
  cx.arcTo(x + w, y + h, x, y + h, r);
  cx.arcTo(x, y + h, x, y, r);
  cx.arcTo(x, y, x + w, y, r);
  cx.closePath();
}

function renderZoomUi() {
  const has = !!(S.peaks && S.aDur);
  const z = has ? Z.zoom : 1;
  $("zLabel").textContent = (z < 10 ? num(z, 1) : Math.round(z)) + "×";
  $("zIn").disabled = !has || z >= maxZoom() - 1e-6;
  $("zOut").disabled = !has || z <= 1 + 1e-6;
  $("zFit").disabled = !has || z <= 1 + 1e-6;
  const ov = $("overview");
  ov.classList.toggle("hidden", !has || z <= 1 + 1e-6);
  if (has) {
    $("ovView").style.left = (Z.view0 / S.aDur) * 100 + "%";
    $("ovView").style.width = (span() / S.aDur) * 100 + "%";
    $("ovWin").style.left = (S.mStart / S.aDur) * 100 + "%";
    $("ovWin").style.width = Math.max(0.6, (mLen() / S.aDur) * 100) + "%";
  }
}
$("zIn").onclick = () => zoomBy(1.5);
$("zOut").onclick = () => zoomBy(1 / 1.5);
$("zFit").onclick = zoomFit;

// Ctrl + lăn chuột: phóng to tại chỗ con trỏ. Lăn chuột khi đã phóng to: cuộn ngang.
const waveWrap = $("waveWrap");
waveWrap.addEventListener("wheel", (e) => {
  if (!S.peaks) return;
  const rect = canvas.getBoundingClientRect();
  const frac = clamp((e.clientX - rect.left) / rect.width, 0, 1);
  if (e.ctrlKey) {
    e.preventDefault();
    zoomBy(e.deltaY < 0 ? 1.25 : 1 / 1.25, xToT(frac * rect.width, rect.width), frac);
  } else if (Z.zoom > 1) {
    e.preventDefault();
    const d = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    Z.view0 += (d / rect.width) * span();
    clampView();
    render();
  }
}, { passive: false });

// Thanh tổng quan: bấm/kéo để di chuyển vùng đang thấy.
let ovDrag = false;
const ovMove = (e) => {
  const r = $("overview").getBoundingClientRect();
  Z.view0 = ((e.clientX - r.left) / r.width) * S.aDur - span() / 2;
  clampView();
  render();
};
$("overview").addEventListener("pointerdown", (e) => { if (e.button !== 0) return; e.preventDefault(); ovDrag = true; ovMove(e); });
window.addEventListener("pointermove", (e) => { if (ovDrag) ovMove(e); });
["pointerup", "pointercancel", "blur"].forEach((ev) => window.addEventListener(ev, () => { ovDrag = false; }));

let mdrag = null, edgeTimer = null;
waveWrap.addEventListener("pointerdown", (e) => {
  if (!S.peaks || e.button !== 0) return;
  e.preventDefault();
  const rect = canvas.getBoundingClientRect();
  const x = e.clientX - rect.left;
  const [x0, ww] = windowPx(rect.width);
  const clickT = clamp(xToT(x, rect.width), 0, S.aDur);
  let off = x - x0;
  if (off < 0 || off > ww) {
    // bấm ra ngoài khung: đưa khung tới, bắt đầu đúng chỗ bấm
    S.mStart = clamp(clickT, 0, Math.max(0, S.aDur - selLen()));
    off = tToX(clickT, rect.width) - tToX(S.mStart, rect.width);
  }
  mdrag = { off, w: rect.width, wasPlaying: S.playing, x, x0: e.clientX, moved: false, start: S.mStart, clickT };
  pause();
  render();
});
function dragTo(x) {
  S.mStart = clamp(xToT(x - mdrag.off, mdrag.w), 0, Math.max(0, S.aDur - selLen()));
  render();
}
window.addEventListener("pointermove", (e) => {
  if (!mdrag) return;
  if (!mdrag.moved && Math.abs(e.clientX - mdrag.x0) < 4) return; // còn là cú bấm, chưa phải kéo
  mdrag.moved = true;
  const rect = canvas.getBoundingClientRect();
  mdrag.x = e.clientX - rect.left;
  dragTo(mdrag.x);
  // kéo sát mép khi đang phóng to thì dải tự cuộn theo
  const edge = Math.min(40, rect.width * 0.06);
  const dir = mdrag.x < edge ? -1 : mdrag.x > rect.width - edge ? 1 : 0;
  clearInterval(edgeTimer);
  if (dir && Z.zoom > 1) {
    edgeTimer = setInterval(() => {
      if (!mdrag) return clearInterval(edgeTimer);
      Z.view0 += dir * span() * 0.03;
      clampView();
      dragTo(mdrag.x);
    }, 30);
  }
});
const endM = (e) => {
  clearInterval(edgeTimer);
  if (!mdrag) return;
  const d = mdrag;
  mdrag = null;
  if (!d.moved && e && e.type === "pointerup") {
    // Bấm (không kéo): phát ngay từ chỗ bấm trong đoạn nhạc.
    render();
    return playFrom(d.clickT - S.mStart);
  }
  render();
  if (d.wasPlaying || !S.v) play(true); // nghe thử ngay đoạn vừa chọn
};
// Phát từ một vị trí (giây tính từ đầu đoạn nhạc đã chọn); video chạy khớp theo.
function playFrom(off) {
  if (!S.a) return;
  off = clamp(off, 0, Math.max(0, mLen() - 0.05));
  if (S.v) video.currentTime = S.vStart + off;
  audio.currentTime = S.mStart + off;
  S.playPos = off;
  play(false);
}
window.addEventListener("pointerup", endM);
window.addEventListener("pointercancel", endM);
window.addEventListener("blur", endM);

// Xê dịch đoạn nhạc bằng phím; nghe lại từ đầu đoạn khi ngừng bấm.
let nudgeTimer = null;
function nudge(sec) {
  if (!S.a || !S.aDur) return;
  const was = S.playing || nudgeTimer !== null;
  S.mStart = clamp(Math.round((S.mStart + sec) * 1000) / 1000, 0, Math.max(0, S.aDur - selLen()));
  if (S.playing) pause();
  keepInView();
  render();
  clearTimeout(nudgeTimer);
  nudgeTimer = setTimeout(() => { nudgeTimer = null; if (was) play(true); }, 350);
}

$("vol").addEventListener("input", () => {
  const v = +$("vol").value;
  $("volLabel").textContent = v + "%";
  audio.volume = Math.min(1, v / 100);
});

// ---------- phát thử ----------
function play(restart) {
  if (!S.v && !S.a) return;
  S.playing = true;
  document.body.classList.add("playing");
  $("bigPlay").classList.add("hidden");
  if (S.v) {
    if (restart || video.currentTime < S.vStart - 0.05 || video.currentTime >= S.vEnd - 0.05) video.currentTime = S.vStart;
    video.play().catch(() => {});
  }
  if (S.a) {
    const off = restart ? 0 : S.v ? Math.max(0, video.currentTime - S.vStart) : clamp(S.playPos, 0, Math.max(0, mLen() - 0.05));
    audio.currentTime = S.mStart + off;
    audio.play().catch(() => {});
  }
  requestAnimationFrame(tick);
}
function pause() {
  const was = S.playing;
  S.playing = false;
  document.body.classList.remove("playing");
  video.pause();
  audio.pause();
  // Giữ con trỏ đúng chỗ vừa dừng; phát tiếp sẽ chạy từ đây.
  if (was) {
    if (S.v) S.playPos = clamp(video.currentTime - S.vStart, 0, selLen());
    else if (S.a) S.playPos = clamp(audio.currentTime - S.mStart, 0, selLen());
  }
  if (S.v) $("bigPlay").classList.remove("hidden");
  renderPlayhead();
  drawWave();
}
function toggle() { S.playing ? pause() : play(false); }
$("btnPlay").onclick = toggle;
$("bigPlay").onclick = () => play(false);
// Bấm một lần để phát/dừng; chờ một chút để phân biệt với nhấn đúp (chọn video khác).
let clickTimer = null;
video.addEventListener("click", () => {
  clearTimeout(clickTimer);
  clickTimer = setTimeout(toggle, 220);
});
// ---------- phím tắt (người dùng tự đặt, lưu vào thiết lập) ----------
const ACTIONS = [
  { id: "openVideo", label: "Chọn video", def: "Ctrl+KeyO", run: () => chooseVideo() },
  { id: "openAudio", label: "Chọn nhạc", def: "Ctrl+KeyM", run: () => chooseAudio() },
  { id: "newVideo", label: "Làm video khác (bắt đầu lại)", def: "F2", run: () => newVideo() },
  { id: "play", label: "Phát / dừng", def: "Space", run: () => toggle() },
  { id: "replay", label: "Nghe lại từ đầu đoạn", def: "KeyR", run: () => play(true) },
  { id: "zoomIn", label: "Phóng to dải nhạc", def: "Equal", run: () => zoomBy(1.5) },
  { id: "zoomOut", label: "Thu nhỏ dải nhạc", def: "Minus", run: () => zoomBy(1 / 1.5) },
  { id: "zoomFit", label: "Xem cả bài", def: "Digit0", run: () => zoomFit() },
  { id: "nudgeL", label: "Lùi đoạn nhạc (bước nhỏ)", def: "ArrowLeft", run: () => nudge(-SET.stepSmall) },
  { id: "nudgeR", label: "Tiến đoạn nhạc (bước nhỏ)", def: "ArrowRight", run: () => nudge(SET.stepSmall) },
  { id: "nudgeLL", label: "Lùi đoạn nhạc (bước lớn)", def: "Shift+ArrowLeft", run: () => nudge(-SET.stepBig) },
  { id: "nudgeRR", label: "Tiến đoạn nhạc (bước lớn)", def: "Shift+ArrowRight", run: () => nudge(SET.stepBig) },
];
const DEF_SET = { stepSmall: 0.1, stepBig: 1 };
const SET = { keys: {}, stepSmall: DEF_SET.stepSmall, stepBig: DEF_SET.stepBig };
const defaultKeys = () => Object.fromEntries(ACTIONS.map((a) => [a.id, a.def]));
SET.keys = defaultKeys();

const MOD_CODES = ["ShiftLeft", "ShiftRight", "ControlLeft", "ControlRight", "AltLeft", "AltRight", "MetaLeft", "MetaRight", "CapsLock"];
// Dùng mã phím vật lý (e.code) để không bị bộ gõ tiếng Việt làm sai.
function comboOf(e) {
  if (!e.code || MOD_CODES.includes(e.code)) return "";
  return (e.ctrlKey ? "Ctrl+" : "") + (e.altKey ? "Alt+" : "") + (e.shiftKey ? "Shift+" : "") + e.code;
}
const KEY_NAMES = {
  Space: "Phím cách", Equal: "=", Minus: "-", Comma: ",", Period: ".", Slash: "/", Backslash: "\\",
  BracketLeft: "[", BracketRight: "]", Semicolon: ";", Quote: "'", Backquote: "`",
  ArrowLeft: "←", ArrowRight: "→", ArrowUp: "↑", ArrowDown: "↓", Enter: "Enter", Tab: "Tab",
  NumpadAdd: "Num +", NumpadSubtract: "Num -", NumpadMultiply: "Num *", NumpadDivide: "Num /",
  NumpadEnter: "Num Enter", NumpadDecimal: "Num .", PageUp: "Page Up", PageDown: "Page Down",
  Home: "Home", End: "End", Insert: "Insert", Delete: "Delete",
};
function keyLabel(combo) {
  if (!combo) return "";
  return combo.split("+").map((p) => {
    if (p === "Ctrl" || p === "Alt" || p === "Shift") return p;
    if (KEY_NAMES[p]) return KEY_NAMES[p];
    if (/^Key[A-Z]$/.test(p)) return p.slice(3);
    if (/^Digit\d$/.test(p)) return p.slice(5);
    if (/^Numpad\d$/.test(p)) return "Num " + p.slice(6);
    return p;
  }).join(" + ");
}

async function loadSettings() {
  try {
    const s = await api("/api/settings");
    if (s.keys && typeof s.keys === "object") {
      for (const a of ACTIONS) if (typeof s.keys[a.id] === "string") SET.keys[a.id] = s.keys[a.id];
    }
    if (+s.maxDur >= 1 && +s.maxDur <= MAX_LIMIT) { S.maxDur = +s.maxDur; render(true); }
    if (+s.stepSmall > 0) SET.stepSmall = +s.stepSmall;
    if (+s.stepBig > 0) SET.stepBig = +s.stepBig;
  } catch (e) { /* dùng mặc định */ }
  renderKeyHint();
}
let saveTimer;
function saveSettings() {
  renderKeyHint();
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => {
    api("/api/settings", { keys: SET.keys, stepSmall: SET.stepSmall, stepBig: SET.stepBig })
      .catch((e) => toast(e.message));
  }, 200);
}
function renderKeyHint() {
  const k = (id) => keyLabel(SET.keys[id]);
  const parts = [];
  if (k("zoomIn") || k("zoomOut")) parts.push(`${[k("zoomIn"), k("zoomOut")].filter(Boolean).join(" / ")} để phóng to, thu nhỏ`);
  if (k("nudgeL") || k("nudgeR")) parts.push(`${[k("nudgeL"), k("nudgeR")].filter(Boolean).join(" / ")} để xê dịch ${num(SET.stepSmall, SET.stepSmall < 0.1 ? 2 : 1)} giây`);
  if (k("nudgeLL") || k("nudgeRR")) parts.push(`${[k("nudgeLL"), k("nudgeRR")].filter(Boolean).join(" / ")} để xê dịch ${num(SET.stepBig, 1)} giây`);
  $("keyHint").textContent = "Phím tắt: " + (parts.length ? parts.join("; ") + ". " : "") + "Ctrl + lăn chuột cũng phóng to được.";
  $("zIn").title = "Phóng to" + (k("zoomIn") ? ` (${k("zoomIn")})` : "");
  $("zOut").title = "Thu nhỏ" + (k("zoomOut") ? ` (${k("zoomOut")})` : "");
  $("zFit").title = "Xem cả bài" + (k("zoomFit") ? ` (${k("zoomFit")})` : "");
  $("btnPlay").title = "Phát / dừng" + (k("play") ? ` (${k("play")})` : "");
}

let recording = null; // id hành động đang chờ nhấn phím
function renderKeysDialog() {
  const list = $("keysList");
  list.innerHTML = "";
  for (const a of ACTIONS) {
    const lab = document.createElement("span");
    lab.textContent = a.label;
    const b = document.createElement("button");
    b.className = "kbtn";
    const cur = SET.keys[a.id];
    if (recording === a.id) { b.textContent = "Nhấn phím…"; b.classList.add("rec"); }
    else if (cur) b.textContent = keyLabel(cur);
    else { b.textContent = "Chưa đặt"; b.classList.add("none"); }
    b.onclick = () => { recording = recording === a.id ? null : a.id; renderKeysDialog(); };
    list.append(lab, b);
  }
  $("stepSmall").value = SET.stepSmall;
  $("stepBig").value = SET.stepBig;
}
function openKeys() { recording = null; pause(); renderKeysDialog(); $("keysModal").classList.remove("hidden"); }
function closeKeys() { recording = null; $("keysModal").classList.add("hidden"); }
$("btnKeys").onclick = openKeys;
$("keysClose").onclick = closeKeys;
$("keysDone").onclick = closeKeys;
$("keysModal").addEventListener("pointerdown", (e) => { if (e.target === $("keysModal")) closeKeys(); });
$("keysReset").onclick = () => {
  SET.keys = defaultKeys();
  SET.stepSmall = DEF_SET.stepSmall; SET.stepBig = DEF_SET.stepBig;
  recording = null;
  renderKeysDialog();
  saveSettings();
};
for (const [id, key, lo, hi] of [["stepSmall", "stepSmall", 0.01, 10], ["stepBig", "stepBig", 0.1, 60]]) {
  $(id).addEventListener("change", () => {
    const v = readNum($(id));
    if (isFinite(v) && v > 0) SET[key] = clamp(Math.round(v * 1000) / 1000, lo, hi);
    $(id).value = SET[key];
    saveSettings();
  });
}

const isTyping = (t) =>
  t instanceof HTMLTextAreaElement ||
  (t instanceof HTMLInputElement && !["checkbox", "radio", "button", "range"].includes(t.type)) ||
  (t && t.isContentEditable);

document.addEventListener("keydown", (e) => {
  // Đang đặt phím tắt
  if (recording) {
    e.preventDefault();
    e.stopPropagation();
    if (e.code === "Escape") { recording = null; return renderKeysDialog(); }
    if (e.code === "Backspace" || (e.code === "Delete" && !e.ctrlKey && !e.altKey && !e.shiftKey)) {
      SET.keys[recording] = ""; recording = null; renderKeysDialog(); return saveSettings();
    }
    const combo = comboOf(e);
    if (!combo) return; // mới nhấn Ctrl/Shift/Alt, chờ phím chính
    const other = ACTIONS.find((a) => a.id !== recording && SET.keys[a.id] === combo);
    if (other) { SET.keys[other.id] = ""; toast(`Đã bỏ phím ${keyLabel(combo)} khỏi “${other.label}”.`); }
    SET.keys[recording] = combo;
    recording = null;
    renderKeysDialog();
    return saveSettings();
  }
  if (!$("keysModal").classList.contains("hidden")) {
    if (e.code === "Escape") closeKeys();
    return;
  }
  if (isTyping(e.target)) return;
  const combo = comboOf(e);
  if (!combo) return;
  const act = ACTIONS.find((a) => SET.keys[a.id] === combo);
  if (!act) return;
  e.preventDefault();
  if (e.repeat && !act.id.startsWith("nudge") && !act.id.startsWith("zoom")) return; // giữ phím không bật/tắt liên tục
  if (document.activeElement && document.activeElement !== document.body && document.activeElement.blur) document.activeElement.blur();
  act.run();
});

function tick() {
  if (!S.playing) return;
  const len = selLen();
  if (S.v) {
    const t = video.currentTime;
    if (t >= S.vEnd - 0.02 || video.ended) {
      video.currentTime = S.vStart;
      if (video.paused) video.play().catch(() => {});
      if (S.a) { audio.currentTime = S.mStart; if (audio.paused) audio.play().catch(() => {}); }
    } else if (S.a && !video.seeking && !video.paused) {
      const exp = S.mStart + (t - S.vStart);
      if (exp < S.aDur - 0.05 && Math.abs(audio.currentTime - exp) > 0.12) audio.currentTime = exp;
      if (audio.paused && exp < S.aDur - 0.05) audio.play().catch(() => {});
    }
    S.playPos = clamp(t - S.vStart, 0, len);
  } else if (S.a) {
    const t = audio.currentTime;
    if (t >= S.mStart + len || audio.ended) { audio.currentTime = S.mStart; if (audio.paused) audio.play().catch(() => {}); }
    S.playPos = clamp(t - S.mStart, 0, len);
  }
  renderPlayhead();
  drawWave();
  requestAnimationFrame(tick);
}

// ---------- vẽ giao diện ----------
function renderPlayhead() {
  const len = selLen();
  $("timeLabel").textContent = `${fmt(S.playPos)} / ${fmt(len)}`;
  const ph = $("playhead");
  if (S.v && (S.playing || S.playPos > 0.001)) {
    ph.style.display = "block";
    ph.style.left = ((video.currentTime / S.v.duration) * 100).toFixed(3) + "%";
  } else ph.style.display = "none";
}

function render(forceInputs) {
  const v = S.v;
  if (v) {
    const d = v.duration;
    const l = (S.vStart / d) * 100, r = (S.vEnd / d) * 100;
    $("sel").style.left = l + "%";
    $("sel").style.width = (r - l) + "%";
    $("shadeL").style.width = l + "%";
    $("shadeR").style.width = (100 - r) + "%";
    $("sel").style.display = "block";
    const active = document.activeElement;
    if (forceInputs || active !== $("inStart")) $("inStart").value = S.vStart.toFixed(3);
    if (forceInputs || active !== $("inEnd")) $("inEnd").value = S.vEnd.toFixed(3);
    $("inStart").max = $("inEnd").max = d.toFixed(3);
    $("durBadge").textContent = Math.floor(S.vEnd - S.vStart + 1e-6);
    $("durBadge").classList.remove("hidden");
    if (!S.playing) $("bigPlay").classList.remove("hidden");
  } else {
    $("sel").style.display = "none";
    $("shadeL").style.width = $("shadeR").style.width = "0";
  }
  const len = selLen();
  $("lenLabel").textContent = v ? `${num(len, 3)} giây` : "–";
  $("inMax").value = String(S.maxDur);
  if (S.a && S.aDur) {
    const end = Math.min(S.aDur, S.mStart + len);
    $("mLabel").textContent = `${fmt(S.mStart)} – ${fmt(end)}`;
  } else $("mLabel").textContent = "–";

  // gợi ý
  let hint = "";
  if (v && S.mode === "copy") {
    if (!S.kfReady) hint = "Đang đọc vị trí khung hình chính để cắt không cần nén lại…";
    else if (S.kfs.length > 1) {
      const gap = (S.kfs[S.kfs.length - 1] - S.kfs[0]) / (S.kfs.length - 1);
      hint = `Điểm đầu tự khớp vào khung hình chính (vạch nhỏ dưới dải hình), cách nhau khoảng ${num(gap, 1)} giây. Cần điểm đầu thật chính xác thì chọn “Cắt chính xác từng khung hình”.`;
    }
  }
  if (S.a && S.aDur && v && S.aDur < len) hint += (hint ? " " : "") + `Bài nhạc chỉ dài ${num(S.aDur, 1)} giây, phần còn lại sẽ im lặng.`;
  $("kfHint").textContent = hint;

  const ready = v && S.a && S.env.ffmpeg && !S.exporting && (S.mode !== "copy" || S.kfReady);
  $("btnExport").disabled = !ready;
  $("btnExport").textContent = S.exporting ? "Đang xuất…" : v && S.a && S.mode === "copy" && !S.kfReady ? "Đang chuẩn bị…" : "Xuất video";
  renderPlayhead();
  drawWave();
}

document.querySelectorAll('input[name="mode"]').forEach((r) =>
  r.addEventListener("change", () => {
    S.mode = document.querySelector('input[name="mode"]:checked').value;
    if (S.v && S.mode === "copy") { setStart(S.vStart); previewAt(S.vStart); fitMusic(); }
    render(true);
  })
);

new ResizeObserver(() => { buildThumbs(); drawWave(); }).observe($("trim"));
new ResizeObserver(() => drawWave()).observe(waveWrap);

// ---------- xuất ----------
$("btnExport").onclick = async () => {
  if (!S.v || !S.a) return;
  let base = S.v.path.replace(/\.[^.\\/]+$/, "");
  if (WD.video) base = WD.video + "\\" + base.split(/[\\/]/).pop();
  let out;
  if (S.env.dialogs) {
    try { out = (await api("/api/pick", { kind: "save", suggest: base + "_short.mp4" })).path; }
    catch (e) { return toast(e.message); }
  } else out = prompt("Lưu thành:", base + "_short.mp4");
  if (!out) return;
  pause();
  const body = {
    vStart: S.vStart, vEnd: S.vEnd, mStart: S.mStart, mode: S.mode,
    fadeIn: $("fadeIn").checked, fadeOut: $("fadeOut").checked,
    volume: +$("vol").value / 100, output: out, maxDur: S.maxDur,
  };
  try {
    await api("/api/export", body);
  } catch (e) { return toast(e.message, 7000); }
  S.exporting = true;
  $("result").classList.add("hidden");
  $("progress").classList.remove("hidden");
  $("bar").style.width = "0";
  $("ptext").textContent = "Đang chuẩn bị…";
  render();
  pollExport();
};
$("btnCancel").onclick = () => api("/api/cancel", {}).catch(() => {});

async function pollExport() {
  while (true) {
    await new Promise((r) => setTimeout(r, 250));
    let j;
    try { j = await api("/api/progress"); } catch (e) { continue; }
    if (j.state === "running") {
      $("bar").style.width = (j.progress * 100).toFixed(1) + "%";
      $("ptext").textContent = `${j.message} ${Math.round(j.progress * 100)}% · ${j.encoder || ""}`;
      continue;
    }
    S.exporting = false;
    $("progress").classList.add("hidden");
    const res = $("result");
    res.classList.remove("hidden", "err");
    if (j.state === "done") {
      const name = j.output.split(/[\\/]/).pop();
      res.innerHTML = `<div class="msg">Đã lưu <b></b><span class="path"></span><small></small></div><div class="res-btns"><button class="btn" id="btnReveal">Mở thư mục</button><button class="btn primary" id="btnNew">Làm video khác</button></div>`;
      res.querySelector("b").textContent = name;
      res.querySelector(".path").textContent = j.output;
      res.querySelector("small").textContent =
        `${num(j.duration, 3)} giây · ${num(j.size / 1048576, 1)} MB · xong trong ${num(j.elapsed, 1)} giây · ${j.encoder}`;
      $("btnReveal").onclick = () => api("/api/reveal", { path: j.output }).catch(() => {});
      $("btnNew").onclick = () => newVideo();
    } else {
      res.classList.add("err");
      res.innerHTML = `<div class="msg"></div>`;
      res.querySelector(".msg").textContent = j.message;
    }
    render();
    return;
  }
}

// ---------- thư mục chung ----------
const WD = { workDir: null, video: null, music: "" };
async function loadWorkDir() {
  try { Object.assign(WD, await api("/api/workdir")); } catch (e) { /* bỏ qua */ }
  const b = $("btnDir");
  if (WD.workDir) {
    $("dirLabel").textContent = WD.workDir.split(/[\\/]/).filter(Boolean).pop() || WD.workDir;
    b.title = `Thư mục lưu: ${WD.workDir}\nNhạc tải về vào “Nhạc”, video xuất gợi ý lưu vào “Video”, tệp tạm vào “Tạm”. Bấm để đổi.`;
    b.classList.add("set");
  } else {
    $("dirLabel").textContent = "Chọn thư mục lưu";
    b.title = "Chọn một thư mục chung để lưu nhạc tải về, video xuất và tệp tạm";
    b.classList.remove("set");
  }
}
$("btnDir").onclick = async () => {
  let p;
  if (S.env.dialogs) {
    try { p = (await api("/api/pick", { kind: "folder", suggest: WD.workDir || "" })).path; }
    catch (e) { return toast(e.message); }
  } else p = prompt("Thư mục lưu:", WD.workDir || "");
  if (!p) return;
  try {
    await api("/api/set-workdir", { path: p });
  } catch (e) { return toast(e.message, 7000); }
  await loadWorkDir();
  loadYtInfo();
  toast("Từ giờ nhạc tải về, video xuất và tệp tạm sẽ nằm trong " + WD.workDir);
};

// ---------- tải nhạc bằng yt-dlp ----------
const YT = { info: null, busy: false };
async function loadYtInfo() {
  try { YT.info = await api("/api/ytdl-info"); } catch (e) { YT.info = null; }
  renderYtInfo();
}
function renderYtInfo(msg) {
  const el = $("ytInfo");
  el.innerHTML = "";
  const i = YT.info;
  if (!i) return;
  if (!i.available) {
    el.innerHTML = `<span class="warn"></span>`;
    el.firstChild.textContent = "Không tìm thấy yt-dlp.exe. Hãy giải nén đủ thư mục “yt-dlp” nằm cạnh ShortMaker.exe.";
    $("btnYt").disabled = true;
    return;
  }
  $("btnYt").disabled = YT.busy;
  const span = document.createElement("span");
  span.textContent = `yt-dlp ${i.version || "?"} · lưu vào ${i.folder} · `;
  const up = document.createElement("button");
  up.className = "link small";
  up.textContent = "Cập nhật yt-dlp";
  up.onclick = updateYtdlp;
  el.append(span, up);
  if (msg) { const m = document.createElement("span"); m.textContent = " · " + msg; el.append(m); }
  if (!i.jsRuntime) {
    const w = document.createElement("div");
    w.className = "warn";
    w.textContent = "Chưa có Deno trên máy nên YouTube có thể chỉ cho tải định dạng kém hơn hoặc báo lỗi. Cài Deno (lệnh: winget install DenoLand.Deno) rồi mở lại app.";
    el.append(w);
  }
}
async function updateYtdlp(e) {
  const b = e.currentTarget;
  b.disabled = true;
  b.textContent = "Đang cập nhật…";
  try {
    const r = await api("/api/ytdl-update", {});
    if (YT.info) YT.info.version = r.version || YT.info.version;
    renderYtInfo(r.message);
  } catch (err) {
    toast(err.message, 8000);
    renderYtInfo();
  }
}
async function startYt() {
  const url = $("ytUrl").value.trim();
  if (!url) { $("ytUrl").focus(); return toast("Hãy dán link bài nhạc vào ô trước."); }
  try { await api("/api/ytdl", { url }); } catch (e) { return toast(e.message, 7000); }
  YT.busy = true;
  $("btnYt").disabled = true;
  $("ytStatus").classList.remove("hidden");
  $("ytBar").style.width = "0";
  $("ytText").textContent = "Đang lấy thông tin…";
  while (true) {
    await new Promise((r) => setTimeout(r, 300));
    let j;
    try { j = await api("/api/ytdl-progress"); } catch (e) { continue; }
    if (j.state === "running") {
      $("ytBar").style.width = (j.progress * 100).toFixed(1) + "%";
      $("ytText").textContent = j.message;
      continue;
    }
    YT.busy = false;
    $("btnYt").disabled = false;
    $("ytStatus").classList.add("hidden");
    if (j.state === "done") {
      $("ytUrl").value = "";
      toast("Đã tải xong: " + j.path.split(/[\\/]/).pop());
      loadAudio(j.path);
    } else if (j.message) toast(j.message, 9000);
    return;
  }
}
$("btnYt").onclick = startYt;
$("ytUrl").addEventListener("keydown", (e) => { if (e.key === "Enter") { e.preventDefault(); startYt(); } });
$("btnYtCancel").onclick = () => api("/api/ytdl-cancel", {}).catch(() => {});

// ---------- làm video khác ----------
// Đưa mọi thứ về như lúc mới mở app; giữ thư mục lưu, phím tắt và độ dài tối đa đã đặt.
async function newVideo() {
  if (S.exporting) return toast("Đang xuất video, hãy đợi xong hoặc bấm Huỷ.");
  pause();
  clearTimeout(clickTimer);
  vGen++; aGen++;
  video.removeAttribute("src"); video.removeAttribute("poster"); video.load();
  audio.removeAttribute("src"); audio.load();
  api("/api/reset", {}).catch(() => {});
  Object.assign(S, {
    v: null, a: null, peaks: null, aDur: 0, kfs: [], kfReady: false,
    vStart: 0, vEnd: 0, mStart: 0, playPos: 0, vProxy: false, aProxy: false, mode: "copy",
  });
  Z.zoom = 1; Z.view0 = 0;
  document.querySelector('input[name="mode"][value="copy"]').checked = true;
  overlay(null);
  $("emptyVideo").classList.remove("hidden");
  $("trim").classList.add("disabled");
  $("inStart").disabled = $("inEnd").disabled = true;
  $("inStart").value = $("inEnd").value = "";
  $("videoName").textContent = "Chưa chọn video, nhấn đúp vào khung hình bên trái để chọn";
  $("videoName").title = "";
  $("audioName").textContent = "Chưa chọn nhạc, nhấn đúp vào khung dạng sóng để chọn";
  $("audioName").title = "";
  $("videoChips").innerHTML = "";
  stopThumbs();
  $("kfTicks").innerHTML = "";
  $("durBadge").classList.add("hidden");
  $("bigPlay").classList.add("hidden");
  $("waveEmpty").textContent = WAVE_EMPTY;
  $("waveEmpty").classList.remove("hidden");
  $("vol").value = 100; $("volLabel").textContent = "100%"; audio.volume = 1;
  $("fadeIn").checked = $("fadeOut").checked = false;
  $("result").classList.add("hidden");
  $("progress").classList.add("hidden");
  $("ytUrl").value = "";
  render(true);
  window.scrollTo(0, 0);
  document.querySelector(".panel") && (document.querySelector(".panel").scrollTop = 0);
}

init();
