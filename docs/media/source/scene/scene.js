// The intro video as a pure function of time: `seek(t)` puts every element
// where it belongs at second `t`. `render.mjs` calls it once per frame.
// App coordinates (1600x1000 CSS px) come from build/shots/boxes.json, which
// render.mjs injects as window.BOXES; the fallbacks match the last capture.
// The terminal scene plays real `hedy do` screens from terminal.js.
// `?lang=es` plays it in Spanish: Spanish captures, captions and terminal.
(function () {
  const ES = new URLSearchParams(location.search).get("lang") === "es";
  /** The text in the video's language. */
  const L = (en, es) => (ES ? es : en);
  const DURATION = 68;
  const OUTRO = 61.0; // When the outro starts.
  const WY = 505; // Stage y of the camera's center.
  const B = Object.assign(
    {
      "home.plans": { x: 1230, y: 106, w: 248, h: 442 },
      "accounts.dialog": { x: 510, y: 242, w: 580, h: 517 },
      "limit.card": { x: 468, y: 192, w: 900, h: 145 },
      "limit.hand": { x: 848, y: 288, w: 161, h: 32 },
      "review.rules": { x: 757, y: 96, w: 164, h: 26 },
      "review.verdict": { x: 757, y: 96, w: 827, h: 71 },
      "review.accept": { x: 757, y: 932, w: 121, h: 26 },
      "review.merge": { x: 929, y: 705, w: 140, h: 32 },
      "review.message": { x: 531, y: 564, w: 538, h: 97 },
      "memory.conflict": { x: 383, y: 319, w: 1074, h: 123 },
      "skills.approve": { x: 1012, y: 532, w: 70, h: 26 },
      "flow.strip": { x: 468, y: 81, w: 900, h: 134 },
    },
    window.BOXES || {},
  );
  const mid = (k) => ({ x: B[k].x + B[k].w / 2, y: B[k].y + B[k].h / 2 });
  const pad = (b, p) => ({ x: b.x - p, y: b.y - p, w: b.w + 2 * p, h: b.h + 2 * p });

  // ------------------------------------------------------------ helpers
  const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
  const lerp = (a, b, p) => a + (b - a) * p;
  const prog = (t, a, b) => clamp((t - a) / (b - a));
  const ease = {
    out: (p) => 1 - Math.pow(1 - p, 3),
    in: (p) => p * p * p,
    inOut: (p) => (p < 0.5 ? 4 * p * p * p : 1 - Math.pow(-2 * p + 2, 3) / 2),
    back: (p) => {
      const c1 = 1.5;
      const c3 = c1 + 1;
      return 1 + c3 * Math.pow(p - 1, 3) + c1 * Math.pow(p - 1, 2);
    },
  };
  /** In over [a, a+fi], out over [b, b+fo]. */
  const window_ = (t, a, b, fi = 0.3, fo = 0.3) => Math.min(ease.out(prog(t, a, a + fi)), 1 - ease.in(prog(t, b, b + fo)));
  /** Piecewise moves: [[start, duration, value], ...], values are objects of numbers. */
  function keyed(keys, t, fn = ease.inOut) {
    let cur = { ...keys[0][2] };
    for (const [start, dur, value] of keys) {
      if (t < start) break;
      const p = dur > 0 ? fn(prog(t, start, start + dur)) : 1;
      for (const k of Object.keys(value)) cur[k] = lerp(cur[k], value[k], p);
    }
    return cur;
  }
  const $ = (id) => document.getElementById(id);
  const css = (el, props) => Object.assign(el.style, props);

  // ------------------------------------------------------------ cold open
  const TERMS = [
    { x: 70, y: 70, r: -3, at: 0.15, title: "claude — tienda", body: '<span class="p">$</span> claude\n<span class="w">' + L("Logged in as… wait, which one?", "Sesión de… ¿cuál era?") + '</span>' },
    { x: 1290, y: 90, r: 2.5, at: 0.35, title: "codex", body: '<span class="p">$</span> codex login\n<span class="m">' + L("Opening browser…", "Abriendo el navegador…") + '</span>' },
    { x: 40, y: 470, r: 2, at: 0.55, title: "zsh", body: '<span class="p">$</span> export CLAUDE_CONFIG_DIR=\\\n  ~/.claude-work <span class="m">' + L("# or -personal?", "# ¿o -personal?") + '</span>' },
    { x: 1320, y: 440, r: -2, at: 0.75, title: "gemini", body: '<span class="p">$</span> gemini\n<span class="e">✗ ' + L("Not signed in", "Sin sesión") + '</span>' },
    { x: 180, y: 780, r: -1.5, at: 0.95, title: "claude — agenda", body: '<span class="p">$</span> claude\n<span class="e">✗ ' + L("Weekly limit reached", "Límite semanal alcanzado") + '</span>' },
    { x: 1180, y: 790, r: 3, at: 1.15, title: "kimi", body: '<span class="p">$</span> kimi\n&gt; ' + L("where was I?", "¿dónde iba?") },
  ];
  for (const term of TERMS) {
    const el = document.createElement("div");
    el.className = "term";
    el.innerHTML = `<div class="term__bar"><i></i><i></i><i></i><span>${term.title}</span></div><div class="term__body">${term.body}</div>`;
    $("terms").append(el);
    term.el = el;
  }

  function coldOpen(t) {
    const away = ease.in(prog(t, 3.8, 4.4));
    for (const [i, term] of TERMS.entries()) {
      const p = prog(t, term.at, term.at + 0.4);
      const shake = t > 1.9 && t < 3.9 ? Math.sin(t * 23 + i * 2) * 2.2 : 0;
      const cx = term.x + 280;
      const cy = term.y + 80;
      const dx = (cx - 960) * away * 1.4;
      const dy = (cy - 540) * away * 1.4;
      css(term.el, {
        left: `${term.x}px`,
        top: `${term.y}px`,
        opacity: String(Math.min(ease.out(p), 1 - away)),
        transform: `translate(${dx + shake}px, ${dy}px) rotate(${term.r + shake * 0.3}deg) scale(${lerp(0.6, 1, ease.back(p)) * (1 - away * 0.3)})`,
      });
    }
    // The plan bar fills up and hits the limit.
    const show = window_(t, 0.6, 3.8, 0.35, 0.4);
    const fill = lerp(62, 100, ease.inOut(prog(t, 0.9, 1.8)));
    const full = fill >= 99.9;
    const shake = full ? Math.sin(t * 60) * 7 * (1 - prog(t, 1.8, 2.4)) : 0;
    css($("limit"), { opacity: String(show), transform: `translate(${shake}px, ${lerp(-40, 0, ease.out(prog(t, 0.6, 1.0)))}px)` });
    css($("limit-fill"), { width: `${fill}%`, background: full ? "var(--red)" : "var(--yellow)" });
    $("limit-pct").textContent = `${Math.round(fill)}%`;
    $("limit-pct").style.color = full ? "var(--red)" : "var(--yellow)";
    $("limit-note").style.opacity = String(ease.out(prog(t, 1.8, 2.1)));
  }

  // ------------------------------------------------------------ Blob
  const drawBlob = window.HedyBlob.mount($("blob-wrap"), "#7C5CFF");
  function blob(t) {
    // Position (center) and size on the stage.
    const pos = keyed(
      [
        [0, 0, { x: 960, y: 560, size: 330 }],
        [4.4, 0.8, { x: 680, y: 505, size: 300 }],
        [6.5, 0.6, { x: 960, y: 300, size: 120 }],
        [OUTRO, 0, { x: 960, y: 330, size: 360 }],
      ],
      t,
    );
    const late = t >= OUTRO;
    let scale = ease.back(prog(t, 0.15, 0.75));
    let opacity = Math.min(prog(t, 0.15, 0.4), 1 - prog(t, 6.6, 7.0));
    if (late) {
      scale = ease.back(prog(t, OUTRO + 0.1, OUTRO + 0.7));
      opacity = prog(t, OUTRO + 0.1, OUTRO + 0.35);
    }
    // Faces: open → dizzy (the limit) → a breath → happy (the title); happy in the outro.
    const dz = prog(t, 1.8, 2.0) * (1 - prog(t, 3.75, 3.9));
    const cl = prog(t, 3.85, 4.0) * (1 - prog(t, 4.4, 4.55));
    const hp = late ? 1 : prog(t, 4.4, 4.55);
    const face = { dizzy: dz, closed: cl, happy: hp, open: clamp(1 - dz - cl - hp) };
    // Dizzy wobble; in the outro, Blob waves (a few quick tilts).
    const wave = late ? Math.sin((t - OUTRO - 0.8) * 9) * 11 * window_(t, OUTRO + 0.8, OUTRO + 2.6, 0.2, 0.4) : 0;
    const wobble = Math.sin(t * 5.2) * 9 * dz + wave;
    // A quick breath: inhale, exhale.
    const inhale = ease.inOut(prog(t, 3.95, 4.2)) * (1 - ease.inOut(prog(t, 4.2, 4.45)));
    // Title: a happy hop; outro: bounces.
    const hop = Math.sin(prog(t, 4.5, 4.95) * Math.PI) * 0.1;
    const b0 = OUTRO + 0.6;
    const bounce = t >= b0 ? Math.max(0, Math.sin((t - b0) * 4.2)) * 0.07 * Math.exp(-(t - b0) * 0.5) : 0;
    const lift = -(hop + bounce) * pos.size * 0.9;
    css($("blob-wrap"), {
      opacity: String(opacity),
      width: `${pos.size}px`,
      height: `${pos.size}px`,
      transform: `translate(${pos.x - pos.size / 2}px, ${pos.y - pos.size / 2 + lift}px) scale(${scale})`,
    });
    drawBlob({
      t,
      face,
      tilt: wobble,
      squash: inhale * 0.13 - hop * 0.5,
      stars: dz,
      sparkles: late ? ease.out(prog(t, OUTRO + 0.6, OUTRO + 1.2)) : prog(t, 4.5, 4.75) * (1 - prog(t, 6.1, 6.6)),
      halo: 1 + inhale * 0.15,
    });
    // The wordmark next to Blob.
    const title = window_(t, 4.7, 6.55, 0.45, 0.4);
    css($("title"), { opacity: String(title), transform: `translate(${lerp(890, 860, ease.out(prog(t, 4.7, 5.3)))}px, 390px)` });
  }

  // ------------------------------------------------------------ app window
  // [start, capture, fade-in seconds]
  const SCREENS = [
    [6.7, "home", 0],
    [9.2, "accounts", 0.3],
    [11.3, "accounts-add", 0.3],
    [13.1, "limit", 0.3],
    [17.0, "home", 0.3],
    [22.6, "changes", 0.3],
    [23.4, "rules", 0.15],
    [25.7, "accept", 0.15],
    [28.1, "merged", 0.15],
    [30.6, "flows", 0.3],
    [33.1, "flow", 0.3],
    [35.8, "memory", 0.3],
    [39.8, "skills", 0.3],
  ];

  // Screenshots are 3200x2000: only the ones around the current moment stay
  // loaded (the screen before, the current one and the next), to keep memory low.
  const imgs = {};
  for (const name of new Set(SCREENS.map((s) => s[1]))) {
    const img = new Image();
    img.dataset.src = `../build/shots${ES ? "-es" : ""}/${name}.png`;
    imgs[name] = img;
    $("screens").append(img);
  }

  function screenIndex(t) {
    let i = -1;
    for (let k = 0; k < SCREENS.length; k++) if (t >= SCREENS[k][0]) i = k;
    return i;
  }
  /** Loads what the frame at `t` needs and frees the rest. */
  async function prepare(t) {
    const i = Math.max(0, screenIndex(t));
    const near = new Set([SCREENS[Math.max(0, i - 1)][1], SCREENS[i][1], SCREENS[Math.min(SCREENS.length - 1, i + 1)][1]]);
    const loads = [];
    for (const [name, img] of Object.entries(imgs)) {
      const want = near.has(name) && t > 6.2 && t < 43.2;
      if (want && !img.getAttribute("src")) {
        img.src = img.dataset.src;
        loads.push(img.decode().catch(() => console.warn("missing", img.dataset.src)));
      } else if (!want && img.getAttribute("src")) {
        img.removeAttribute("src");
      }
    }
    await Promise.all(loads);
  }

  const FIT = { cx: 800, cy: 500, s: 0.86 };
  const CAMERA = [
    [0, 0, FIT],
    // Home, with every provider's name over it; the plans of each account.
    [7.6, 1.0, { cx: 1080, cy: 360, s: 1.45 }],
    // Accounts: two Claude accounts side by side; adding one by API key.
    [9.1, 0.8, { cx: 1030, cy: 380, s: 1.3 }],
    [11.2, 0.8, { cx: 800, cy: 500, s: 1.35 }],
    // A limit: the card and its ways out.
    [13.0, 0.8, { cx: 918, cy: 360, s: 1.6 }],
    // Home again: tasks in parallel, each in its copy (the graph on the right).
    [16.9, 0.9, { cx: 1010, cy: 500, s: 0.95 }],
    // Review: the rules, accept, merge.
    [22.5, 0.8, { cx: 1170, cy: 380, s: 1.35 }],
    [24.9, 0.6, { cx: 1100, cy: 640, s: 1.05 }],
    [25.75, 0.5, { cx: 800, cy: 500, s: 1.4 }],
    [28.15, 0.5, { cx: 800, cy: 480, s: 1.5 }],
    // A flow on its canvas, then a task following it.
    [30.5, 0.8, { cx: 760, cy: 548, s: 1.9 }],
    [33.0, 0.8, { cx: 918, cy: 360, s: 1.45 }],
    // Memory: notes, then skills.
    [35.7, 0.8, { cx: 920, cy: 420, s: 1.3 }],
    [39.7, 0.8, { cx: 790, cy: 450, s: 1.4 }],
    [41.9, 0.7, { cx: 800, cy: 500, s: 0.8 }],
  ];

  let cam = FIT;
  let winDy = 0;
  const toStage = (p) => ({ x: 960 + (p.x - cam.cx) * cam.s, y: WY + (p.y - cam.cy) * cam.s + winDy });

  function appWindow(t) {
    cam = keyed(CAMERA, t);
    winDy = lerp(620, 0, ease.out(prog(t, 6.75, 7.55))) - 140 * ease.in(prog(t, 42.3, 43.0));
    const opacity = Math.min(prog(t, 6.75, 7.1), 1 - ease.in(prog(t, 42.3, 42.9)));
    css($("win"), {
      opacity: String(opacity),
      transform: `translate(${960 - cam.cx * cam.s}px, ${WY - cam.cy * cam.s + winDy}px) scale(${cam.s})`,
    });
    // The screen on top fades in over the one before it.
    const i = screenIndex(t);
    for (const img of Object.values(imgs)) img.style.opacity = "0";
    if (i >= 0) {
      const [start, name, fade] = SCREENS[i];
      const p = fade > 0 ? ease.inOut(prog(t, start, start + fade)) : 1;
      if (i > 0 && p < 1) {
        const prev = imgs[SCREENS[i - 1][1]];
        prev.style.opacity = "1";
        prev.style.zIndex = "0";
      }
      imgs[name].style.opacity = String(p);
      imgs[name].style.zIndex = "1";
    }
  }

  // Highlights, in app coordinates.
  const MARKS = [
    [7.8, 9.1, () => pad(B["home.plans"], 4)],
    [13.6, 15.0, () => pad(B["limit.card"], 4)],
    [15.1, 16.8, () => pad(B["limit.hand"], 5)],
    [23.7, 25.0, () => pad(B["review.verdict"], 2)],
    [26.0, 27.6, () => pad(B["review.message"], 4)],
    [33.5, 35.6, () => pad(B["flow.strip"], 2)],
    [37.4, 39.6, () => pad(B["memory.conflict"], 8)],
    [40.6, 42.2, () => pad(B["skills.approve"], 5)],
  ];

  for (const m of MARKS) {
    const el = document.createElement("div");
    el.className = "mark";
    $("marks").append(el);
    m.push(el);
  }
  function marks(t) {
    for (const [a, b, boxOf, el] of MARKS) {
      const o = window_(t, a, b, 0.3, 0.3);
      const box = boxOf();
      const pulse = 1 + 0.02 * Math.sin((t - a) * 6);
      css(el, {
        opacity: String(o),
        left: `${box.x}px`,
        top: `${box.y}px`,
        width: `${box.w}px`,
        height: `${box.h}px`,
        transform: `scale(${lerp(1.12, 1, ease.out(prog(t, a, a + 0.35))) * pulse})`,
      });
    }
  }

  // ------------------------------------------------------------ cursor
  const CURSOR = [
    {
      from: 22.7,
      to: 28.1,
      path: [[0, 0, { x: 1300, y: 300 }], [22.8, 0.45, mid("review.rules")], [24.9, 0.6, mid("review.accept")], [27.3, 0.6, mid("review.merge")]],
      clicks: [23.3, 25.6, 28.0],
    },
  ];

  function cursor(t) {
    const c = CURSOR.find((k) => t >= k.from && t < k.to + 0.3);
    if (!c) {
      $("cursor").style.opacity = "0";
      return;
    }
    const p = keyed(c.path, t);
    const s = toStage(p);
    let press = 1;
    let ripple = 0;
    let rippleAge = 1;
    for (const click of c.clicks) {
      if (t >= click - 0.12 && t < click + 0.12) press = 0.82;
      if (t >= click && t < click + 0.45) {
        ripple = 1;
        rippleAge = (t - click) / 0.45;
      }
    }
    css($("cursor"), {
      opacity: String(window_(t, c.from, c.to, 0.25, 0.3)),
      transform: `translate(${s.x}px, ${s.y}px) scale(${press})`,
    });
    css($("ripple"), {
      opacity: String(ripple * (1 - rippleAge)),
      transform: `scale(${lerp(0.3, 1.7, ease.out(rippleAge))})`,
    });
  }

  // ------------------------------------------------------------ overlays
  const CHIPS = [
    ["Claude Code", "#BB9AF7"],
    ["Codex", "#9ECE6A"],
    ["Gemini CLI", "#7AA2F7"],
    ["Kimi Code", "#FF9E64"],
    ["Antigravity", "#73DACA"],
    ["DeepSeek", "#7DCFFF"],
    ["GLM", "#E0AF68"],
  ].map(([name, color]) => {
    const el = document.createElement("div");
    el.className = "chip";
    el.innerHTML = `<i style="background:${color}"></i>${name}`;
    $("chips").append(el);
    return el;
  });
  function chips(t) {
    CHIPS.forEach((el, i) => {
      const a = 7.1 + i * 0.1;
      const o = window_(t, a, 8.9 + i * 0.03, 0.3, 0.3);
      css(el, { opacity: String(o), transform: `translateY(${lerp(-30, 0, ease.back(prog(t, a, a + 0.45)))}px)` });
    });
  }

  // Branches off main: one per task.
  const BRANCHES = [
    { y: 52, x0: 70, label: L("hedy/whatsapp-reminders", "hedy/recordatorios-whatsapp"), color: "#BB9AF7" },
    { y: 122, x0: 150, label: L("hedy/fix-invoice-tax", "hedy/impuestos-facturas"), color: "#BB9AF7" },
    { y: 192, x0: 230, label: L("tienda/card-payments", "tienda/pago-con-tarjeta"), color: "#7AA2F7" },
  ];
  $("graph").innerHTML = `<svg width="640" height="300" viewBox="0 0 640 300">
    ${BRANCHES.map(
      (b, i) => `<path class="br" data-i="${i}" d="M${b.x0} 262 C ${b.x0 + 40} 262, ${b.x0 + 20} ${b.y}, ${b.x0 + 70} ${b.y} L 620 ${b.y}" fill="none" stroke="${b.color}" stroke-width="5" stroke-linecap="round"/>
      ${[0, 1, 2].map((j) => `<circle class="cm" data-i="${i}" data-j="${j}" cx="${b.x0 + 130 + j * 110 + i * 10}" cy="${b.y}" r="10" fill="#16161e" stroke="${b.color}" stroke-width="4"/>`).join("")}
      <text class="bl" data-i="${i}" x="${b.x0 + 80}" y="${b.y - 16}">${b.label}</text>`,
    ).join("")}
    <path id="main-line" d="M20 262 L 620 262" stroke="#9AA5CE" stroke-width="6" stroke-linecap="round"/>
    <text class="lbl-main" x="20" y="296">main · your folder</text>
    <g id="untouched" opacity="0"><rect x="372" y="272" width="250" height="36" rx="18" fill="#20303B"/><text x="392" y="297" style="fill:#9ECE6A">✓ untouched</text></g>
  </svg>`;
  const brs = [...document.querySelectorAll("#graph .br")];
  for (const el of brs) {
    const len = el.getTotalLength();
    el.dataset.len = String(len);
    el.style.strokeDasharray = String(len);
  }
  const G0 = 17.3; // When the branches come in.
  function graph(t) {
    const o = window_(t, G0, 22.3, 0.4, 0.4);
    css($("graph"), { opacity: String(o), transform: `translateX(${lerp(60, 0, ease.out(prog(t, G0, G0 + 0.55)))}px)` });
    brs.forEach((el) => {
      const i = Number(el.dataset.i);
      const p = ease.out(prog(t, G0 + 0.25 + i * 0.25, G0 + 1.05 + i * 0.25));
      el.style.strokeDashoffset = String(Number(el.dataset.len) * (1 - p));
    });
    for (const el of document.querySelectorAll("#graph .cm")) {
      const i = Number(el.dataset.i);
      const j = Number(el.dataset.j);
      const a = G0 + 0.75 + i * 0.25 + j * 0.18;
      el.setAttribute("opacity", String(prog(t, a, a + 0.15)));
      el.setAttribute("r", String(10 * ease.back(prog(t, a, a + 0.35))));
    }
    for (const el of document.querySelectorAll("#graph .bl")) {
      const i = Number(el.dataset.i);
      el.setAttribute("opacity", String(prog(t, G0 + 0.55 + i * 0.25, G0 + 0.95 + i * 0.25)));
    }
    const u = ease.out(prog(t, 20.75, 21.1));
    $("untouched").setAttribute("opacity", String(u));
    $("main-line").setAttribute("stroke", u > 0.5 ? "#9ECE6A" : "#9AA5CE");
  }

  // ------------------------------------------------------------ terminal
  // Real screens of `hedy do` and `hedy task accept` (terminal.js), played at
  // their recorded pace, a little faster.
  const TERM = window.TERMINAL || { do: [], accept: [] };
  const T_IN = 42.8; // The window comes in.
  const T_TYPE = [43.4, 44.5]; // Typing `hedy do …`.
  const T_DO = 44.8; // Its first screen.
  const SPEED = 1.25;
  const doEnd = T_DO + (TERM.do.length ? TERM.do[TERM.do.length - 1].t : 0) / SPEED;
  const T_TYPE2 = [doEnd + 0.3, doEnd + 1.0]; // Typing `hedy task accept`.
  const T_ACC = doEnd + 1.2;
  const T_OUT = OUTRO - 0.5;
  const PROMPT = '<span style="color:#9ece6a">~/tienda</span> <span style="color:#7aa2f7">$</span> ';
  const CMD1 = L('hedy do "Add discount codes to the cart"', 'hedy do "Agrega códigos de descuento al carrito"');
  const CMD2 = "hedy task accept";
  /** The frame of `frames` showing at `sec` seconds into it. */
  function frameAt(frames, sec) {
    let f = null;
    for (const x of frames) if (x.t <= sec) f = x;
    return f ? f.lines : [];
  }
  const typed = (cmd, t, [a, b]) => cmd.slice(0, Math.round(cmd.length * prog(t, a, b)));
  let shownTerm = "";
  function terminal(t) {
    const o = Math.min(ease.out(prog(t, T_IN, T_IN + 0.5)), 1 - ease.in(prog(t, T_OUT, T_OUT + 0.45)));
    css($("tty"), {
      opacity: String(o),
      transform: `translateY(${lerp(80, 0, ease.out(prog(t, T_IN, T_IN + 0.6))) - 40 * ease.in(prog(t, T_OUT, T_OUT + 0.45))}px)`,
    });
    if (o <= 0) return;
    const caret = '<span class="tty__caret"></span>';
    const blink = Math.floor(t * 2.2) % 2 === 0;
    let lines = [];
    const first = PROMPT + typed(CMD1, t, T_TYPE);
    if (t < T_DO) {
      lines = [first + (blink || (t > T_TYPE[0] && t < T_TYPE[1]) ? caret : "")];
    } else {
      lines = [first, ...frameAt(TERM.do, (Math.min(t, doEnd) - T_DO) * SPEED)];
      if (t >= doEnd + 0.2) {
        const second = PROMPT + typed(CMD2, t, T_TYPE2);
        if (t < T_ACC) lines.push("", second + (blink || (t > T_TYPE2[0] && t < T_TYPE2[1]) ? caret : ""));
        else lines.push("", second, ...frameAt(TERM.accept, (t - T_ACC) * SPEED));
      }
    }
    const html = lines.map((l) => `<div class="tty__line">${l || "&nbsp;"}</div>`).join("");
    if (html !== shownTerm) {
      shownTerm = html;
      $("tty-body").innerHTML = html;
    }
  }

  // Keycaps: Shift + Tab while the terminal switches the task's mode.
  const KEYS_AT = T_DO + 9.83 / SPEED; // The recorded Shift+Tab.
  function keys(t) {
    const a = KEYS_AT - 0.9;
    const o = window_(t, a, KEYS_AT + 1.0, 0.3, 0.3);
    const pressed = t >= KEYS_AT - 0.1 && t < KEYS_AT + 0.12;
    css($("keys"), {
      opacity: String(o),
      transform: `translate(${1500}px, ${560 + lerp(30, 0, ease.back(prog(t, a, a + 0.35)))}px)`,
    });
    const [shift, , tab] = $("keys").children;
    for (const el of [shift, tab]) {
      css(el, {
        transform: pressed ? "translateY(5px)" : "none",
        borderBottomWidth: pressed ? "2px" : "7px",
        background: pressed ? "#3a2f7a" : "#24263a",
      });
    }
  }

  // ------------------------------------------------------------ captions
  // `*word*` is violet, `!word!` red, `+word+` green. `at` sets each word's
  // entry time (relative to the start); otherwise they come in one by one.
  const td = (sec) => T_DO + sec / SPEED; // A recorded second of `hedy do`, on the timeline.
  const CAPTIONS = [
    { a: 0.25, b: 1.85, text: L("Hit your Claude limit !again?!", "¿Otra vez sin Claude? !Uf!"), y: 1000 },
    { a: 2.0, b: 3.75, text: L("Juggling accounts and *terminals?*", "¿Malabares con cuentas y *terminales?*"), y: 1000 },
    { a: 4.9, b: 6.55, text: L("Meet *Hedy.*", "Te presento a *Hedy.*"), y: 880 },
    { a: 7.3, b: 9.05, text: L("All your AIs. *One app.*", "Todas tus IAs. *Una app.*") },
    { a: 9.3, b: 11.15, text: L("Every account, *side by side.*", "Cada cuenta, *lado a lado.*") },
    { a: 11.45, b: 12.95, text: L("Or bring an *API key.*", "O trae una *API key.*") },
    { a: 13.3, b: 14.95, text: L("Limit hit? It *tells you.*", "¿Llegaste al límite? Te *avisa.*") },
    { a: 15.1, b: 16.8, text: L("Hand it to another AI. *Your call.*", "Pásala a otra IA. *Tú decides.*") },
    { a: 17.15, b: 18.8, text: L("Run tasks in *parallel.*", "Tareas en *paralelo.*") },
    { a: 18.95, b: 20.6, text: L("Each in *its own copy.*", "Cada una en *su propia copia.*") },
    { a: 20.75, b: 22.35, text: L("Your folder stays *untouched.*", "Tu carpeta *no se toca.*") },
    { a: 22.8, b: 24.95, text: L("Checked against *your rules.*", "Revisado con *tus reglas.*") },
    { a: 25.2, b: 27.7, text: L("Commit message: *ready.*", "Mensaje de commit: *listo.*") },
    { a: 28.2, b: 30.35, text: L("+Merged.+ In one click.", "+Integrado.+ En un clic.") },
    { a: 30.8, b: 32.9, text: L("One plans. One codes. One *tests.*", "Una planifica. Otra programa. Otra *prueba.*") },
    { a: 33.25, b: 35.6, text: L("Your AIs, *working together.*", "Tus IAs, *trabajando juntas.*") },
    { a: 36.0, b: 37.8, text: L("It learns *your rules.*", "Aprende *tus reglas.*") },
    { a: 37.95, b: 39.6, text: L("And spots the ones that *clash.*", "Y detecta las que *chocan.*") },
    { a: 40.0, b: 42.2, text: L("You approve. The next task *knows.*", "Tú apruebas. La próxima tarea *lo sabe.*") },
    { a: T_DO, b: td(1.6), text: L("Love the *terminal?*", "¿Te gusta la *terminal?*") },
    { a: td(1.75), b: td(3.6), text: L("Enter approves the *plan.*", "Enter aprueba el *plan.*") },
    { a: td(6.1), b: td(8.3), text: L("See what it *will change.*", "Mira lo que *va a cambiar.*") },
    { a: td(8.5), b: td(10.4), text: L("*Shift+Tab:* edits go through.", "*Shift+Tab:* las ediciones pasan.") },
    { a: td(10.6), b: td(13.0), text: L("Live progress. *Single keys.*", "Progreso en vivo. *Una tecla.*") },
    { a: T_ACC + 1.4, b: T_OUT - 0.1, text: L("+Accepted.+ It's on main.", "+Aceptada.+ Ya está en main.") },
  ];

  let shownCaption = null;
  function captions(t) {
    const el = $("caption");
    const c = CAPTIONS.find((k) => t >= k.a && t < k.b + 0.35);
    if (!c) {
      el.style.opacity = "0";
      return;
    }
    if (shownCaption !== c) {
      shownCaption = c;
      el.className = c.small ? "small" : "";
      el.innerHTML = c.text
        .split(" ")
        .map((w) => {
          let cls = "word";
          let word = w;
          const m = w.match(/^([*!+])(.*)\1$/) || w.match(/^([*!+])(.*)$/) || w.match(/^(.*?)([*!+])$/);
          if (m) {
            const mark = /[*!+]/.exec(w)[0];
            word = w.split(mark).join("");
            cls += mark === "*" ? " acc" : mark === "!" ? " bad" : " ok";
          }
          return `<span class="${cls}">${word}</span>`;
        })
        .join("");
    }
    const words = [...el.children];
    const out = ease.in(prog(t, c.b, c.b + 0.3));
    words.forEach((w, i) => {
      const at = c.a + (c.at ? c.at[i] : i * 0.07);
      const p = prog(t, at, at + 0.45);
      if (c.at) w.style.display = t >= at ? "inline-block" : "none";
      css(w, {
        opacity: String(Math.min(ease.out(prog(t, at, at + 0.25)), 1 - out)),
        transform: `translateY(${lerp(34, 0, ease.back(p)) - out * 14}px) scale(${lerp(0.85, 1, ease.out(p))})`,
      });
    });
    const width = el.offsetWidth;
    const height = el.offsetHeight;
    const y = c.y ?? 990;
    const pill = Math.min(ease.out(prog(t, c.a - 0.05, c.a + 0.25)), 1 - out);
    css(el, {
      opacity: String(pill),
      transform: `translate(${960 - width / 2}px, ${y - height / 2}px) scale(${lerp(0.94, 1, ease.out(prog(t, c.a, c.a + 0.3)))})`,
    });
  }

  // ------------------------------------------------------------ outro
  const LINE = ES ? ["Local.", "Sin telemetría.", "*Tus sesiones son tuyas.*"] : ["Local.", "No telemetry.", "*Your logins stay yours.*"];
  // The page's fixed texts, in the video's language.
  if (ES) {
    $("limit-note").textContent = "Límite semanal alcanzado";
    document.querySelector(".title__sub").textContent = "Por Hedy Lamarr";
  }
  $("outro-meta").textContent = L(
    "Free & open source (MIT) · Arch Linux for now · other systems on the way",
    "Libre y gratis (MIT) · por ahora en Arch Linux · otros sistemas en camino",
  );
  $("outro-line").innerHTML = LINE.map((w) => {
    const acc = w.startsWith("*");
    return `<span class="word${acc ? " acc" : ""}">${w.replace(/\*/g, "")}</span>`;
  }).join("");
  function outro(t) {
    [...$("outro-line").children].forEach((w, i) => {
      const a = OUTRO + 0.9 + i * 0.45;
      const p = prog(t, a, a + 0.5);
      css(w, { opacity: String(ease.out(prog(t, a, a + 0.3))), transform: `translateY(${lerp(40, 0, ease.back(p))}px)` });
    });
    const u = prog(t, OUTRO + 2.6, OUTRO + 3.1);
    css($("outro-url"), { opacity: String(ease.out(u)), transform: `translateX(-50%) translateY(${lerp(24, 0, ease.out(u))}px)` });
    $("outro-meta").style.opacity = String(ease.out(prog(t, OUTRO + 3.2, OUTRO + 3.7)));
  }

  // ------------------------------------------------------------ frame
  function seek(t) {
    document.getElementById("bg").style.setProperty("--gx", `${28 + Math.sin(t * 0.25) * 6}%`);
    document.getElementById("bg").style.setProperty("--gy", `${18 + Math.cos(t * 0.2) * 5}%`);
    coldOpen(t);
    blob(t);
    appWindow(t);
    marks(t);
    chips(t);
    graph(t);
    terminal(t);
    keys(t);
    cursor(t);
    captions(t);
    outro(t);
    $("fade").style.opacity = String(Math.max(1 - ease.out(prog(t, 0, 0.45)), ease.in(prog(t, DURATION - 0.6, DURATION))));
  }

  window.DURATION = DURATION;
  window.seek = async (t) => {
    await prepare(t);
    seek(t);
  };
  window.ready = document.fonts.ready.then(() => window.seek(0));
  // Opened by hand: ?t=12.5 shows that moment, ?play plays it in real time.
  const params = new URLSearchParams(location.search);
  if (params.has("t")) window.ready.then(() => window.seek(Number(params.get("t"))));
  if (params.has("play")) {
    window.ready.then(() => {
      const start = performance.now() - Number(params.get("play") || 0) * 1000;
      const tick = () => {
        const t = (performance.now() - start) / 1000;
        window.seek(t % DURATION).then(() => requestAnimationFrame(tick));
      };
      tick();
    });
  }
})();
