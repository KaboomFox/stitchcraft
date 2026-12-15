"""Corpus texts of one label beside another: python3 -I corpus_cmp.py BASE LABEL [LABEL ...]. Notes only."""
import json, statistics as st, sys
k = lambda r: (r['font'], r['h'], r['text'])
base = sys.argv[1]; A = {k(r): r['branch'] for r in json.load(open(f'corpus-{base}.json'))}
for label in sys.argv[2:]:
    M = {k(r): r['branch'] for r in json.load(open(f'corpus-{label}.json'))}
    err = [x for x in M if 'error' in M[x]]
    keys = [x for x in M if 'error' not in M[x] and 'error' not in A.get(x, {'error': 1})]
    d = [M[x]['thick'] - A[x]['thick'] for x in keys]
    print(f"{base} -> {label}: texts {len(M)}, errors {len(err)}, identical {sum(A[x].get('sha') == M[x].get('sha') for x in keys)}; "
          f"stitches median {st.median(A[x]['stitches'] for x in keys)} -> {st.median(M[x]['stitches'] for x in keys)}; "
          f"moves median {st.median(A[x]['cut'] for x in keys)} -> {st.median(M[x]['cut'] for x in keys)}; "
          f"thickest median {st.median(A[x]['thick'] for x in keys):.2f} -> {st.median(M[x]['thick'] for x in keys):.2f}, "
          f"higher {sum(v > 0.005 for v in d)}, lower {sum(v < -0.005 for v in d)}, by > 0.3 {sum(v > 0.3 for v in d)}; "
          f"over 3.25 {sum(A[x]['thick'] > 3.25 for x in keys)} -> {sum(M[x]['thick'] > 3.25 for x in keys)}, newly {sum(A[x]['thick'] <= 3.25 < M[x]['thick'] for x in keys)}")
