# HANDOFF: x/letters-stack (EXPERIMENT, never merged)

The question: each lettering rule stopped today for a few jump threads, measured alone with columns' ends as
drawn. With the ends chosen by the order (x/column-ends), which of them now hold? Stacks:

- A main (everything off, ends as drawn); B ends chosen (`SC_X_ENDS=end,rail,ahead,pen`);
- C = B + slanted ends (b, `flat`) + hole cut (c, `hole`); Cb, Cc: each alone on B;
- D = C + slab serif (a, `slab`); Da: slab alone on B;
- E = C + even zigzag on open columns below 2.5 mm, rings left out (`SC_X_RING=off`);
- F = E + rings (area rings among them) at 2.5 mm; F5 = E + rings below 5 mm (open columns stay at 2.5);
- G = everything that held.

A stack holds on a sample when it leaves no more jump threads than A, reads no thicker than A by more than
0.36 fills at the median, and sews no more than 5 % more stitches.

## What was built

1. Branch from x/column-ends (457dc9d84), merged `origin/m15.19-even-zigzag` (26514aa67) and
   `origin/m15.6-ends-serifs` (195d13a3e). Docs conflicts keep this branch's side; code merged by hand in
   `auto/columns.rs` (the ring's `closed` and the flat ends' `kept` both kept).
2. Run-time switches (all off when unset, as on main):
   - `SC_X_ENDS` (x/column-ends): the order chooses an open column's ends (`pipeline/ends.rs`).
   - `SC_X_RULES=flat,hole,slab`: (b) M15.6's slanted ends (`auto/flat.rs`), (c) M15.6's hole cut
     (`auto/corners/opened.rs`), (a) the slab serif left out of M15.6, brought back from its kept code as
     `auto/slab.rs` (`auto::x_rule`).
   - `SC_X_RING=off|MM`: the even zigzag's bound for rings (`auto::x_ring`, `satin_settings::even_zigzag`);
     unset follows `auto_even_zigzag_below_mm`.
   - The even zigzag itself: element settings `auto_even_zigzag_below_mm`, `auto_even_zigzag_open`
     (`stitch lettering --set`, or the probe's `SETTINGS=label:bound:open`).
3. Probes: `apps/stitchcraft-cli/tests/probe_stack.rs` (the table's rows, with `SC-W1128` and the parts
   digitizing makes) and `probe_sheet.rs` (the sew sheet and the letter crops).

## How to run

Notes folder `/home/claude/work/notes/x-letters-stack-work/`: `cargo.sh` (the rules' cargo settings),
`measure.sh` (one probe run), `stacks.sh [A B ...]` (every stack), `table.py` (the table from `rows.tsv`).

## Numbers

(filled in as measured)
