// Plays the design that the page holds as JSON (crates/stitchcraft-render/src/playback.rs). It draws a stitch once and leaves it, and
// begins again only to go back, so that a long design plays as smoothly as a short one.
"use strict";
(() => {
  const { threads, steps, minutes } = JSON.parse(document.getElementById("data").textContent);
  const el = (id) => document.getElementById(id);
  const count = steps.length / 3;
  const SEWN = 0, LOOSE = 1;
  const THREAD = 4; // 0.4 mm, in the 0.1 mm the places are in.
  const MARGIN = 30;
  // Stitches a second: at least so many, or as many as play the whole design in so many seconds.
  const SPEEDS = { slow: [8, 120], normal: [25, 40], fast: [100, 12] };

  const xs = new Int32Array(count), ys = new Int32Array(count);
  let left = 0, top = 0, right = 0, bottom = 0;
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
  const line = (pen, [x1, y1, x2, y2], color, width) => {
    pen.strokeStyle = color;
    pen.lineWidth = width;
    pen.beginPath();
    pen.moveTo(x1, y1);
    pen.lineTo(x2, y2);
    pen.stroke();
  };
  // The step i of the thread `thread`, between its 2 ends on the picture. `flat` leaves out the darker edge that shows each stitch.
  const stitch = (pen, i, thread, ends, scale, flat) => {
    const how = steps[3 * i + 2];
    if (i && how === SEWN) {
      if (!flat) line(pen, ends, shades[thread], THREAD * scale);
      line(pen, ends, threads[thread].color, THREAD * (flat ? 1 : 0.6) * scale);
    } else if (i && how === LOOSE) {
      line(pen, ends, threads[thread].color, THREAD * 0.35 * scale);
    }
  };
  const draw = () => {
    if (shown < drawn) {
      pen.clearRect(-sewn.width, -sewn.height, 3 * sewn.width, 3 * sewn.height);
      drawn = 0;
    }
    let thread = threadAt(drawn);
    for (; drawn < shown; drawn++) {
      while (thread + 1 < threads.length && threads[thread + 1].from <= drawn) thread++;
      stitch(pen, drawn, thread, [x(drawn - 1), y(drawn - 1), x(drawn), y(drawn)], scale);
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

  // About how much thread, as `stitch inspect` says it.
  const long = (metres) => `${metres < 9.95 ? Math.max(metres, 0.1).toFixed(1) : number(Math.round(metres))} m`;
  threads.forEach((thread, i) => {
    const item = document.createElement("li"), button = document.createElement("button"), spool = document.createElement("span");
    const until = i + 1 < threads.length ? threads[i + 1].from : count;
    spool.className = "spool";
    spool.style.background = thread.color;
    button.type = "button";
    button.append(spool, `${i + 1}. ${thread.name}${thread.stop ? ", again after a stop" : ""} · ${number(until - thread.from)} · ${long(thread.metres)}`);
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
  // On paper: the design at its real size, its size and time, and the threads to press off in the list above.
  const inches = (tenths) => (tenths / 254).toFixed(1), millimetres = (tenths) => (tenths / 10).toFixed(0);
  const [wide, tall] = [right - left, bottom - top];
  const changes = threads.filter((thread) => !thread.stop).length;
  el("facts").textContent = [
    `${millimetres(wide)} × ${millimetres(tall)} mm (${inches(wide)} × ${inches(tall)} in)`,
    `${number(count)} stitches`,
    `${changes} ${changes === 1 ? "thread" : "threads"} to put on`,
    `about ${number(minutes)} ${minutes === 1 ? "minute" : "minutes"} of sewing`,
    `about ${long(threads.reduce((sum, thread) => sum + thread.metres, 0))} of thread`,
  ].join(", ");
  let ready = false;
  const onPaper = () => {
    if (ready) return;
    ready = true;
    // Flat, because a printer makes dark bands of rows of fine edges.
    const paint = (pen, fromX, fromY, scale) => {
      pen.lineCap = "round";
      for (let i = 0, thread = 0; i < count; i++) {
        while (thread + 1 < threads.length && threads[thread + 1].from <= i) thread++;
        const at = (step) => [(xs[step] - fromX) * scale, (ys[step] - fromY) * scale];
        stitch(pen, i, thread, i ? [...at(i - 1), ...at(i)] : [], scale, true);
      }
    };
    paper({ left, top, right, bottom, paint });
  };
  window.addEventListener("beforeprint", onPaper);
  el("print").addEventListener("click", () => { onPaper(); window.print(); });
  window.addEventListener("resize", fit);
  fit();
  say();
})();
