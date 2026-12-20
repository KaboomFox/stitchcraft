# HANDOFF: x/patch-border (EXPERIMENT, never merged, no pull request)

The fill under a satin border: on main, a satin column made of a stroke is sewn over the whole fill under it.
This branch cuts that fill inside the satin's width before it is planned, keeping an overlap, behind the switch
`SC_X_BORDER` (off = main byte for byte). The other digitizer is "C".

Folders: worktree `/home/claude/work/wt/patch-border`, build `/home/claude/work/targets/patch-border`,
notes `/home/claude/work/notes/patch-border-work`. Builds: `CARGO_BUILD_JOBS=1`, `nice -n 19`.

## Status
- [ ] main built (release), copied to notes `bin/stitch-main`
- [ ] step 1: table of satin-over-fill pairs (ours, C), main's rule named, C's method in our words
- [ ] step 2: switch built
- [ ] step 3: scoreboard, seams, corners, byte checks
- [ ] pictures, sew-out files

## Numbers so far
(none yet)
