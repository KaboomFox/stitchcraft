//! A column that automatic digitizing made starts at the end nearer the piece sewn before it, and ends at the
//! end nearer the piece sewn after it (`REQ-AUTO-223`, M13.83).
//!
//! The failing case is a sun drawn in code, as M13.78 drew it: a disc 17.6 mm in radius in one thread and 8
//! rays round it in another, lines 5.6 mm wide from 21 to 35 mm from the middle, drawn outwards and inwards by
//! turns. Each ray sewed from its drawn start to its drawn end, so after a ray drawn outwards the needle went
//! from its outer end to the middle of the next ray: 4 moves of 24.5 mm, 148.7 mm in all. A rule here names no
//! picture: the sun is a test case.

// Test code may unwrap and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code, math};
use stitchcraft_engine::design::{Cap, Design, DesignSettings, Element};
use stitchcraft_engine::plan;
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{StitchKind, StitchPlan, Thread};
use stitchcraft_testkit::designs::{RED, along, capped, fill, in_place, outlined, polylines, stroke, widened};
use stitchcraft_testkit::pictures::GOLD;

/// The middle of the sun.
const MIDDLE: (f64, f64) = (50.0, 50.0);

/// The point `radius` mm from the middle in the direction `degrees`.
fn at(degrees: f64, radius: f64) -> (f64, f64) {
    let (sin, cos) = math::sin_cos(degrees.to_radians());
    (MIDDLE.0 + radius * cos, MIDDLE.1 + radius * sin)
}

/// The sun: the disc, and 8 rays round it drawn as one path, outwards and inwards by turns.
fn sun() -> Design {
    let ring: Vec<(f64, f64)> = (0..64).map(|k| at(f64::from(k) * 360.0 / 64.0, 17.6)).collect();
    let rays: Vec<[(f64, f64); 2]> = (0..8)
        .map(|k| {
            let degrees = 270.0 + f64::from(k) * 45.0;
            let (inner, outer) = (at(degrees, 21.0), at(degrees, 35.0));
            if k % 2 == 0 { [inner, outer] } else { [outer, inner] }
        })
        .collect();
    let lines: Vec<&[(f64, f64)]> = rays.iter().map(<[(f64, f64); 2]>::as_slice).collect();
    let rays = outlined(capped(widened(along("rays", polylines(&lines), &RED, &[]), 5.6), Cap::Round));
    Design::new(vec![outlined(fill("disc", &[&ring], &GOLD, &[])), rays], DesignSettings::default()).unwrap()
}

/// The moves of `plan` between 2 stitches of the thread `thread`, each in millimetres.
fn moves(plan: &StitchPlan, thread: &Thread) -> Vec<f64> {
    let mut moves = Vec::new();
    for block in plan.blocks.iter().filter(|block| block.thread == *thread) {
        let (mut last, mut jumping) = (None, false);
        for stitch in &block.stitches {
            match stitch.kind {
                StitchKind::Normal => {
                    if let (true, Some(from)) = (jumping, last) {
                        moves.push(stitch.at.distance(from));
                    }
                    (jumping, last) = (false, Some(stitch.at));
                }
                StitchKind::Jump => jumping = true,
                StitchKind::Trim | StitchKind::Stop => {}
            }
        }
    }
    moves
}

#[test]
fn req_auto_223_the_rays_of_a_sun_start_and_end_at_their_nearer_ends() {
    let plan = in_place(&sun()).plan.unwrap();
    let rays = moves(&plan, &RED);
    // The rays' thread moves as often as before, 7 times, and no move runs from a ray's far end to the middle
    // of the next: each is shorter than the 24.5 mm such a move was, and together they are far shorter than
    // the 148.7 mm they were.
    let total: f64 = rays.iter().sum();
    assert_eq!(rays.len(), 7, "{rays:?}");
    assert!(rays.iter().all(|&length| length < 20.0) && total < 100.0, "{rays:?} {total}");
}

#[test]
fn req_auto_223_a_column_a_person_drew_sews_the_way_it_is_drawn() {
    // The same 2 columns drawn as satin columns of a design read with its own settings: not automatic, they
    // keep their drawn start, and the plan records no turn.
    let column = |id: &str, from: f64| stroke(id, &[((from, 0.0), 20.0)], &RED, &[("satin_column", "true"), ("end_at_nearest_point", "false")]);
    let design = Design::new(vec![widened(column("a", 0.0), 2.0), widened(column("b", 25.0), 2.0)], DesignSettings::default()).unwrap();
    let outcome = plan(&design, REFERENCE, &Budget::DEFAULT);
    assert!(outcome.diagnostics.iter().all(|said| said.code != Code::AutoEndsLeft));
    let plan = outcome.plan.unwrap();
    let first: Vec<f64> = plan.stitches().filter(|s| s.kind == StitchKind::Normal).map(|s| s.at.x()).take(1).collect();
    assert!(first[0] < 2.0, "{first:?}");
}

/// Rows of automatic lines 1.5 mm wide, `count` in all, 10 to a row, each 4 mm long and drawn right to left,
/// 2 mm apart: each sews as a satin column that the order may turn.
fn row(count: u32) -> Design {
    let lines: Vec<Element> = (0..count)
        .map(|k| {
            let (x, y) = (f64::from(k % 10) * 6.0, f64::from(k / 10) * 5.0);
            outlined(widened(along(&format!("line-{k}"), polylines(&[&[(x + 4.0, y), (x, y)]]), &RED, &[]), 1.5))
        })
        .collect();
    Design::new(lines, DesignSettings::default()).unwrap()
}

#[test]
fn diag_sc_i0929_choosing_ends_stops_where_the_work_runs_out() {
    // With the default budget the order chooses every column's ends and says nothing.
    let said =
        |budget: &Budget| plan(&row(40), REFERENCE, budget).diagnostics.into_iter().filter(|d| d.code == Code::AutoEndsLeft).collect::<Vec<_>>();
    assert!(said(&Budget::DEFAULT).is_empty());
    // With work enough for each element but not for weighing every column of the row, it stops and names the
    // column it stopped at; the design still sews.
    let budget = Budget { max_work: WORK, ..Budget::DEFAULT };
    let found = said(&budget);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].element.as_ref().is_some_and(|id| id.as_str().starts_with("line-")) && found[0].message.contains(&format!("{WORK} units")));
    assert!(plan(&row(40), REFERENCE, &budget).plan.is_some());
}

/// The work budget of the case above.
const WORK: u64 = 7_000;
