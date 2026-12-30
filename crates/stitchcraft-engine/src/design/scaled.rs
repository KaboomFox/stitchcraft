//! A design drawn larger or smaller (`REQ-CLI-056`, roadmap step M16.4): what `stitch plan --size` does to a drawing before it is planned.
//!
//! **Why here and not in the plan.** Stitches keep their length, their distance and their pull compensation at any size, so a
//! plan stretched afterwards sews too open or too dense. The drawing is scaled instead, as if it had been drawn at that size, and planned
//! like any other.
//!
//! **What is scaled.** Everything the drawing gives in its own millimetres: points, strokes' widths and glyphs' outlines. An
//! element's settings, such as the distance between a fill's rows, are lengths of thread on cloth and stay as they are.

use std::sync::Arc;

use stitchcraft_core::{Code, Diagnostic, Mm, Point, Rect};

use super::mark::Mark;
use super::{Design, DesignSettings, Element, Frame, Guide, Hints, Lettered, Shape};

impl Design {
    /// The smallest rectangle round every element as it is drawn: round its path's points, half a stroke's width wider on each side
    /// for a stroke. `None` for a design without a point.
    pub fn drawn(&self) -> Option<Rect> {
        Rect::around(self.elements.iter().flat_map(|element| {
            let reach = match element.shape {
                Shape::Stroke { width, .. } => width.get() / 2.0,
                Shape::Fill { .. } => 0.0,
            };
            let corners = Rect::around(element.shape.path().points()).map(|drawn| [(drawn.min(), -reach), (drawn.max(), reach)]);
            corners.into_iter().flatten().filter_map(|(corner, by)| Point::new(corner.x() + by, corner.y() + by).ok())
        }))
    }

    /// The design as if it had been drawn `factor` times as large, from the origin: `SC-E0009`, as from [`Design::new`], when a point
    /// would lie more than 10 m from it or `factor` is no number above 0.
    pub fn scaled(&self, factor: f64) -> Result<Design, Diagnostic> {
        let refused = || Diagnostic::new(Code::InternalCheckFailed, format!("The design can't be drawn {factor} times as large."));
        if !(factor > 0.0 && factor.is_finite()) {
            return Err(refused());
        }
        let point = |p: Point| Point::new(p.x() * factor, p.y() * factor).map_err(|_| refused());
        let length = |mm: Mm| Mm::new(mm.get() * factor).map_err(|_| refused());
        let shape = |shape: &Shape| {
            Ok::<_, Diagnostic>(match shape.map(point)? {
                Shape::Stroke { path, width, join, cap } => Shape::Stroke { path, width: length(width)?, join, cap },
                fill @ Shape::Fill { .. } => fill,
            })
        };
        let hints = |hints: Hints| {
            let guide = hints.guide.map(|guide| Ok::<_, Diagnostic>(Guide { width: length(guide.width)?, ..guide })).transpose()?;
            Ok::<_, Diagnostic>(Hints { guide, ..hints })
        };
        let lettered = |lettered: Option<Lettered>| {
            Ok::<_, Diagnostic>(match lettered {
                Some(Lettered::Glyph(frame)) => Some(Lettered::Glyph(Frame {
                    outline: Arc::new(frame.outline.map(point)?),
                    advance: frame.advance.map(|advance| advance * factor),
                    text: frame.text.map(|(at, height)| (at, height * factor)),
                    ..frame
                })),
                other => other,
            })
        };
        let elements = self.elements.iter().map(|element| {
            // Its clips, its positions and its glyph's origin are points, which `map` moves.
            let moved = element.map(point)?;
            Ok(Element { shape: shape(&element.shape)?, hints: hints(moved.hints)?, lettered: lettered(moved.lettered)?, ..moved })
        });
        let marked =
            |marks: &[Mark]| marks.iter().map(|mark| Ok(Mark { id: mark.id.clone(), shape: shape(&mark.shape)? })).collect::<Result<_, Diagnostic>>();
        let (marks, guides) = (marked(&self.marks)?, marked(&self.guides)?);
        let settings = DesignSettings {
            origin: self.settings.origin.map(point).transpose()?,
            stop_position: self.settings.stop_position.map(point).transpose()?,
            ..self.settings
        };
        Ok(Design {
            sort_colours: self.sort_colours,
            marks,
            guides,
            patch: self.patch.clone(),
            ..Design::new(elements.collect::<Result<_, Diagnostic>>()?, settings)?
        })
    }
}

#[cfg(test)]
mod tests {
    use stitchcraft_core::ElementId;
    use stitchcraft_params::ParamSet;
    use stitchcraft_plan::{Rgb, Thread};

    use super::super::{Clip, FillRule, Gradient, GradientStop, Path, Segment, Subpath};
    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y).unwrap()
    }

    /// A design with something of everything a drawing gives in millimetres, drawn `k` times as large.
    fn drawing(k: f64) -> Design {
        let line = |x: f64, y: f64| Path {
            subpaths: vec![Subpath { start: p(x * k, y * k), segments: vec![Segment::Line(p((x + 8.0) * k, (y + 4.0) * k))], closed: false }],
        };
        let width = Mm::new(1.5 * k).unwrap();
        let wide = |path: Path| {
            let mut stroke = Shape::stroke(path);
            if let Shape::Stroke { width: drawn, .. } = &mut stroke {
                *drawn = width;
            }
            stroke
        };
        let element = |id: &str, shape: Shape| Element {
            id: ElementId::new(id).unwrap(),
            name: None,
            shape,
            thread: Thread::new(Rgb::new(9, 9, 9)),
            params: [("row_spacing_mm", "0.4")].into_iter().fold(ParamSet::new(), |mut params, (key, value)| {
                params.set(key, value);
                params
            }),
            automatic: false,
            lettered: None,
            hints: Hints::default(),
            clips: Vec::new(),
        };
        let stop = |offset| GradientStop { offset, colour: Rgb::new(1, 2, 3), opacity: 1.0 };
        let gradient = Gradient { start: p(k, 0.0), end: p(3.0 * k, k), stops: vec![stop(0.0), stop(1.0)] };
        let mut stroke = element("stroke", wide(line(1.0, 2.0)));
        let guide = Guide { path: line(0.0, 3.0), width, join: super::super::Join::UNSET, params: ParamSet::new() };
        stroke.hints = Hints { start: Some(p(k, k)), end: None, target: Some(p(2.0 * k, 5.0 * k)), guide: Some(guide), anchor: Some(line(4.0, 4.0)) };
        stroke.clips = vec![Clip::of(line(2.0, 2.0), FillRule::NonZero)];
        let fill = element("fill", Shape::Fill { path: line(-5.0, 1.0), rule: FillRule::EvenOdd, gradient: Some(gradient) });
        let mut glyph = element("glyph", wide(line(3.0, 3.0)));
        glyph.lettered = Some(Lettered::Glyph(Frame::at(p(6.0 * k, 7.0 * k), Arc::new(line(0.0, 0.0))).with_advance(5.0 * k).with_text(2, 10.0 * k)));
        let settings = DesignSettings { origin: Some(p(3.0 * k, 0.0)), stop_position: Some(p(0.0, 9.0 * k)), ..DesignSettings::default() };
        let mut design = Design::new(vec![stroke, fill, glyph], settings).unwrap();
        design.sort_colours = true;
        design.marks = vec![Mark { id: ElementId::new("mark").unwrap(), shape: wide(line(0.0, 0.0)) }];
        design.guides = vec![Mark { id: ElementId::new("guide").unwrap(), shape: wide(line(1.0, 0.0)) }];
        design
    }

    #[test]
    fn req_cli_056_a_design_scaled_is_the_design_drawn_so() {
        // By powers of 2, so that no product is rounded.
        for factor in [0.5, 1.0, 4.0] {
            assert_eq!(drawing(1.0).scaled(factor).unwrap(), drawing(factor), "{factor}");
        }
    }

    #[test]
    fn req_cli_056_a_drawing_s_box_has_its_strokes_width() {
        let drawn = drawing(1.0).drawn().unwrap();
        // The fill reaches from -5 and the strokes, 1.5 wide, to 11 and from 1 to 7.
        assert_eq!((drawn.min(), drawn.max()), (p(-5.0, 1.0), p(11.75, 7.75)));
        // A stroke by itself, from 1 to 9 across and 2 to 6 down, reaches half its width past every side.
        let stroke = drawing(1.0).elements.into_iter().next().unwrap();
        let drawn = Design::new(vec![stroke], DesignSettings::default()).unwrap().drawn().unwrap();
        assert_eq!((drawn.min(), drawn.max()), (p(0.25, 1.25), p(9.75, 6.75)));
        assert_eq!(Design::new(Vec::new(), DesignSettings::default()).unwrap().drawn(), None);
    }

    #[test]
    fn req_cli_056_a_design_is_scaled_by_no_other_number_and_not_out_of_reach() {
        for factor in [0.0, -1.0, f64::NAN, f64::INFINITY, 1e4, 1e308] {
            assert_eq!(drawing(1.0).scaled(factor).unwrap_err().code, Code::InternalCheckFailed, "{factor}");
        }
        // A dot at the origin stays there, and its width alone is out of reach.
        let mut dot = drawing(1.0).elements.into_iter().next().unwrap();
        let path = Path { subpaths: vec![Subpath { start: p(0.0, 0.0), segments: vec![Segment::Line(p(0.0, 0.0))], closed: false }] };
        if let Shape::Stroke { path: drawn, .. } = &mut dot.shape {
            *drawn = path;
        }
        (dot.hints, dot.clips) = (Hints::default(), Vec::new());
        let dot = Design::new(vec![dot], DesignSettings::default()).unwrap();
        assert_eq!(dot.scaled(1.5e308).unwrap_err().code, Code::InternalCheckFailed);
    }
}
