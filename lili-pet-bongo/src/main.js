import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";

import idleUrl from "./assets/idle.png";
import leftUrl from "./assets/left.png";
import rightUrl from "./assets/right.png";
import bothUrl from "./assets/both.png";

const SPRITES = { idle: idleUrl, left: leftUrl, right: rightUrl, both: bothUrl };
const POSES = ["idle", "left", "right", "both"];

const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
const appWindow = isTauri ? getCurrentWindow() : null;

// ---------------------------------------------------------------- DOM
const stage = document.getElementById("stage");
const pet = document.getElementById("pet");
const counterEl = document.getElementById("counter");
const keyCountEl = document.getElementById("key-count");
const wpmEl = document.getElementById("wpm");
const sprites = {};

for (const pose of POSES) {
  const img = pet.querySelector(`[data-pose="${pose}"]`);
  img.src = SPRITES[pose];
  img.decoding = "async";
  // decode eagerly so switching is instant and never flashes
  if (img.decode) img.decode().catch(() => {});
  sprites[pose] = img;
}

// ---------------------------------------------------------------- state
/** vk -> { side, t } while the key is held down */
const pressed = new Map();
let currentPose = null; // set to "idle" on boot so the first setPose() applies the class
let showCounter = true;

let totalKeys = 0;
/** timestamps (ms) of key presses within the last 10 s (for WPM) */
const keyTimes = [];
const WPM_WINDOW_MS = 10_000;
let lastBounceAt = 0;
let countersDirty = true;

// ---------------------------------------------------------------- pose logic
function computePose() {
  let hasLeft = false;
  let hasRight = false;
  let hasBoth = false;
  for (const { side } of pressed.values()) {
    if (side === "both") hasBoth = true;
    else if (side === "left") hasLeft = true;
    else if (side === "right") hasRight = true;
  }
  if (hasBoth || (hasLeft && hasRight)) return "both";
  if (hasLeft) return "left";
  if (hasRight) return "right";
  return "idle";
}

function setPose(pose) {
  if (pose === currentPose) return;
  currentPose = pose;
  for (const name of POSES) {
    sprites[name].classList.toggle("active", name === pose);
  }
}

function bounce(now) {
  // keep rapid typing smooth: retrigger at most every ~45 ms
  if (now - lastBounceAt < 45) return;
  lastBounceAt = now;
  pet.classList.remove("bounce");
  // force reflow so the animation restarts cleanly
  void pet.offsetWidth;
  pet.classList.add("bounce");
}

pet.addEventListener("animationend", (e) => {
  if (e.target === pet) pet.classList.remove("bounce");
});

// ---------------------------------------------------------------- key handling
function handleKey(side, vk, down) {
  const now = performance.now();
  if (down) {
    const isNewPress = !pressed.has(vk);
    pressed.set(vk, { side, t: now });
    if (isNewPress) {
      totalKeys += 1;
      keyTimes.push(now);
      countersDirty = true;
    }
    bounce(now);
  } else {
    pressed.delete(vk);
  }
  setPose(computePose());
}

/** Keys that were held but whose key-up we never saw (e.g. hook started late). */
function sweepStaleKeys() {
  const now = performance.now();
  let changed = false;
  for (const [vk, info] of pressed) {
    if (now - info.t > 6000) {
      pressed.delete(vk);
      changed = true;
    }
  }
  if (changed) setPose(computePose());
}

// ---------------------------------------------------------------- counter / WPM
function refreshCounter() {
  const now = performance.now();
  while (keyTimes.length && now - keyTimes[0] > WPM_WINDOW_MS) keyTimes.shift();
  const wpm = keyTimes.length ? Math.round((keyTimes.length / 5) * (60_000 / WPM_WINDOW_MS)) : 0;
  keyCountEl.textContent = String(totalKeys);
  wpmEl.textContent = String(wpm);
  countersDirty = false;
}

setInterval(() => {
  sweepStaleKeys();
  // keep WPM rolling down to zero even without new keystrokes
  if (showCounter) refreshCounter();
}, 250);

function setCounterVisible(visible) {
  showCounter = Boolean(visible);
  counterEl.classList.toggle("hidden", !showCounter);
  if (showCounter) refreshCounter();
}

function setOpacity(opacity) {
  const v = Math.max(0.2, Math.min(1, Number(opacity) || 1));
  document.documentElement.style.setProperty("--pet-opacity", String(v));
}

function updateUiScale() {
  // pill scales with window size (base window is 480px wide = 100%)
  const s = window.innerWidth / 480;
  document.documentElement.style.setProperty("--ui-scale", String(s || 1));
}
window.addEventListener("resize", updateUiScale);
updateUiScale();

// ---------------------------------------------------------------- dragging
let dragging = false;
stage.addEventListener("pointerdown", async (e) => {
  if (e.button !== 0) return;
  if (!appWindow) return;
  dragging = true;
  document.body.classList.add("dragging");
  try {
    await appWindow.startDragging();
  } catch (err) {
    console.warn("startDragging failed", err);
  }
});
window.addEventListener("pointerup", () => {
  dragging = false;
  document.body.classList.remove("dragging");
});
window.addEventListener("contextmenu", (e) => e.preventDefault());

// ---------------------------------------------------------------- Tauri wiring
async function initTauri() {
  await listen("key-event", (event) => {
    const { side, vk, down } = event.payload || {};
    if (typeof vk !== "number" || (side !== "left" && side !== "right" && side !== "both")) return;
    handleKey(side, vk, Boolean(down));
  });

  await listen("opacity-change", (event) => {
    setOpacity(event.payload?.opacity);
  });

  await listen("counter-toggle", (event) => {
    setCounterVisible(event.payload?.show);
  });

  try {
    const settings = await invoke("get_settings");
    if (settings) {
      setOpacity(settings.opacity);
      setCounterVisible(settings.show_counter);
    }
  } catch (err) {
    console.warn("get_settings failed", err);
    setCounterVisible(true);
  }
}

// ---------------------------------------------------------------- browser preview fallback
// When opened in a normal browser (npm run dev without the shell) we simulate the hook
// from DOM keyboard events so the sprites can still be previewed.
const CODE_LEFT = new Set([
  "KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "KeyA", "KeyS", "KeyD", "KeyF", "KeyG",
  "KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5",
  "Tab", "CapsLock", "Backquote", "ShiftLeft", "ControlLeft", "AltLeft", "MetaLeft",
]);
const CODE_RIGHT = new Set([
  "KeyY", "KeyU", "KeyI", "KeyO", "KeyP", "KeyH", "KeyJ", "KeyK", "KeyL", "KeyN", "KeyM",
  "Digit6", "Digit7", "Digit8", "Digit9", "Digit0", "Minus", "Equal", "BracketLeft",
  "BracketRight", "Backslash", "Semicolon", "Quote", "Comma", "Period", "Slash",
  "Backspace", "Enter", "ShiftRight", "ControlRight", "AltRight", "MetaRight",
]);
function sideFromCode(code) {
  if (!code) return "both";
  if (code === "Space" || code === "Enter" || code === "Backspace" || code === "Escape" ||
      code.startsWith("Arrow") || /^F\d+$/.test(code)) return "both";
  if (CODE_LEFT.has(code)) return "left";
  if (CODE_RIGHT.has(code)) return "right";
  return "both";
}
function vkFromCode(code) {
  // simple stable hash so each key gets its own vk slot in preview mode
  let h = 0;
  for (let i = 0; i < code.length; i++) h = (h * 31 + code.charCodeAt(i)) >>> 0;
  return h % 200 + 1;
}

function initPreviewFallback() {
  setCounterVisible(true);
  window.addEventListener("keydown", (e) => {
    if (e.repeat) {
      // refresh hold timestamp only
      const vk = vkFromCode(e.code);
      const cur = pressed.get(vk);
      if (cur) cur.t = performance.now();
      return;
    }
    handleKey(sideFromCode(e.code), vkFromCode(e.code), true);
  });
  window.addEventListener("keyup", (e) => {
    handleKey(sideFromCode(e.code), vkFromCode(e.code), false);
  });
  window.addEventListener("blur", () => {
    pressed.clear();
    setPose("idle");
  });
}

// ---------------------------------------------------------------- boot
setPose("idle");
updateUiScale();

if (isTauri) {
  initTauri().catch((err) => console.error("Tauri init failed", err));
} else {
  initPreviewFallback();
}
