#!/bin/bash
# One run of the sheet probe: LABEL, EVEN and the SC_X_* switches from the caller; TEST=sheet|words.
W=/home/claude/work/notes/x-letters-stack-work
C=/root/.cache/stitchcraft/corpus/craft-fonts-16bbfc3d451fad51971ca3f2a28c1e69e279b67c/fonts
export FONTS="serif=$C/liberation-serif/LiberationSerif-Regular.ttf,sans=$C/poppins/Poppins-Regular.ttf"
export SHEET_DIR=$W/out
echo "RUN ${TEST:-sheet} $LABEL ENDS=$SC_X_ENDS RULES=$SC_X_RULES RING=$SC_X_RING EVEN=$EVEN $(date +%H:%M:%S)" >> $W/sheet.tsv
$W/cargo.sh test -q -p stitchcraft-cli --test probe_sheet ${TEST:-sheet} -- --ignored --nocapture 2>&1 | grep --line-buffered -E "^SHEET|^WORD|panicked|^error|warning: unused" >> $W/sheet.tsv
echo "EXIT $LABEL $(date +%H:%M:%S)" >> $W/sheet.tsv
