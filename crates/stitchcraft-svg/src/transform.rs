//! Affine maps: SVG's `transform` attributes, and the root's mapping from user units to millimetres.
//!
//! svgtypes parses the transform lists, but the matrices are built here: its own `Transform` uses the
//! platform's sine, cosine and tangent, which differ in the last bits between operating systems, and
//! StitchCraft's output must be the same everywhere (`docs/src/design/determinism.md`). Rotations and
//! skews therefore use `stitchcraft_core::math`.

use std::str::FromStr;
use stitchcraft_core::math;
use stitchcraft_core::units::{MM_PER_INCH, MM_PER_SVG_PX};

use svgtypes::{Align, Angle, AspectRatio, Length, LengthUnit, Number, TransformListParser, TransformListToken, ViewBox};

/// How far apart, as a fraction, a map's stretches of 2 directions may be and still count as alike: far
/// more than rounding makes of a rotation, far less than any scale a drawing gives on purpose.
const EVEN: f64 = 1e-9;

/// `x' = a·x + c·y + e`, `y' = b·x + d·y + f`: SVG's `matrix(a b c d e f)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: f64,
}

impl Affine {
    /// The map that changes nothing.
    pub const IDENTITY: Affine = Affine { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };

    /// A move by (`tx`, `ty`).
    pub const fn translate(tx: f64, ty: f64) -> Affine {
        Affine { e: tx, f: ty, ..Affine::IDENTITY }
    }

    /// A scale by `sx` across and `sy` down.
    pub const fn scale(sx: f64, sy: f64) -> Affine {
        Affine { a: sx, d: sy, ..Affine::IDENTITY }
    }

    /// A rotation by `degrees`, clockwise on screen (y points down).
    pub fn rotate(degrees: f64) -> Affine {
        let (sin, cos) = math::sin_cos(math::to_radians(degrees));
        Affine { a: cos, b: sin, c: -sin, d: cos, e: 0.0, f: 0.0 }
    }

    /// A turn that takes the x axis the way (`x`, `y`) points, a direction 1 long.
    pub const fn towards(x: f64, y: f64) -> Affine {
        Affine { a: x, b: y, c: -y, d: x, e: 0.0, f: 0.0 }
    }

    /// A skew along x by `degrees`.
    pub fn skew_x(degrees: f64) -> Affine {
        Affine { c: math::tan(math::to_radians(degrees)), ..Affine::IDENTITY }
    }

    /// A skew along y by `degrees`.
    pub fn skew_y(degrees: f64) -> Affine {
        Affine { b: math::tan(math::to_radians(degrees)), ..Affine::IDENTITY }
    }

    /// This map applied after `inner`: `(self × inner)(p) = self(inner(p))`.
    pub fn after(self, inner: Affine) -> Affine {
        let (l, r) = (self, inner);
        Affine {
            a: l.a * r.a + l.c * r.b,
            b: l.b * r.a + l.d * r.b,
            c: l.a * r.c + l.c * r.d,
            d: l.b * r.c + l.d * r.d,
            e: l.a * r.e + l.c * r.f + l.e,
            f: l.b * r.e + l.d * r.f + l.f,
        }
    }

    /// Where the map takes (`x`, `y`).
    pub fn apply(self, x: f64, y: f64) -> (f64, f64) {
        (self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f)
    }

    /// The average of how far the map stretches the x and y axes: how much wider it draws a stroke, as
    /// Ink/Stitch measures it. Exact when the map scales both axes alike; under an uneven scale or a skew
    /// the stroke is drawn wider one way than the other, and this is the middle way.
    pub fn stretch(self) -> f64 {
        (math::hypot(self.a, self.b) + math::hypot(self.c, self.d)) / 2.0
    }

    /// Whether the map stretches every direction alike, give or take rounding: it scales both axes alike
    /// and turns them as one, perhaps mirrored, without a skew. A stroke it draws is then as wide all along
    /// as [`stretch`](Affine::stretch) says.
    pub fn stretches_evenly(self) -> bool {
        // The images of the 2 axes are as long as each other and square to each other.
        let (x, y) = (math::hypot(self.a, self.b), math::hypot(self.c, self.d));
        let square = (self.a * self.c + self.b * self.d).abs();
        (x - y).abs() <= EVEN * x.max(y) && square <= EVEN * x * y
    }

    /// This map with (`x`, `y`) in the place of the origin, as `transform-origin` has it: the point stays where it
    /// is under a turn or a scale.
    pub fn about(self, (x, y): (f64, f64)) -> Affine {
        Affine::translate(x, y).after(self).after(Affine::translate(-x, -y))
    }

    /// Whether the map mirrors what it draws: a turn that runs clockwise runs the other way after it. Its
    /// determinant is negative.
    pub fn mirrors(self) -> bool {
        (self.a * self.d - self.b * self.c).is_sign_negative()
    }

    /// Whether the map flattens the plane onto a line or a point: its determinant is 0, so it has no
    /// inverse. A viewer shows nothing that such a map draws (CSS Transforms 1, transform function lists).
    pub fn flattens(self) -> bool {
        self.a * self.d - self.b * self.c == 0.0
    }

    /// Whether every coefficient is a finite number.
    pub fn is_finite(self) -> bool {
        [self.a, self.b, self.c, self.d, self.e, self.f].iter().all(|v| v.is_finite())
    }

    /// The map that undoes this one; `None` when it flattens the plane, or its inverse is no number.
    pub fn inverse(self) -> Option<Affine> {
        let det = self.a * self.d - self.b * self.c;
        let inverse = Affine {
            a: self.d / det,
            b: -self.b / det,
            c: -self.c / det,
            d: self.a / det,
            e: (self.c * self.f - self.d * self.e) / det,
            f: (self.b * self.e - self.a * self.f) / det,
        };
        (det != 0.0 && inverse.is_finite()).then_some(inverse)
    }

    /// The angle a fill's rows at `degrees` lie at once the map has drawn them, in degrees counter-clockwise
    /// on screen, as a fill's `angle` counts them: the rows' direction taken through the map, as Ink/Stitch
    /// turns a clone's fills (`lib/elements/clone.py` at `d59c9ab`). The move doesn't count, and a map that
    /// takes the direction to nothing gives 0, as Ink/Stitch gives it.
    pub fn turn(self, degrees: f64) -> f64 {
        // Counter-clockwise on screen is up from the x axis, and y points down.
        let (sin, cos) = math::sin_cos(math::to_radians(degrees));
        let (x, y) = (self.a * cos - self.c * sin, self.b * cos - self.d * sin);
        if x == 0.0 && y == 0.0 { 0.0 } else { -math::to_degrees(math::atan2(y, x)) }
    }
}

/// The transform list in `text`, as one map; the reason when `text` is not a transform list.
pub fn parse(text: &str) -> Result<Affine, String> {
    let mut map = Affine::IDENTITY;
    for token in TransformListParser::from(text) {
        let next = match token.map_err(|e| e.to_string())? {
            TransformListToken::Matrix { a, b, c, d, e, f } => Affine { a, b, c, d, e, f },
            TransformListToken::Translate { tx, ty } => Affine::translate(tx, ty),
            TransformListToken::Scale { sx, sy } => Affine::scale(sx, sy),
            TransformListToken::Rotate { angle } => Affine::rotate(angle),
            TransformListToken::SkewX { angle } => Affine::skew_x(angle),
            TransformListToken::SkewY { angle } => Affine::skew_y(angle),
        };
        map = map.after(next);
    }
    if map.is_finite() { Ok(map) } else { Err("its numbers are too large".to_string()) }
}

/// The map of the CSS `transform` property's value `text` (CSS Transforms 1), which a `style` attribute or a style
/// sheet writes otherwise than SVG's attribute: its lengths and angles have units, as `translate(10px, 5%)
/// rotate(45deg)`, and `none` is no transform. A percentage is of `viewport`, the width and height of the
/// viewport in user units. The reason when `text` is no such list; a transform in 3 dimensions isn't read.
pub fn parse_css(text: &str, viewport: (f64, f64)) -> Result<Affine, String> {
    let mut map = Affine::IDENTITY;
    let mut rest = text.trim();
    if rest.eq_ignore_ascii_case("none") {
        return Ok(map);
    }
    if rest.is_empty() {
        return Err("it is empty".to_string());
    }
    while !rest.is_empty() {
        let read = rest.split_once('(').and_then(|(name, after)| after.split_once(')').map(|(arguments, after)| (name, arguments, after)));
        let Some((name, arguments, after)) = read else { return Err(format!("`{}` is not a transform", short(rest))) };
        let name = name.trim();
        map = map.after(function(&name.to_ascii_lowercase(), arguments, viewport).ok_or_else(|| format!("`{}` doesn't read", short(name)))?);
        rest = after.trim_start_matches(|c: char| c == ',' || c.is_whitespace());
    }
    if map.is_finite() { Ok(map) } else { Err("its numbers are too large".to_string()) }
}

/// The start of `text`, as a message quotes it.
fn short(text: &str) -> String {
    text.chars().take(24).collect()
}

/// The map of the CSS transform function `name`, in small letters, of `arguments`.
fn function(name: &str, arguments: &str, (width, height): (f64, f64)) -> Option<Affine> {
    let given: Vec<&str> = arguments.split(|c: char| c == ',' || c.is_whitespace()).filter(|part| !part.is_empty()).collect();
    // CSS reads no length or angle without its unit, but 0, where SVG's attribute reads user units and degrees.
    let measured = |text: &str, zero: bool| zero || text.ends_with(|c: char| c == '%' || c.is_ascii_alphabetic());
    let length = |text: &str, reference: f64| {
        Length::from_str(text).ok().filter(|length| measured(text, length.number == 0.0)).map(|length| user_units(length, reference))
    };
    let number = |text: &str| Number::from_str(text).ok().map(|number| number.0);
    let angle = |text: &str| Angle::from_str(text).ok().filter(|angle| measured(text, angle.number == 0.0)).map(|angle| angle.to_degrees());
    Some(match (name, given.as_slice()) {
        ("matrix", [a, b, c, d, e, f]) => Affine { a: number(a)?, b: number(b)?, c: number(c)?, d: number(d)?, e: number(e)?, f: number(f)? },
        ("translate" | "translatex", [x]) => Affine::translate(length(x, width)?, 0.0),
        ("translate", [x, y]) => Affine::translate(length(x, width)?, length(y, height)?),
        ("translatey", [y]) => Affine::translate(0.0, length(y, height)?),
        ("scale", [both]) => Affine::scale(number(both)?, number(both)?),
        ("scale", [x, y]) => Affine::scale(number(x)?, number(y)?),
        ("scalex", [x]) => Affine::scale(number(x)?, 1.0),
        ("scaley", [y]) => Affine::scale(1.0, number(y)?),
        ("rotate", [turn]) => Affine::rotate(angle(turn)?),
        ("skew" | "skewx", [x]) => Affine::skew_x(angle(x)?),
        ("skew", [x, y]) => Affine { b: math::tan(math::to_radians(angle(y)?)), ..Affine::skew_x(angle(x)?) },
        ("skewy", [y]) => Affine::skew_y(angle(y)?),
        _ => return None,
    })
}

/// The point the `transform-origin` property's value `text` names, in user units: 1 or 2 lengths, percentages of
/// `viewport` or the keywords `left`, `center`, `right`, `top` and `bottom`, which may come in either order. A
/// third value is a depth, which a drawing doesn't have. `None` when it doesn't read.
pub fn origin(text: &str, (width, height): (f64, f64)) -> Option<(f64, f64)> {
    let words: Vec<String> = text.split_ascii_whitespace().map(str::to_ascii_lowercase).collect();
    let (first, second) = match words.as_slice() {
        [one] => (one.as_str(), "center"),
        [first, second] | [first, second, _] => (first.as_str(), second.as_str()),
        _ => return None,
    };
    let down = |word: &str| matches!(word, "top" | "bottom");
    let across = |word: &str| matches!(word, "left" | "right");
    let (x, y) = if down(first) || across(second) { (second, first) } else { (first, second) };
    let place = |word: &str, (least, most): (&str, &str), size: f64| match word {
        "center" => Some(size / 2.0),
        _ if word == least => Some(0.0),
        _ if word == most => Some(size),
        _ => Length::from_str(word).ok().map(|length| user_units(length, size)),
    };
    let at = (place(x, ("left", "right"), width)?, place(y, ("top", "bottom"), height)?);
    (at.0.is_finite() && at.1.is_finite()).then_some(at)
}

/// A length in user units (CSS pixels), for lengths written with a unit: `10mm` is 37.8 user units.
/// Percentages are of `reference`; `em` and `ex` assume CSS's default 16-pixel font.
pub fn user_units(length: Length, reference: f64) -> f64 {
    let px_per_mm = 1.0 / MM_PER_SVG_PX;
    let factor = match length.unit {
        LengthUnit::None | LengthUnit::Px => 1.0,
        LengthUnit::Mm => px_per_mm,
        LengthUnit::Cm => 10.0 * px_per_mm,
        LengthUnit::In => MM_PER_INCH * px_per_mm,
        LengthUnit::Pt => MM_PER_INCH / 72.0 * px_per_mm,
        LengthUnit::Pc => MM_PER_INCH / 6.0 * px_per_mm,
        LengthUnit::Em => 16.0,
        LengthUnit::Ex => 8.0,
        LengthUnit::Percent => reference / 100.0,
    };
    length.number * factor
}

/// Why a viewBox of zero or negative width or height cannot be used: a viewer draws nothing in it.
pub const NO_AREA: &str = "its viewBox has no area";

/// The map from the root element's user units to millimetres, from its `width`, `height`, `viewBox` and
/// `preserveAspectRatio` (SVG 1.1 § 7.8). Without a viewBox a user unit is a CSS pixel, 1/96 inch. With one,
/// a side given in a unit other than % is that long, and a side not given takes the viewBox's shape from
/// the other, as a viewer sizes it (SVG 2). With neither given, the sides are the viewBox's, in pixels. A
/// percentage is of a viewport a file does not have, and counts as not given.
pub fn root_to_mm(width: Option<Length>, height: Option<Length>, view_box: Option<ViewBox>, aspect: AspectRatio) -> Result<Affine, String> {
    // A zero size turns rendering off, and a negative one is an error (SVG 1.1 § 7.7).
    for (name, length) in [("width", width), ("height", height)] {
        if let Some(l) = length
            && l.unit != LengthUnit::Percent
            && (l.number <= 0.0 || l.number.is_nan())
        {
            return Err(format!("its {name} is zero or negative"));
        }
    }
    let px = Affine::scale(MM_PER_SVG_PX, MM_PER_SVG_PX);
    let Some(vb) = view_box else { return Ok(px) };
    if !(vb.w > 0.0 && vb.h > 0.0) {
        return Err(NO_AREA.to_string());
    }
    // The viewport in millimetres.
    let given = |length: Option<Length>| length.filter(|l| l.unit != LengthUnit::Percent).map(|l| user_units(l, 0.0) * MM_PER_SVG_PX);
    let (width, height) = match (given(width), given(height)) {
        (Some(width), Some(height)) => (width, height),
        (Some(width), None) => (width, width * vb.h / vb.w),
        (None, Some(height)) => (height * vb.w / vb.h, height),
        (None, None) => (vb.w * MM_PER_SVG_PX, vb.h * MM_PER_SVG_PX),
    };
    usable(fit(width, height, vb, aspect))
}

/// The map that fits the viewBox `vb` into a viewport `width` by `height` from (0, 0), as `aspect` aligns
/// and scales it (SVG 1.1 § 7.8): the root's into the page, and a symbol's into the clone that shows it.
pub fn fit(width: f64, height: f64, vb: ViewBox, aspect: AspectRatio) -> Affine {
    let (sx, sy) = (width / vb.w, height / vb.h);
    let (fx, fy) = match aspect.align {
        Align::None => return Affine::translate(-vb.x * sx, -vb.y * sy).after(Affine::scale(sx, sy)),
        Align::XMinYMin => (0.0, 0.0),
        Align::XMidYMin => (0.5, 0.0),
        Align::XMaxYMin => (1.0, 0.0),
        Align::XMinYMid => (0.0, 0.5),
        Align::XMidYMid => (0.5, 0.5),
        Align::XMaxYMid => (1.0, 0.5),
        Align::XMinYMax => (0.0, 1.0),
        Align::XMidYMax => (0.5, 1.0),
        Align::XMaxYMax => (1.0, 1.0),
    };
    let s = if aspect.slice { sx.max(sy) } else { sx.min(sy) };
    let (tx, ty) = ((width - vb.w * s) * fx - vb.x * s, (height - vb.h * s) * fy - vb.y * s);
    Affine::translate(tx, ty).after(Affine::scale(s, s))
}

/// `map`, when its numbers are finite: a size so large that the viewBox scales to no number gives none,
/// however the viewBox is fitted to it.
fn usable(map: Affine) -> Result<Affine, String> {
    if map.is_finite() { Ok(map) } else { Err("its size and viewBox give no usable scale".to_string()) }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    fn close(a: (f64, f64), b: (f64, f64)) -> bool {
        (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
    }

    #[test]
    fn req_svg_017_a_map_mirrors_when_it_turns_a_turn_the_other_way() {
        for plain in [
            "scale(2)",
            "rotate(90)",
            "rotate(200) translate(5 6)",
            "matrix(1 1 -1 0 0 0)",
            "matrix(1 1 0 1 0 0)",
            "matrix(1 3 0.1 1 0 0)",
            "skewX(45)",
        ] {
            assert!(!parse(plain).unwrap().mirrors(), "{plain}");
        }
        for mirrored in ["scale(1 -1)", "scale(-1 1)", "matrix(0 1 1 0 0 0)", "matrix(0 -1 -1 0 0 0)", "matrix(1 1 1 0 0 0)", "matrix(1 2 2 1 5 6)"] {
            assert!(parse(mirrored).unwrap().mirrors(), "{mirrored}");
        }
    }

    #[test]
    fn a_map_flattens_when_it_has_no_inverse() {
        for flat in ["scale(0 1)", "scale(1 0)", "scale(0)", "matrix(1 1 1 1 0 0)", "matrix(1 2 2 4 5 6)", "rotate(30) scale(0 1) skewX(10)"] {
            assert!(parse(flat).unwrap().flattens(), "{flat}");
        }
        for kept in ["scale(-1 1)", "rotate(90)", "skewX(80)", "matrix(1 1 1 1.000001 0 0)", "scale(1e-100)"] {
            assert!(!parse(kept).unwrap().flattens(), "{kept}");
        }
    }

    #[test]
    fn transform_lists_apply_right_to_left() {
        // Scale first, then move: (1, 1) → (2, 2) → (12, 2).
        let map = parse("translate(10) scale(2)").unwrap();
        assert!(close(map.apply(1.0, 1.0), (12.0, 2.0)));
        // A quarter turn clockwise on screen takes +x to +y, and +y to −x.
        assert!(close(parse("rotate(90)").unwrap().apply(1.0, 0.0), (0.0, 1.0)));
        assert!(close(parse("rotate(90)").unwrap().apply(0.0, 1.0), (-1.0, 0.0)));
        // Composition multiplies out every coefficient: matrix(1 2 3 4 5 6) × matrix(7 8 9 10 11 12) is
        // matrix(31 46 39 58 52 76).
        let product = parse("matrix(1 2 3 4 5 6) matrix(7 8 9 10 11 12)").unwrap();
        assert!(close(product.apply(0.0, 0.0), (52.0, 76.0)));
        assert!(close(product.apply(1.0, 0.0), (83.0, 122.0)));
        assert!(close(product.apply(0.0, 1.0), (91.0, 134.0)));
        // Rotation about a centre.
        assert!(close(parse("rotate(180 5 5)").unwrap().apply(0.0, 0.0), (10.0, 10.0)));
        assert!(close(parse("skewX(45)").unwrap().apply(0.0, 1.0), (1.0, 1.0)));
        assert!(close(parse("skewY(45)").unwrap().apply(1.0, 0.0), (1.0, 1.0)));
        assert!(close(parse("matrix(1 2 3 4 5 6)").unwrap().apply(1.0, 1.0), (9.0, 12.0)));
        assert_eq!(parse("").unwrap(), Affine::IDENTITY);
        assert!(parse("rotate(").is_err());
        assert!(parse("scale(1e308) scale(1e308)").is_err());
    }

    #[test]
    fn a_map_stretches_strokes_by_its_average_axis() {
        let stretch = |text: &str| parse(text).unwrap().stretch();
        assert!((stretch("translate(7 9)") - 1.0).abs() < 1e-12, "a move stretches nothing");
        assert!((stretch("scale(2 4)") - 3.0).abs() < 1e-12);
        assert!((stretch("scale(-2)") - 2.0).abs() < 1e-12, "a mirror is as wide");
        assert!((stretch("rotate(30) scale(2)") - 2.0).abs() < 1e-12);
        // The y axis skewed to (1, 1) is √2 long; the x axis is not stretched.
        assert!((stretch("skewX(45)") - (1.0 + 2.0_f64.sqrt()) / 2.0).abs() < 1e-12);
        assert!((stretch("matrix(3 4 0 1 5 6)") - 3.0).abs() < 1e-12);
    }

    #[test]
    fn a_map_stretches_evenly_when_it_scales_alike_and_does_not_skew() {
        let even = |text: &str| parse(text).unwrap().stretches_evenly();
        for text in ["translate(7 9)", "scale(-2)", "rotate(30) scale(1000)", "rotate(17 4 4) scale(3 -3)", "matrix(1000 0 0 1000.000000000001 0 0)"]
        {
            assert!(even(text), "{text}");
        }
        // Scaled more one way, skewed, or with axes as long as each other but not square to each other.
        for text in ["scale(1 3)", "skewX(30)", "matrix(1000 0 0 1000.001 0 0)", "matrix(1000 0 600 800 0 0)", "matrix(1000 0 0.001 1000 0 0)"] {
            assert!(!even(text), "{text}");
        }
        // Rounding, not a skew: axes 1000 long that lean toward each other by half a billionth of a radian.
        assert!(even("matrix(1000 0 0.0000005 1000 0 0)"));
    }

    #[test]
    fn a_map_s_inverse_undoes_it() {
        for text in ["translate(7 9)", "rotate(30 4 5) scale(2 3)", "matrix(1 2 3 4 5 6)", "skewX(20) translate(-3 1)"] {
            let map = parse(text).unwrap();
            let (back, (x, y)) = (map.inverse().unwrap(), map.apply(3.0, -2.0));
            assert!(close(back.apply(x, y), (3.0, -2.0)), "{text}");
            assert!(close(map.after(back).apply(1.5, 2.5), (1.5, 2.5)), "{text}");
        }
        // A map that flattens the plane has none, and nor does one whose inverse is too large to be a number.
        assert_eq!(parse("scale(0 1)").unwrap().inverse(), None);
        assert_eq!(parse("matrix(1e-309 0 0 1 0 0)").unwrap().inverse(), None);
        assert!(parse("matrix(1e-300 0 0 1 0 0)").unwrap().inverse().is_some());
    }

    #[test]
    fn a_map_turns_a_fill_s_rows_with_it_as_ink_stitch_turns_a_clone_s() {
        let turn = |text: &str, degrees: f64| parse(text).unwrap().turn(degrees);
        let about = |turned: f64, expected: f64| (turned - expected).abs() < 1e-9;
        // A quarter turn clockwise on screen takes rows at 0° to -90°, and rows at 30° to -60°; a move turns
        // nothing.
        assert!(about(turn("rotate(90)", 0.0), -90.0));
        assert!(about(turn("rotate(90) translate(50 7)", 30.0), -60.0));
        assert!(about(turn("translate(5 5)", 30.0), 30.0));
        // A mirror turns 30° to 150°, the same rows, and a scale along one axis tilts them.
        assert!(about(turn("scale(-1 1)", 30.0), 150.0));
        assert!(about(turn("scale(1 2)", 45.0), 63.43494882292201));
        // Exact quarter and half turns, whose rows lie along an axis.
        assert_eq!(turn("matrix(0 1 -1 0 0 0)", 0.0), -90.0);
        assert_eq!(turn("scale(-1)", 0.0), -180.0);
        // A map that takes the rows' direction to nothing gives 0.
        assert_eq!(turn("scale(0)", 30.0), 0.0);
    }

    #[test]
    fn lengths_convert_to_user_units() {
        let px = |text: &str| user_units(Length::from_str(text).unwrap(), 200.0);
        assert!((px("25.4mm") - 96.0).abs() < 1e-9);
        assert!((px("1in") - 96.0).abs() < 1e-9);
        assert!((px("72pt") - 96.0).abs() < 1e-9);
        assert!((px("6pc") - 96.0).abs() < 1e-9);
        assert!((px("2.54cm") - 96.0).abs() < 1e-9);
        assert_eq!((px("3"), px("3px"), px("1em"), px("1ex"), px("50%")), (3.0, 3.0, 16.0, 8.0, 100.0));
    }

    #[test]
    fn the_root_maps_user_units_to_millimetres() {
        let length = |t: &str| Some(Length::from_str(t).unwrap());
        let view_box = |t: &str| Some(ViewBox::from_str(t).unwrap());
        let aspect = |t: &str| AspectRatio::from_str(t).unwrap();
        // No viewBox: user units are CSS pixels.
        assert!(close(root_to_mm(length("100mm"), length("50mm"), None, aspect("xMidYMid")).unwrap().apply(96.0, 0.0), (25.4, 0.0)));
        // A viewBox in millimetres: Inkscape's usual document.
        let mm = root_to_mm(length("210mm"), length("297mm"), view_box("0 0 210 297"), aspect("xMidYMid")).unwrap();
        assert!(close(mm.apply(105.0, 148.5), (105.0, 148.5)));
        // A viewBox with an origin, scaled to fit and centred ("meet").
        let meet = root_to_mm(length("100mm"), length("50mm"), view_box("10 10 50 50"), aspect("xMidYMid")).unwrap();
        assert!(close(meet.apply(10.0, 10.0), (25.0, 0.0)));
        assert!(close(meet.apply(60.0, 60.0), (75.0, 50.0)));
        let slice = root_to_mm(length("100mm"), length("50mm"), view_box("0 0 50 50"), aspect("xMinYMin slice")).unwrap();
        assert!(close(slice.apply(50.0, 50.0), (100.0, 100.0)));
        let stretch = root_to_mm(length("100mm"), length("50mm"), view_box("0 0 50 50"), aspect("none")).unwrap();
        assert!(close(stretch.apply(50.0, 50.0), (100.0, 50.0)));
        // No size: the viewBox's own size in pixels.
        assert!(close(root_to_mm(None, None, view_box("0 0 96 96"), aspect("xMidYMid")).unwrap().apply(96.0, 96.0), (25.4, 25.4)));
        let flat = Some(ViewBox::new(0.0, 0.0, 0.0, 10.0));
        assert_eq!(root_to_mm(length("10mm"), length("10mm"), flat, aspect("xMidYMid")), Err("its viewBox has no area".to_string()));
        let low = Some(ViewBox::new(0.0, 0.0, 10.0, 0.0));
        assert_eq!(root_to_mm(length("10mm"), length("10mm"), low, aspect("xMidYMid")), Err("its viewBox has no area".to_string()));
        // A viewBox with an origin and a scale other than 1, under each kind of alignment.
        let origin = |align: &str| root_to_mm(length("100mm"), length("100mm"), view_box("10 20 200 100"), aspect(align)).unwrap();
        assert!(close(origin("xMidYMid").apply(10.0, 20.0), (0.0, 25.0)));
        assert!(close(origin("xMidYMid").apply(210.0, 120.0), (100.0, 75.0)));
        assert!(close(origin("none").apply(10.0, 20.0), (0.0, 0.0)));
        assert!(close(origin("none").apply(210.0, 120.0), (100.0, 100.0)));
        let tall = root_to_mm(length("100mm"), length("200mm"), view_box("10 20 200 100"), aspect("none")).unwrap();
        assert!(close(tall.apply(10.0, 20.0), (0.0, 0.0)));
        assert!(close(tall.apply(210.0, 120.0), (100.0, 200.0)));
        assert_eq!(root_to_mm(length("0"), None, None, aspect("xMidYMid")), Err("its width is zero or negative".to_string()));
        assert!(root_to_mm(None, length("-1mm"), view_box("0 0 10 10"), aspect("xMidYMid")).is_err());
        // A relative size is the viewBox's own, in pixels.
        assert!(close(root_to_mm(length("50%"), None, view_box("0 0 96 96"), aspect("xMidYMid")).unwrap().apply(96.0, 0.0), (25.4, 0.0)));
    }
}
