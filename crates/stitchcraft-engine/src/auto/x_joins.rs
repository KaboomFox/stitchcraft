//! EXPERIMENT (x/letter-joins, never merged): run-time switches for the 2 rules tried on satin letters that pile
//! thread where their columns meet. Unset, each sews as `main`.
//!
//! - `SC_X_PULL=share`: an area's satin column takes its pull compensation by its width, as a glyph's and a
//!   line's do ([`super::letters::own_pull`]): a tenth of its width, 0.1 mm at the least and
//!   `auto_pull_compensation_mm` at the most, on its sides and at an end that reaches under another column.
//! - `SC_X_JOIN=butt`: a column that ends under another ends at the chord where they meet, with no push past it.

/// Whether `SC_X_PULL` is `share`.
pub(crate) fn pull_share() -> bool {
    std::env::var("SC_X_PULL").is_ok_and(|value| value == "share")
}

/// Whether `SC_X_JOIN` is `butt`.
pub(crate) fn butt() -> bool {
    std::env::var("SC_X_JOIN").is_ok_and(|value| value == "butt")
}

/// How `SC_X_ROWS` asks a part of an automatic area, a glyph's too, to sew as rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Rows {
    /// `all` (try 1): every part narrow enough for a satin column or a line, but a dot, sews as rows.
    All,
    /// `fans` (try 2): a part sews as rows where its satin columns would pile or fan: 2 columns or more,
    /// which meet in it, or a column that crowds or whose rails don't pair evenly. A part of one even column
    /// keeps its satin, as a border, a ring as wide as it is round, or an even stroke does.
    Fans,
}

/// What `SC_X_ROWS` asks: `None` when unset or unknown.
pub(crate) fn rows() -> Option<Rows> {
    match std::env::var("SC_X_ROWS").ok().as_deref() {
        Some("all") => Some(Rows::All),
        Some("fans") => Some(Rows::Fans),
        _ => None,
    }
}

/// Whether a part whose columns are `sewn` sews as rows by `rows`.
pub(crate) fn as_rows(rows: Rows, sewn: &[super::columns::Sewn]) -> bool {
    let satin: Vec<(bool, f64)> = sewn
        .iter()
        .filter_map(|column| match column {
            super::columns::Sewn::Satin { even, thread, .. } => Some((*even, thread.crowded)),
            super::columns::Sewn::Running { .. } => None,
        })
        .collect();
    match rows {
        Rows::All => true,
        Rows::Fans => satin.len() >= 2 || satin.iter().any(|(even, crowded)| !even || *crowded > 0.0),
    }
}

/// The widest of the columns `sewn`, in millimetres.
pub(crate) fn widest(sewn: &[super::columns::Sewn]) -> f64 {
    sewn.iter()
        .map(|column| match column {
            super::columns::Sewn::Satin { width, .. } | super::columns::Sewn::Running { width, .. } => width.get(),
        })
        .fold(0.0, f64::max)
}

/// `part`, whose widest column is `widest` millimetres wide, as rows of a plain tatami fill with its shape's
/// settings `params`: narrower than a glyph's bare column (`letters::BARE_BELOW`, 1.5 mm, under which a glyph's
/// satin and C's have no underlay, and C's fill has none under about 1.1 mm) with no underlay, no pull
/// compensation and no expansion, as small letters' rows (`small_rows`); wider with its area's own fill
/// settings.
pub(crate) fn rows_sewn(params: &stitchcraft_params::ParamSet, part: &crate::normalize::region::Polygon, widest: f64) -> (crate::design::Shape, stitchcraft_params::ParamSet) {
    if widest < super::letters::BARE_BELOW.get() {
        let (shape, mut params) = super::small_rows::sewn(params, part);
        params.set(super::params::FILL_OUTLINE, "false");
        return (shape, params);
    }
    let mut params = params.clone();
    params.set(stitchcraft_params::Family::Fill.method_param(), stitchcraft_params::StitchType::TatamiFill.id());
    params.set(super::params::FILL_OUTLINE, "false");
    let path = super::outline(std::slice::from_ref(part));
    (crate::design::Shape::Fill { path, rule: crate::design::FillRule::NonZero, gradient: None }, params)
}

/// The rules `rules` of an area that automatic digitizing made, whose own settings are `own`: with no outline
/// when `SC_X_ROWS` is set and the area is rows of a part that says `auto_fill_outline` false ([`rows_sewn`]).
pub(crate) fn unoutlined(rules: &super::AutoParams, own: &stitchcraft_params::ParamSet) -> super::AutoParams {
    let mut rules = rules.clone();
    if rows().is_some() && own.get(super::params::FILL_OUTLINE) == Some("false") {
        rules.auto_fill_outline = false;
    }
    rules
}

/// Whether `SC_X_ROWFIX`, a comma list, names `step`: `one` (a rows shape is one fill), `pieces` (one fill for each
/// connected piece of it), `twice`, `ends`, `passes`.
pub(crate) fn fix(step: &str) -> bool {
    std::env::var("SC_X_ROWFIX").is_ok_and(|value| value.split(',').any(|named| named == step))
}

/// `parts` joined into one region, with the default budget's work: `None` when they can't be joined.
pub(crate) fn joined(parts: &[crate::normalize::region::Polygon]) -> Option<Vec<crate::normalize::region::Polygon>> {
    let mut meter = stitchcraft_core::Budget::DEFAULT.meter();
    match crate::normalize::region::ops::union([parts], &mut meter) {
        Ok(Ok(joined)) => Some(joined),
        _ => None,
    }
}

/// The settings of a shape sewn as one rows fill (`SC_X_ROWFIX=one`), from its shape's `params`, the widest of its
/// parts `widest` millimetres wide (infinite for a part too wide for a column): a plain tatami fill with no outline.
/// Without `twice` it has no underlay where every part is narrower than 1.5 mm, as those parts' own rows had none.
/// With `twice` (`SC_X_ROWFIX=twice`) it sews no underlay of its own at all. An underlay over a small part sewed a
/// second layer on it, and the run round its edge to reach it (qt07). Set in from the edges, as C sets its
/// underlay rows in 0.4 mm (and none under 1.1 mm, the set-in at both ends and a shortest stitch), it shrank letters into slivers
/// that each ran round their outline (`SC-I0308`) and sewed thicker than with none (logos 2.78 against 2.51
/// fills, 4 grids' median). On a design with a base layer, the base layer is its underlay either way.
/// With `ends` (`SC_X_ROWFIX=ends`) each row is [`ROW_PULL`] longer at each end, C's pull compensation, and nothing
/// else grows it.
pub(crate) fn rows_settings(params: &stitchcraft_params::ParamSet, widest: f64, twice: bool) -> stitchcraft_params::ParamSet {
    let mut params = params.clone();
    params.set(stitchcraft_params::Family::Fill.method_param(), stitchcraft_params::StitchType::TatamiFill.id());
    params.set(super::params::FILL_OUTLINE, "false");
    if twice || widest < super::letters::BARE_BELOW.get() {
        params.set(crate::generators::tatami::FILL_UNDERLAY, "false");
    }
    if fix("ends") {
        params.set(crate::generators::pull::PULL_COMPENSATION, ROW_PULL.to_string().as_str());
        params.set(crate::generators::tatami::EXPAND, "0");
    }
    params
}

/// How much longer a rows fill's row is at each end, in millimetres: C's pull compensation for a fill's rows.
pub(crate) const ROW_PULL: f64 = 0.2;

#[cfg(test)]
mod tests {
    // Test code may unwrap (clippy.toml allows it in tests).
    #![allow(clippy::unwrap_used)]

    use stitchcraft_core::{Budget, ElementId, Point};
    use stitchcraft_params::ParamSet;
    use stitchcraft_plan::{Rgb, Role, Thread};

    use crate::design::{Design, DesignSettings, Element, FillRule, Hints, Path, Segment, Shape, Subpath};

    /// The top thread a fill of a square `side` mm across lays, with `params`, over the thread one layer of rows
    /// 0.25 mm apart lays there: locks left out.
    fn thread_over_one_layer(side: f64, params: ParamSet) -> f64 {
        let p = |x: f64, y: f64| Point::new(x, y).unwrap();
        let square = Subpath {
            start: p(5.0, 5.0),
            segments: vec![Segment::Line(p(5.0 + side, 5.0)), Segment::Line(p(5.0 + side, 5.0 + side)), Segment::Line(p(5.0, 5.0 + side))],
            closed: true,
        };
        let element = Element {
            id: ElementId::new("square").unwrap(),
            name: None,
            shape: Shape::Fill { path: Path { subpaths: vec![square] }, rule: FillRule::NonZero, gradient: None },
            thread: Thread::new(Rgb::new(0, 0, 0)),
            params,
            automatic: false,
            lettered: None,
            hints: Hints::default(),
            clips: Vec::new(),
        };
        let design = Design::new(vec![element], DesignSettings::default()).unwrap();
        let plan = crate::plan(&design, stitchcraft_plan::profiles::REFERENCE, &Budget::DEFAULT).plan.unwrap();
        let thread: f64 = plan.sewn_stitches().iter().filter(|s| s.role == Role::Top && !s.is_lock()).map(|s| s.length()).sum();
        thread / (side * side / 0.25)
    }

    #[test]
    fn x_a_rows_fill_too_narrow_for_an_underlay_sews_none() {
        // The small fill at the thickest spot of a sans word 10 mm tall (qt07) sewed a whole underlay across
        // itself, and a run round its edge to reach it. A part as narrow as C sews no underlay under, a set-in
        // at each end and a shortest row, lays no more thread than with its underlay off.
        let no_underlay: ParamSet = [("fill_underlay", "false")].into_iter().collect();
        for side in [0.8, 1.0] {
            let rows = thread_over_one_layer(side, super::rows_settings(&ParamSet::default(), side, true));
            let bare = thread_over_one_layer(side, no_underlay.clone());
            assert!(rows <= bare * 1.02, "{side} mm: {rows:.2} times one layer, {bare:.2} with no underlay");
        }
    }
}
