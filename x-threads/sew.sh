# sew.sh NAME BIN SWITCHES
cd /home/claude/work/notes/threads-work/ocr; export SC_X_OVER=$3
for f in svg/*-[345].svg; do n=$(basename $f .svg); [ -f sew/$n-$1.pes ] || nice -n 12 ../bin/$2 plan $f --auto $4 -p brother-pe800-5x7 --report sew/$n-$1.json -o sew/$n-$1.pes > sew/$n-$1.log 2>&1; done
