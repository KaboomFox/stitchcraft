//! The home and small-business machines of Brother and Baby Lock that read PES files, each with the hoops it comes with
//! (roadmap step M16.16, `REQ-PRF-005`).
//!
//! **Why these, and why a table.** Both makers' machines read the file the reference machine reads. A person has one machine and
//! looks for its name, so each is a line of its own, and each of its hoops becomes a profile.
//!
//! **Where the values come from.** Each line names the maker's page or manual its hoops are from. No other program's list is a
//! source. None of these machines has sewn for the project, and each profile's evidence says so. The makers name a hoop
//! in inches. Its field in millimetres is the one Brother gives for the hoop of that name (`field`). Where a maker's inches come to less,
//! the lesser figure stands: a design that fits it fits the hoop.
//!
//! **What isn't known counts as less.** A machine cuts its jump threads here only where its maker says so. A thread that is
//! planned for and then cut does no harm, and one that was to be cut and hangs loose does. Where the person sets how long a
//! jump has to be, from 5 to 50 mm, the shortest is taken. The stitch limits are the reference machine's.

use stitchcraft_core::{Mm, Size};

use super::brother::PE800 as REFERENCE_MACHINE;
use crate::profile::{MachineProfile, TrimSupport};

/// Each hoop's field across and down in tenths of a millimetre, by the name in inches its profile's id ends with.
macro_rules! field {
    ("4x4") => {
        [1000, 1000]
    };
    ("5x7") => {
        [1300, 1800]
    };
    ("6x10") => {
        [1600, 2600]
    };
    ("8x12") => {
        [2000, 3000]
    };
    ("8x14") => {
        [2000, 3600]
    };
    ("9x9") => {
        [2400, 2400]
    };
    ("9x14") => {
        [2400, 3600]
    };
    ("10x10") => {
        [2720, 2720]
    };
    ("10x16") => {
        [2720, 4080]
    };
    ("11x18") => {
        [2950, 4630]
    };
    ("small") => {
        [200, 600]
    };
    ("2x2") => {
        [400, 600]
    };
}

/// How a machine cuts its jump threads: `cuts` where its maker says it does, and `uncut` elsewhere, with the words for the evidence.
macro_rules! trims {
    (cuts) => {
        TrimSupport::LongJumps(Mm::from_tenths(50))
    };
    (uncut) => {
        TrimSupport::None
    };
    (said cuts) => {
        "The maker says that it cuts the jump threads within a colour. The person sets from which length, and the shortest, 5 mm, is taken."
    };
    (said uncut) => {
        "The maker's page doesn't say that it cuts the jump threads within a colour, so it is taken not to."
    };
}

/// The profiles of the machines listed, one for each hoop.
macro_rules! machines {
    ($($id:literal $name:literal $trims:tt $source:literal [$($hoop:tt $called:literal),+])+) => {
        /// A profile for each machine and hoop, as the table lists them.
        pub static MAKERS: &[MachineProfile] = &[$($(MachineProfile {
            id: concat!($id, "-", $hoop),
            name: concat!($name, " with its ", $called, " hoop"),
            hoop: {
                let [across, down] = field!($hoop);
                Size::new(Mm::from_tenths(across), Mm::from_tenths(down))
            },
            trims: trims!($trims),
            evidence: concat!(
                "Not sewn yet. Hoop: ", $source, " (2026-12-29). ", trims!(said $trims), " Stitch limits: the reference machine's."
            ),
            ..REFERENCE_MACHINE
        },)+)+];
    };
}

machines! {
    "brother-se600" "Brother SE600" uncut "https://www.brother-usa.com/products/se600" ["4x4" "4 × 4 in"]
    "brother-se630" "Brother SE630" uncut "https://www.brother-usa.com/products/se630" ["4x4" "4 × 4 in"]
    "brother-se700" "Brother SE700" uncut "https://www.brother-usa.com/products/SE700" ["4x4" "4 × 4 in"]
    "brother-se725" "Brother SE725" uncut "https://www.brother-usa.com/support/se725" ["4x4" "4 × 4 in"]
    "brother-pe545" "Brother PE545" uncut "https://download.brother.com/welcome/doch102611/888p30_om01en.pdf" ["4x4" "4 × 4 in", "small" "small"]
    "brother-se1900" "Brother SE1900" uncut "https://www.brother-usa.com/products/SE1900" ["5x7" "5 × 7 in"]
    "brother-se2000" "Brother SE2000" cuts "https://www.brother-usa.com/products/SE2000" ["5x7" "5 × 7 in"]
    "brother-pe900" "Brother PE900" cuts "https://www.brother-usa.com/products/pe900" ["5x7" "5 × 7 in"]
    "brother-nq1700e" "Brother NQ1700E" uncut "https://www.brother-usa.com/p/embroidery/NQ1700E" ["6x10" "6 × 10 in", "5x7" "5 × 7 in"]
    "brother-nq3600d" "Brother NQ3600D" uncut "https://www.brother-usa.com/products/NQ3600D" ["6x10" "6 × 10 in", "5x7" "5 × 7 in"]
    "brother-stellaire-xe1" "Brother Stellaire XE1" uncut "https://www.brother.com.au/en/sewing-machines/all-sewing-machines/stellaire-innov-is-xe1" ["9x14" "9½ × 14 in"]
    "brother-stellaire-xe2" "Brother Stellaire XE2" uncut "https://www.brother.com.au/en/sewing-machines/all-sewing-machines/stellaire2-innov-is-xe2" ["9x14" "9½ × 14 in"]
    "brother-luminaire-xp1" "Brother Luminaire XP1" cuts "https://www.brother.com.au/en/sewing-machines/all-sewing-machines/luminaire%20innov-is%20xp1" ["10x16" "10⅝ × 16 in", "9x9" "9½ × 9½ in", "5x7" "5 × 7 in", "4x4" "4 × 4 in"]
    "brother-luminaire-xp3" "Brother Luminaire XP3" cuts "https://www.brother.com.au/en/sewing-machines/all-sewing-machines/luminaire-3-innov-is-xp3" ["10x16" "10⅝ × 16 in", "10x10" "10⅝ × 10⅝ in"]
    "brother-pr1055x" "Brother PR1055X" uncut "https://www.brother.com.au/en/products/all-sewing-machines/sewing-machines/pr1055x" ["8x14" "8 × 14 in", "4x4" "4 × 4 in", "2x2" "1½ × 2¼ in"]
    "baby-lock-aurora" "Baby Lock Aurora" uncut "https://babylock.com/embroidery-comparison-charts" ["4x4" "4 × 4 in"]
    "baby-lock-bloom" "Baby Lock Bloom" uncut "https://babylock.com/embroidery-comparison-charts" ["5x7" "5 × 7 in"]
    "baby-lock-vesta" "Baby Lock Vesta" uncut "https://babylock.com/embroidery-comparison-charts" ["6x10" "6 × 10 in", "5x7" "5 × 7 in"]
    "baby-lock-flare" "Baby Lock Flare" uncut "https://babylock.com/embroidery-comparison-charts" ["6x10" "6 × 10 in", "5x7" "5 × 7 in"]
    "baby-lock-pathfinder" "Baby Lock Pathfinder" uncut "https://babylock.com/embroidery-comparison-charts" ["8x12" "8 × 12 in", "5x7" "5 × 7 in"]
    "baby-lock-capella" "Baby Lock Capella" uncut "https://babylock.com/embroidery-comparison-charts" ["8x12" "8 × 12 in", "4x4" "4 × 4 in"]
    "baby-lock-array" "Baby Lock Array" uncut "https://babylock.com/embroidery-comparison-charts" ["8x12" "8 × 12 in", "5x7" "5 × 7 in", "4x4" "4 × 4 in"]
    "baby-lock-luna" "Baby Lock Luna" uncut "https://babylock.com/embroidery-comparison-charts" ["8x14" "8 × 14 in", "5x7" "5 × 7 in"]
    "baby-lock-venture" "Baby Lock Venture" uncut "https://babylock.com/embroidery-comparison-charts" ["8x14" "8 × 14 in", "5x7" "5 × 7 in", "4x4" "4 × 4 in"]
    "baby-lock-altair-2" "Baby Lock Altair 2" uncut "https://babylock.com/embroidery-comparison-charts" ["9x14" "9½ × 14 in", "9x9" "9½ × 9½ in", "5x7" "5 × 7 in", "4x4" "4 × 4 in"]
    "baby-lock-meridian-2" "Baby Lock Meridian 2" uncut "https://babylock.com/embroidery-comparison-charts" ["9x14" "9½ × 14 in", "5x7" "5 × 7 in"]
    "baby-lock-radiance" "Baby Lock Radiance" uncut "https://babylock.com/embroidery-comparison-charts" ["11x18" "11⅝ × 18¼ in", "10x10" "10⅝ × 10⅝ in", "5x7" "5 × 7 in", "4x4" "4 × 4 in"]
}
