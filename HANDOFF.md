# HANDOFF: x/fill-stitch (EXPERIMENT lane, never merged)

Cut from `origin/x/small-text` 960adcd7. Question: our longest stitch (median 4.0 to 4.3 mm) is behind C's (3.0 to 3.2)
on every kind; 35 % of fill stitches sit at 4.0 to 4.5 mm because a fill's longest stitch defaults to 4 mm.
Switches to build: `SC_X_FILL=3` (fills of automatic digitizing sew with a 3 mm longest stitch), with
`SC_X_SMALL=rows`, and satin / run switches if C's source shows a reason.

Notes folder `/home/claude/work/notes/fill-stitch-work`, build folder `/home/claude/work/targets/fill-stitch`.

## Status

- Step 0: branch cut, nothing built yet.
