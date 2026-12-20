"""Planning cost, main against ends,best (and es): CPU seconds of `stitch lettering` (user + system of the child, less
sensitive to a loaded machine than wall time), run one at a time, the builds interleaved text by text.
python3 -I timing.py corpus   -> every corpus text, main | ends,best: sums and medians
python3 -I timing.py line     -> a 400-letter line in 2 faces at 4 mm, main | es | ends,best, 3 runs each (median)"""
import json, os, resource, statistics as st, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__)); CORPUS = '/root/.cache/stitchcraft/corpus'
rows = json.load(open('/home/claude/work/notes/margins-serif-work/s5-corpus.json'))
B = {'main': f'{HERE}/bin/stitch-main', 'es': f'{HERE}/bin/stitch-es', 'eb': f'{HERE}/bin/stitch-eb'}
def cpu(binp, text, font, h):
    r0 = resource.getrusage(resource.RUSAGE_CHILDREN); t = time.monotonic()
    p = subprocess.run([binp, 'lettering', text, '--font', font, '--height', str(h), '-o', f'{HERE}/out/timing/t.dst'], capture_output=True, text=True)
    if 'nothing was written' in p.stdout + p.stderr: print('NOT WRITTEN', binp)
    r1 = resource.getrusage(resource.RUSAGE_CHILDREN)
    return (r1.ru_utime - r0.ru_utime) + (r1.ru_stime - r0.ru_stime), time.monotonic() - t
if sys.argv[1] == 'corpus':
    res = {'main': [], 'eb': []}
    for m in rows:
        for k in res: res[k].append(cpu(B[k], m['text'], os.path.join(CORPUS, m['font']), m['h']))
    for k, v in res.items():
        c = [x[0] for x in v]; w = [x[1] for x in v]
        print(f'{k}: CPU s summed {sum(c):.1f}, median {st.median(c):.3f}, max {max(c):.2f}; wall summed {sum(w):.1f}')
    json.dump(res, open(f'{HERE}/timing-corpus.json', 'w'))
else:
    # 400 letters in lines that fit the hoop: a neutral pangram, a line each, `\\n` between lines
    sentence = 'Sphinx of black quartz judge my vow'; lines = []; n = 0
    while n < 400:
        take = sentence if n + sum(c != ' ' for c in sentence) <= 400 else sentence[:400 - n + sentence[:400 - n].count(' ')]
        lines.append(take.strip()); n += sum(c != ' ' for c in take)
    line = '\\n'.join(lines)
    print('letters', n, 'lines', len(lines))
    faces = [r['font'] for r in rows if 'Carlito-Regular' in r['font']][:1] + [r['font'] for r in rows if 'MonteCarlo' in r['font']][:1]
    for f in faces:
        for k in ('main', 'es', 'eb'):
            runs = [cpu(B[k], line, os.path.join(CORPUS, f), 4) for _ in range(3)]
            print(f"{f.split('/')[-1]} {k}: CPU s median {st.median(x[0] for x in runs):.2f} (runs {', '.join('%.2f' % x[0] for x in runs)}), wall median {st.median(x[1] for x in runs):.2f}")
