#!/bin/sh
# Round 6 design sets (never unseen): ends,best,all,near on logos, patches, text and the 10 design photos.
cd /home/claude/work/notes/quality-loop-work
W=/home/claude/work/notes/small-text-work
for k in logos patches text; do
  nice -n 19 python3 -I run_ql.py $k design --force --bin $W/bin/stitch-n6 --label st6-r6 > $W/logs-st6-r6-$k-design.log 2>&1; echo "st6-r6 $k design exit $?"
done
nice -n 19 python3 -I run_ql.py images design --force --bin $W/bin/stitch-n6 --label st6-r6 dog-on-turf-6 dog-running-6 pear k08-town-8-vt-cutout k21-8-vt-cutout cat-4 k06-8-vt-cutout k09-sails-8-vt-cutout temple-8 k03-hats-8-vt-cutout > $W/logs-st6-r6-images-design.log 2>&1; echo "st6-r6 images exit $?"
echo DONE
