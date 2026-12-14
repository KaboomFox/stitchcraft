# HANDOFF: M13.95, the photo style sews no outline round its fills

Branch `m13-photo-no-outline` from origin/main d016230c. Scope from the coordinator (narrowed from the
general default, which waits on branch `m13-fill-outline-off`).

## Done
- REQ-AUTO-224 (new) and REQ-AUTO-051 amended. Case `req_auto_224_...` in tests/suite/auto_settings.rs
  (fails on main: photo style sewed sky#2, hut#2, hill#2, sun#2).
- PRESETS photo sets `auto_fill_outline` false (auto/rules.rs).

## Next
Engine suite; photo-style goldens/records only; docs; changelog; roadmap M13.95 + M13.96 (findings); machine row; PR.
