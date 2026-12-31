// The design on paper at its real size, to lay on the cloth (crates/stitchcraft-render/src/playback.rs). It is made when the page is printed.
// `design` has the box it lies in, in 0.1 mm from the hoop's centre, and `paint(pen, x, y, scale)`, which draws all of it with
// the place x, y at the pen's corner.
"use strict";
const paper = (design) => {
  // What an A4 and a US letter sheet both have room for within margins of 10 mm, in 0.1 mm: less the title and the words below it on a page of
  // their own with the design, and less one line on a sheet that is one of several.
  const WIDE = 1880, TALL = 2050, TALL_ALONE = 2400;
  // Two sheets both show a strip so wide, to lay one on the other.
  const SHARED = 100;
  const DOTS = 1.2; // in 0.1 mm: about 300 to the inch.
  // The centre lines reach so far out of the design, where the cloth is seen beside the paper.
  const OUT = 60;

  const across = { from: Math.min(design.left, 0) - OUT, to: Math.max(design.right, 0) + OUT };
  const down = { from: Math.min(design.top, 0) - OUT, to: Math.max(design.bottom, 0) + OUT };
  const sheets = ({ from, to }, room) => {
    const count = Math.max(1, Math.ceil((to - from - SHARED) / (room - SHARED)));
    const size = Math.min(room, to - from);
    const starts = Array.from({ length: count }, (_, i) => from + i * (room - SHARED));
    return { count, size, starts, joins: starts.slice(1).map((start) => start + SHARED / 2) };
  };
  const columns = sheets(across, WIDE);
  const rows = sheets(down, columns.count > 1 || down.to - down.from > TALL ? TALL_ALONE : TALL);

  const drawn = (x, y) => {
    const canvas = document.createElement("canvas"), pen = canvas.getContext("2d");
    canvas.width = Math.round(columns.size * DOTS);
    canvas.height = Math.round(rows.size * DOTS);
    canvas.style.width = `${columns.size / 10}mm`;
    canvas.style.height = `${rows.size / 10}mm`;
    canvas.setAttribute("role", "img");
    canvas.setAttribute("aria-label", "The design at its real size, with 2 lines that cross at the middle of the hoop");
    design.paint(pen, x, y, DOTS);
    const line = (x1, y1, x2, y2, dash) => {
      for (const [color, width] of [["#fff", 7], ["#000", 3]]) {
        pen.setLineDash(dash.map((part) => part * DOTS));
        [pen.strokeStyle, pen.lineWidth, pen.lineCap] = [color, width * DOTS, "butt"];
        pen.beginPath();
        pen.moveTo((x1 - x) * DOTS, (y1 - y) * DOTS);
        pen.lineTo((x2 - x) * DOTS, (y2 - y) * DOTS);
        pen.stroke();
      }
    };
    line(across.from, 0, across.to, 0, [40, 20]);
    line(0, down.from, 0, down.to, [40, 20]);
    for (const at of columns.joins) line(at, down.from, at, down.to, []);
    for (const at of rows.joins) line(across.from, at, across.to, at, []);
    for (const [color, width] of [["#fff", 9], ["#000", 4]]) {
      [pen.strokeStyle, pen.lineWidth] = [color, width * DOTS];
      pen.setLineDash([]);
      pen.beginPath();
      pen.arc(-x * DOTS, -y * DOTS, 25 * DOTS, 0, 2 * Math.PI);
      pen.stroke();
    }
    return canvas;
  };

  const count = columns.count * rows.count;
  const pages = rows.starts.flatMap((y) => columns.starts.map((x) => [x, y])).map(([x, y], i) => {
    const sheet = document.createElement("div");
    sheet.className = "sheet";
    if (count > 1) {
      const said = document.createElement("p");
      said.textContent = `Sheet ${i + 1} of ${count}. Cut along a solid line and lay the sheet on the same line of the next.`;
      sheet.append(said);
    }
    sheet.append(drawn(x, y));
    return sheet;
  });
  const real = document.getElementById("real");
  real.replaceChildren(...pages);
  // More than one sheet: the first page has the words and the threads, and each sheet a page of its own.
  if (count > 1) {
    real.className = "many";
    document.querySelector("main").append(real);
  }
};
