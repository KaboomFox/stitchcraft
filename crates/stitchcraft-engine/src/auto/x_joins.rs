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
