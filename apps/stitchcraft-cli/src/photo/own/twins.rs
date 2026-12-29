//! Colours of a flat drawing that look alike in thread are one (`REQ-CLI-058`; `docs/src/design/image-to-embroidery.md` ›
//! Colours too alike for 2 spools).
//!
//! **Why.** A drawing put together from several files often has 2 yellows or 2 blacks that nobody chose. Traced in each, it
//! asks for a spool more and often a stop more, and on cloth the 2 look the same.
//!
//! **How alike.** By CIEDE2000, which follows the eye better than HyAB does between dark or strong colours: 2 navies 3.8
//! apart by it are more than 11 apart by HyAB. 2 colours near black are alike from farther off ([`BLACKS`]).
//!
//! The commonest colour of those alike stays. A colour joins one that stays, never one that has joined another, so a row of
//! shades, each like the next, doesn't end up as one.

use stitchcraft_plan::Rgb;
use stitchcraft_plan::palette::color::{Lab, ciede2000};

use super::Found;

/// 2 colours nearer each other than this (CIEDE2000) sew in one thread. Of 98 drawings, those that look the same on
/// screen lay up to 3.8 apart, and the nearest 2 that don't, a pale and a bright yellow, 7.1.
const ALIKE: f64 = 4.0;
/// 2 colours near black ([`black`]) nearer than this do too: they lay 6.3 to 8 apart.
const BLACKS: f64 = 9.0;
/// The most lightness, and the most chroma, of a colour near black: a navy as dark is far more colourful.
const BLACK: (f64, f64) = (15.0, 6.0);

/// `found` with those too alike joined, in the order they came, and each colour that joined another with that one. One of `kept` neither
/// joins another nor takes one in: a person who names a colour wants it told from the rest.
pub fn joined(found: Vec<Found>, kept: &[Rgb]) -> (Vec<Found>, Vec<[Rgb; 2]>) {
    let mut order: Vec<(usize, Found)> = found.into_iter().enumerate().collect();
    order.sort_by(|(_, a), (_, b)| b.pixels.total_cmp(&a.pixels));
    let mut stay: Vec<(usize, Found)> = Vec::new();
    let mut joins = Vec::new();
    for (at, one) in order {
        let free = |rgb: Rgb| !kept.contains(&rgb);
        let near =
            stay.iter_mut().filter(|(_, other)| free(one.rgb) && free(other.rgb)).filter_map(|(_, other)| Some((alike(one.rgb, other.rgb)?, other)));
        match near.min_by(|(a, _), (b, _)| a.total_cmp(b)) {
            Some((_, other)) => {
                other.pixels += one.pixels;
                joins.push([one.rgb, other.rgb]);
            }
            None => stay.push((at, one)),
        }
    }
    stay.sort_by_key(|(at, _)| *at);
    (stay.into_iter().map(|(_, one)| one).collect(), joins)
}

/// How far apart 2 colours are that look the same in thread; `None` for 2 that don't.
fn alike(a: Rgb, b: Rgb) -> Option<f64> {
    let [a, b] = [a, b].map(Lab::from_rgb);
    let far = ciede2000(a, b);
    let most = if black(a) && black(b) { BLACKS } else { ALIKE };
    (far < most).then_some(far)
}

/// Whether a colour is near black.
fn black(is: Lab) -> bool {
    is.l <= BLACK.0 && is.chroma() <= BLACK.1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(hex: u32) -> Rgb {
        Rgb::from_hex(hex)
    }

    /// What is left of the colours `all`, each with its pixels, and what joined what.
    fn left(all: &[(u32, f64)], kept: &[u32]) -> (Vec<(Rgb, f64)>, Vec<[Rgb; 2]>) {
        let found = all.iter().map(|&(hex, pixels)| Found { rgb: rgb(hex), pixels }).collect();
        let kept: Vec<Rgb> = kept.iter().map(|&hex| rgb(hex)).collect();
        let (left, joins) = joined(found, &kept);
        (left.into_iter().map(|one| (one.rgb, one.pixels)).collect(), joins)
    }

    #[test]
    fn req_cli_058_2_colours_that_look_the_same_in_thread_are_the_commoner_one() {
        // 2 yellows, 2 oranges and 2 navies of drawn logos. The rarer joins the commoner, wherever it stands in the row.
        for (one, other) in [(0xfc_d213, 0xfd_d527), (0xf3_711f, 0xf3_6617), (0x18_1056, 0x22_164c)] {
            let both = [(one, 900.0), (0xff_ffff, 500.0), (other, 100.0)];
            assert_eq!(left(&both, &[]), (vec![(rgb(one), 1000.0), (rgb(0xff_ffff), 500.0)], vec![[rgb(other), rgb(one)]]));
            let turned = [(one, 100.0), (0xff_ffff, 500.0), (other, 900.0)];
            assert_eq!(left(&turned, &[]), (vec![(rgb(0xff_ffff), 500.0), (rgb(other), 1000.0)], vec![[rgb(one), rgb(other)]]));
        }
        // Of 2 as common the first stays.
        assert_eq!(left(&[(0xfc_d213, 5.0), (0xfd_d527, 5.0)], &[]).1, [[rgb(0xfd_d527), rgb(0xfc_d213)]]);
    }

    #[test]
    fn req_cli_058_colours_told_apart_in_thread_stay() {
        // A pale and a bright yellow, 7.1 apart, and 2 greys farther apart than 2 blacks may be, by lightness alone.
        for pair in [[0xf6_f286, 0xff_fd4d], [0x80_8080, 0x8c_8c8c]] {
            let far = ciede2000(Lab::from_rgb(rgb(pair[0])), Lab::from_rgb(rgb(pair[1])));
            assert!((ALIKE..BLACKS).contains(&far), "{far}");
            assert_eq!(left(&pair.map(|hex| (hex, 9.0)), &[]).0.len(), 2);
        }
    }

    #[test]
    fn req_cli_058_colours_near_black_join_from_farther_off() {
        assert_eq!(left(&[(0, 9.0), (0x23_1f20, 3.0)], &[]).1, [[rgb(0x23_1f20), rgb(0)]]);
        // Not with one that is lighter or more colourful than a black, at a distance at which 2 blacks join.
        for other in [0x2b_2b2b, 0x19_1923] {
            let (far, is) = (ciede2000(Lab::from_rgb(rgb(0x18_1818)), Lab::from_rgb(rgb(other))), Lab::from_rgb(rgb(other)));
            assert!((ALIKE..BLACKS).contains(&far) && !black(is), "{other:06x}: {far}, {is:?}");
            assert_eq!(left(&[(0x18_1818, 9.0), (other, 3.0)], &[]).1, Vec::<[Rgb; 2]>::new());
        }
        // Both bounds count what lies on them.
        for (l, a, is) in [(15.0, 6.0, true), (15.1, 0.0, false), (5.0, 6.1, false)] {
            assert_eq!(black(Lab { l, a, b: 0.0 }), is);
        }
    }

    #[test]
    fn req_cli_058_a_row_of_shades_keeps_every_other_one_and_a_colour_joins_the_nearest() {
        let greys = [0x80_8080, 0x85_8585, 0x8a_8a8a].map(|hex| (hex, 1.0));
        let apart = |a: usize, b: usize| ciede2000(Lab::from_rgb(rgb(greys[a].0)), Lab::from_rgb(rgb(greys[b].0)));
        assert!(apart(0, 1) < ALIKE && apart(1, 2) < ALIKE);
        // The middle one, the rarest, joins the nearer of the 2 that stay, though the other is commoner.
        let far = [(0x80_8080, 9.0), (0x8b_8b8b, 8.0), (0x86_8686, 1.0)];
        let (stay, joins) = left(&far, &[]);
        assert_eq!((stay.len(), joins), (2, vec![[rgb(0x86_8686), rgb(0x8b_8b8b)]]));
    }

    #[test]
    fn req_cli_058_a_colour_named_to_keep_neither_joins_another_nor_takes_one_in() {
        let both = [(0xfc_d213, 9.0), (0xfd_d527, 3.0)];
        for kept in [0xfc_d213, 0xfd_d527] {
            assert_eq!(left(&both, &[kept]), (both.map(|(hex, pixels)| (rgb(hex), pixels)).to_vec(), Vec::new()));
        }
    }
}
