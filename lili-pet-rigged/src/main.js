/* Lili Pet — 狸哩原画关节版前端
 * Vanilla ES module, no bundler: talks to Tauri through window.__TAURI__ (withGlobalTauri).
 * Still renders (in browser preview mode) if opened outside Tauri.
 */

const stage = document.getElementById('stage');
const els = {
  tail: document.getElementById('tail'),
  body: document.getElementById('body'),
  ear_left: document.getElementById('ear_left'),
  ear_right: document.getElementById('ear_right'),
  head: document.getElementById('head'),
  arm_left: document.getElementById('arm_left'),
  arm_right: document.getElementById('arm_right'),
};

/* pivots in full-canvas pixels (must match src/assets/parts_meta.json) */
const PIVOTS = {
  tail: [704, 652],
  body: [538, 1438], // feet centre: breathing scale pivot
  ear_left: [462, 168],
  ear_right: [622, 164],
  head: [534, 252],
  arm_left: [446, 292],
  arm_right: [655, 290],
};

for (const [name, el] of Object.entries(els)) {
  if (!el) continue;
  const [px, py] = PIVOTS[name];
  el.style.transformOrigin = `${px}px ${py}px`;
}

/* ------------------------------------------------------------------ */
/* Tauri bridge (optional when previewing in a plain browser)          */
/* ------------------------------------------------------------------ */
const T = window.__TAURI__ || null;
let appWindow = null;

/* ------------------------------------------------------------------ */
/* Mini frosted keyboard                                               */
/* ------------------------------------------------------------------ */
const KEY_ROWS = [
  // [virtual-key code, label, sizeClass]
  [
    [49, '1'],
    [50, '2'],
    [51, '3'],
    [52, '4'],
    [53, '5'],
    [54, '6'],
    [55, '7'],
    [56, '8'],
    [57, '9'],
    [48, '0'],
  ],
  [
    [81, 'Q'],
    [87, 'W'],
    [69, 'E'],
    [82, 'R'],
    [84, 'T'],
    [89, 'Y'],
    [85, 'U'],
    [73, 'I'],
    [79, 'O'],
    [80, 'P'],
  ],
  [
    [65, 'A'],
    [83, 'S'],
    [68, 'D'],
    [70, 'F'],
    [71, 'G'],
    [72, 'H'],
    [74, 'J'],
    [75, 'K'],
    [76, 'L'],
    [186, ';'],
  ],
  [
    [90, 'Z'],
    [88, 'X'],
    [67, 'C'],
    [86, 'V'],
    [66, 'B'],
    [78, 'N'],
    [77, 'M'],
    [188, ','],
    [190, '.'],
    [191, '/'],
  ],
  [
    [9, 'Tab', 'med'],
    [160, 'Shift', 'med'],
    [162, 'Ctrl', 'med'],
    [32, 'Space', 'wide'],
    [13, 'Enter', 'med'],
    [8, '⌫', 'med'],
  ],
];

const vkEl = new Map();

function buildKeyboard() {
  const kb = document.getElementById('kb');
  for (const row of KEY_ROWS) {
    const rowEl = document.createElement('div');
    rowEl.className = 'kb-row';
    for (const [vk, label, size] of row) {
      const key = document.createElement('div');
      key.className = 'key' + (size ? ' ' + size : '');
      key.dataset.vk = String(vk);
      key.textContent = label;
      rowEl.appendChild(key);
      vkEl.set(vk, key);
    }
    kb.appendChild(rowEl);
  }
}

/* ------------------------------------------------------------------ */
/* Reactive state                                                      */
/* ------------------------------------------------------------------ */
let scale = 0.5;
let opacity = 1;

let targetL = 0;
let targetR = 0;
let armL = 0;
let armR = 0;
let tailBoost = 0;
let headNod = 0;
let glow = 0; // extra keyboard rim pulse when typing fast

const held = new Set();

const earState = {
  ear_left: { rot: 0, t0: -1, dur: 320, amp: 0, next: 1800 },
  ear_right: { rot: 0, t0: -1, dur: 320, amp: 0, next: 3200 },
};

function applySettings(s) {
  if (!s) return;
  if (typeof s.scale === 'number') {
    scale = s.scale;
    document.documentElement.style.setProperty('--s', String(scale));
  }
  if (typeof s.opacity === 'number') {
    opacity = s.opacity;
    stage.style.opacity = String(opacity);
  }
}

function onKeyEvent(ev) {
  if (!ev) return;
  const { vk, side, down } = ev;
  const el = vkEl.get(vk);
  if (down) {
    const fresh = !held.has(vk);
    held.add(vk);
    if (el) {
      el.classList.remove('side-left', 'side-right', 'side-both');
      el.classList.add('pressed', 'side-' + side);
    }
    if (fresh) {
      if (side === 'left') {
        targetL = 1;
      } else if (side === 'right') {
        targetR = 1;
      } else {
        targetL = 1;
        targetR = 1;
        tailBoost = 1;
        headNod = 1;
      }
    }
    glow = Math.min(1, glow + 0.25);
  } else {
    held.delete(vk);
    if (el) {
      el.classList.remove('pressed', 'side-left', 'side-right', 'side-both');
    }
  }
}

function pressKeyVisual(vk, side) {
  // for browser preview mode: simulate a tap
  onKeyEvent({ vk, side, down: true });
  setTimeout(() => onKeyEvent({ vk, side, down: false }), 90);
}

/* ------------------------------------------------------------------ */
/* Idle / typing pose engine                                           */
/* ------------------------------------------------------------------ */
const smoothstep = (x) => x * x * (3 - 2 * x);

function frame(now) {
  const t = now / 1000;

  // impulses decay; arms follow with a soft spring
  targetL *= 0.86;
  targetR *= 0.86;
  if (targetL < 0.002) targetL = 0;
  if (targetR < 0.002) targetR = 0;
  armL += (targetL - armL) * 0.34;
  armR += (targetR - armR) * 0.34;
  tailBoost *= 0.93;
  headNod *= 0.88;
  glow *= 0.9;

  // breathing (0..1): lifts chest/head by ~2.6 canvas px
  const breath = 0.5 - 0.5 * Math.cos(t * 1.55);
  const dy = -2.6 * breath;

  // ears: gentle sway + random twitch
  for (const [name, st] of Object.entries(earState)) {
    if (st.t0 >= 0) {
      const p = (now - st.t0) / st.dur;
      if (p >= 1) {
        st.t0 = -1;
        st.rot = 0;
      } else {
        const env = Math.sin(Math.PI * smoothstep(p));
        st.rot = st.amp * env;
      }
    }
    if (now > st.next && st.t0 < 0) {
      st.t0 = now;
      st.amp = (Math.random() < 0.5 ? -1 : 1) * (6 + Math.random() * 5);
      st.next = now + 3400 + Math.random() * 5200;
    }
  }

  // ---------------- transforms ----------------
  // body breathes around the feet (vertical stretch); everything above rides the same lift
  els.body.style.transform = `scaleY(${(1 + 0.0022 * breath).toFixed(5)})`;

  const headAngle = 1.25 * Math.sin(t * 0.62) + 0.45 * Math.sin(t * 1.31 + 1.2) + 2.2 * headNod;
  els.head.style.transform = `translateY(${dy.toFixed(2)}px) rotate(${headAngle.toFixed(3)}deg)`;

  const earIdle = 0.55 * Math.sin(t * 0.9 + 0.4);
  els.ear_left.style.transform = `translateY(${dy.toFixed(2)}px) rotate(${(earIdle + earState.ear_left.rot).toFixed(3)}deg)`;
  els.ear_right.style.transform = `translateY(${dy.toFixed(2)}px) rotate(${(-earIdle + earState.ear_right.rot).toFixed(3)}deg)`;

  const armIdle = 0.75 * Math.sin(t * 0.85) + 0.35;
  const liftL = 9.5 * armL;
  const liftR = 9.5 * armR;
  els.arm_left.style.transform = `translateY(${dy.toFixed(2)}px) rotate(${(armIdle + liftL).toFixed(3)}deg)`;
  els.arm_right.style.transform = `translateY(${dy.toFixed(2)}px) rotate(${(-armIdle - liftR).toFixed(3)}deg)`;

  const tailAngle =
    3.2 * Math.sin(t * 1.05) +
    1.1 * Math.sin(t * 2.2 + 0.7) +
    2.6 * tailBoost +
    5.5 * tailBoost * Math.sin(t * 11);
  els.tail.style.transform = `translateY(${(dy * 0.35).toFixed(2)}px) rotate(${tailAngle.toFixed(3)}deg)`;

  // subtle keyboard rim pulse while typing
  const kb = document.getElementById('kb');
  if (kb) {
    kb.style.boxShadow = `0 14px 34px rgba(34,20,88,0.38), 0 2px 6px rgba(34,20,88,0.22), inset 0 1.5px 0 rgba(255,255,255,0.62), inset 0 -10px 20px rgba(88,68,172,0.18), 0 0 ${(glow * 26).toFixed(1)}px rgba(176,150,255,${(glow * 0.55).toFixed(3)})`;
  }

  requestAnimationFrame(frame);
}

/* ------------------------------------------------------------------ */
/* Boot                                                                */
/* ------------------------------------------------------------------ */
async function boot() {
  buildKeyboard();

  // wait for every layer to decode, then reveal (no pop-in flash)
  try {
    await Promise.all(Object.values(els).map((el) => (el.decode ? el.decode().catch(() => {}) : Promise.resolve())));
  } catch (_) {
    /* ignore */
  }
  stage.classList.add('ready');

  if (T) {
    try {
      appWindow = T.window.getCurrentWindow();
      const s = await T.core.invoke('get_settings');
      applySettings(s);
      await T.event.listen('pet-settings', (e) => applySettings(e.payload));
      await T.event.listen('key-event', (e) => onKeyEvent(e.payload));
    } catch (err) {
      console.warn('[lili-pet] tauri bridge error', err);
    }
  } else {
    document.documentElement.style.setProperty('--s', '0.5');
  }

  // left-drag anywhere on the pet -> move the frameless window
  window.addEventListener('mousedown', (ev) => {
    if (ev.button === 0 && appWindow) {
      ev.preventDefault();
      appWindow.startDragging().catch(() => {});
    }
  });
  window.addEventListener('contextmenu', (ev) => ev.preventDefault());

  // browser preview: click a keycap to test the animation
  if (!T) {
    document.getElementById('kb').style.pointerEvents = 'auto';
    for (const [vk, el] of vkEl.entries()) {
      el.addEventListener('mousedown', (ev) => {
        ev.stopPropagation();
        let side = 'left';
        if (vk === 32 || vk === 13) side = 'both';
        else if ([54, 55, 56, 57, 48, 89, 85, 73, 79, 80, 72, 74, 75, 76, 186, 78, 77, 188, 190, 191, 8].includes(vk)) side = 'right';
        pressKeyVisual(vk, side);
      });
    }
  }

  requestAnimationFrame(frame);
}

boot();
