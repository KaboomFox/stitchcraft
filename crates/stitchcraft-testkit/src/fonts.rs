//! Font files built in code, byte by byte, for the cases of `stitchcraft-outlines` and its fuzz target's
//! seeds. No font file is ever committed (ADR-0020), so every case that needs a font makes one here.
//!
//! The fonts are small and exact. Their glyphs are polygons in whole units, so a case can state the outline
//! it expects. [`word`] is the TrueType font of 9 glyphs that M15.1 drew the words LAVA VALLEY with (the
//! `kerned-word` picture), with a `kern` table, a ligature of L and E in `GSUB`, a combining acute accent
//! that `GPOS` places on V and A, a composite Á, and an O drawn with quadratic curves. [`variable`] adds a
//! weight axis with 3 named instances, [`cff`] draws an O with cubic curves in a `CFF` table, and
//! [`collection`] holds 2 fonts. [`hostile`] lists fonts with one thing wrong in each.
//!
//! The builder writes the tables as the OpenType specification lays them out, and no more of them than a
//! reader and a shaper need. It's test support: lengths and counts are cast without checks, as no font
//! here comes near a table's limits.

#![allow(clippy::cast_possible_truncation)]

/// A glyph: a character, an advance, and contours of points `(x, y, on the curve)`, or components each
/// placed at an offset.
#[derive(Clone, Debug)]
pub struct Glyph {
    /// The character the character map gives it, if any.
    pub ch: Option<char>,
    /// Its advance, in font units.
    pub advance: u16,
    /// Its contours: outer contours clockwise, holes counter-clockwise, as TrueType draws them.
    pub contours: Vec<Vec<(i16, i16, bool)>>,
    /// Its components: a glyph and where its origin is placed.
    pub components: Vec<(u16, i16, i16)>,
}

/// The glyph ids of [`glyphs`], by name.
pub mod gid {
    /// The glyph shown for a character the font lacks.
    pub const NOTDEF: u16 = 0;
    /// The space.
    pub const SPACE: u16 = 1;
    /// V.
    pub const V: u16 = 2;
    /// A.
    pub const A: u16 = 3;
    /// L.
    pub const L: u16 = 4;
    /// E.
    pub const E: u16 = 5;
    /// Y.
    pub const Y: u16 = 6;
    /// O, drawn with quadratic curves, with a hole.
    pub const O: u16 = 7;
    /// The combining acute accent, U+0301.
    pub const ACUTE: u16 = 8;
    /// Á, a composite of A and the accent.
    pub const A_ACUTE: u16 = 9;
    /// The ligature of L and E, which no character maps to.
    pub const L_E: u16 = 10;
}

/// The point on each of V and A that the accent's [`MARK_ANCHOR`] is placed on.
pub const BASE_ANCHOR: (i16, i16) = (320, 700);
/// The accent's point that `GPOS` places on a base's [`BASE_ANCHOR`].
pub const MARK_ANCHOR: (i16, i16) = (60, 700);
/// The kerning pairs of the `kern` table, by glyph: V A, A V and L Y.
pub const KERN: &[(u16, u16, i16)] = &[(gid::V, gid::A, -90), (gid::A, gid::V, -90), (gid::L, gid::Y, -110)];
/// The font's capitals' height and x-height in `OS/2`, and its units per em.
pub const CAP_HEIGHT: i16 = 700;
/// The x-height in `OS/2`.
pub const X_HEIGHT: i16 = 500;
/// The units per em in `head`.
pub const UNITS_PER_EM: u16 = 1000;
/// How far [`variable`]'s L stem widens at the weight axis's maximum, 900, from its default, 100.
pub const L_STEM_DELTA: i16 = 80;

fn on(points: &[(i16, i16)]) -> Vec<(i16, i16, bool)> {
    points.iter().map(|&(x, y)| (x, y, true)).collect()
}

fn letter(ch: char, advance: u16, contours: Vec<Vec<(i16, i16, bool)>>) -> Glyph {
    Glyph { ch: Some(ch), advance, contours, components: Vec::new() }
}

/// L's contour: its stem is 100 units wide.
pub const L_CONTOUR: [(i16, i16); 6] = [(0, 0), (0, 700), (100, 700), (100, 100), (500, 100), (500, 0)];
const E_CONTOUR: [(i16, i16); 12] =
    [(0, 0), (0, 700), (500, 700), (500, 600), (100, 600), (100, 400), (440, 400), (440, 300), (100, 300), (100, 100), (510, 100), (510, 0)];

/// The glyphs of [`word`], in the order of [`gid`].
pub fn glyphs() -> Vec<Glyph> {
    let shifted = |points: &[(i16, i16)], dx: i16| -> Vec<(i16, i16, bool)> { points.iter().map(|&(x, y)| (x + dx, y, true)).collect() };
    vec![
        Glyph { ch: None, advance: 500, contours: vec![on(&[(50, 0), (50, 700), (450, 700), (450, 0)])], components: Vec::new() },
        Glyph { ch: Some(' '), advance: 260, contours: Vec::new(), components: Vec::new() },
        letter('V', 640, vec![on(&[(0, 700), (100, 700), (320, 110), (540, 700), (640, 700), (370, 0), (270, 0)])]),
        letter(
            'A',
            640,
            vec![
                on(&[(0, 0), (270, 700), (370, 700), (640, 0), (540, 0), (471, 180), (169, 180), (100, 0)]),
                on(&[(208, 280), (432, 280), (320, 570)]),
            ],
        ),
        letter('L', 520, vec![on(&L_CONTOUR)]),
        letter('E', 540, vec![on(&E_CONTOUR)]),
        letter('Y', 640, vec![on(&[(270, 0), (270, 300), (0, 700), (115, 700), (320, 390), (525, 700), (640, 700), (370, 300), (370, 0)])]),
        // A ring of 4 quadratic curves each way: corners off the curve, sides' middles on it.
        letter(
            'O',
            700,
            vec![
                vec![
                    (350, 0, true),
                    (0, 0, false),
                    (0, 350, true),
                    (0, 700, false),
                    (350, 700, true),
                    (700, 700, false),
                    (700, 350, true),
                    (700, 0, false),
                ],
                vec![
                    (350, 100, true),
                    (600, 100, false),
                    (600, 350, true),
                    (600, 600, false),
                    (350, 600, true),
                    (100, 600, false),
                    (100, 350, true),
                    (100, 100, false),
                ],
            ],
        ),
        letter('\u{0301}', 0, vec![on(&[(0, 750), (60, 860), (160, 860), (100, 750)])]),
        Glyph { ch: Some('Á'), advance: 640, contours: Vec::new(), components: vec![(gid::A, 0, 0), (gid::ACUTE, 260, 0)] },
        Glyph { ch: None, advance: 1060, contours: vec![on(&L_CONTOUR), shifted(&E_CONTOUR, 520)], components: Vec::new() },
    ]
}

fn be16(v: &mut Vec<u8>, x: u16) {
    v.extend_from_slice(&x.to_be_bytes());
}
fn bei16(v: &mut Vec<u8>, x: i16) {
    v.extend_from_slice(&x.to_be_bytes());
}
fn be32(v: &mut Vec<u8>, x: u32) {
    v.extend_from_slice(&x.to_be_bytes());
}
fn words(v: &mut Vec<u8>, xs: &[u16]) {
    xs.iter().for_each(|&x| be16(v, x));
}

/// `glyf` and a long `loca` for `glyphs`, and the box round them all.
fn glyf(glyphs: &[Glyph]) -> (Vec<u8>, Vec<u8>, [i16; 4]) {
    let (mut glyf, mut loca) = (Vec::new(), Vec::new());
    let mut all = [i16::MAX, i16::MAX, i16::MIN, i16::MIN];
    for g in glyphs {
        be32(&mut loca, glyf.len() as u32);
        let points: Vec<(i16, i16, bool)> = g.contours.iter().flatten().copied().collect();
        if !g.components.is_empty() {
            bei16(&mut glyf, -1);
            for v in [0i16, 0, g.advance as i16, 860] {
                bei16(&mut glyf, v);
            }
            for (i, &(glyph, dx, dy)) in g.components.iter().enumerate() {
                // Words for the offsets, which are x and y; more components follow but for the last.
                let more = if i + 1 < g.components.len() { 0x0020 } else { 0 };
                be16(&mut glyf, 0x0003 | more);
                be16(&mut glyf, glyph);
                bei16(&mut glyf, dx);
                bei16(&mut glyf, dy);
            }
        } else if !points.is_empty() {
            let xs = points.iter().map(|p| p.0);
            let ys = points.iter().map(|p| p.1);
            let bbox = [xs.clone().min().unwrap_or(0), ys.clone().min().unwrap_or(0), xs.max().unwrap_or(0), ys.max().unwrap_or(0)];
            all = [all[0].min(bbox[0]), all[1].min(bbox[1]), all[2].max(bbox[2]), all[3].max(bbox[3])];
            bei16(&mut glyf, g.contours.len() as i16);
            bbox.iter().for_each(|&v| bei16(&mut glyf, v));
            let mut end = 0u16;
            for c in &g.contours {
                end += c.len() as u16;
                be16(&mut glyf, end - 1);
            }
            be16(&mut glyf, 0);
            glyf.extend(points.iter().map(|p| u8::from(p.2)));
            let mut prev = (0i16, 0i16);
            for p in &points {
                bei16(&mut glyf, p.0 - prev.0);
                prev.0 = p.0;
            }
            for p in &points {
                bei16(&mut glyf, p.1 - prev.1);
                prev.1 = p.1;
            }
        }
        while glyf.len() % 4 != 0 {
            glyf.push(0);
        }
    }
    be32(&mut loca, glyf.len() as u32);
    (glyf, loca, all)
}

/// The search fields of a table of `n` records of `size` bytes: range, selector, shift.
fn search(n: u16, size: u16) -> [u16; 3] {
    let p = if n == 0 { 0 } else { 1u16 << (15 - n.leading_zeros()) };
    [p * size, if p == 0 { 0 } else { p.trailing_zeros() as u16 }, n * size - p * size]
}

/// A Windows Unicode `cmap` of format 4, a segment for each character.
pub fn cmap(glyphs: &[Glyph]) -> Vec<u8> {
    let mut map: Vec<(u16, u16)> = glyphs.iter().enumerate().filter_map(|(i, g)| g.ch.map(|c| (c as u16, i as u16))).collect();
    map.sort_unstable();
    let segments = map.len() as u16 + 1;
    let mut sub = Vec::new();
    words(&mut sub, &[4, 16 + 8 * segments, 0, segments * 2]);
    words(&mut sub, &search(segments, 2));
    map.iter().for_each(|m| be16(&mut sub, m.0));
    words(&mut sub, &[0xFFFF, 0]);
    map.iter().for_each(|m| be16(&mut sub, m.0));
    be16(&mut sub, 0xFFFF);
    map.iter().for_each(|m| be16(&mut sub, m.1.wrapping_sub(m.0)));
    be16(&mut sub, 1);
    (0..segments).for_each(|_| be16(&mut sub, 0));
    let mut t = Vec::new();
    words(&mut t, &[0, 1, 3, 1]);
    be32(&mut t, 12);
    t.extend(sub);
    t
}

/// A `kern` table of version 0 with one subtable of `pairs`.
pub fn kern(pairs: &[(u16, u16, i16)]) -> Vec<u8> {
    let n = pairs.len() as u16;
    let mut t = Vec::new();
    words(&mut t, &[0, 1, 0, 14 + 6 * n, 0x0001, n]);
    words(&mut t, &search(n, 6));
    let mut sorted = pairs.to_vec();
    sorted.sort_unstable();
    for (left, right, value) in sorted {
        words(&mut t, &[left, right]);
        bei16(&mut t, value);
    }
    t
}

/// The script list (`DFLT` alone, with feature 0) and a feature list of one feature, `tag`, with lookup 0,
/// as `GSUB` and `GPOS` share them, followed by one lookup of `kind` holding `subtable`.
fn layout(tag: &[u8; 4], kind: u16, subtable: &[u8]) -> Vec<u8> {
    let mut scripts = b"\x00\x01DFLT\x00\x08".to_vec();
    words(&mut scripts, &[4, 0, 0, 0xFFFF, 1, 0]);
    let mut features = vec![0, 1];
    features.extend_from_slice(tag);
    words(&mut features, &[8, 0, 1, 0]);
    let mut lookups = Vec::new();
    words(&mut lookups, &[1, 4, kind, 0, 1, 8]);
    lookups.extend_from_slice(subtable);
    let mut t = Vec::new();
    let at = 10u16;
    words(&mut t, &[1, 0, at, at + scripts.len() as u16, at + (scripts.len() + features.len()) as u16]);
    t.extend(scripts);
    t.extend(features);
    t.extend(lookups);
    t
}

/// `GSUB` with the standard ligature of L and E.
pub fn gsub() -> Vec<u8> {
    let mut sub = Vec::new();
    words(&mut sub, &[1, 8, 1, 14, 1, 1, gid::L, 1, 4, gid::L_E, 2, gid::E]);
    layout(b"liga", 4, &sub)
}

/// `GPOS` that places the accent's [`MARK_ANCHOR`] on V's and A's [`BASE_ANCHOR`].
pub fn gpos() -> Vec<u8> {
    let (bx, by) = (BASE_ANCHOR.0 as u16, BASE_ANCHOR.1 as u16);
    let (mx, my) = (MARK_ANCHOR.0 as u16, MARK_ANCHOR.1 as u16);
    let mut sub = Vec::new();
    // Header, mark coverage, base coverage (V, A), mark array, base array with an anchor for each base.
    words(&mut sub, &[1, 12, 18, 1, 26, 38]);
    words(&mut sub, &[1, 1, gid::ACUTE]);
    words(&mut sub, &[1, 2, gid::V, gid::A]);
    words(&mut sub, &[1, 0, 6, 1, mx, my]);
    words(&mut sub, &[2, 6, 12, 1, bx, by, 1, bx, by]);
    layout(b"mark", 4, &sub)
}

/// `GDEF` with each glyph's class from V on: bases, the mark, a base for Á, the ligature.
pub fn gdef(glyphs: &[Glyph]) -> Vec<u8> {
    let classes: Vec<u16> = (gid::V..glyphs.len() as u16)
        .map(|g| match g {
            gid::ACUTE => 3,
            gid::L_E => 2,
            _ => 1,
        })
        .collect();
    let mut t = Vec::new();
    words(&mut t, &[1, 0, 12, 0, 0, 0, 1, gid::V, classes.len() as u16]);
    words(&mut t, &classes);
    t
}

/// `OS/2` of version 4, with [`CAP_HEIGHT`] and [`X_HEIGHT`].
pub fn os2() -> Vec<u8> {
    let mut t = Vec::new();
    words(&mut t, &[4, 500, 400, 5, 0]);
    t.extend([0u8; 22 + 10 + 16]);
    t.extend_from_slice(b"NONE");
    words(&mut t, &[0x0040, 0x20, 0x01C1, 800, 0xFF38, 0, 1000, 200]);
    t.extend([0u8; 8]);
    words(&mut t, &[X_HEIGHT as u16, CAP_HEIGHT as u16, 0, 0x20, 2]);
    t
}

/// A `name` table of format 0 with Windows English names, `(id, text)`.
pub fn name(names: &[(u16, &str)]) -> Vec<u8> {
    let mut strings = Vec::new();
    let mut records = Vec::new();
    for &(id, text) in names {
        let utf16: Vec<u8> = text.encode_utf16().flat_map(u16::to_be_bytes).collect();
        words(&mut records, &[3, 1, 0x0409, id, utf16.len() as u16, strings.len() as u16]);
        strings.extend(utf16);
    }
    let mut t = Vec::new();
    words(&mut t, &[0, names.len() as u16, 6 + records.len() as u16]);
    t.extend(records);
    t.extend(strings);
    t
}

/// The required tables and `OS/2` and `name`, by tag, for `glyphs`: `glyf` outlines, a `kern` table of
/// `pairs` when there are any.
pub fn tables(glyphs: &[Glyph], pairs: &[(u16, u16, i16)]) -> Vec<([u8; 4], Vec<u8>)> {
    let n = glyphs.len() as u16;
    let (glyf, loca, bbox) = glyf(glyphs);
    let mut t = vec![
        (*b"OS/2", os2()),
        (*b"cmap", cmap(glyphs)),
        (*b"glyf", glyf),
        (*b"head", head(bbox, 1)),
        (*b"hhea", hhea(n)),
        (*b"hmtx", hmtx(glyphs)),
        (*b"loca", loca),
        (*b"maxp", maxp(n, true)),
        (*b"name", name(&[(1, "Built"), (2, "Regular")])),
        (*b"post", post()),
    ];
    if !pairs.is_empty() {
        t.push((*b"kern", kern(pairs)));
    }
    t.sort_by_key(|(tag, _)| *tag);
    t
}

fn head(bbox: [i16; 4], long_loca: u16) -> Vec<u8> {
    let mut t = Vec::new();
    be32(&mut t, 0x0001_0000);
    be32(&mut t, 0x0001_0000);
    be32(&mut t, 0);
    be32(&mut t, 0x5F0F_3CF5);
    words(&mut t, &[0x000B, UNITS_PER_EM]);
    t.extend([0u8; 16]);
    bbox.iter().for_each(|&v| bei16(&mut t, v));
    words(&mut t, &[0, 8, 2, long_loca, 0]);
    t
}

fn hhea(n: u16) -> Vec<u8> {
    let mut t = Vec::new();
    be32(&mut t, 0x0001_0000);
    for v in [800i16, -200, 0] {
        bei16(&mut t, v);
    }
    be16(&mut t, 1060);
    for v in [0i16, 0, 1060, 1, 0, 0, 0, 0, 0, 0, 0] {
        bei16(&mut t, v);
    }
    be16(&mut t, n);
    t
}

fn hmtx(glyphs: &[Glyph]) -> Vec<u8> {
    let mut t = Vec::new();
    glyphs.iter().for_each(|g| words(&mut t, &[g.advance, 0]));
    t
}

/// `maxp`: version 1.0 for `glyf` outlines, else 0.5.
fn maxp(n: u16, truetype: bool) -> Vec<u8> {
    let mut t = Vec::new();
    if truetype {
        be32(&mut t, 0x0001_0000);
        words(&mut t, &[n, 64, 4, 64, 4, 2, 0, 0, 0, 0, 0, 0, 2, 1]);
    } else {
        be32(&mut t, 0x0000_5000);
        be16(&mut t, n);
    }
    t
}

fn post() -> Vec<u8> {
    let mut t = Vec::new();
    be32(&mut t, 0x0003_0000);
    t.extend([0u8; 28]);
    t
}

/// The font file of `tables`, an sfnt of `version` whose offsets count from `base`, for a collection.
pub fn sfnt_of(version: u32, tables: &[([u8; 4], Vec<u8>)], base: u32) -> Vec<u8> {
    let n = tables.len() as u16;
    let mut out = Vec::new();
    be32(&mut out, version);
    be16(&mut out, n);
    words(&mut out, &search(n, 16));
    let mut body = Vec::new();
    for (tag, data) in tables {
        out.extend_from_slice(tag);
        let sum = data
            .chunks(4)
            .map(|c| {
                let mut b = [0u8; 4];
                b.iter_mut().zip(c).for_each(|(b, c)| *b = *c);
                u32::from_be_bytes(b)
            })
            .fold(0u32, u32::wrapping_add);
        be32(&mut out, sum);
        be32(&mut out, base + 12 + 16 * u32::from(n) + body.len() as u32);
        be32(&mut out, data.len() as u32);
        body.extend_from_slice(data);
        while body.len() % 4 != 0 {
            body.push(0);
        }
    }
    out.extend(body);
    out
}

/// A TrueType font file of `tables`.
pub fn sfnt(tables: &[([u8; 4], Vec<u8>)]) -> Vec<u8> {
    sfnt_of(0x0001_0000, tables, 0)
}

/// The tables of [`word`].
pub fn word_tables() -> Vec<([u8; 4], Vec<u8>)> {
    let g = glyphs();
    let mut t = tables(&g, KERN);
    t.extend([(*b"GDEF", gdef(&g)), (*b"GPOS", gpos()), (*b"GSUB", gsub())]);
    t.sort_by_key(|(tag, _)| *tag);
    t
}

/// The stroke of the letters of [`letters`], in font units: 90, a regular weight's at a capitals' height of
/// 700.
pub const STROKE: f64 = 90.0;

/// The letters font's glyphs ([`letters`]): `v`, whose arms meet at a sharp foot, `7`, whose stem leaves its
/// bar at a corner, `s`, a stroke 90 units wide bent round 2 bowls tighter than its width and drawn with
/// quadratic curves, `i` with a dot 90 units square, `H`, and the space. Each is drawn as a font draws it,
/// and none is a picture of a letter of any font.
pub fn letter_glyphs() -> Vec<Glyph> {
    vec![
        Glyph { ch: None, advance: 500, contours: vec![on(&[(50, 0), (50, 700), (450, 700), (450, 0)])], components: Vec::new() },
        Glyph { ch: Some(' '), advance: 260, contours: Vec::new(), components: Vec::new() },
        letter('v', 520, vec![on(&[(0, 500), (95, 500), (260, 105), (425, 500), (520, 500), (305, 0), (215, 0)])]),
        letter('7', 520, vec![on(&[(0, 610), (0, 700), (500, 700), (500, 615), (215, 0), (115, 0), (390, 610)])]),
        letter('s', 420, vec![ess()]),
        letter('i', 220, vec![on(&[(65, 0), (65, 500), (155, 500), (155, 0)]), on(&[(65, 600), (65, 690), (155, 690), (155, 600)])]),
        letter(
            'H',
            640,
            vec![on(&[
                (40, 0),
                (40, 700),
                (130, 700),
                (130, 400),
                (510, 400),
                (510, 700),
                (600, 700),
                (600, 0),
                (510, 0),
                (510, 310),
                (130, 310),
                (130, 0),
            ])],
        ),
    ]
}

/// The outline of `s`: its middle line bends round a bowl above and a bowl below, each 102.5 units across
/// from its middle to its line, and the outline lies [`STROKE`] / 2 either side of it. Its points but the 4 of
/// its ends lie off the curve, so it is a smooth string of quadratic curves.
fn ess() -> Vec<(i16, i16, bool)> {
    use stitchcraft_core::math::{sin_cos, to_radians};
    let radius = 102.5;
    // The middle line, as points with the way it runs: round the upper bowl anticlockwise from 20 degrees to
    // 270, then round the lower bowl clockwise from 90 degrees to -160.
    let mut middle: Vec<((f64, f64), (f64, f64))> = Vec::new();
    for k in 0..=12 {
        let a = to_radians(20.0 + 250.0 * f64::from(k) / 12.0);
        let (sin, cos) = sin_cos(a);
        middle.push(((210.0 + radius * cos, 352.5 + radius * sin), (-sin, cos)));
    }
    for k in 1..=12 {
        let a = to_radians(90.0 - 250.0 * f64::from(k) / 12.0);
        let (sin, cos) = sin_cos(a);
        middle.push(((210.0 + radius * cos, 147.5 + radius * sin), (sin, -cos)));
    }
    let half = STROKE / 2.0;
    // Left of the way and right of it, each point as its own corner is drawn.
    let side = |sign: f64| -> Vec<(i16, i16)> {
        middle.iter().map(|&((x, y), (dx, dy))| ((x - sign * dy * half).round() as i16, (y + sign * dx * half).round() as i16)).collect()
    };
    let (left, right) = (side(1.0), side(-1.0));
    let mut contour: Vec<(i16, i16, bool)> = Vec::new();
    let last = right.len() - 1;
    for (i, &(x, y)) in right.iter().enumerate() {
        contour.push((x, y, i == 0 || i == last));
    }
    for (i, &(x, y)) in left.iter().rev().enumerate() {
        contour.push((x, y, i == 0 || i == last));
    }
    contour
}

/// The letters font, a TrueType font of [`letter_glyphs`] with the word font's metrics: capitals 700 units
/// tall in 1000 units to the em. Its letters turn the corners and bend the bends that automatic digitizing
/// refuses one satin column for (`REQ-FONT-041`).
pub fn letters() -> Vec<u8> {
    sfnt(&tables(&letter_glyphs(), &[]))
}

/// The word font: [`glyphs`] with [`KERN`], the ligature, the accent's placing and `OS/2`.
pub fn word() -> Vec<u8> {
    sfnt(&word_tables())
}

/// A stroke of [`script`]: the contour of the box from `(x0, y0)` to `(x1, y1)`, in font units.
fn block(x0: i16, y0: i16, x1: i16, y1: i16) -> Vec<(i16, i16, bool)> {
    on(&[(x0, y0), (x0, y1), (x1, y1), (x1, y0)])
}

/// The glyphs of [`script`]: `n` and `u`, each 2 stems 90 units wide joined by a bar at the top or at the foot,
/// with a stroke along the baseline that runs in from 70 units before the glyph and one that runs out 70 units
/// past its advance, into the next letter, as the letters of a connected script overlap where they join.
pub fn script_glyphs() -> Vec<Glyph> {
    let (entry, exit) = (block(-70, 0, 60, 90), block(390, 0, 530, 90));
    let stems = [block(60, 0, 150, 500), block(300, 0, 390, 500)];
    vec![
        Glyph { ch: None, advance: 500, contours: vec![on(&[(50, 0), (50, 700), (450, 700), (450, 0)])], components: Vec::new() },
        Glyph { ch: Some(' '), advance: 260, contours: Vec::new(), components: Vec::new() },
        letter('n', 460, [vec![entry.clone()], stems.to_vec(), vec![block(60, 410, 390, 500), exit.clone()]].concat()),
        letter('u', 460, [vec![entry], stems.to_vec(), vec![block(60, 0, 390, 90), exit]].concat()),
    ]
}

/// The script font, a TrueType font of [`script_glyphs`] with the word font's metrics: a word set in it
/// overlaps at every join (`REQ-FONT-069`). Drawn here, not taken from any font.
pub fn script() -> Vec<u8> {
    sfnt(&tables(&script_glyphs(), &[]))
}

/// [`word`] with a weight axis, `wght`, from 100, its default, to 900, and the named instances Thin (100),
/// Regular (400) and Bold (700). Only L varies: its stem is [`L_STEM_DELTA`] wider at 900, so 30 units
/// wider at Regular and 60 at Bold.
pub fn variable() -> Vec<u8> {
    let mut t = word_tables();
    t.retain(|(tag, _)| tag != b"name");
    let names = [(1, "Built"), (2, "Thin"), (256, "Weight"), (257, "Thin"), (258, "Regular"), (259, "Bold")];
    t.extend([(*b"fvar", fvar(&[(257, 100), (258, 400), (259, 700)])), (*b"gvar", gvar(glyphs().len() as u16)), (*b"name", name(&names))]);
    t.sort_by_key(|(tag, _)| *tag);
    sfnt(&t)
}

/// `fvar` with the axis `wght` from 100 to 900, default 100, named 256, and `instances` of (name id, weight).
pub fn fvar(instances: &[(u16, u16)]) -> Vec<u8> {
    let mut t = Vec::new();
    words(&mut t, &[1, 0, 16, 2, 1, 20, instances.len() as u16, 8]);
    t.extend_from_slice(b"wght");
    for v in [100u32, 100, 900] {
        be32(&mut t, v << 16);
    }
    words(&mut t, &[0, 256]);
    for &(id, weight) in instances {
        words(&mut t, &[id, 0]);
        be32(&mut t, u32::from(weight) << 16);
    }
    t
}

/// `gvar` for `n` glyphs, in which L's stem's right side moves [`L_STEM_DELTA`] to the right at the axis's
/// maximum.
fn gvar(n: u16) -> Vec<u8> {
    // L: 6 points and 4 phantom points. All points (0), x deltas: 2 zeros, 2 bytes of the delta, 6
    // zeros; y deltas: 10 zeros.
    let data = [0x00, 0x81, 0x01, L_STEM_DELTA as u8, L_STEM_DELTA as u8, 0x85, 0x89];
    let mut l = Vec::new();
    // One tuple, its data after the header of 4 bytes and the tuple's 6.
    words(&mut l, &[1, 10, data.len() as u16, 0xA000, 0x4000]);
    l.extend_from_slice(&data);
    let header = 20 + 4 * (u32::from(n) + 1);
    let mut t = Vec::new();
    words(&mut t, &[1, 0, 1, 0]);
    be32(&mut t, header);
    words(&mut t, &[n, 1]);
    be32(&mut t, header);
    for g in 0..=n {
        be32(&mut t, if g > gid::L { l.len() as u32 } else { 0 });
    }
    t.extend(l);
    t
}

/// A number in a Type 2 charstring, as a 16-bit integer.
fn charstring_number(v: &mut Vec<u8>, x: i16) {
    v.push(28);
    bei16(v, x);
}

/// An `INDEX` of `items` with 4-byte offsets.
fn cff_index(items: &[Vec<u8>]) -> Vec<u8> {
    let mut t = Vec::new();
    be16(&mut t, items.len() as u16);
    if items.is_empty() {
        return t;
    }
    t.push(4);
    let mut at = 1u32;
    be32(&mut t, at);
    for item in items {
        at += item.len() as u32;
        be32(&mut t, at);
    }
    items.iter().for_each(|i| t.extend_from_slice(i));
    t
}

/// A `CFF` table whose glyphs are .notdef, the space and an O of 4 cubic curves each way, 700 units wide.
pub fn cff_table() -> Vec<u8> {
    let mut o = Vec::new();
    // The ring from (350, 0) round anticlockwise, then the hole from (350, 100) clockwise.
    for v in [350, 0] {
        charstring_number(&mut o, v);
    }
    o.push(21);
    for v in [193, 0, 157, 157, 0, 193, 0, 193, -157, 157, -193, 0, -193, 0, -157, -157, 0, -193, 0, -193, 157, -157, 193, 0] {
        charstring_number(&mut o, v);
    }
    o.push(8);
    for v in [0, 100] {
        charstring_number(&mut o, v);
    }
    o.push(21);
    for v in [-138, 0, -112, 112, 0, 138, 0, 138, 112, 112, 138, 0, 138, 0, 112, -112, 0, -138, 0, -138, -112, -112, -138, 0] {
        charstring_number(&mut o, v);
    }
    o.extend([8, 14]);
    let charstrings = cff_index(&[vec![14], vec![14], o]);
    let private = vec![139, 21];
    let header = [1u8, 0, 4, 4];
    let names = cff_index(&[b"Built".to_vec()]);
    let empty = cff_index(&[]);
    // The top dictionary: CharStrings (17) and Private (18), as 5-byte integers so its size is known.
    let top_size = 5 + 1 + 5 + 5 + 1;
    let top_index = 2 + 1 + 8 + top_size;
    let charstrings_at = header.len() + names.len() + top_index + empty.len() * 2;
    let private_at = charstrings_at + charstrings.len();
    let mut top = vec![29];
    top.extend_from_slice(&(charstrings_at as i32).to_be_bytes());
    top.push(17);
    top.push(29);
    top.extend_from_slice(&(private.len() as i32).to_be_bytes());
    top.push(29);
    top.extend_from_slice(&(private_at as i32).to_be_bytes());
    top.push(18);
    let mut t = header.to_vec();
    t.extend(names);
    t.extend(cff_index(&[top]));
    t.extend(&empty);
    t.extend(&empty);
    t.extend(charstrings);
    t.extend(private);
    t
}

/// An OpenType font with `CFF` outlines: [`cff_table`]'s glyphs, the O mapped from 'O'.
pub fn cff() -> Vec<u8> {
    let glyphs = vec![
        Glyph { ch: None, advance: 500, contours: Vec::new(), components: Vec::new() },
        Glyph { ch: Some(' '), advance: 260, contours: Vec::new(), components: Vec::new() },
        Glyph { ch: Some('O'), advance: 700, contours: Vec::new(), components: Vec::new() },
    ];
    let n = glyphs.len() as u16;
    let t = vec![
        (*b"CFF ", cff_table()),
        (*b"OS/2", os2()),
        (*b"cmap", cmap(&glyphs)),
        (*b"head", head([0, 0, 700, 700], 0)),
        (*b"hhea", hhea(n)),
        (*b"hmtx", hmtx(&glyphs)),
        (*b"maxp", maxp(n, false)),
        (*b"name", name(&[(1, "Built"), (2, "Regular")])),
        (*b"post", post()),
    ];
    sfnt_of(u32::from_be_bytes(*b"OTTO"), &t, 0)
}

/// A collection of 2 fonts: [`word`], and the same font with every advance 100 units wider.
pub fn collection() -> Vec<u8> {
    let wide: Vec<Glyph> = glyphs().into_iter().map(|g| Glyph { advance: g.advance + 100, ..g }).collect();
    let fonts = [tables(&glyphs(), KERN), tables(&wide, KERN)];
    let header = 12 + 4 * fonts.len() as u32;
    let first = sfnt_of(0x0001_0000, &fonts[0], header);
    let second = sfnt_of(0x0001_0000, &fonts[1], header + first.len() as u32);
    let mut out = b"ttcf".to_vec();
    be32(&mut out, 0x0001_0000);
    be32(&mut out, fonts.len() as u32);
    be32(&mut out, header);
    be32(&mut out, header + first.len() as u32);
    out.extend(first);
    out.extend(second);
    out
}

/// [`word`] with the table `tag` changed by `change`.
pub fn with(tag: &[u8; 4], change: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
    let mut t = word_tables();
    if let Some((_, data)) = t.iter_mut().find(|(t, _)| t == tag) {
        change(data);
    }
    sfnt(&t)
}

/// Where an `OS/2` table of version 2 or later states the capitals' height.
pub const OS2_CAP_HEIGHT_AT: usize = 88;

/// A TrueType font of `glyphs`, kerned by `pairs`, whose `OS/2` states capitals `stated` units tall, or with
/// no `OS/2` when `stated` is `None`.
pub fn stating(glyphs: &[Glyph], pairs: &[(u16, u16, i16)], stated: Option<u16>) -> Vec<u8> {
    let mut t = tables(glyphs, pairs);
    match stated {
        Some(height) => {
            if let Some((_, data)) = t.iter_mut().find(|(tag, _)| tag == b"OS/2") {
                poke(data, OS2_CAP_HEIGHT_AT, &height.to_be_bytes());
            }
        }
        None => t.retain(|(tag, _)| tag != b"OS/2"),
    }
    sfnt(&t)
}

/// A capital `ch` drawn as a bar 100 units wide from the baseline to `top`, 200 units of advance.
pub fn capital(ch: char, top: i16) -> Glyph {
    letter(ch, 200, vec![on(&[(50, 0), (50, top), (150, top), (150, 0)])])
}

/// Writes `value` at `at` in `data`, if it fits.
pub fn poke(data: &mut [u8], at: usize, value: &[u8]) {
    if let Some(place) = data.get_mut(at..at + value.len()) {
        place.copy_from_slice(value);
    }
}

/// Fonts with one thing wrong in each, named by it.
pub fn hostile() -> Vec<(&'static str, Vec<u8>)> {
    let g = glyphs();
    let mut own = g.clone();
    own[usize::from(gid::A_ACUTE)].components = vec![(gid::A_ACUTE, 0, 0)];
    let mut deep = g.clone();
    let first = g.len() as u16;
    deep[usize::from(gid::A_ACUTE)].components = vec![(first, 0, 0)];
    for i in first..first + 200 {
        deep.push(Glyph { ch: None, advance: 640, contours: Vec::new(), components: vec![(if i == first + 199 { gid::V } else { i + 1 }, 0, 0)] });
    }
    let mut many = g;
    many.push(Glyph { ch: None, advance: 640, contours: Vec::new(), components: (0..4000).map(|i| (gid::V + i % 5, 0, 0)).collect() });
    many[usize::from(gid::A_ACUTE)].components = vec![(first, 0, 0); 4];
    vec![
        ("composite glyph made of itself", sfnt(&tables(&own, KERN))),
        ("composite 200 levels deep", sfnt(&tables(&deep, KERN))),
        ("composite of 4 x 4,000 components", sfnt(&tables(&many, KERN))),
        (
            "loca past the end of glyf",
            with(b"loca", |d| {
                let n = d.len();
                poke(d, n - 4, &0x00FF_FFFFu32.to_be_bytes());
            }),
        ),
        (
            "V cut short in glyf",
            with(b"loca", |d| {
                let v = u32::from_be_bytes([d[8], d[9], d[10], d[11]]);
                poke(d, 12, &(v + 14).to_be_bytes());
            }),
        ),
        ("contour ends at point 60,000", with(b"glyf", |d| poke(d, 10, &60000u16.to_be_bytes()))),
        ("cmap with 32,767 segments", with(b"cmap", |d| poke(d, 18, &0xFFFEu16.to_be_bytes()))),
        ("kern with 65,535 pairs", with(b"kern", |d| poke(d, 10, &0xFFFFu16.to_be_bytes()))),
        ("hhea with no horizontal metrics", with(b"hhea", |d| poke(d, 34, &0u16.to_be_bytes()))),
        ("maxp with 65,535 glyphs", with(b"maxp", |d| poke(d, 4, &0xFFFFu16.to_be_bytes()))),
        ("head with 0 units per em", with(b"head", |d| poke(d, 18, &0u16.to_be_bytes()))),
        ("GSUB lookup past its end", with(b"GSUB", |d| poke(d, 8, &0xFFF0u16.to_be_bytes()))),
        (
            "GPOS anchor past its end",
            with(b"GPOS", |d| {
                let n = d.len();
                poke(d, n - 16, &0xFFF0u16.to_be_bytes());
            }),
        ),
        ("no tables", sfnt(&[])),
        ("empty file", Vec::new()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_sorted_and_aligned() {
        let font = word();
        let n = usize::from(u16::from_be_bytes([font[4], font[5]]));
        let tags: Vec<[u8; 4]> = (0..n).map(|i| font[12 + 16 * i..16 + 16 * i].try_into().unwrap()).collect();
        let mut sorted = tags.clone();
        sorted.sort_unstable();
        assert_eq!(tags, sorted);
        assert!((0..n).all(|i| u32::from_be_bytes(font[20 + 16 * i..24 + 16 * i].try_into().unwrap()) % 4 == 0));
    }

    #[test]
    fn the_collection_points_at_both_fonts() {
        let ttc = collection();
        assert_eq!(&ttc[..4], b"ttcf");
        let second = u32::from_be_bytes(ttc[16..20].try_into().unwrap()) as usize;
        assert_eq!(&ttc[second..second + 4], &[0, 1, 0, 0]);
    }
}
