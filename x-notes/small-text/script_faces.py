"""What a switch does to the script faces (words joined by M13.100 are one glyph): python3 -I script_faces.py LABEL."""
import json, sys, statistics as st
sys.path.insert(0, '/home/claude/work/notes/small-text-work'); import roles as R
QL = '/home/claude/work/notes/quality-loop-work'; L = sys.argv[1]
a = json.load(open('corpus/main.json')); b = json.load(open(f'corpus/{L}.json')); crow = json.load(open(f'{QL}/corpus-look/c-rows.json'))
for f in sorted({c['fam'] for c in crow if c['fam'] in R.SCRIPT}):
    ids = [i for i in range(len(a)) if crow[i]['fam'] == f]; ch = [i for i in ids if a[i]['hash'] != b[i]['hash']]
    d = [b[i]['thick'] - a[i]['thick'] for i in ch]
    print(f'{f}: changed {len(ch)}/{len(ids)}, thickest median {st.median(a[i]["thick"] for i in ids):.2f} -> {st.median(b[i]["thick"] for i in ids):.2f}, rise/fall {sum(x>0.05 for x in d)}/{sum(x<-0.05 for x in d)}, trims {st.median(a[i]["trims"] for i in ids)} -> {st.median(b[i]["trims"] for i in ids)}, stitches {st.median(a[i]["stitches"] for i in ids)} -> {st.median(b[i]["stitches"] for i in ids)}')
