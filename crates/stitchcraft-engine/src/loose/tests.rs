//! Cases of the loose thread that shows, and of the share of its place that each thread keeps (`REQ-AUTO-274`).

// Test code may unwrap (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::cast_possible_truncation, clippy::cast_sign_loss)]

use stitchcraft_core::{Budget, Point};
use stitchcraft_plan::{ElementRef, PlanBuilder, Provenance, Rgb, Role, StitchPlan, Thread};

use super::{kept, shown};

const RED: Rgb = Rgb::new(200, 0, 0);
const BLUE: Rgb = Rgb::new(0, 0, 200);

/// What a thread does next.
enum Do {
    /// Sews rows 0.3 mm apart from the first corner of a box to the other.
    Rows([f64; 4]),
    /// Jumps to a place and sews on there.
    Jump(f64, f64),
    /// Asks for a trim, which the machine leaves out.
    Trim,
}

/// A plan of `turns`, each a thread and what it does.
fn plan(turns: &[(Rgb, &[Do])]) -> StitchPlan {
    let origin = Provenance::new(ElementRef::from_index(0).unwrap(), Role::Top);
    let p = |x: f64, y: f64| Point::new(x, y).unwrap();
    let mut made: Option<PlanBuilder> = None;
    for (colour, does) in turns {
        let builder = match made.as_mut() {
            Some(builder) => {
                builder.change_thread(Thread::new(*colour));
                builder
            }
            None => made.insert(PlanBuilder::new(Thread::new(*colour))),
        };
        for what in *does {
            match *what {
                Do::Rows([x0, y0, x1, y1]) => {
                    for row in 0..=((y1 - y0) / 0.3).round() as u32 {
                        let y = y0 + 0.3 * f64::from(row);
                        let ends = if row % 2 == 0 { [x0, x1] } else { [x1, x0] };
                        ends.iter().for_each(|&x| builder.stitch(p(x, y), origin));
                    }
                }
                Do::Trim => builder.trim(None),
                Do::Jump(x, y) => {
                    builder.jump(p(x, y), origin);
                    builder.stitch(p(x, y), origin);
                }
            }
        }
    }
    made.unwrap().finish()
}

fn loose(turns: &[(Rgb, &[Do])]) -> f64 {
    shown(&plan(turns), &mut Budget::DEFAULT.meter()).unwrap()
}

#[test]
fn req_auto_274_loose_thread_shows_on_bare_cloth_and_on_another_colour() {
    // 2 red patches 20 mm apart, and the red thread from one to the other.
    let patches = [Do::Rows([0.0, 0.0, 5.0, 3.0]), Do::Jump(25.0, 3.0), Do::Rows([25.0, 3.0, 30.0, 6.0])];
    let bare = loose(&[(RED, &patches)]);
    assert!((bare - 20.0).abs() < 0.7, "{bare}");
    let over = loose(&[(BLUE, &[Do::Rows([5.0, -3.0, 25.0, 9.0])]), (RED, &patches)]);
    assert!((over - bare).abs() < 0.7, "{over}");
}

#[test]
fn req_auto_274_loose_thread_that_a_later_stitch_covers_or_that_lies_on_its_own_colour_doesnt_show() {
    let patches = || [Do::Rows([0.0, 0.0, 5.0, 3.0]), Do::Jump(25.0, 3.0), Do::Rows([25.0, 3.0, 30.0, 6.0])];
    // Blue sews over the whole way, and over half of it.
    let covered = loose(&[(RED, &patches()), (BLUE, &[Do::Rows([4.0, -3.0, 26.0, 9.0])])]);
    assert!(covered < 0.3, "{covered}");
    let half = loose(&[(RED, &patches()), (BLUE, &[Do::Rows([4.0, -3.0, 15.0, 9.0])])]);
    assert!((half - 10.0).abs() < 0.7, "{half}");
    // Red lies under it, and red under blue under it.
    let own = loose(&[(RED, &[Do::Rows([4.0, -3.0, 26.0, 9.0]), Do::Jump(5.0, 3.0), Do::Jump(25.0, 3.0)])]);
    assert!(own < 0.7, "{own}");
    let buried = loose(&[(RED, &[Do::Rows([4.0, -3.0, 26.0, 9.0])]), (BLUE, &[Do::Rows([4.0, -3.0, 26.0, 9.0])]), (RED, &patches())]);
    assert!((buried - 20.0).abs() < 1.7, "{buried}");
}

#[test]
fn req_auto_274_a_thread_keeps_the_cells_where_no_other_shows() {
    let meter = || Budget::DEFAULT.meter();
    let (red, blue) = ([Do::Rows([0.0, 0.0, 20.0, 10.0])], [Do::Rows([30.0, 0.0, 50.0, 10.0])]);
    let whole = plan(&[(RED, &red), (BLUE, &blue)]);
    assert_eq!(kept(&whole, &whole, &mut meter()), Ok(1.0));
    // Blue over a quarter of the red: red keeps three quarters and blue all, however large blue is.
    let quarter = plan(&[(RED, &red), (BLUE, &blue), (BLUE, &[Do::Rows([15.0, 0.0, 20.0, 10.0])])]);
    let share = kept(&whole, &quarter, &mut meter()).unwrap();
    assert!((share - 0.75).abs() < 0.03, "{share}");
    // Cloth that is left bare is no other thread.
    assert_eq!(kept(&whole, &plan(&[(BLUE, &blue)]), &mut meter()), Ok(1.0));
}

#[test]
fn req_auto_274_what_needs_more_work_than_there_is_measures_nothing() {
    let plan = plan(&[(RED, &[Do::Rows([0.0, 0.0, 5.0, 3.0]), Do::Jump(25.0, 3.0)])]);
    let little = || Budget { max_work: 10, ..Budget::DEFAULT };
    assert!(shown(&plan, &mut little().meter()).is_err() && kept(&plan, &plan, &mut little().meter()).is_err());
}

#[test]
fn req_auto_274_the_first_stitch_after_a_jump_covers_its_thread() {
    let patch = [Do::Rows([0.0, 0.0, 5.0, 3.0]), Do::Jump(25.0, 3.0)];
    // One blue row, just along the way.
    let covered = loose(&[(RED, &patch), (BLUE, &[Do::Rows([4.0, 3.0, 26.0, 3.0])])]);
    assert!(covered < 0.7, "{covered}");
}

#[test]
fn req_auto_274_a_thread_s_place_is_told_to_the_thread_s_width() {
    let meter = || Budget::DEFAULT.meter();
    let red = [Do::Rows([0.0, 0.0, 20.0, 10.0])];
    let covered = |over: [f64; 4]| kept(&plan(&[(RED, &red)]), &plan(&[(RED, &red), (BLUE, &[Do::Rows(over)])]), &mut meter()).unwrap();
    // A tenth is covered, at one side and at the other.
    for over in [[0.0, 0.0, 20.0, 0.9], [0.0, 0.0, 1.9, 10.0]] {
        assert!((covered(over) - 0.9).abs() < 0.03, "{}", covered(over));
    }
}

#[test]
fn req_auto_274_a_jump_s_thread_is_looked_at_all_along_it() {
    // 1 mm in 5 steps, the first of which lies on the red it leaves.
    let short = loose(&[(RED, &[Do::Rows([0.0, 0.0, 5.0, 3.0]), Do::Jump(6.0, 3.0)])]);
    assert!((short - 0.8).abs() < 1e-9, "{short}");
}

#[test]
fn req_auto_274_a_trim_that_the_machine_leaves_out_cuts_no_thread() {
    let way = |trims: usize| {
        let mut does = vec![Do::Rows([0.0, 0.0, 5.0, 3.0])];
        does.extend((0..trims).map(|_| Do::Trim));
        does.extend([Do::Jump(25.0, 3.0), Do::Rows([25.0, 3.0, 30.0, 6.0])]);
        loose(&[(RED, &does)])
    };
    assert!(way(0) > 19.0);
    assert_eq!(way(1), way(0));
}
