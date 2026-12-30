// Plays the design that the page holds as JSON (crates/stitchcraft-render/src/playback.rs). It draws a stitch once and leaves it, and
// begins again only to go back, so that a long design plays as smoothly as a short one.
"use strict";
(() => {
  const { threads, steps } = JSON.parse(document.getElementById("data").textContent);
  const el = (id) => document.getElementById(id);
  const count = steps.length / 3;
  const SEWN = 0, LOOSE = 1;
  const THREAD = 4; // 0.4 mm, in the 0.1 mm the places are in.
  const MARGIN = 30;
  // Stitches a second: at least so many, or as many as play the whole design in so many seconds.
  const SPEEDS = { slow: [8, 120], normal: [25, 40], fast: [100, 12] };

  const xs = new Int32Array(count), ys = new Int32Array(count);
  let left = 0, top = 0, right = 1, bottom = 1;
  for (let i = 0, x = 0, y = 0; i < count; i++) {
    x += steps[3 * i];
    y += steps[3 * i + 1];
    xs[i] = x;
    ys[i] = y;
    left = i ? Math.min(left, x) : x;
    right = i ? Math.max(right, x) : x;
    top = i ? Math.min(top, y) : y;
    bottom = i ? Math.max(bottom, y) : y;
  }
  const across = right - left + 2 * MARGIN, down = bottom - top + 2 * MARGIN;
  const threadAt = (step) => {
    let at = 0;
    while (at + 1 < threads.length && threads[at + 1].from <= step) at++;
    return at;
  };
  const shaded = (color) =>
    "#" + [1, 3, 5].map((at) => Math.round(parseInt(color.slice(at, at + 2), 16) * 0.78).toString(16).padStart(2, "0")).join("");
  const shades = threads.map((thread) => shaded(thread.color));

  const cloth = el("cloth"), sewn = el("sewn"), needle = el("needle");
  const pen = sewn.getContext("2d"), over = needle.getContext("2d");
  let scale = 1, drawn = 0, shown = count, playing = false, owed = 0, last = 0;

  const x = (i) => (xs[i] - left + MARGIN) * scale, y = (i) => (ys[i] - top + MARGIN) * scale;
  const line = (i, color, width) => {
    pen.strokeStyle = color;
    pen.lineWidth = width * scale;
    pen.beginPath();
    pen.moveTo(x(i - 1), y(i - 1));
    pen.lineTo(x(i), y(i));
    pen.stroke();
  };
  const draw = () => {
    if (shown < drawn) {
      pen.clearRect(-sewn.width, -sewn.height, 3 * sewn.width, 3 * sewn.height);
      drawn = 0;
    }
    let thread = threadAt(drawn);
    for (; drawn < shown; drawn++) {
      while (thread + 1 < threads.length && threads[thread + 1].from <= drawn) thread++;
      const how = steps[3 * drawn + 2];
      if (drawn && how === SEWN) {
        line(drawn, shades[thread], THREAD);
        line(drawn, threads[thread].color, THREAD * 0.6);
      } else if (drawn && how === LOOSE) {
        line(drawn, threads[thread].color, THREAD * 0.35);
      }
    }
    over.clearRect(-needle.width, -needle.height, 3 * needle.width, 3 * needle.height);
    if (shown && shown < count) {
      const r = Math.max(6 * (window.devicePixelRatio || 1), THREAD * scale);
      over.lineWidth = r / 3;
      for (const [color, more] of [["#fff", r / 3], ["#111", 0]]) {
        over.strokeStyle = color;
        over.beginPath();
        over.arc(x(shown - 1), y(shown - 1), r + more, 0, 2 * Math.PI);
        over.stroke();
      }
    }
  };
  const number = (n) => n.toLocaleString("en-US");
  const say = () => {
    const at = threadAt(Math.max(shown - 1, 0));
    const name = threads.length ? `, thread ${at + 1} of ${threads.length}: ${threads[at].name}` : "";
    el("where").textContent = shown === count ? `All ${number(count)} stitches` : `Stitch ${number(shown)} of ${number(count)}${name}`;
    el("place").value = shown;
    el("place").setAttribute("aria-valuetext", el("where").textContent);
    el("threads").querySelectorAll("button").forEach((button, i) => button.setAttribute("aria-current", String(shown < count && i === at)));
  };
  const show = (step) => {
    shown = Math.min(Math.max(step, 0), count);
    draw();
    say();
  };
  const play = (on) => {
    playing = on && count > 0;
    el("play").textContent = playing ? "Pause" : "Play";
    if (!playing) return;
    if (shown === count) show(0);
    owed = 0;
    last = performance.now();
    requestAnimationFrame(tick);
  };
  const tick = (now) => {
    if (!playing) return;
    const [least, seconds] = SPEEDS[el("speed").value];
    owed += (Math.min(now - last, 250) / 1000) * Math.max(least, count / seconds);
    last = now;
    const whole = Math.floor(owed);
    owed -= whole;
    if (whole) show(shown + whole);
    if (shown === count) play(false);
    else requestAnimationFrame(tick);
  };
  const fit = () => {
    const wide = cloth.clientWidth, tall = Math.min((wide * down) / across, window.innerHeight * 0.7);
    cloth.style.height = `${tall}px`;
    const ratio = window.devicePixelRatio || 1;
    for (const canvas of [sewn, needle]) {
      canvas.width = Math.round(wide * ratio);
      canvas.height = Math.round(tall * ratio);
    }
    scale = Math.min(sewn.width / across, sewn.height / down);
    for (const context of [pen, over]) context.setTransform(1, 0, 0, 1, (sewn.width - across * scale) / 2, (sewn.height - down * scale) / 2);
    pen.lineCap = "round";
    drawn = 0;
    draw();
  };

  threads.forEach((thread, i) => {
    const item = document.createElement("li"), button = document.createElement("button"), spool = document.createElement("span");
    const until = i + 1 < threads.length ? threads[i + 1].from : count;
    spool.className = "spool";
    spool.style.background = thread.color;
    button.type = "button";
    button.append(spool, `${i + 1}. ${thread.name}${thread.stop ? ", again after a stop" : ""} · ${number(until - thread.from)}`);
    button.addEventListener("click", () => {
      play(false);
      show(thread.from + 1);
    });
    item.append(button);
    el("threads").append(item);
  });
  el("place").max = count;
  el("place").addEventListener("input", (event) => {
    play(false);
    show(Number(event.target.value));
  });
  el("play").addEventListener("click", () => play(!playing));
  el("back").addEventListener("click", () => { play(false); show(shown - 1); });
  el("on").addEventListener("click", () => { play(false); show(shown + 1); });
  // A button and the speed keep what the space bar does to them.
  window.addEventListener("keydown", (event) => {
    if (event.key !== " " || event.target.closest("button, select")) return;
    event.preventDefault();
    if (!event.repeat) play(!playing);
  });
  window.addEventListener("resize", fit);
  fit();
  say();
})();
