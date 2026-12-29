//! Small letters drawn in 2 shades of a colour, a thin dark line round lighter strokes, sew whole in one thread (`REQ-AUTO-277`,
//! `SC-I0936`), and the smallest without the line (`REQ-AUTO-278`).

// Test code may unwrap, panic and index (clippy.toml allows it in tests).
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use stitchcraft_core::{Budget, Code};
use stitchcraft_engine::auto::{WHOLE_LETTERS, digitized, expand};
use stitchcraft_engine::design::{Design, DesignSettings, Element};
use stitchcraft_plan::profiles::REFERENCE;
use stitchcraft_plan::{Rgb, Thread};
use stitchcraft_testkit::designs::{fill, in_place, in_rows, letter};

const DARK: Thread = Thread::new(Rgb::new(15, 25, 78));
const BLUE: Thread = Thread::new(Rgb::new(24, 44, 143));

/// The letters HTEH, `high` mm high, 0.8 mm apart, each blue strokes 0.5 mm wide with a dark line 0.15 mm wide round them, as a trace
/// leaves them: the blue cut out of the dark. `params` are every shape's.
fn word(high: f64, params: &[(&str, &str)]) -> Vec<Element> {
    let place = |(at, name): (usize, char)| {
        let x = at as f64 * 3.4;
        // The strokes 0.8 mm wide, and those 0.5 mm wide along their middle.
        let outer: Vec<(f64, f64)> = letter(name, high, 0.8).into_iter().map(|(u, v)| (x + u, v)).collect();
        let inner = inset(&outer, 0.15);
        let hole: Vec<(f64, f64)> = inner.iter().rev().copied().collect();
        let params: Vec<(&str, &str)> = params.to_vec();
        [
            in_rows(fill(&format!("{name}{at}line"), &[&outer, &hole], &DARK, &params)),
            in_rows(fill(&format!("{name}{at}"), &[&inner], &BLUE, &params)),
        ]
    };
    "HTEH".chars().enumerate().flat_map(place).collect()
}

/// The upright and level sides of `ring`, clockwise as it is seen, each moved inwards by `by`.
fn inset(ring: &[(f64, f64)], by: f64) -> Vec<(f64, f64)> {
    let count = ring.len();
    let inwards = |from: (f64, f64), to: (f64, f64)| {
        let sign = |along: f64| if along.abs() < 1e-9 { 0.0 } else { along.signum() };
        (-by * sign(to.1 - from.1), by * sign(to.0 - from.0))
    };
    (0..count)
        .map(|at| {
            let (before, here, after) = (ring[(at + count - 1) % count], ring[at], ring[(at + 1) % count]);
            let (a, b) = (inwards(before, here), inwards(here, after));
            (here.0 + a.0 + b.0, here.1 + a.1 + b.1)
        })
        .collect()
}

/// The word 5.2 mm high.
fn design(params: &[(&str, &str)]) -> Design {
    Design::new(word(5.2, params), DesignSettings::default()).unwrap()
}

/// The threads that `design` sews with, the base layer left out, each once.
fn threads(design: &Design) -> Vec<Rgb> {
    let (elements, _) = digitized(design, &Budget::DEFAULT);
    let mut threads: Vec<Rgb> =
        elements.iter().filter(|element| !element.id.as_str().starts_with("stitchcraft:")).map(|element| element.thread.color).collect();
    threads.sort();
    threads.dedup();
    threads
}

#[test]
fn req_auto_277_small_letters_in_2_shades_sew_in_the_one_that_stands_out_most() {
    assert_eq!(threads(&design(&[])), [DARK.color]);
    assert_eq!(threads(&design(&[(WHOLE_LETTERS, "false")])).len(), 2);
    let stitches =
        |params: &[(&str, &str)]| -> usize { in_place(&design(params)).plan.unwrap().blocks.iter().map(|block| block.stitches.len()).sum() };
    let (whole, apart) = (stitches(&[]), stitches(&[(WHOLE_LETTERS, "false")]));
    assert!(whole < apart, "{whole} {apart}");
}

#[test]
fn req_auto_277_an_expanded_word_sews_the_same() {
    let design = design(&[]);
    let (expanded, _) = expand(&design, REFERENCE, &Budget::DEFAULT).unwrap();
    assert_eq!(in_place(&expanded).plan, in_place(&design).plan);
}

#[test]
fn req_auto_278_the_smallest_letters_sew_without_the_line_round_them() {
    // A flat drawing keeps its thin parts, as the logo style does; elsewhere such a letter could merge into its ground.
    let small =
        |params: &[(&str, &str)]| Design::new(word(4.4, &[&[("auto_fill_uneven", "false")], params].concat()), DesignSettings::default()).unwrap();
    assert_eq!(threads(&Design::new(word(4.4, &[]), DesignSettings::default()).unwrap()), [DARK.color]);
    assert_eq!(threads(&small(&[])), [BLUE.color]);
    assert_eq!(threads(&small(&[(WHOLE_LETTERS, "false")])).len(), 2);
    let (_, said) = digitized(&small(&[]), &Budget::DEFAULT);
    let said: Vec<String> = said.iter().filter(|said| said.code == Code::AutoLetterShades).map(ToString::to_string).collect();
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with("info SC-I0936: 4 small letters drawn with a thin line round them sew without it"), "{said:?}");
    let (expanded, _) = expand(&small(&[]), REFERENCE, &Budget::DEFAULT).unwrap();
    assert_eq!(in_place(&expanded).plan, in_place(&small(&[])).plan);
}

#[test]
fn diag_sc_i0936_says_how_many_letters_sew_in_one_shade() {
    let said = |params: &[(&str, &str)], work: u64| -> Vec<String> {
        let (_, said) = digitized(&design(params), &Budget { max_work: work, ..Budget::DEFAULT });
        said.iter().filter(|said| said.code == Code::AutoLetterShades).map(ToString::to_string).collect()
    };
    let all = Budget::DEFAULT.max_work;
    let whole = said(&[], all);
    assert_eq!(whole.len(), 1);
    assert!(whole[0].starts_with("info SC-I0936: 4 small letters drawn in 2 shades of a colour sew in the one that stands out most"), "{whole:?}");
    assert!(said(&[(WHOLE_LETTERS, "false")], all).is_empty());
    // A budget too small for the search says so, and each shade sews as it is drawn.
    let (mut low, mut high) = (0, 1 << 24);
    assert_eq!(said(&[], high), whole);
    while high - low > 1 {
        let middle = u64::midpoint(low, high);
        if said(&[], middle) == whole { high = middle } else { low = middle }
    }
    let short = format!(
        "info SC-I0936: Finding the small letters drawn in 2 shades needed more than the work budget of {low} units, so each shade sews as it is drawn."
    );
    assert_eq!(said(&[], low), [short]);
}
