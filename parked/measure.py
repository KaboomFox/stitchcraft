"""MEASURING ONLY (M13.84). Plans each test picture under each anchor mode and reads it.
usage: measure.py OUTDIR MODE[,MODE..] [NAME..]   (MODE '' = main; origin; design)"""
import json, os, re, subprocess, sys, time
WT = "/home/claude/work/wt/m13.84-thickness-grid"
S = "/home/claude/work/targets/m13.84/release/stitch"
F = WT + "/docs/fixtures/"
PICS = [(f"TS-13{x}", ["testsheet", f"TS-13{x}"], True) for x in "ABCDEF"] + [
    (n, ["export", F + f"traced-{n}.vectorcraft"], False) for n in ["dog-on-turf-6", "dog-on-turf-9", "dog-running-6", "dog-running-9", "pear"]
] + [(n, ["plan", F + f"{n}.svg", "--auto"], False) for n in ["sun-crossing", "sun-round", "rules", "traced-badge"]] + [
    ("round-patch", ["export", F + "round-patch.vectorcraft"], False)]

def run(cmd, env):
    e = dict(os.environ); e.update(env)
    t = time.monotonic(); p = subprocess.run(cmd, env=e, capture_output=True, text=True, cwd=WT); return p, time.monotonic() - t

def inspect(pes, half):
    env = {"M1384": "max", "M1384_HALF": half}
    p, _ = run([S, "inspect", pes, "--report", pes + f".{half or 'all'}.json"], env)
    return json.load(open(pes + f".{half or 'all'}.json"))

def one(out, mode, name, args, halves):
    pes = f"{out}/{name}.{mode or 'main'}.pes"
    p, secs = run([S] + args + ["-o", pes], {"M1384": mode})
    open(pes + ".out.txt", "w").write(p.stdout + p.stderr)
    if not os.path.exists(pes):
        return {"name": name, "mode": mode or "main", "error": p.stderr[-300:]}
    took = " | ".join(re.findall(r"and the cap (.*?)\. Left", " ".join((p.stdout + p.stderr).split())))
    whole = inspect(pes, "")
    row = {"name": name, "mode": mode or "main", "secs": round(secs, 3), "stitches": whole["stitches"], "jumps": whole["jumps"],
           "changes": whole["color_changes"], "thick": whole["thickness"]["thickest_fills"], "area4": whole["thickness"]["area_at_limit_mm2"],
           "cap": took.strip(" |")}
    if halves:
        h = inspect(pes, "neg")
        row.update({"auto_thick": h["thickness"]["thickest_fills"], "auto_area4": h["thickness"]["area_at_limit_mm2"]})
    return row

if __name__ == "__main__":
    out, modes = os.path.abspath(sys.argv[1]), sys.argv[2].split(",")
    names = sys.argv[3:]
    os.makedirs(out, exist_ok=True)
    with open(f"{out}/rows.jsonl", "a") as f:
        for name, args, halves in PICS:
            if names and name not in names:
                continue
            for mode in modes:
                mode = "" if mode == "main" else mode
                r = one(out, mode, name, args, halves)
                print(json.dumps(r), flush=True); f.write(json.dumps(r) + "\n")
