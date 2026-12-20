"""Planning time on the design sets (never unseen), main against a variant: python3 -I timing4.py BIN_A BIN_B > FILE
CPU seconds (user + system) of each `plan` / `lettering` child, placement 0, A and B in turn picture by picture."""
import json, os, resource, subprocess, sys, statistics as st
QL = '/home/claude/work/notes/quality-loop-work/sets'
A, B = sys.argv[1], sys.argv[2]

def cpu(cmd):
    r0 = resource.getrusage(resource.RUSAGE_CHILDREN)
    subprocess.run(cmd, capture_output=True)
    r1 = resource.getrusage(resource.RUSAGE_CHILDREN)
    return (r1.ru_utime - r0.ru_utime) + (r1.ru_stime - r0.ru_stime)

tot = {}
for kind in ('logos', 'patches', 'text'):
    for m in json.load(open(f'{QL}/{kind}/design/set.json')):
        if m.get('typed'):
            L = m['letter']; args = ['lettering', L['words'], '--font', L['font'], '--height', str(L['height'])]
        else:
            args = ['plan', f"{QL}/{kind}/design/svg/{m['name']}.svg", '--auto']
        ta = cpu([A, *args, '-o', '/tmp/st4/ta.pes']); tb = cpu([B, *args, '-o', '/tmp/st4/tb.pes'])
        tot.setdefault(kind, []).append((m['name'], ta, tb))
        print(f"{kind} {m['name']}: {ta:.2f} {tb:.2f} x{tb / ta if ta else 0:.1f}", flush=True)
for kind, v in tot.items():
    a = sum(x[1] for x in v); b = sum(x[2] for x in v)
    print(f"{kind}: summed {a:.1f} s -> {b:.1f} s (x{b / a:.1f}); median per picture {st.median(x[1] for x in v):.2f} -> {st.median(x[2] for x in v):.2f}; most {max(x[2] for x in v):.2f} ({max(v, key=lambda x: x[2])[0]})")
