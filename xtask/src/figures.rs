//! Figures in hand-written pages, written by `cargo xtask docs` from the shots they show.
//!
//! A page marks a figure with `<!-- shot: ID -->` and `<!-- /shot -->`, each on a line of its own, and
//! `cargo xtask docs` writes the figure between them. A shot without panels becomes one image with the
//! shot's alternative text. A shot with panels shows each panel's image with its caption, and the image's
//! alternative text is the shot's followed by the caption. Laid out in columns (the default), the figure is
//! a table with a column per panel, the caption on top. Laid out in rows, each caption is a line in bold
//! with its image below it, as wide as the page allows: pictures side by side shrink to share the page's
//! width, and a wide picture's stitches then become too small to tell apart. The links are relative to the
//! page. `--check` fails when a figure is stale, as for a generated page, so the
//! text a page shows with an image is always its shot's.

use std::fmt::Write as _;

use crate::shots::{self, Layout, Shot};

/// The line that opens a figure, before the shot's id and `-->`.
const OPEN: &str = "<!-- shot: ";
/// The line that closes a figure.
const CLOSE: &str = "<!-- /shot -->";
/// Where pages live.
const SRC: &str = "docs/src/";

/// The figure of each page a generator writes, by the page's path and the shot's id: every page of the book has
/// a picture, and a generated page can't be given one by hand. [`placed`] puts it below the page's first
/// paragraph.
const GENERATED_PAGES: &[(&str, &str)] = &[
    ("docs/src/design/inkstitch-compat-contract.md", "testsheet-ts-16"),
    ("docs/src/user/reference/auto-rules.md", "auto-rules"),
    ("docs/src/user/reference/cli.md", "badge"),
    ("docs/src/user/reference/compatibility.md", "vectorcraft-plugins-menu"),
    ("docs/src/user/reference/diagnostics.md", "inspect-patch"),
    ("docs/src/user/reference/font-settings.md", "kerned-word"),
    ("docs/src/user/reference/formats.md", "testsheet-ts-02"),
    ("docs/src/user/reference/params.md", "vectorcraft-fill-dialog"),
    ("docs/src/user/reference/params/auto.md", "vectorcraft-auto-dialog"),
    ("docs/src/user/reference/params/common.md", "lock-drawn"),
    ("docs/src/user/reference/params/contour.md", "contour-strategies"),
    ("docs/src/user/reference/params/cross.md", "cross-methods"),
    ("docs/src/user/reference/params/fill.md", "tatami-fill"),
    ("docs/src/user/reference/params/guided.md", "guided-angle"),
    ("docs/src/user/reference/params/meander.md", "meander-tiles"),
    ("docs/src/user/reference/params/path-fill.md", "contour-path"),
    ("docs/src/user/reference/params/pull.md", "testsheet-ts-07"),
    ("docs/src/user/reference/params/repeat.md", "testsheet-ts-03"),
    ("docs/src/user/reference/params/ripple.md", "ripple-kinds"),
    ("docs/src/user/reference/params/running.md", "running-length"),
    ("docs/src/user/reference/params/satin.md", "satin-column-underlays"),
    ("docs/src/user/reference/params/stroke.md", "vectorcraft-stroke-dialog"),
    ("docs/src/user/reference/params/tartan.md", "tartan-setts"),
    ("docs/src/user/reference/params/tatami.md", "tatami-angle"),
    ("docs/src/user/reference/params/zigzag-stroke.md", "zigzag-spacing"),
    ("docs/src/user/reference/profiles.md", "testsheet-ts-10b"),
];

/// `text`, the generated page at `page`, with the lines of its figure below its first paragraph, for
/// [`refresh`] to fill. A page without a figure of its own is returned as it is.
pub fn placed(page: &str, text: String) -> String {
    let Some((_, id)) = GENERATED_PAGES.iter().find(|(path, _)| *path == page) else { return text };
    let Some(title) = text.find("\n# ") else { return text };
    let Some(intro) = text[title..].find("\n\n").map(|at| title + at + 2) else { return text };
    let end = text[intro..].find("\n\n").map_or(text.len(), |at| intro + at + 2);
    format!("{}{OPEN}{id} -->\n{CLOSE}\n\n{}", &text[..end], &text[end..])
}

/// Whether `text` has a figure to write.
pub fn has_figures(text: &str) -> bool {
    text.lines().any(|line| line.trim_start().starts_with(OPEN))
}

/// The ids of the shots whose figures `text` shows, in order.
pub fn shown(text: &str) -> Vec<&str> {
    text.lines().filter_map(opened).collect()
}

/// The id of the shot whose figure `line` opens, if it opens one.
fn opened(line: &str) -> Option<&str> {
    line.trim().strip_prefix(OPEN)?.strip_suffix("-->").map(str::trim)
}

/// `text`, the page at `page` (a path from the repository root, under `docs/src`), with every figure
/// written anew from `shots`.
pub fn refresh(page: &str, text: &str, shots: &[Shot]) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut lines = text.split_inclusive('\n').enumerate();
    while let Some((index, line)) = lines.next() {
        out.push_str(line);
        let Some(id) = opened(line) else { continue };
        let at = format!("{page}:{}", index + 1);
        let shot = shots.iter().find(|s| s.id == id).ok_or_else(|| format!("{at}: there is no shot `{id}` in docs/shots.toml"))?;
        let close = lines.by_ref().map(|(_, old)| old).find(|old| old.trim() == CLOSE);
        let Some(close) = close else { return Err(format!("{at}: the figure of `{id}` has no `{CLOSE}` line")) };
        out.push_str(&figure(page, shot)?);
        out.push_str(close);
    }
    Ok(out)
}

/// The Markdown of `shot`'s figure on the page at `page`.
fn figure(page: &str, shot: &Shot) -> Result<String, String> {
    let inside = page.strip_prefix(SRC).ok_or_else(|| format!("{page} is not under {SRC}"))?;
    let up = "../".repeat(inside.matches('/').count());
    let images = shots::GENERATED.strip_prefix(SRC).unwrap_or(shots::GENERATED);
    let link = |name: &str| format!("{up}{images}/{name}.png");
    if shot.panels.is_empty() {
        return Ok(format!("![{}]({})\n", shot.alt, link(&shot.id)));
    }
    let mut out = String::new();
    let captions: Vec<&str> = shot.panels.iter().map(|panel| panel.caption.as_str()).collect();
    let images: Vec<String> =
        shot.images().iter().zip(&captions).map(|(name, caption)| format!("![{}, {caption}]({})", shot.alt, link(name))).collect();
    match shot.layout {
        Layout::Columns => {
            let _ = writeln!(out, "| {} |", captions.join(" | "));
            let _ = writeln!(out, "|{}", ":-:|".repeat(captions.len()));
            let _ = writeln!(out, "| {} |", images.join(" | "));
        }
        Layout::Rows => {
            let rows: Vec<String> = captions.iter().zip(&images).map(|(caption, image)| format!("**{caption}**\n\n{image}\n")).collect();
            out.push_str(&rows.join("\n"));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::shots::Panel;

    fn shot(id: &str, captions: &[&str]) -> Shot {
        let panels = captions.iter().map(|c| Panel { caption: (*c).to_string(), params: BTreeMap::new(), style: None, auto_style: None }).collect();
        let toml = format!("id = \"{id}\"\nkind = \"stitch\"\nalt = \"A wave in running stitch\"\nfixture = \"f.svg\"");
        Shot { panels, ..toml::from_str(&toml).unwrap() }
    }

    #[test]
    fn a_figure_is_written_between_its_lines_with_links_from_the_page() {
        let shots = [shot("wave", &["1.5 mm", "4 mm"]), shot("one", &[])];
        let page = "Before.\n\n<!-- shot: wave -->\nstale\nlines\n<!-- /shot -->\n\n<!-- shot: one -->\n<!-- /shot -->\nAfter.\n";
        let fresh = refresh("docs/src/user/stitches/running.md", page, &shots).unwrap();
        assert_eq!(
            fresh,
            "Before.\n\n<!-- shot: wave -->\n| 1.5 mm | 4 mm |\n|:-:|:-:|\n\
             | ![A wave in running stitch, 1.5 mm](../../images/generated/wave-1.png) | ![A wave in running stitch, 4 mm](../../images/generated/wave-2.png) |\n\
             <!-- /shot -->\n\n<!-- shot: one -->\n![A wave in running stitch](../../images/generated/one.png)\n<!-- /shot -->\nAfter.\n"
        );
        assert_eq!(refresh("docs/src/user/stitches/running.md", &fresh, &shots).unwrap(), fresh, "written once, it stays");
        assert!(has_figures(page) && !has_figures("No figure.\n"));
    }

    #[test]
    fn a_figure_in_rows_puts_each_caption_above_its_image() {
        let shots = [Shot { layout: Layout::Rows, ..shot("wave", &["1.5 mm", "4 mm"]) }];
        let page = "<!-- shot: wave -->\n<!-- /shot -->\n";
        assert_eq!(
            refresh("docs/src/user/stitches/running.md", page, &shots).unwrap(),
            "<!-- shot: wave -->\n**1.5 mm**\n\n![A wave in running stitch, 1.5 mm](../../images/generated/wave-1.png)\n\n\
             **4 mm**\n\n![A wave in running stitch, 4 mm](../../images/generated/wave-2.png)\n<!-- /shot -->\n"
        );
        let toml = "id = \"w\"\nkind = \"stitch\"\nlayout = \"rows\"";
        assert_eq!(toml::from_str::<Shot>(toml).unwrap().layout, Layout::Rows);
        assert!(toml::from_str::<Shot>("id = \"w\"\nkind = \"stitch\"\nlayout = \"grid\"").is_err(), "no other layout");
    }

    #[test]
    fn a_generated_page_has_its_figure_below_its_first_paragraph() {
        let text = "<!-- Generated -->\n\n# Command line\n\nThe tool\nand its help.\n\n## stitch\n";
        assert_eq!(
            placed("docs/src/user/reference/cli.md", text.to_string()),
            "<!-- Generated -->\n\n# Command line\n\nThe tool\nand its help.\n\n<!-- shot: badge -->\n<!-- /shot -->\n\n## stitch\n"
        );
        assert_eq!(placed("docs/src/user/reference/none.md", text.to_string()), text, "a page without a figure stays as it is");
    }

    #[test]
    fn a_figure_must_name_a_shot_and_be_closed() {
        let shots = [shot("wave", &[])];
        assert!(refresh("docs/src/a.md", "<!-- shot: nope -->\n<!-- /shot -->\n", &shots).unwrap_err().contains("no shot `nope`"));
        assert!(refresh("docs/src/a.md", "<!-- shot: wave -->\nopen\n", &shots).unwrap_err().contains("has no `<!-- /shot -->` line"));
        assert!(refresh("README.md", "<!-- shot: wave -->\n<!-- /shot -->\n", &shots).unwrap_err().contains("is not under docs/src/"));
    }
}
