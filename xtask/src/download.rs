//! `cargo xtask download OUT`: the folder that is packed into the plug-ins' download (M17.1).
//!
//! **Why.** A person who wants StitchCraft in VectorCraft had to install Rust and build each module by a command of its own. Whoever
//! missed the option that builds the embroidery fonts in got plug-ins that letter nothing.
//!
//! **What is in it.** Every module but *hello*, which proves the plug-in contract and does nothing for a person. VectorCraft reads a
//! folder of plug-ins when it starts and skips the ones a person has to allow, so those lie in a folder of their own.
//! `README.txt` says what to do with each. The threads of the machines go with them as swatches, since VectorCraft can't read a palette from a plug-in. The licences are StitchCraft's, those of the crates in the modules and those of the
//! fonts built in, whose licence asks that its text go with every copy.
//!
//! **Where it goes.** `.github/workflows/plugins.yml` packs the folder and tries the packed file with VectorCraft's command line. It
//! publishes the file only when a person asks it to. The install page has a person who builds the plug-ins run the same command.

use std::path::{Path, PathBuf};

use stitchcraft_plan::profiles::BUILTIN;

use crate::extension::{self, Program};
use crate::{compat, corpus, util};

/// The plug-ins' package.
const PLUGINS: Program = ("", "stitchcraft-vc-plugin");
/// The list of the fonts built in, each of which may be shared.
pub(crate) const FONTS: &str = "apps/stitchcraft-vc-plugin/built-in-fonts.txt";
/// The folder VectorCraft can read when it starts.
const FOLDER: &str = "plugins";
/// The folder of the threads of the machines, as swatches (M17.14).
const THREADS: &str = "threads";
/// The folder of the modules a person installs one at a time.
const BY_HAND: &str = "install-by-hand";

/// Writes the download's folder to `out`, which must not exist.
pub fn run(out: &Path) -> Result<(), String> {
    if out.exists() {
        return Err(format!("{} is there already", util::rel(out)));
    }
    let root = util::root();
    let fonts = corpus::own(&root)?;
    let built = compat::build_modules(Some(&fonts))?;
    for name in named() {
        extension::copy(&built.join(format!("{name}.wasm")), &out.join(place(name)))?;
    }
    for (name, swatches) in threads() {
        extension::write(&out.join(THREADS).join(name), swatches.as_bytes())?;
    }
    let licences = out.join("licences");
    extension::licences(&licences, &[PLUGINS])?;
    for font in listed(&util::read(&root.join(FONTS))?) {
        copy_licence(&fonts.join(font), &licences.join("fonts").join(font))?;
    }
    extension::write(&out.join("README.txt"), readme(&util::git(&root, &["rev-parse", "HEAD"])?).as_bytes())?;
    println!("download: {} is ready to pack", util::rel(out));
    Ok(())
}

/// A swatch file for each palette of the machines, by its name: a person paints with their machine's threads without the `stitch` command.
fn threads() -> std::collections::BTreeMap<String, String> {
    let palettes = BUILTIN.iter().map(|profile| profile.palette.palette());
    palettes.map(|palette| (format!("{} threads.gpl", palette.name), palette.gpl("The machine's threads, from StitchCraft."))).collect()
}

/// The modules a person gets.
fn named() -> impl Iterator<Item = &'static str> {
    compat::modules().into_iter().filter(|name| *name != "hello")
}

/// Where the module `name` lies in the download.
fn place(name: &str) -> PathBuf {
    Path::new(if compat::heavy(name) { BY_HAND } else { FOLDER }).join(format!("stitchcraft-{name}.wasm"))
}

/// The fonts the list `text` names.
pub(crate) fn listed(text: &str) -> Vec<&str> {
    text.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')).collect()
}

/// Copies the licence of the font in `font` to the folder `to`. A font without one can't be shared.
fn copy_licence(font: &Path, to: &Path) -> Result<(), String> {
    let mut found = util::every_file(font).into_iter().filter(|file| corpus::is_licence(file)).peekable();
    if found.peek().is_none() {
        return Err(format!("the font in {} has no licence file, so no download can hold it", font.display()));
    }
    found.try_for_each(|file| extension::copy(&file, &to.join(file.file_name().unwrap_or_default())))
}

/// What a person reads first, with the commit `built` the modules are from.
fn readme(built: &str) -> String {
    let by_hand: String =
        named().filter(|name| compat::heavy(name)).map(|name| format!("     {}\n", place(name).display()).replace('\\', "/")).collect();
    let swatches: Vec<String> = threads().into_keys().map(|name| format!("\"{THREADS}/{name}\"")).collect();
    let swatches = swatches.join(" or ");
    format!(
        "StitchCraft for VectorCraft\n\
         ===========================\n\n\
         You need VectorCraft 0.17 or later: https://github.com/storytold/vectorcraft/releases\n\n\
         1. Unpack this file into a folder that can stay where it is, such as Documents.\n\n\
         2. In VectorCraft, open Edit > Preferences > Plug-ins & Scratch Disks. Choose the folder\n\
        \x20  \"{FOLDER}\" as the Additional Plug-ins Folder, and start VectorCraft again.\n\n\
         3. If you want these 3 tools too, install each with Object > Plug-ins > Install Plug-in,\n\
        \x20  and choose OK when VectorCraft asks:\n{by_hand}\n\
         4. To paint with the threads of your machine, choose Window > Swatch Libraries >\n\
        \x20  Other Library, and open {swatches}.\n\n\
         You then find StitchCraft in Effect > Plug-ins, Object > Plug-ins and File > Export.\n\n\
         How to use it: https://kaboomfox.github.io/stitchcraft/dev/user/how-to/embroider-a-vectorcraft-design.html\n\n\
         StitchCraft isn't finished. Sew a small test before you sew on anything you care about.\n\n\
         Built from https://github.com/KaboomFox/stitchcraft at {}.\n",
        built.trim()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_person_gets_every_module_but_hello_and_the_readme_names_those_to_allow() {
        assert_eq!(named().count(), compat::modules().len() - 1);
        assert_eq!(place("fill"), Path::new("plugins/stitchcraft-fill.wasm"));
        let text = readme("abc123\n");
        for name in named() {
            assert_eq!(text.contains(&format!("stitchcraft-{name}.wasm")), compat::heavy(name), "{name}");
        }
        assert!(text.ends_with("at abc123.\n"), "{text}");
    }

    #[test]
    fn req_vc_042_the_threads_of_the_machines_go_with_them_as_swatches() {
        assert!(readme("abc123").contains("\"threads/Brother PEC threads.gpl\" or \"threads/Janome threads.gpl\"."));
        assert!(threads()["Brother PEC threads.gpl"].contains("\tPrussian Blue\n"));
    }

    #[test]
    fn a_font_goes_with_its_licence_or_not_at_all() {
        let folder = util::root().join("target/xtask-tests/download");
        let _ = std::fs::remove_dir_all(&folder);
        for file in ["free/font.json", "free/LICENSE", "bare/font.json"] {
            extension::write(&folder.join(file), b"text").unwrap();
        }
        copy_licence(&folder.join("free"), &folder.join("out")).unwrap();
        let copied: Vec<PathBuf> = util::every_file(&folder.join("out"));
        assert_eq!(copied, [folder.join("out/LICENSE")]);
        assert!(copy_licence(&folder.join("bare"), &folder.join("out")).unwrap_err().contains("no licence file"));
        assert_eq!(listed("# a note\n\nsmall_font\n other \n"), ["small_font", "other"]);
    }
}
