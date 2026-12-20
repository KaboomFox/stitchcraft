"""Which way `best` kept, how often, by face group: python3 -I ways.py LABEL. Reads corpus/LABEL-ways/NNNN.log (one line per
choice: element, way, readings). A text's planning reads its glyphs alone first (REQ-FONT-062) and the whole text last, so
the last line of each element is the one sewn. Prints a markdown table of pieces by group and way, and the texts' share."""
import collections, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
rows = json.load(open('/home/claude/work/notes/margins-serif-work/s5-corpus.json'))
crow = json.load(open('/home/claude/work/notes/quality-loop-work/corpus-look/c-rows.json'))
sys.path.insert(0, HERE)
from q1 import SCRIPT
def group(i):
    # script and display faces as q1.py names them, italic faces, else the corpus's kind
    if crow[i]['fam'] in SCRIPT: return 'script/display'
    if 'Italic' in rows[i]['font']: return 'italic'
    return rows[i]['kind']
L = sys.argv[1]; WAYS = ['main', 'sections', 'ends', 'ends,sections']
by = collections.defaultdict(collections.Counter); texts = collections.defaultdict(collections.Counter); unread = 0
for i, m in enumerate(rows):
    p = f'{HERE}/corpus/{L}-ways/{i:04d}.log'
    if not os.path.exists(p): continue
    last = {}
    for line in open(p):
        el, way, _ = line.rstrip('\n').split('\t')
        last[el] = way
    for way in last.values():
        if way not in WAYS: unread += 1; way = 'main'
        by[group(i)][way] += 1; by['all'][way] += 1
    for way in set(last.values()):
        texts[group(i)][way] += 1; texts['all'][way] += 1
print(f'| {L}: pieces kept, by face group | ' + ' | '.join(WAYS) + ' | pieces |')
print('|---|' + '---:|' * (len(WAYS) + 1))
for k in sorted(by, key=lambda k: (k == 'all', k)):
    n = sum(by[k].values())
    print(f'| {k} | ' + ' | '.join(f'{by[k][w]} ({100 * by[k][w] / n:.0f} %)' for w in WAYS) + f' | {n} |')
print(f'\nunread main: {unread}')
