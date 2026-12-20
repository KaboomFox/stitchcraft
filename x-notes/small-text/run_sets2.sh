#!/bin/sh
# Round 2 part B design sets (never unseen): sections and ends,sections,rows on logos, patches, text; ends,sections on text
# (its logos and patches are those of sections: ends changes only lettering); sections on the 10 design photos.
cd /home/claude/work/notes/quality-loop-work
W=/home/claude/work/notes/small-text-work
for l in sections esr; do
  for k in logos patches text; do
    nice -n 19 python3 -I run_ql.py $k design --force --bin $W/bin/stitch-$l --label st-$l > $W/logs-st-$l-$k-design.log 2>&1; echo "st-$l $k design exit $?"
  done
done
for e in es esc; do nice -n 19 python3 -I run_ql.py text design --force --bin $W/bin/stitch-$e --label st-$e > $W/logs-st-$e-text-design.log 2>&1; echo "st-$e text design exit $?"; done
nice -n 19 python3 -I run_ql.py images design --force --bin $W/bin/stitch-sections --label st-sections dog-on-turf-6 dog-running-6 pear k08-town-8-vt-cutout k21-8-vt-cutout cat-4 k06-8-vt-cutout k09-sails-8-vt-cutout temple-8 k03-hats-8-vt-cutout > $W/logs-st-sections-images-design.log 2>&1; echo "st-sections images exit $?"
echo DONE
