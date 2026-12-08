"""MEASURING ONLY (M13.84). Readings of an SVG moved by small amounts, under each anchor mode.
usage: spread.py OUTDIR SVG ID|all MODE,..   moves the element ID (or the whole drawing: all) by d = 0, .03, .05, .08 mm."""
import json, os, re, subprocess, sys
S = "/home/claude/work/targets/m13.84/release/stitch"
out, svg, which, modes = os.path.abspath(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4].split(",")
os.makedirs(out, exist_ok=True)
text = open(svg).read()
base = os.path.basename(svg)[:-4]
for mode in modes:
    reads = []
    for d in [0.0, 0.03, 0.05, 0.08]:
        if which == "all":
            moved = re.sub(r"(<svg[^>]*>)", r'\1<g transform="translate(%g %g)">' % (d, d * 0.7), text, count=1).replace("</svg>", "</g></svg>")
        else:
            moved = re.sub(r'(<[a-z]+ id="%s")' % which, r'\1 transform="translate(%g %g)"' % (d, d * 0.7), text, count=1)
        f = f"{out}/{base}-{which}-{d}.svg"; open(f, "w").write(moved)
        pes = f"{f}.{mode or 'main'}.pes"
        e = dict(os.environ); e["M1384"] = mode if mode != "main" else ""
        subprocess.run([S, "plan", f, "--auto", "-o", pes], env=e, capture_output=True)
        e["M1384"] = "max"
        subprocess.run([S, "inspect", pes, "--report", pes + ".json"], env=e, capture_output=True)
        e["M1384"] = mode if mode != "main" else ""
        subprocess.run([S, "inspect", pes, "--report", pes + ".own.json"], env=e, capture_output=True)
        r = json.load(open(pes + ".json")); o = json.load(open(pes + ".own.json"))
        reads.append((r["thickness"]["thickest_fills"], o["thickness"]["thickest_fills"], r["stitches"]))
    rob = [x[0] for x in reads]
    print(json.dumps({"svg": base, "moved": which, "mode": mode, "reads": reads, "spread_max25": round(max(rob) - min(rob), 3)}), flush=True)
