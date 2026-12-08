//! Where the cap's grid lies: a change to one shape leaves the needle points the cap keeps of another alone.

use super::*;

/// `points` moved by (`dx`, `dy`).
fn moved_by(points: Vec<(f64, f64)>, dx: f64, dy: f64) -> Vec<(f64, f64)> {
    points.into_iter().map(|(x, y)| (x + dx, y + dy)).collect()
}

/// The needle points of `element`'s stitches that `plan` sews.
fn kept(plan: &StitchPlan, element: &str) -> Vec<Point> {
    let at = plan.elements.iter().position(|id| id.as_str() == element).and_then(ElementRef::from_index).unwrap();
    plan.stitches().filter(|s| s.kind == StitchKind::Normal && s.origin.element == Some(at)).map(|s| s.at).collect()
}

/// A zigzag 3.7 mm wide, sewn first at (`x`, 0.3) or else last, then rows 4 mm wide turned by 17 degrees and,
/// over them, 4 fills of a zigzag, both at (10.37, 5.21), capped: the needle points the cap keeps of the rows.
fn rows_kept(x: f64, first: bool, (rows_apart, over_apart): (f64, f64)) -> Vec<Point> {
    let mark = ("mark", Role::Top, moved_by(zigzag(3.7, 0.53), x, 0.3 + x * 0.6));
    // sin and cos of 17 degrees.
    let (sin, cos) = (0.292_371_704_7, 0.956_304_755_9);
    let turned: Vec<(f64, f64)> = rows(4.0, rows_apart).into_iter().map(|(x, y)| (x * cos - y * sin, x * sin + y * cos)).collect();
    let under = ("under", Role::Top, moved_by(turned, 10.37, 5.21));
    let over = ("over", Role::Top, moved_by(zigzag(4.0, over_apart), 10.37, 5.21));
    let mut sewn = if first { plan(&[mark, under, over]) } else { plan(&[under, over, mark]) };
    let (capped, _, _) = cap(&mut sewn, &rules());
    assert!(capped.unwrap().took());
    kept(&sewn, "under")
}

#[test]
fn probe_the_first_shape_moves_the_cap_s_choices_elsewhere() {
    for apart in [(0.25, 0.0625), (0.3125, 0.078), (0.29, 0.081)] {
        let at = rows_kept(0.0, true, apart);
        let mut line = format!("{apart:?}: {} |", at.len());
        for x in [0.01, 0.03, 0.05, 0.08, 0.2, 0.37] {
            let other = rows_kept(x, true, apart);
            line += &format!(" x{x}: {}{}", other.len(), if at == other { "" } else { "*" });
        }
        let last = rows_kept(0.0, false, apart);
        line += &format!(" last: {}{}", last.len(), if at == last { "" } else { "*" });
        eprintln!("{line}");
    }
}
