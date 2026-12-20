#!/bin/sh
# Round 3 design sets (never unseen): ends,best on logos, patches, text and the 10 design photos; best on text.
cd /home/claude/work/notes/quality-loop-work
W=/home/claude/work/notes/small-text-work
for k in logos patches text; do
  nice -n 19 python3 -I run_ql.py $k design --force --bin $W/bin/stitch-eb --label st-eb > $W/logs-st-eb-$k-design.log 2>&1; echo "st-eb $k design exit $?"
done
nice -n 19 python3 -I run_ql.py text design --force --bin $W/bin/stitch-best --label st-best > $W/logs-st-best-text-design.log 2>&1; echo "st-best text design exit $?"
nice -n 19 python3 -I run_ql.py images design --force --bin $W/bin/stitch-eb --label st-eb dog-on-turf-6 dog-running-6 pear k08-town-8-vt-cutout k21-8-vt-cutout cat-4 k06-8-vt-cutout k09-sails-8-vt-cutout temple-8 k03-hats-8-vt-cutout > $W/logs-st-eb-images-design.log 2>&1; echo "st-eb images exit $?"
echo DONE
