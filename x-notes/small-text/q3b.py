"""Question 3, the spot: at the thickest window, how many separate locks (tie-ins and tie-offs) lie within 0.6 mm of
it, and whether a tie-in and a tie-off of the same piece are both there. python3 -I q3b.py BIN [VAR=VALUE...]"""
import json, math, os, subprocess, sys, statistics as st
HERE = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, HERE)
import q1, cause_split as X
binp = sys.argv[1]; env_extra = dict(kv.split('=', 1) for kv in sys.argv[2:])
od = f'{HERE}/out/q3b'; os.makedirs(od, exist_ok=True)
stack = []; same = 0; at_start = 0
for r in q1.pick():
    i = r['i']; m = q1.ROWS[i]; dump = f'{od}/{i:04d}.dump.json'
    subprocess.run([binp, 'lettering', m['text'], '--font', os.path.join(q1.CORPUS, m['font']), '--height', str(m['h']), '-o', f'{od}/{i:04d}.dst'],
                   env=dict(os.environ, SC_X_DUMP_PLAN=dump, **env_extra), capture_output=True)
    d = json.load(open(dump)); os.remove(dump)
    g0 = max(X.analyse(d), key=lambda g: g['max']); at = g0['at']
    s = d['sewn']; groups = []; k = 0
    while k < len(s):
        if s[k][2] == 'Lock':
            j = k
            # A lock ends at a jump (a stitch that doesn't start where the one before ended) or at a stitch not a lock.
            while j < len(s) and s[j][2] == 'Lock' and (j == k or (s[j][4], s[j][5]) == (s[j - 1][6], s[j - 1][7])): j += 1
            kind = 'off' if k > 0 and s[k - 1][2] != 'Lock' and (s[k][4], s[k][5]) == (s[k - 1][6], s[k - 1][7]) else 'in'
            pts = [(q[4], q[5]) for q in s[k:j]] + [(q[6], q[7]) for q in s[k:j]]
            groups.append((kind, s[k][1], min(math.dist(p, at) for p in pts)))
            k = j
        else: k += 1
    near = [g for g in groups if g[2] <= 0.6]
    stack.append(len(near))
    if any(a[0] == 'in' and b[0] == 'off' and a[1] == b[1] for a in near for b in near): same += 1
print('locks within 0.6 mm of the thickest spot, median', st.median(stack), 'counts', sorted(stack))
print('texts whose thickest spot holds a tie-in and a tie-off of the same piece:', same, 'of', len(stack))
