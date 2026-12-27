"""python3 -I run.py sew LABEL BIN SET SIZES [WORD]   plans SET with SC_X_OVER=WORD into sewn/LABEL (skips what is there)
python3 -I run.py table SET SIZES LABEL...          one row a label: sums and medians, and how many pictures got worse"""
import glob, json, os, statistics as st, subprocess, sys, time
sys.dont_write_bytecode = True
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as nd
from skimage.color import deltaE_ciede2000, rgb2lab
N = '/home/claude/work/notes'; H = N + '/threads-work'; J = N + '/jump-over-work'; sys.path.insert(0, N + '/jump-threads-work')
from jumps import decode, jump_runs
READER = '/home/claude/work/targets/x-fixes-rel/release/stitch'; K = 10; EXTRA = []


def material(s):
    if s in 'ab': return sorted(glob.glob(f'{J}/faces/{s}*.png'))
    if s == 'dark': return [f'{N}/thin-letters-work/dark/set/d{i:02d}-{"cj"[i % 2]}.{"png" if i % 2 == 0 else "jpg"}' for i in range(0, 60)]
    if s == 'fresh': return [f'{N}/thin-letters-work/fresh/set/f{i:02d}-{"cj"[i % 2]}.{"png" if i % 2 == 0 else "jpg"}' for i in range(0, 60)]
    if s == 'emoji':
        out = []
        for l, p in (('noto', 'noto-emoji'), ('openmoji', 'openmoji')):
            for f in open(f'{N}/real-art/lists/{l}-design.txt').read().split():
                g = glob.glob(f'{N}/real-art/svg/{l}*_{os.path.basename(f)}') or glob.glob(f'{N}/real-art/svg/*{os.path.basename(f)}')
                out += g[:1]
        return out
    if s == 'dogs': return sorted(glob.glob('/home/claude/work/wt/jump-over/docs/fixtures/dog-*-cutout.png'))
    if s == 'pets':
        names = json.load(open(N + '/photos-pets/split.json'))['tune']; out = []
        for n in names[::3]:
            f = f'{N}/photos-pets/dl/pets/{n}'; f = f if os.path.exists(f) else f'{N}/photos-pets/dl/pets/{os.path.basename(n)}'
            if os.path.exists(f): out.append(f)
        return out
    raise SystemExit('no set ' + s)


def sized(f, mm):
    import re
    t = open(f, encoding='utf-8').read(); m = re.search(r'<svg[^>]*>', t); h = m.group(0)
    if 'viewBox' not in h:
        w = re.search(r'\swidth="([\d.]+)', h); v = re.search(r'\sheight="([\d.]+)', h); h = h[:-1] + f' viewBox="0 0 {w.group(1)} {v.group(1)}">'
    v = [float(x) for x in re.search(r'viewBox="([^"]+)"', h).group(1).replace(',', ' ').split()][2:]; k = mm / max(v)
    h = re.sub(r'\s(width|height)="[^"]*"', '', h); h = h[:-1] + f' width="{v[0] * k}mm" height="{v[1] * k}mm">'
    g = f'{H}/svg/{name(f)}-{mm}.svg'; open(g, 'w', encoding='utf-8').write(t[:m.start()] + h + t[m.end():]); return g


def name(f): return os.path.splitext(os.path.basename(f))[0]


STOPS = ['--set', 'auto_stops=0']


def sew(label, binp, s, sizes, word='', every=1, at=0):
    env = dict(os.environ); env.pop('SC_X_OVER', None)
    if word: env['SC_X_OVER'] = word
    d = f'{H}/sewn/{label}'; os.makedirs(d, exist_ok=True); bad = 0; t0 = time.time()
    for f in material(s)[at::every]:
        for mm in sizes:
            b = f'{d}/{name(f)}-{mm}'
            if os.path.exists(b + '.dst'): continue
            g = f if not f.endswith('.svg') else sized(f, mm)
            args = [binp, 'plan', g, *([] if g.endswith('.svg') else ['--size', str(mm)]), '-p', 'brother-pe800-5x7', '-o', b + '.pes', '--report', b + '.json', *STOPS, *EXTRA]
            args += ['--auto'] if f.endswith('.svg') else ['--vectorcraft-cli', N + '/photo-proof-work/vectorcraft-cli']
            t = time.time(); r = subprocess.run(args, capture_output=True, text=True, env=env, timeout=1500)
            if not os.path.exists(b + '.pes'): bad += 1; open(b + '.log', 'w').write(r.stderr); (bad < 3 and print('FAILED', name(f), mm, r.stderr[:120].replace('\n', ' '))); continue
            subprocess.run([READER, 'convert', '-o', b + '.dst', b + '.pes'], capture_output=True); os.remove(b + '.pes')
            open(b + '.t', 'w').write(f'{time.time() - t:.1f}')
    print(label, s, 'done', f'{time.time() - t0:.0f} s, failed {bad}', flush=True)


def rgb(h): return tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))


def load(b):
    a = decode(b + '.dst'); R = json.load(open(b + '.json')); cols = [rgb(t['color']) for t in R['threads']]
    return a, R, cols


def raster(a, box, pull=0.0, value=None):
    x0, y0, W, Hh = box; im = Image.new('I', (W, Hh), -1); d = ImageDraw.Draw(im)
    for i in range(1, len(a)):
        if a[i, 2]: continue
        p, q = a[i - 1, :2], a[i, :2]
        if pull:
            L = float(np.hypot(*(q - p)))
            if L > 1: v = (q - p) / L * pull; p, q = p + v, q - v
        d.line([((p[0] - x0) * K, (p[1] - y0) * K), ((q[0] - x0) * K, (q[1] - y0) * K)], fill=i, width=4)
    return np.array(im)


def boxof(a):
    s = a[a[:, 2] == 0]; x0, y0 = s[:, 0].min() - 2, s[:, 1].min() - 2
    return x0, y0, int((s[:, 0].max() - x0 + 2) * K) + 1, int((s[:, 1].max() - y0 + 2) * K) + 1


def measure(b):
    c = b + '.m.json'
    if os.path.exists(c): return json.load(open(c))
    a, R, cols = load(b); box = boxof(a); x0, y0, W, Hh = box; last = raster(a, box)
    lab = rgb2lab(np.array(cols, np.uint8)[None] / 255.)[0]; blk = a[:, 3].astype(int)
    over = weigh = cloth = 0.0; cuts = n = 0; worst = []; hid = 0.0; each = []
    for i, j in jump_runs(a):
        p, q = a[i - 1, :2], a[j - 1, :2]; L = float(np.hypot(*(q - p)))
        if L < .1: continue
        n += 1; m = max(1, int(L / .1)); t = (np.arange(m) + .5) / m
        x = np.clip(((p[0] + (q[0] - p[0]) * t - x0) * K).astype(int), 0, W - 1); y = np.clip(((p[1] + (q[1] - p[1]) * t - y0) * K).astype(int), 0, Hh - 1)
        u = last[y, x]; open_ = u <= j - 1; on = open_ & (u >= 0); me = lab[min(blk[i - 1], len(cols) - 1)]
        de = np.zeros(m)
        if on.any(): de[on] = deltaE_ciede2000(np.repeat(me[None], on.sum(), 0), lab[np.minimum(blk[u[on]], len(cols) - 1)])
        o, w, cl = float((de > 10).sum() * L / m), float(de.sum() * L / m / 100), float((u < 0).sum() * L / m)
        over += o; weigh += w; cloth += cl; hid += float((~open_).sum() * L / m); cuts += open_.sum() * L / m >= 1
        each.append([round(w, 2), round(o, 1), round(float(open_.sum() * L / m), 1)])
        if w > .5: worst.append(round(w, 1))
    pulled = raster(a, box, .2) >= 0; cov = last >= 0
    sil = nd.binary_fill_holes(nd.binary_closing(np.pad(cov, 12), iterations=8))[12:-12, 12:-12] & nd.binary_dilation(cov, iterations=8)
    gap = nd.binary_opening(sil & ~pulled, iterations=2)
    p4 = raster(a, box, .4) >= 0; gap4 = nd.binary_opening(sil & ~p4 & nd.binary_erosion(sil, iterations=8), iterations=1)
    out = dict(gap4=float(gap4.sum() / K / K), over=over, weigh=weigh, cloth=cloth, jumps=n, cuts=int(cuts), stops=R['stops'], cc=R['color_changes'], st=R['stitches'],
               gap=float(gap.sum() / K / K), area=float(sil.sum() / K / K), worst=sorted(worst)[::-1][:5], each=each, sec=float(open(b + '.t').read()), thick=max([float(x['message'].split('up to ')[1].split()[0]) for x in R['diagnostics'] if x['code'] == 'SC-W0913' and 'up to' in x['message']], default=0.))
    json.dump(out, open(c, 'w')); return out


def top(b):
    a, R, cols = load(b); box = boxof(a); u = raster(a, box); blk = np.minimum(a[:, 3].astype(int), len(cols) - 1)
    ids = {}; col = np.array([ids.setdefault(tuple(cols[int(k)]), len(ids)) for k in blk]); m = np.where(u >= 0, col[np.maximum(u, 0)], -1)
    return m, box, ids


def kept(b0, b1):
    """parts of one colour on the finished top of plan b0: how many keep under 70 % of themselves in b1, and the area lost and won by parts under 1.5 mm wide"""
    c = b1 + '.k.json'
    if os.path.exists(c): return json.load(open(c))
    A, ba, ia = top(b0); B, bb, ib = top(b1); H2, W2 = A.shape; dx, dy = round((ba[0] - bb[0]) * K), round((ba[1] - bb[1]) * K)
    C = np.full(A.shape, -2); ys = slice(max(0, -dy), min(H2, B.shape[0] - dy)); xs = slice(max(0, -dx), min(W2, B.shape[1] - dx)); C[ys, xs] = B[ys.start + dy:ys.stop + dy, xs.start + dx:xs.stop + dx]
    lost = 0; la = ta = 0.; where = []; wid = []
    for t, i in ia.items():
        S = A == i; T = C == ib.get(t, -9); T2 = nd.binary_dilation(T, iterations=1); L, n = nd.label(S); d0 = nd.distance_transform_edt(S)
        size = nd.sum(S, L, range(1, n + 1)); hit = nd.sum(T2 & S, L, range(1, n + 1)); w = nd.maximum(d0, L, range(1, n + 1)); com = nd.center_of_mass(S, L, range(1, n + 1))
        for s_, h, r, p in zip(size, hit, w, com):
            if s_ < 40 or 2 * r / K > 1.5: continue
            ta += s_ / 100; la += (s_ - h) / 100; wid.append(h / s_)
            if h < .7 * s_: lost += 1; where.append([round(p[1] / K, 1), round(p[0] / K, 1), round(s_ / 100, 1), round(h / s_, 2)])
    out = dict(lost=lost, thin=ta, gone=la, where=sorted(where, key=lambda v: -v[2] * (1 - v[3]))[:6]); json.dump(out, open(c, 'w')); return out


def stopped(m, rule, k):
    e = m['each']; key = (lambda v: v[2]) if rule == 'long' else (lambda v: v[0])
    c = sorted([v for v in e if (v[2] >= 10 if rule == 'long' else v[0] >= 1)], key=key)[::-1][:k]
    return len(c), sum(v[0] for v in c), sum(v[1] for v in c), sum(v[2] >= 1 for v in c)


def stops(s, sizes, labels):
    B, M = table(s, sizes, labels); print('| way | stops rule | presses | over mm | contrast | cuts |')
    for l in labels:
        for rule, k in (('long', 0), ('long', 3), ('worst', 3), ('worst', 5), ('worst', 8)):
            q = [stopped(m, rule, k) for m in M[l]]; T = lambda key: sum(m[key] for m in M[l])
            print(f"| {l} | {rule} {k} | {sum(v[0] for v in q)} | {T('over') - sum(v[2] for v in q):.0f} | {T('weigh') - sum(v[1] for v in q):.0f} | {T('cuts') - sum(v[3] for v in q)} |")


def table(s, sizes, labels):
    F = [f for q in s.split(',') for f in material(q)]
    B = [(f'{name(f)}-{mm}') for f in F for mm in sizes if all(os.path.exists(f'{H}/sewn/{l}/{name(f)}-{mm}.dst') for l in labels)]
    M = {l: [measure(f'{H}/sewn/{l}/{b}') for b in B] for l in labels}; base = M[labels[0]]
    print(f'{s} at {sizes}: {len(B)} plans'); print('| way | over mm | contrast | cloth mm | cuts | jumps | stops | changes | stitches | gap mm² | bare at pull .4 | ≥4 fills | better/worse | thin parts lost | thin area kept % |')
    for l in labels:
        S = lambda k: sum(m[k] for m in M[l]); d = [m['weigh'] - o['weigh'] for m, o in zip(M[l], base)]
        Q = [kept(f'{H}/sewn/{labels[0]}/{b}', f'{H}/sewn/{l}/{b}') for b in B] if l != labels[0] else [dict(lost=0, gone=0, thin=1)]
        print(f"| {l} | {S('over'):.0f} | {S('weigh'):.0f} | {S('cloth'):.0f} | {S('cuts')} | {S('jumps')} | {S('stops')} | {S('cc')} | {S('st')} | {S('gap'):.0f} | {S('gap4'):.0f} | {sum(m['thick'] >= 4 for m in M[l])} | {sum(x < -1 for x in d)}/{sum(x > 1 for x in d)} | {sum(k['lost'] for k in Q)} | {100 - 100 * sum(k['gone'] for k in Q) / max(1, sum(k['thin'] for k in Q)):.1f} |")
    return B, M


if __name__ == '__main__':
    v = sys.argv
    if '--' in v: EXTRA += v[v.index('--') + 1:]; v = v[:v.index('--')]
    if '--stops' in v: v.remove('--stops'); STOPS.clear()
    ev = 1; at = 0
    if '--every' in v: i = v.index('--every'); ev = int(v[i + 1]); del v[i:i + 2]
    if v[1] == 'stops': stops(v[2], [int(x) for x in v[3].split(',')], v[4:])
    elif v[1] == 'sew':
        for s in v[4].split(','): sew(v[2], v[3], s, [int(x) for x in v[5].split(',')], v[6] if len(v) > 6 else '', ev)
    else: table(v[2], [int(x) for x in v[3].split(',')], v[4:])
