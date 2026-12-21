/* LiliKey — 狸哩磨砂玻璃悬浮键盘前端
 * Vanilla ES module: talks to Tauri through window.__TAURI__ (withGlobalTauri),
 * and still runs in a plain browser preview (DOM keyboard + clickable keycaps).
 */

/* =====================================================================
   Tauri bridge
   ===================================================================== */
const T = typeof window !== "undefined" ? window.__TAURI__ || null : null;
const isTauri = Boolean(T && T.core && T.core.invoke);
let appWindow = null;

function invoke(cmd, args) {
  if (!isTauri) return Promise.reject(new Error("not running in Tauri"));
  return T.core.invoke(cmd, args);
}

/* =====================================================================
   Constants: virtual keys, legends, layouts, accents
   ===================================================================== */
const VK = {
  Escape: 27,
  F1: 112, F2: 113, F3: 114, F4: 115, F5: 116, F6: 117,
  F7: 118, F8: 119, F9: 120, F10: 121, F11: 122, F12: 123,
  Backquote: 192, Minus: 189, Equal: 187, Backspace: 8,
  Tab: 9, BracketLeft: 219, BracketRight: 221, Backslash: 220,
  CapsLock: 20, Semicolon: 186, Quote: 222, Enter: 13,
  ShiftLeft: 160, ShiftRight: 161, Comma: 188, Period: 190, Slash: 191,
  ArrowUp: 38, ArrowDown: 40, ArrowLeft: 37, ArrowRight: 39,
  ControlLeft: 162, ControlRight: 163, AltLeft: 164, AltRight: 165,
  MetaLeft: 91, MetaRight: 92, ContextMenu: 93, Space: 32,
  Delete: 46, Fn: 0,
};
for (let i = 0; i < 26; i += 1) VK[`Key${String.fromCharCode(65 + i)}`] = 65 + i;
for (let d = 0; d <= 9; d += 1) VK[`Digit${d}`] = 48 + d;

const LEGENDS = {
  Escape: { label: "Esc", small: true },
  Backspace: { label: "⌫" },
  Tab: { label: "Tab", small: true },
  CapsLock: { label: "Caps", small: true },
  Enter: { label: "Enter", small: true },
  ShiftLeft: { label: "Shift", small: true },
  ShiftRight: { label: "Shift", small: true },
  ControlLeft: { label: "Ctrl", small: true },
  ControlRight: { label: "Ctrl", small: true },
  AltLeft: { label: "Alt", small: true },
  AltRight: { label: "Alt", small: true },
  MetaLeft: { label: "Win", small: true },
  MetaRight: { label: "Win", small: true },
  Fn: { label: "Fn", small: true },
  ContextMenu: { label: "Menu", small: true },
  Delete: { label: "Del", small: true },
  Space: { label: "LILIKEY", space: true },
  ArrowUp: { label: "↑" },
  ArrowDown: { label: "↓" },
  ArrowLeft: { label: "←" },
  ArrowRight: { label: "→" },
  Backquote: { top: "~", label: "`" },
  Minus: { top: "_", label: "-" },
  Equal: { top: "+", label: "=" },
  BracketLeft: { top: "{", label: "[" },
  BracketRight: { top: "}", label: "]" },
  Backslash: { top: "|", label: "\\" },
  Semicolon: { top: ":", label: ";" },
  Quote: { top: '"', label: "'" },
  Comma: { top: "<", label: "," },
  Period: { top: ">", label: "." },
  Slash: { top: "?", label: "/" },
};
const DIGIT_TOPS = { 1: "!", 2: "@", 3: "#", 4: "$", 5: "%", 6: "^", 7: "&", 8: "*", 9: "(", 0: ")" };
for (let d = 0; d <= 9; d += 1) LEGENDS[`Digit${d}`] = { top: DIGIT_TOPS[d], label: String(d) };

const GAP = (w) => ({ gap: w });

const LAYOUT_75 = [
  [
    ["Escape", 1], ["F1", 1], ["F2", 1], ["F3", 1], ["F4", 1], GAP(0.33),
    ["F5", 1], ["F6", 1], ["F7", 1], ["F8", 1], GAP(0.33),
    ["F9", 1], ["F10", 1], ["F11", 1], ["F12", 1], GAP(0.33), ["Delete", 1],
  ],
  [
    ["Backquote", 1], ["Digit1", 1], ["Digit2", 1], ["Digit3", 1], ["Digit4", 1], ["Digit5", 1],
    ["Digit6", 1], ["Digit7", 1], ["Digit8", 1], ["Digit9", 1], ["Digit0", 1],
    ["Minus", 1], ["Equal", 1], ["Backspace", 2],
  ],
  [
    ["Tab", 1.5], ["KeyQ", 1], ["KeyW", 1], ["KeyE", 1], ["KeyR", 1], ["KeyT", 1],
    ["KeyY", 1], ["KeyU", 1], ["KeyI", 1], ["KeyO", 1], ["KeyP", 1],
    ["BracketLeft", 1], ["BracketRight", 1], ["Backslash", 1.5],
  ],
  [
    ["CapsLock", 1.75], ["KeyA", 1], ["KeyS", 1], ["KeyD", 1], ["KeyF", 1], ["KeyG", 1],
    ["KeyH", 1], ["KeyJ", 1], ["KeyK", 1], ["KeyL", 1],
    ["Semicolon", 1], ["Quote", 1], ["Enter", 2.25],
  ],
  [
    ["ShiftLeft", 2.25], ["KeyZ", 1], ["KeyX", 1], ["KeyC", 1], ["KeyV", 1], ["KeyB", 1],
    ["KeyN", 1], ["KeyM", 1], ["Comma", 1], ["Period", 1], ["Slash", 1],
    ["ShiftRight", 1.75], ["ArrowUp", 1],
  ],
  [
    ["ControlLeft", 1.25], ["MetaLeft", 1.25], ["AltLeft", 1.25], ["Space", 5.75],
    ["AltRight", 1.25], ["ControlRight", 1.25],
    ["ArrowLeft", 1], ["ArrowDown", 1], ["ArrowRight", 1],
  ],
];

const LAYOUT_60 = [
  [
    ["Escape", 1], ["Digit1", 1], ["Digit2", 1], ["Digit3", 1], ["Digit4", 1], ["Digit5", 1],
    ["Digit6", 1], ["Digit7", 1], ["Digit8", 1], ["Digit9", 1], ["Digit0", 1],
    ["Minus", 1], ["Equal", 1], ["Backspace", 2],
  ],
  [
    ["Tab", 1.5], ["KeyQ", 1], ["KeyW", 1], ["KeyE", 1], ["KeyR", 1], ["KeyT", 1],
    ["KeyY", 1], ["KeyU", 1], ["KeyI", 1], ["KeyO", 1], ["KeyP", 1],
    ["BracketLeft", 1], ["BracketRight", 1], ["Backslash", 1.5],
  ],
  [
    ["CapsLock", 1.75], ["KeyA", 1], ["KeyS", 1], ["KeyD", 1], ["KeyF", 1], ["KeyG", 1],
    ["KeyH", 1], ["KeyJ", 1], ["KeyK", 1], ["KeyL", 1],
    ["Semicolon", 1], ["Quote", 1], ["Enter", 2.25],
  ],
  [
    ["ShiftLeft", 2.25], ["KeyZ", 1], ["KeyX", 1], ["KeyC", 1], ["KeyV", 1], ["KeyB", 1],
    ["KeyN", 1], ["KeyM", 1], ["Comma", 1], ["Period", 1], ["Slash", 1], ["ShiftRight", 2.75],
  ],
  [
    ["ControlLeft", 1.25], ["MetaLeft", 1.25], ["AltLeft", 1.25], ["Space", 6.25],
    ["AltRight", 1.25], ["Fn", 1.25], ["ContextMenu", 1.25], ["ControlRight", 1.25],
  ],
];

const LAYOUT_GAME = [
  [["Escape", 1], ["Digit1", 1], ["Digit2", 1], ["Digit3", 1], ["Digit4", 1], ["Digit5", 1]],
  [["Tab", 1.5], ["KeyQ", 1.125], ["KeyW", 1.125], ["KeyE", 1.125], ["KeyR", 1.125]],
  [["ShiftLeft", 1.5], ["KeyA", 0.9], ["KeyS", 0.9], ["KeyD", 0.9], ["KeyF", 0.9], ["KeyG", 0.9]],
  [["ControlLeft", 1.25], ["AltLeft", 1.25], ["Space", 3.5]],
];

const LAYOUTS = { "75": LAYOUT_75, "60": LAYOUT_60, game: LAYOUT_GAME };
const SKINS = ["full", "desk", "glass"];
const SOUNDS = ["off", "thock", "clicky", "tactile"];
const SOUND_NAMES = { off: "静音", thock: "麻将音", clicky: "青轴", tactile: "茶轴" };

const ACCENTS = {
  lili: { name: "狸紫", hex: "#9b72ff", rgb: "155, 114, 255" },
  eye: { name: "瞳紫", hex: "#b565ff", rgb: "181, 101, 255" },
  fin: { name: "鳍蓝", hex: "#5aa8ff", rgb: "90, 168, 255" },
  coral: { name: "珊瑚", hex: "#ff7d8f", rgb: "255, 125, 143" },
  mint: { name: "薄荷", hex: "#56e3bd", rgb: "86, 227, 189" },
};

const DEFAULTS = {
  mode: "75",
  skin: "full",
  accent: "lili",
  opacity: 100,
  scale: 100,
  sound: "thock",
  volume: 55,
  showKps: true,
};
const STORE_KEY = "lilikey.settings.v1";

const clamp = (n, lo, hi) => Math.max(lo, Math.min(hi, n));

/* =====================================================================
   DOM refs
   ===================================================================== */
const appEl = document.getElementById("app");
const chassisEl = document.getElementById("chassis");
const keyboardEl = document.getElementById("keyboard");
const kpsBadgeEl = document.getElementById("kps-badge");
const kpsValEl = document.getElementById("kps-val");
const keysValEl = document.getElementById("keys-val");
const toastEl = document.getElementById("toast");
const btnSoundEl = document.getElementById("btn-sound");
const btnLockEl = document.getElementById("btn-lock");
const btnPinEl = document.getElementById("btn-pin");
const btnSettingsEl = document.getElementById("btn-settings");
const modeSegEl = document.getElementById("mode-seg");
const segButtons = Array.from(modeSegEl.querySelectorAll("button"));
const skinChipsEl = document.getElementById("skin-chips");
const accentSwatchesEl = document.getElementById("accent-swatches");
const accentNameEl = document.getElementById("accent-name");
const soundChipsEl = document.getElementById("sound-chips");
const toggleChipsEl = document.getElementById("toggle-chips");
const opacityRange = document.getElementById("opacity-range");
const opacityVal = document.getElementById("opacity-val");
const scaleRange = document.getElementById("scale-range");
const scaleVal = document.getElementById("scale-val");
const volumeRange = document.getElementById("volume-range");
const volumeVal = document.getElementById("volume-val");

const mouseEls = {};
for (const el of document.querySelectorAll("[data-mouse]")) {
  mouseEls[el.dataset.mouse] = el;
}

/* =====================================================================
   State
   ===================================================================== */
let state = { ...DEFAULTS };
let appState = { clickThroughLocked: false, alwaysOnTop: true, autostart: false, scale: 1 };

let held = new Map(); // vk -> { code, els: Element[], at: number }
let keyByCode = new Map();
let keyByVk = new Map();
let totalKeys = 0;
let keyTimes = [];
let countersDirty = false;
let pulseTimer = 0;
let toastTimer = 0;
let wheelTimer = 0;

/* =====================================================================
   Mechanical switch sound synth (Web Audio API, zero assets)
   ===================================================================== */
const Sound = {
  ctx: null,
  master: null,
  noiseBuf: null,
  ensure() {
    if (!this.ctx) {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return null;
      this.ctx = new AC();
      this.master = this.ctx.createGain();
      this.master.gain.value = 0;
      this.master.connect(this.ctx.destination);
      const len = Math.floor(this.ctx.sampleRate * 0.25);
      const buf = this.ctx.createBuffer(1, len, this.ctx.sampleRate);
      const data = buf.getChannelData(0);
      for (let i = 0; i < len; i += 1) data[i] = Math.random() * 2 - 1;
      this.noiseBuf = buf;
      this.updateVolume();
    }
    if (this.ctx.state === "suspended") this.ctx.resume().catch(() => {});
    return this.ctx;
  },
  updateVolume() {
    if (!this.ctx || !this.master) return;
    const vol = clamp(Number(state.volume) || 0, 0, 100) / 100;
    const target = state.sound === "off" ? 0 : Math.pow(vol, 1.35) * 0.6;
    const t = this.ctx.currentTime;
    this.master.gain.cancelScheduledValues(t);
    this.master.gain.setTargetAtTime(target, t, 0.02);
  },
  tone(t, type, f0, f1, dur, peak) {
    const ctx = this.ctx;
    const osc = ctx.createOscillator();
    const g = ctx.createGain();
    osc.type = type;
    osc.frequency.setValueAtTime(Math.max(20, f0), t);
    osc.frequency.exponentialRampToValueAtTime(Math.max(20, f1), t + dur);
    g.gain.setValueAtTime(Math.max(0.0001, peak), t);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    osc.connect(g);
    g.connect(this.master);
    osc.start(t);
    osc.stop(t + dur + 0.02);
  },
  noise(t, filterType, freq, q, dur, peak) {
    const ctx = this.ctx;
    const src = ctx.createBufferSource();
    src.buffer = this.noiseBuf;
    const filter = ctx.createBiquadFilter();
    filter.type = filterType;
    filter.frequency.value = freq;
    filter.Q.value = q;
    const g = ctx.createGain();
    g.gain.setValueAtTime(Math.max(0.0001, peak), t);
    g.gain.exponentialRampToValueAtTime(0.0001, t + dur);
    src.connect(filter);
    filter.connect(g);
    g.connect(this.master);
    src.start(t, Math.random() * 0.1, dur + 0.02);
  },
  play(kind, seed = 0) {
    if (state.sound === "off" || state.volume <= 0) return;
    const ctx = this.ensure();
    if (!ctx) return;
    const jitter = 0.93 + Math.abs(Math.sin((seed + 1) * 12.9898)) % 1 * 0.14;
    const t = ctx.currentTime + 0.001;
    const isRelease = kind === "release";

    if (state.sound === "thock") {
      // 麻将音: deep, marbly "thock"
      if (isRelease) {
        this.noise(t, "bandpass", 1500 * jitter, 1.0, 0.02, 0.1);
        return;
      }
      this.tone(t, "sine", 430 * jitter, 138, 0.085, 0.55);
      this.tone(t, "triangle", 190 * jitter, 84, 0.11, 0.3);
      this.noise(t, "bandpass", 820 * jitter, 0.9, 0.045, 0.48);
      this.noise(t, "bandpass", 3900 * jitter, 1.2, 0.012, 0.1);
    } else if (state.sound === "clicky") {
      // 青轴: sharp high click + bottom-out clack
      if (isRelease) {
        this.noise(t, "highpass", 3500 * jitter, 0.8, 0.011, 0.28);
        this.tone(t, "square", 2900 * jitter, 1400, 0.008, 0.045);
        return;
      }
      this.noise(t, "highpass", 3100 * jitter, 0.7, 0.015, 0.5);
      this.tone(t, "square", 2500 * jitter, 1200, 0.012, 0.09);
      this.tone(t, "sine", 260 * jitter, 118, 0.05, 0.34);
      this.noise(t, "bandpass", 1500 * jitter, 1.0, 0.024, 0.16);
    } else if (state.sound === "tactile") {
      // 茶轴: soft bump + rounded bottom-out
      if (isRelease) {
        this.noise(t, "bandpass", 1800 * jitter, 1.4, 0.012, 0.14);
        this.tone(t, "sine", 185 * jitter, 118, 0.03, 0.13);
        return;
      }
      this.noise(t, "bandpass", 2050 * jitter, 2.2, 0.014, 0.36);
      this.tone(t, "triangle", 1300 * jitter, 500, 0.014, 0.07);
      this.tone(t, "sine", 205 * jitter, 112, 0.06, 0.42);
      this.noise(t, "bandpass", 720 * jitter, 1.0, 0.032, 0.2);
    }
  },
};

/* =====================================================================
   Keyboard rendering
   ===================================================================== */
function defaultLabel(code) {
  if (code.startsWith("Key")) return code.slice(3);
  if (/^F\d+$/.test(code)) return code;
  return "";
}

function makeKey(code, w) {
  const meta = LEGENDS[code] || {};
  const el = document.createElement("div");
  const isFn = /^F\d+$/.test(code);
  const small = meta.small === true || (meta.small === undefined && isFn);
  el.className = "key" + (small ? " k-small" : "") + (meta.space ? " k-space" : "");
  el.style.flex = `${w} 1 0px`;
  el.dataset.code = code;
  el.dataset.vk = String(VK[code] ?? 0);
  if (meta.top) {
    const top = document.createElement("span");
    top.className = "cap-top";
    top.textContent = meta.top;
    el.appendChild(top);
  }
  const label = meta.label !== undefined ? meta.label : defaultLabel(code);
  if (label) {
    const lab = document.createElement("span");
    lab.className = "cap-label";
    lab.textContent = label;
    el.appendChild(lab);
  }
  return el;
}

function pushIndex(map, key, el) {
  if (!key) return;
  const list = map.get(key);
  if (list) list.push(el);
  else map.set(key, [el]);
}

function findKeyEls(code, vk) {
  const byCode = keyByCode.get(code);
  if (byCode && byCode.length) return byCode;
  const byVk = vk > 0 ? keyByVk.get(String(vk)) : null;
  return byVk || [];
}

function buildKeyboard() {
  const layout = LAYOUTS[state.mode] || LAYOUT_75;
  keyboardEl.textContent = "";
  keyByCode = new Map();
  keyByVk = new Map();

  for (const row of layout) {
    const rowEl = document.createElement("div");
    rowEl.className = "krow";
    for (const item of row) {
      if (item && item.gap) {
        const sp = document.createElement("div");
        sp.className = "kspacer";
        sp.style.flex = `${item.gap} 1 0px`;
        rowEl.appendChild(sp);
        continue;
      }
      const [code, w] = item;
      const el = makeKey(code, w);
      rowEl.appendChild(el);
      pushIndex(keyByCode, code, el);
      pushIndex(keyByVk, el.dataset.vk, el);
    }
    keyboardEl.appendChild(rowEl);
  }

  // keep currently held keys lit after a layout switch
  for (const [vk, cur] of held) {
    cur.els = findKeyEls(cur.code, vk);
    for (const el of cur.els) el.classList.add("pressed");
  }

  if (!isTauri) attachPreviewKeyHandlers();
}

function spawnRipple(el) {
  const old = el.querySelector(".ripple");
  if (old) old.remove();
  const r = document.createElement("span");
  r.className = "ripple";
  el.appendChild(r);
  window.setTimeout(() => r.remove(), 460);
}

function pulseChassis() {
  chassisEl.classList.add("typing");
  window.clearTimeout(pulseTimer);
  pulseTimer = window.setTimeout(() => chassisEl.classList.remove("typing"), 260);
}

/* =====================================================================
   Real-time key events
   ===================================================================== */
function handleKeyEvent(ev) {
  if (!ev || typeof ev !== "object") return;
  const code = typeof ev.code === "string" && ev.code ? ev.code : "Unidentified";
  const vk = Number(ev.vk) || 0;
  const pressed = Boolean(ev.pressed);
  const now = performance.now();

  if (pressed) {
    const existing = held.get(vk);
    if (existing) {
      existing.at = now; // auto-repeat, keep the key lit without double counting
      return;
    }
    const els = findKeyEls(code, vk);
    held.set(vk, { code, els, at: now });
    totalKeys += 1;
    keyTimes.push(now);
    countersDirty = true;
    for (const el of els) {
      el.classList.add("pressed");
      spawnRipple(el);
    }
    Sound.play("press", vk || code.length);
    pulseChassis();
  } else {
    const cur = held.get(vk);
    if (!cur) return;
    held.delete(vk);
    for (const el of cur.els) el.classList.remove("pressed");
    Sound.play("release", vk || code.length);
  }
}

function handleMouseEvent(ev) {
  if (!ev || typeof ev !== "object") return;
  const button = ev.button;
  const el = mouseEls[button];
  if (!el) return;

  if (button === "wheel") {
    const delta = Number(ev.delta) || 0;
    const up = delta >= 0;
    el.classList.remove("spin", "spin-up", "spin-down");
    // restart the animation cleanly
    void el.offsetWidth;
    el.classList.add("spin", up ? "spin-up" : "spin-down");
    window.clearTimeout(wheelTimer);
    wheelTimer = window.setTimeout(() => el.classList.remove("spin", "spin-up", "spin-down"), 150);
    Sound.play("press", 300 + Math.abs(delta));
    pulseChassis();
    return;
  }

  const active = Boolean(ev.pressed);
  el.classList.toggle("active", active);
  if (active) {
    Sound.play("press", 200 + String(button).length * 7);
    pulseChassis();
  } else {
    Sound.play("release", 200 + String(button).length * 7);
  }
}

function tick() {
  const now = performance.now();
  for (const [vk, cur] of held) {
    if (now - cur.at > 6500) {
      held.delete(vk);
      for (const el of cur.els) el.classList.remove("pressed");
    }
  }
  if (!state.showKps) return;
  while (keyTimes.length && now - keyTimes[0] > 1000) keyTimes.shift();
  const kps = keyTimes.length;
  if (kpsValEl.textContent !== String(kps)) kpsValEl.textContent = String(kps);
  if (countersDirty) {
    keysValEl.textContent = String(totalKeys);
    countersDirty = false;
  }
}

/* =====================================================================
   Settings application
   ===================================================================== */
function showToast(msg) {
  toastEl.textContent = msg;
  toastEl.classList.add("show");
  window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => toastEl.classList.remove("show"), 2200);
}

function applyAccent(id) {
  const accent = ACCENTS[id] || ACCENTS.lili;
  const root = document.documentElement;
  root.style.setProperty("--accent", accent.hex);
  root.style.setProperty("--accent-rgb", accent.rgb);
  accentNameEl.textContent = accent.name;
}

function setToggleChip(name, on) {
  const chip = toggleChipsEl.querySelector(`[data-toggle="${name}"]`);
  if (chip) chip.classList.toggle("on", Boolean(on));
}

function fitView() {
  const s = Math.min(window.innerWidth / 820, window.innerHeight / 320);
  document.documentElement.style.setProperty("--view-scale", String(s > 0 ? s : 1));
}

function applyOpacity() {
  document.documentElement.style.setProperty("--skin-opacity", String(state.opacity / 100));
}

function applyScale(push) {
  const pct = clamp(Number(state.scale) || 100, 60, 140);
  scaleRange.value = String(pct);
  scaleVal.textContent = `${pct}%`;
  if (push) invoke("set_window_scale", { scale: pct / 100 }).catch(() => {});
}

function syncPanel() {
  for (const b of skinChipsEl.querySelectorAll(".chip")) b.classList.toggle("on", b.dataset.skin === state.skin);
  for (const b of accentSwatchesEl.querySelectorAll(".swatch")) b.classList.toggle("on", b.dataset.accent === state.accent);
  for (const b of soundChipsEl.querySelectorAll(".chip")) b.classList.toggle("on", b.dataset.sound === state.sound);
  opacityRange.value = String(state.opacity);
  opacityVal.textContent = `${state.opacity}%`;
  scaleRange.value = String(state.scale);
  scaleVal.textContent = `${state.scale}%`;
  volumeRange.value = String(state.volume);
  volumeVal.textContent = `${state.volume}%`;
  btnSoundEl.classList.toggle("on", state.sound !== "off");
  btnLockEl.classList.toggle("on", appState.clickThroughLocked);
  btnPinEl.classList.toggle("on", appState.alwaysOnTop);
  setToggleChip("showKps", state.showKps);
  setToggleChip("lock", appState.clickThroughLocked);
  setToggleChip("pin", appState.alwaysOnTop);
  setToggleChip("autostart", appState.autostart);
}

function saveSettings() {
  try {
    localStorage.setItem(STORE_KEY, JSON.stringify(state));
  } catch (_) {
    /* storage unavailable */
  }
}

function loadSettings() {
  const next = { ...DEFAULTS };
  try {
    const raw = localStorage.getItem(STORE_KEY);
    if (!raw) return next;
    const parsed = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object") return next;
    for (const key of Object.keys(DEFAULTS)) {
      if (Object.prototype.hasOwnProperty.call(parsed, key)) next[key] = parsed[key];
    }
  } catch (_) {
    return { ...DEFAULTS };
  }
  if (!LAYOUTS[next.mode]) next.mode = DEFAULTS.mode;
  if (!SKINS.includes(next.skin)) next.skin = DEFAULTS.skin;
  if (!ACCENTS[next.accent]) next.accent = DEFAULTS.accent;
  if (!SOUNDS.includes(next.sound)) next.sound = DEFAULTS.sound;
  next.opacity = clamp(Number.isFinite(Number(next.opacity)) ? Number(next.opacity) : DEFAULTS.opacity, 30, 100);
  next.scale = clamp(Number.isFinite(Number(next.scale)) ? Number(next.scale) : DEFAULTS.scale, 60, 140);
  next.volume = clamp(Number.isFinite(Number(next.volume)) ? Number(next.volume) : DEFAULTS.volume, 0, 100);
  next.showKps = next.showKps !== false;
  return next;
}

function applyMode(mode) {
  if (!LAYOUTS[mode]) return;
  state.mode = mode;
  appEl.dataset.mode = mode;
  for (const b of segButtons) b.classList.toggle("on", b.dataset.mode === mode);
  buildKeyboard();
}

function setMode(mode) {
  if (!LAYOUTS[mode] || state.mode === mode) return;
  applyMode(mode);
  saveSettings();
}

function setSkin(skin) {
  if (!SKINS.includes(skin)) return;
  state.skin = skin;
  appEl.dataset.skin = skin;
  syncPanel();
  saveSettings();
}

function setAccent(id) {
  if (!ACCENTS[id]) return;
  state.accent = id;
  applyAccent(id);
  syncPanel();
  saveSettings();
}

function setSound(mode) {
  if (!SOUNDS.includes(mode)) return;
  state.sound = mode;
  appEl.dataset.sound = mode;
  btnSoundEl.classList.toggle("on", mode !== "off");
  Sound.updateVolume();
  if (mode !== "off") Sound.ensure();
  syncPanel();
  saveSettings();
}

function cycleSound() {
  const order = SOUNDS; // ["off", "thock", "clicky", "tactile"]
  const i = order.indexOf(state.sound);
  const next = order[(i + 1) % order.length];
  setSound(next);
  showToast(`音效：${SOUND_NAMES[next]}`);
}

/* =====================================================================
   Tauri app state (lock / pin / autostart)
   ===================================================================== */
function applyAppState(snap) {
  if (!snap || typeof snap !== "object") return;
  const prevLocked = appState.clickThroughLocked;
  appState = {
    clickThroughLocked: Boolean(snap.clickThroughLocked ?? appState.clickThroughLocked),
    alwaysOnTop: Boolean(snap.alwaysOnTop ?? appState.alwaysOnTop),
    autostart: Boolean(snap.autostart ?? appState.autostart),
    scale: Number(snap.scale) || appState.scale,
  };
  btnLockEl.classList.toggle("on", appState.clickThroughLocked);
  btnPinEl.classList.toggle("on", appState.alwaysOnTop);
  setToggleChip("lock", appState.clickThroughLocked);
  setToggleChip("pin", appState.alwaysOnTop);
  setToggleChip("autostart", appState.autostart);
  if (prevLocked && !appState.clickThroughLocked) {
    showToast("已解锁穿透 · 可以点击键盘了");
  }
}

async function toggleLock() {
  const target = !appState.clickThroughLocked;
  if (target) showToast("已锁定穿透 · Ctrl+Alt+L 或托盘图标解锁");
  if (!isTauri) {
    appState.clickThroughLocked = target;
    syncPanel();
    return;
  }
  try {
    const snap = await invoke("set_ignore_cursor_events", { ignore: target });
    applyAppState(snap);
  } catch (err) {
    console.warn("[lilikey] set_ignore_cursor_events failed", err);
  }
}

async function togglePin() {
  const target = !appState.alwaysOnTop;
  if (!isTauri) {
    appState.alwaysOnTop = target;
    syncPanel();
    return;
  }
  try {
    const snap = await invoke("set_always_on_top", { top: target });
    applyAppState(snap);
  } catch (err) {
    console.warn("[lilikey] set_always_on_top failed", err);
  }
}

async function toggleAutostart() {
  if (!isTauri) return;
  try {
    const snap = await invoke("toggle_autostart");
    applyAppState(snap);
    showToast(`开机自启：${snap && snap.autostart ? "已开启" : "已关闭"}`);
  } catch (err) {
    console.warn("[lilikey] toggle_autostart failed", err);
  }
}

/* =====================================================================
   Static interactions (bar, panel, drag)
   ===================================================================== */
function bindUi() {
  modeSegEl.addEventListener("click", (e) => {
    const btn = e.target.closest("button[data-mode]");
    if (btn) setMode(btn.dataset.mode);
  });

  skinChipsEl.addEventListener("click", (e) => {
    const btn = e.target.closest("button[data-skin]");
    if (btn) setSkin(btn.dataset.skin);
  });

  accentSwatchesEl.addEventListener("click", (e) => {
    const btn = e.target.closest("button[data-accent]");
    if (btn) setAccent(btn.dataset.accent);
  });

  soundChipsEl.addEventListener("click", (e) => {
    const btn = e.target.closest("button[data-sound]");
    if (btn) setSound(btn.dataset.sound);
  });

  toggleChipsEl.addEventListener("click", (e) => {
    const btn = e.target.closest("button[data-toggle]");
    if (!btn) return;
    const name = btn.dataset.toggle;
    if (name === "showKps") {
      state.showKps = !state.showKps;
      kpsBadgeEl.classList.toggle("hidden", !state.showKps);
      if (state.showKps) {
        countersDirty = true;
        tick();
      }
      syncPanel();
      saveSettings();
    } else if (name === "lock") {
      toggleLock();
    } else if (name === "pin") {
      togglePin();
    } else if (name === "autostart") {
      toggleAutostart();
    }
  });

  opacityRange.addEventListener("input", () => {
    state.opacity = clamp(Number(opacityRange.value) || DEFAULTS.opacity, 30, 100);
    opacityVal.textContent = `${state.opacity}%`;
    applyOpacity();
    saveSettings();
  });

  scaleRange.addEventListener("input", () => {
    state.scale = clamp(Number(scaleRange.value) || DEFAULTS.scale, 60, 140);
    scaleVal.textContent = `${state.scale}%`;
    applyScale(true);
    saveSettings();
  });

  volumeRange.addEventListener("input", () => {
    state.volume = clamp(Number(volumeRange.value) || 0, 0, 100);
    volumeVal.textContent = `${state.volume}%`;
    Sound.updateVolume();
    if (state.sound !== "off" && state.volume > 0) {
      Sound.ensure();
      Sound.play("press", 40);
    }
    saveSettings();
  });

  btnSoundEl.addEventListener("click", cycleSound);
  btnLockEl.addEventListener("click", toggleLock);
  btnPinEl.addEventListener("click", togglePin);
  btnSettingsEl.addEventListener("click", (e) => {
    e.stopPropagation();
    appEl.classList.toggle("panel-open");
  });

  // dragging the frameless window + closing the settings popover
  appEl.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    const inPanel = e.target.closest("#panel");
    const inSettingsBtn = e.target.closest("#btn-settings");
    if (appEl.classList.contains("panel-open") && !inPanel && !inSettingsBtn) {
      appEl.classList.remove("panel-open");
    }
    if (e.target.closest("button, input, #panel, .key, .mouse-body, .m-side, .m-wheel")) return;
    if (!e.target.closest("[data-drag]")) return;
    if (appState.clickThroughLocked) return;
    if (!appWindow) return;
    document.body.classList.add("dragging");
    Promise.resolve(appWindow.startDragging())
      .catch((err) => console.warn("[lilikey] startDragging failed", err))
      .finally(() => document.body.classList.remove("dragging"));
  });

  window.addEventListener("contextmenu", (e) => e.preventDefault());
  window.addEventListener("resize", fitView);
  window.addEventListener("pointerdown", () => {
    if (state.sound !== "off") Sound.ensure();
  });
}

/* =====================================================================
   Browser preview fallback (no Tauri shell)
   ===================================================================== */
function attachPreviewKeyHandlers() {
  for (const el of keyboardEl.querySelectorAll(".key")) {
    const code = el.dataset.code;
    const vk = Number(el.dataset.vk);
    const down = (e) => {
      e.preventDefault();
      handleKeyEvent({ code, vk, pressed: true });
    };
    const up = () => handleKeyEvent({ code, vk, pressed: false });
    el.addEventListener("pointerdown", down);
    el.addEventListener("pointerup", up);
    el.addEventListener("pointerleave", up);
    el.addEventListener("pointercancel", up);
  }
}

function attachPreviewMouseHandlers() {
  for (const [button, el] of Object.entries(mouseEls)) {
    if (button === "wheel") {
      el.addEventListener(
        "wheel",
        (e) => {
          e.preventDefault();
          handleMouseEvent({ button: "wheel", pressed: true, delta: -e.deltaY });
        },
        { passive: false }
      );
      el.addEventListener("click", () => handleMouseEvent({ button: "wheel", pressed: true, delta: 120 }));
      continue;
    }
    el.addEventListener("pointerdown", (e) => {
      e.stopPropagation();
      handleMouseEvent({ button, pressed: true, delta: 0 });
    });
    el.addEventListener("pointerup", () => handleMouseEvent({ button, pressed: false, delta: 0 }));
    el.addEventListener("pointerleave", () => handleMouseEvent({ button, pressed: false, delta: 0 }));
  }
}

function initPreviewFallback() {
  window.addEventListener("keydown", (e) => {
    if (e.repeat) return;
    handleKeyEvent({ code: e.code, vk: VK[e.code] ?? 0, pressed: true });
  });
  window.addEventListener("keyup", (e) => {
    handleKeyEvent({ code: e.code, vk: VK[e.code] ?? 0, pressed: false });
  });
  window.addEventListener("blur", () => {
    for (const cur of held.values()) for (const el of cur.els) el.classList.remove("pressed");
    held.clear();
  });
  attachPreviewMouseHandlers();
}

/* =====================================================================
   Tauri boot
   ===================================================================== */
async function initTauri() {
  appWindow = T.window.getCurrentWindow();
  await T.event.listen("key-event", (ev) => handleKeyEvent(ev.payload || {}));
  await T.event.listen("mouse-event", (ev) => handleMouseEvent(ev.payload || {}));
  await T.event.listen("app-state", (ev) => applyAppState(ev.payload || {}));
  try {
    const snap = await T.core.invoke("get_app_state");
    applyAppState(snap);
  } catch (err) {
    console.warn("[lilikey] get_app_state failed", err);
  }
  try {
    await T.core.invoke("set_window_scale", { scale: state.scale / 100 });
  } catch (err) {
    console.warn("[lilikey] set_window_scale failed", err);
  }
}

/* =====================================================================
   Boot
   ===================================================================== */
function boot() {
  state = loadSettings();
  fitView();
  appEl.dataset.skin = state.skin;
  appEl.dataset.sound = state.sound;
  applyAccent(state.accent);
  applyOpacity();
  applyMode(state.mode);
  applyScale(false);
  kpsBadgeEl.classList.toggle("hidden", !state.showKps);
  syncPanel();
  bindUi();

  if (isTauri) {
    initTauri().catch((err) => console.error("[lilikey] Tauri init failed", err));
  } else {
    initPreviewFallback();
  }

  window.setInterval(tick, 120);
}

boot();
