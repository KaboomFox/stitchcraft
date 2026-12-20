#!/bin/sh
# Round 4 design sets (never unseen): best,all and ends,best,all on logos, patches, text; ends,best,all on the 10 design photos.
cd /home/claude/work/notes/quality-loop-work
W=/home/claude/work/notes/small-text-work
for lab in eba ba; do
  for k in logos patches text; do
    nice -n 19 python3 -I run_ql.py $k design --force --bin $W/bin/stitch-$lab --label st4-$lab > $W/logs-st4-$lab-$k-design.log 2>&1; echo "st4-$lab $k design exit $?"
  done
done
nice -n 19 python3 -I run_ql.py images design --force --bin $W/bin/stitch-eba --label st4-eba dog-on-turf-6 dog-running-6 pear k08-town-8-vt-cutout k21-8-vt-cutout cat-4 k06-8-vt-cutout k09-sails-8-vt-cutout temple-8 k03-hats-8-vt-cutout > $W/logs-st4-eba-images-design.log 2>&1; echo "st4-eba images exit $?"
echo DONE
