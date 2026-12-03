const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;
const $ = (id) => document.getElementById(id);

const SOLFEGE = ["DO", "", "RE", "", "MI", "FA", "", "SOL", "", "LA", "", "TI"];
const DEGREE = [1, 0, 2, 0, 3, 4, 0, 5, 0, 6, 0, 7];
const PASTELS = ["#ff9f73", "#ff8fab", "#7fd8be", "#b8a4f5", "#ffc94d"];
const NOTE_CHARS = ["♪", "♫", "♬"];

const TOUCH_PRESETS = {
  beginner: { holdMs: 110, holdVariationMs: 60, timingMs: 18, chordSpreadMs: 28, driftMs: 22 },
  pro: { holdMs: 85, holdVariationMs: 40, timingMs: 7, chordSpreadMs: 14, driftMs: 10 },
  master: { holdMs: 70, holdVariationMs: 20, timingMs: 3, chordSpreadMs: 7, driftMs: 4 },
  precise: { holdMs: 40, holdVariationMs: 0, timingMs: 0, chordSpreadMs: 0, driftMs: 0 },
};
const HUMAN_LEVELS = ["beginner", "pro", "master"];
const TOUCH_HINTS = {
  beginner: "Como alguém aprendendo: erra mais o tempo, segura as teclas de jeitos bem diferentes e dedilha os acordes devagar.",
  pro: "Como um pianista que toca bem: pequenas variações no ritmo e no aperto, com acordes levemente dedilhados. É o padrão.",
  master: "Como um mestre: quase perfeito, com variações bem sutis que ainda soam humanas.",
  precise: "Toca exatamente no tempo do MIDI, sem nenhuma variação. Fica perfeito, mas soa mecânico.",
  custom: "Do seu jeito! Mexa nos controles abaixo. Você pode voltar para o humanizado quando quiser.",
};

const PREF_DEFAULTS = {
  speed: 1,
  semitone: true,
  maxChord: 0,
  countdown: 3,
  endMode: "next",
  focusLock: true,
  touchMode: "pro",
  customTouch: { ...TOUCH_PRESETS.pro },
};
const prefs = { ...PREF_DEFAULTS, ...JSON.parse(localStorage.getItem("prefs") || "{}") };
if (!TOUCH_HINTS[prefs.touchMode]) prefs.touchMode = "pro";

let library = [];
let current = -1;
let song = null;
let transpose = 0;
let enabledParts = new Set();
let fits = [];
let status = "stopped";
let position = 0;
let keyEls = [];
let away = false;
let targetTitle = "";

const db = {
  open() {
    return new Promise((resolve, reject) => {
      const req = indexedDB.open("pianola", 1);
      req.onupgradeneeded = () => req.result.createObjectStore("songs", { keyPath: "id", autoIncrement: true });
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
  },
  async run(mode, fn) {
    const conn = await this.open();
    return new Promise((resolve, reject) => {
      const tx = conn.transaction("songs", mode);
      const req = fn(tx.objectStore("songs"));
      tx.oncomplete = () => resolve(req?.result);
      tx.onerror = () => reject(tx.error);
    });
  },
  all() { return this.run("readonly", (s) => s.getAll()); },
  add(item) { return this.run("readwrite", (s) => s.add(item)); },
  remove(id) { return this.run("readwrite", (s) => s.delete(id)); },
};

function savePrefs() {
  localStorage.setItem("prefs", JSON.stringify(prefs));
}

function fmt(us) {
  const s = Math.max(0, Math.floor(us / 1e6));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
}

function toast(msg) {
  const el = $("toast");
  el.textContent = msg;
  el.hidden = false;
  clearTimeout(toast.timer);
  toast.timer = setTimeout(() => (el.hidden = true), 3200);
}

function paintRange(el) {
  const p = ((el.value - el.min) / (el.max - el.min)) * 100;
  el.style.setProperty("--p", `${p}%`);
}

function currentTouch() {
  return prefs.touchMode === "custom" ? prefs.customTouch : TOUCH_PRESETS[prefs.touchMode];
}

function settings() {
  return {
    transpose,
    speed: prefs.speed,
    semitone: prefs.semitone,
    parts: [...enabledParts],
    maxChord: Number(prefs.maxChord),
    touch: currentTouch(),
    focusLock: prefs.focusLock,
  };
}

function bindChips(id, getValue, onPick) {
  const box = $(id);
  const render = () => {
    for (const b of box.querySelectorAll("button")) b.classList.toggle("on", b.dataset.value === String(getValue()));
  };
  box.addEventListener("click", (e) => {
    const b = e.target.closest("button");
    if (!b) return;
    onPick(b.dataset.value);
    render();
  });
  render();
  return render;
}

async function renderKeyboard() {
  const keys = await invoke("layout_keys");
  const box = $("keyboard");
  const rows = [["top", 24, 37, 1], ["middle", 12, 24, 0], ["bottom", 0, 12, -1]];
  keyEls = [];
  for (const [name, from, to, octave] of rows) {
    const row = document.createElement("div");
    row.className = `krow ${name}`;
    for (let i = from; i < to; i++) {
      const k = keys[i];
      const el = document.createElement("div");
      if (k.black) {
        el.className = "bkey";
        el.innerHTML = `<div class="cap"><span class="label"></span></div>`;
      } else {
        const dotCount = i === 36 ? 2 : Math.abs(octave);
        const dots = `<span class="dots">${"<i></i>".repeat(dotCount)}</span>`;
        const above = octave > 0 ? dots : `<span class="dots"></span>`;
        const below = octave < 0 ? dots : "";
        el.className = "wkey";
        el.innerHTML = `<div class="cap">${above}<span class="num">${DEGREE[i % 12]}</span>${below}<span class="sol">${SOLFEGE[i % 12]}</span></div><div class="tag"></div>`;
      }
      el.querySelector(".tag, .label").textContent = k.label;
      keyEls[i] = el;
      row.appendChild(el);
    }
    box.appendChild(row);
  }
}

function flashKeys(keys) {
  const now = performance.now();
  for (const k of keys) {
    const el = keyEls[k];
    if (!el) continue;
    el.classList.add("hit");
    clearTimeout(el._t);
    el._t = setTimeout(() => el.classList.remove("hit"), 120);
    if (now - (el._pop || 0) < 180) continue;
    el._pop = now;
    const pop = document.createElement("span");
    pop.className = "note-pop";
    pop.textContent = NOTE_CHARS[Math.floor(Math.random() * NOTE_CHARS.length)];
    pop.style.color = PASTELS[Math.floor(Math.random() * PASTELS.length)];
    pop.style.setProperty("--dx", `${Math.round(Math.random() * 28 - 14)}px`);
    el.appendChild(pop);
    setTimeout(() => pop.remove(), 900);
  }
}

function renderLibrary() {
  const q = $("search").value.trim().toLowerCase();
  const list = $("playlist");
  list.innerHTML = "";
  library.forEach((item, i) => {
    if (q && !item.name.toLowerCase().includes(q)) return;
    const li = document.createElement("li");
    li.className = i === current ? "active" : "";
    li.innerHTML = `<span class="song-badge"></span><span class="name"></span><button class="remove" title="Remover">✕</button>`;
    const badge = li.querySelector(".song-badge");
    badge.style.background = PASTELS[i % PASTELS.length];
    badge.textContent = NOTE_CHARS[i % NOTE_CHARS.length];
    li.querySelector(".name").textContent = item.name;
    li.onclick = () => selectSong(i);
    li.querySelector(".remove").onclick = (e) => {
      e.stopPropagation();
      removeSong(i);
    };
    list.appendChild(li);
  });
  $("libCount").textContent = library.length;
  $("emptyLib").hidden = library.length > 0;
}

async function addFiles(files) {
  const midis = [...files].filter((f) => /\.midi?$/i.test(f.name));
  if (!midis.length) return toast("Nenhum arquivo .mid encontrado 🥺");
  const firstNew = library.length;
  for (const f of midis) {
    const item = { name: f.name.replace(/\.midi?$/i, ""), bytes: new Uint8Array(await f.arrayBuffer()) };
    item.id = await db.add({ name: item.name, bytes: item.bytes });
    library.push(item);
  }
  renderLibrary();
  toast(midis.length === 1 ? "Música adicionada ♪" : `${midis.length} músicas adicionadas ♪`);
  if (current < 0) selectSong(firstNew);
}

async function removeSong(i) {
  const [item] = library.splice(i, 1);
  await db.remove(item.id);
  if (i === current) {
    await stop();
    current = -1;
    song = null;
    $("songTitle").textContent = "Escolha uma música ♪";
    renderParts();
    renderTranspose();
    updateProgress();
  } else if (i < current) {
    current--;
  }
  renderLibrary();
}

async function selectSong(i) {
  if (i < 0 || i >= library.length) return false;
  await invoke("stop_playback");
  try {
    song = await invoke("load_midi", { bytes: Array.from(library[i].bytes) });
  } catch (e) {
    toast(String(e));
    return false;
  }
  current = i;
  position = 0;
  setStatus("stopped");
  enabledParts = new Set(song.parts.map((p, idx) => (p.drums ? -1 : idx)).filter((x) => x >= 0));
  $("songTitle").textContent = library[i].name;
  renderParts();
  renderLibrary();
  await refreshAnalysis(true);
  updateProgress();
  return true;
}

function renderParts() {
  const box = $("partsList");
  box.innerHTML = "";
  if (!song) {
    box.innerHTML = `<p class="hint">Escolha uma música para ver os instrumentos dela.</p>`;
    $("partsCount").textContent = "";
    return;
  }
  $("partsCount").textContent = `· ${song.parts.length}`;
  song.parts.forEach((p, idx) => {
    const row = document.createElement("label");
    row.className = `part ${enabledParts.has(idx) ? "on" : ""}`;
    row.innerHTML = `<input type="checkbox"><span class="check">✓</span><span class="pname"></span><span class="pcount">${p.notes} notas</span>`;
    row.querySelector(".pname").textContent = p.name;
    const cb = row.querySelector("input");
    cb.checked = enabledParts.has(idx);
    cb.onchange = async () => {
      cb.checked ? enabledParts.add(idx) : enabledParts.delete(idx);
      row.classList.toggle("on", cb.checked);
      await refreshAnalysis(false);
      restartIfPlaying();
    };
    box.appendChild(row);
  });
}

async function refreshAnalysis(applyBest) {
  if (!song) return;
  const res = await invoke("analyze", { settings: settings() });
  fits = res.fits;
  if (applyBest) transpose = res.best;
  renderTranspose();
}

function renderTranspose() {
  $("transposeVal").textContent = transpose > 0 ? `+${transpose}` : `${transpose}`;
  const ratio = song ? fits[transpose + 24] : undefined;
  $("fitFill").style.width = ratio !== undefined ? `${ratio * 100}%` : "0";
  if (ratio === undefined) {
    $("fitLabel").textContent = "Carregue uma música para ver quantas notas cabem no piano.";
    return;
  }
  const pct = Math.round(ratio * 100);
  const mood = pct >= 95 ? "Perfeito! ✨" : pct >= 80 ? "Bem bom ♡" : "Algumas notas vão mudar de oitava.";
  $("fitLabel").textContent = `${pct}% das notas cabem no piano. ${mood}`;
}

function setStatus(s) {
  status = s;
  if (s !== "playing") away = false;
  if (s === "stopped" || s === "countdown") targetTitle = "";
  renderStatus();
}

function renderStatus() {
  const s = status;
  const waiting = s === "playing" && away;
  const labels = { stopped: "Dormindo", paused: "Pausado", countdown: "Se preparando...", playing: "Tocando ♪" };
  const chip = $("statusChip");
  chip.textContent = waiting ? "Esperando o jogo..." : labels[s];
  chip.className = `status ${waiting ? "waiting" : s}`;
  $("mascot").className = `mascot ${waiting || s === "countdown" ? "ready" : s === "playing" ? "play" : "sleep"}`;
  const active = s === "playing" || s === "countdown";
  $("playIcon").toggleAttribute("hidden", active);
  $("pauseIcon").toggleAttribute("hidden", !active);
  if (s !== "countdown") $("countdown-overlay").hidden = true;

  const target = $("targetLabel");
  const showTarget = prefs.focusLock && s === "playing" && (away || targetTitle);
  target.hidden = !showTarget;
  target.classList.toggle("away", waiting);
  if (!showTarget) return;
  if (waiting) {
    target.textContent = targetTitle ? `⏸ Volte para "${targetTitle}" para continuar` : "👆 Clique na janela do Heartopia para começar";
  } else {
    target.textContent = `🎮 Tocando em: ${targetTitle || "janela sem título"}`;
  }
}

function updateProgress() {
  const dur = song?.durationUs || 0;
  $("posLabel").textContent = fmt(position);
  $("durLabel").textContent = fmt(dur);
  $("fill").style.width = dur ? `${Math.min(100, (position / dur) * 100)}%` : "0";
}

async function start(countdown) {
  if (!song) {
    if (library.length && (await selectSong(Math.max(0, current)))) return start(countdown);
    return toast("Adicione uma música primeiro ♪");
  }
  if (!enabledParts.size) return toast("Ative pelo menos uma faixa 🎹");
  if (position >= song.durationUs) position = 0;
  setStatus(countdown > 0 ? "countdown" : "playing");
  await invoke("play", { settings: settings(), startUs: Math.floor(position), countdown });
}

async function pause() {
  await invoke("stop_playback");
  setStatus("paused");
}

async function stop() {
  await invoke("stop_playback");
  position = 0;
  setStatus("stopped");
  updateProgress();
}

async function toggle(fromHotkey) {
  if (status === "playing" || status === "countdown") return pause();
  return start(fromHotkey ? 0 : Number(prefs.countdown));
}

function restartIfPlaying() {
  if (status === "playing") start(0);
}

async function step(dir, fromHotkey) {
  if (!library.length) return;
  const wasPlaying = status === "playing" || status === "countdown";
  const next = (current + dir + library.length) % library.length;
  if ((await selectSong(next)) && wasPlaying) start(fromHotkey ? 0 : Number(prefs.countdown));
}

async function onEnded() {
  const mode = prefs.endMode;
  if (mode === "repeat") {
    position = 0;
    return start(0);
  }
  if ((mode === "next" || mode === "shuffle") && library.length > 1) {
    const next = mode === "shuffle"
      ? (current + 1 + Math.floor(Math.random() * (library.length - 1))) % library.length
      : current + 1;
    if (next < library.length && (await selectSong(next))) return start(0);
  }
  position = 0;
  setStatus("stopped");
  updateProgress();
}

function bindTouch() {
  const sliders = [...document.querySelectorAll("[data-touch]")];
  let renderMode;

  const render = () => {
    const touch = currentTouch();
    for (const s of sliders) {
      s.value = touch[s.dataset.touch];
      paintRange(s);
      document.querySelector(`[data-out="${s.dataset.touch}"]`).textContent = `${touch[s.dataset.touch]} ms`;
    }
    $("touchHint").textContent = TOUCH_HINTS[prefs.touchMode];
    $("touchSliders").classList.toggle("locked", prefs.touchMode !== "custom");
    $("resetTouch").hidden = HUMAN_LEVELS.includes(prefs.touchMode);
    renderMode();
  };

  renderMode = bindChips("touchMode", () => prefs.touchMode, (v) => {
    prefs.touchMode = v;
    savePrefs();
    render();
    restartIfPlaying();
  });

  for (const s of sliders) {
    s.addEventListener("input", () => {
      if (prefs.touchMode !== "custom") {
        prefs.customTouch = { ...currentTouch() };
        prefs.touchMode = "custom";
      }
      prefs.customTouch[s.dataset.touch] = Number(s.value);
      savePrefs();
      render();
    });
    s.addEventListener("change", restartIfPlaying);
  }

  $("resetTouch").onclick = () => {
    prefs.touchMode = "pro";
    savePrefs();
    render();
    restartIfPlaying();
    toast("De volta ao toque humanizado (Pro) 🌸");
  };

  render();
}

function bindMusic() {
  const speed = $("speed");
  let renderSpeedChips;
  const applySpeed = (v) => {
    prefs.speed = Number(v);
    speed.value = prefs.speed;
    paintRange(speed);
    $("speedVal").textContent = `${prefs.speed.toFixed(2)}×`;
    savePrefs();
    invoke("set_speed", { speed: prefs.speed });
    renderSpeedChips?.();
  };
  speed.oninput = () => applySpeed(speed.value);
  renderSpeedChips = bindChips("speedChips", () => prefs.speed, applySpeed);
  applySpeed(prefs.speed);

  const changeTranspose = (v) => {
    transpose = Math.max(-24, Math.min(24, v));
    renderTranspose();
    restartIfPlaying();
  };
  $("tDown").onclick = () => changeTranspose(transpose - 1);
  $("tUp").onclick = () => changeTranspose(transpose + 1);
  $("tAuto").onclick = async () => {
    await refreshAnalysis(true);
    restartIfPlaying();
  };

  bindChips("maxChord", () => prefs.maxChord, (v) => {
    prefs.maxChord = Number(v);
    savePrefs();
    restartIfPlaying();
  });

  const semitone = $("semitone");
  semitone.checked = prefs.semitone;
  semitone.onchange = async () => {
    prefs.semitone = semitone.checked;
    savePrefs();
    await refreshAnalysis(false);
    restartIfPlaying();
  };

  const cdRange = $("cdRange");
  const setCountdown = (v) => {
    prefs.countdown = Math.max(0, Math.min(30, Number(v)));
    cdRange.value = prefs.countdown;
    paintRange(cdRange);
    $("cdVal").textContent = prefs.countdown === 0 ? "na hora" : `${prefs.countdown} s`;
    savePrefs();
  };
  cdRange.oninput = () => setCountdown(cdRange.value);
  $("cdDown").onclick = () => setCountdown(prefs.countdown - 1);
  $("cdUp").onclick = () => setCountdown(prefs.countdown + 1);
  setCountdown(prefs.countdown);

  const focusLock = $("focusLock");
  focusLock.checked = prefs.focusLock;
  focusLock.onchange = () => {
    prefs.focusLock = focusLock.checked;
    savePrefs();
    renderStatus();
    restartIfPlaying();
  };
  bindChips("endMode", () => prefs.endMode, (v) => {
    prefs.endMode = v;
    savePrefs();
  });
}

function bindTransport() {
  $("playBtn").onclick = () => toggle(false);
  $("stopBtn").onclick = stop;
  $("nextBtn").onclick = () => step(1, false);
  $("prevBtn").onclick = () => step(-1, false);
  $("addBtn").onclick = () => $("fileInput").click();
  $("fileInput").onchange = (e) => {
    addFiles(e.target.files);
    e.target.value = "";
  };
  $("search").oninput = renderLibrary;
  $("bar").onclick = (e) => {
    if (!song) return;
    const rect = e.currentTarget.getBoundingClientRect();
    position = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width)) * song.durationUs;
    updateProgress();
    restartIfPlaying();
  };
}

function bindDrop() {
  let depth = 0;
  window.addEventListener("dragenter", (e) => {
    e.preventDefault();
    depth++;
    $("dropOverlay").hidden = false;
  });
  window.addEventListener("dragleave", () => {
    if (--depth <= 0) {
      depth = 0;
      $("dropOverlay").hidden = true;
    }
  });
  window.addEventListener("dragover", (e) => e.preventDefault());
  window.addEventListener("drop", (e) => {
    e.preventDefault();
    depth = 0;
    $("dropOverlay").hidden = true;
    addFiles(e.dataTransfer.files);
  });
}

async function bindEvents() {
  await listen("progress", (e) => {
    position = e.payload.positionUs;
    updateProgress();
    flashKeys(e.payload.keys);
  });
  await listen("countdown", (e) => {
    $("countdown-overlay").hidden = e.payload === 0;
    $("countdownNum").textContent = e.payload;
  });
  await listen("started", () => setStatus("playing"));
  await listen("focus", (e) => {
    away = !e.payload.active;
    if (e.payload.title) targetTitle = e.payload.title;
    renderStatus();
  });
  await listen("ended", onEnded);
  await listen("hotkey", (e) => {
    const actions = { toggle: () => toggle(true), stop, next: () => step(1, true), prev: () => step(-1, true) };
    actions[e.payload]?.();
  });
}

async function init() {
  bindTouch();
  bindMusic();
  bindTransport();
  bindDrop();
  await bindEvents();
  await renderKeyboard();
  $("adminWarn").hidden = await invoke("is_elevated");
  library = (await db.all()).map((s) => ({ id: s.id, name: s.name, bytes: new Uint8Array(s.bytes) }));
  renderLibrary();
  if (library.length) selectSong(0);
}

init();
