#!/bin/sh
# Design sets (never unseen) for the small-text experiment: python3 -I run_ql.py KIND design --bin BIN --label st-LABEL.
cd /home/claude/work/notes/quality-loop-work
for l in "$@"; do
  for k in logos patches text; do
    nice -n 19 python3 -I run_ql.py $k design --bin /home/claude/work/notes/small-text-work/bin/stitch-$l --label st-$l > /home/claude/work/notes/small-text-work/logs-st-$l-$k-design.log 2>&1
    echo "st-$l $k design exit $?"
  done
done
