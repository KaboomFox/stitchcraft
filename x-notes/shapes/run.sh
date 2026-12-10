#!/bin/bash
# Plans every drawing three ways with the experiment's switches: main today, ends chosen, ends chosen and rings.
S=/home/claude/work/targets/x-stack/debug/stitch
cd /home/claude/work/notes/x-shapes-work
: > rows.tsv
for f in svg/*.svg; do n=$(basename $f .svg)
  for v in main ends newest; do
    case $v in
      main)   env SC_X_RULES=flat $S plan $f --auto -o out/$n-$v.pes > out/$n-$v.log 2>&1 ;;
      ends)   env SC_X_RULES=flat SC_X_ENDS=end,rail,ahead,pen $S plan $f --auto -o out/$n-$v.pes > out/$n-$v.log 2>&1 ;;
      newest) env SC_X_RULES=flat SC_X_ENDS=end,rail,ahead,pen SC_X_RING=2.5 $S plan $f --auto --set auto_even_zigzag_below_mm=2.5 -o out/$n-$v.pes > out/$n-$v.log 2>&1 ;;
    esac
    echo "$n $v exit $?" >> rows.tsv
    $S inspect out/$n-$v.pes 2>&1 | grep -E "stitches |travel|thickness" | sed "s/^/$n $v /" >> rows.tsv
    $S preview --style realistic --scale 8 -o out/$n-$v.png out/$n-$v.pes > /dev/null 2>&1
  done
done
