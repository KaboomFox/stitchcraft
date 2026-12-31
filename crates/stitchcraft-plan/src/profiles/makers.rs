//! The home and small-business machines that read a file StitchCraft writes, each with the hoops it comes with (roadmap step
//! M16.16, `REQ-PRF-005`).
//!
//! **Why a table.** A person has one machine and looks for its maker and its name, so each machine is a line of its own, and each of its
//! hoops becomes a profile.
//!
//! **Which file a machine is given.** Brother's and Baby Lock's read the PES file the reference machine reads. The others have a file
//! type of their own and read PES or DST besides, as each maker says. Janome's read JEF, and some of them DST. PES is taken where a machine reads both: it says which thread each
//! colour is, and a DST file doesn't.
//!
//! **Where the values come from.** Each line names the maker's page or manual its hoops are from, and `made!` the one that says which
//! files the machine reads. No other program's list is a source. None of these machines has sewn for the project, and each profile's
//! evidence says so. Brother and Baby Lock name a hoop in inches. Its field in millimetres is the one Brother gives for the hoop of that
//! name (`field`). Where a maker's inches come to less, the lesser figure stands: a design that fits it fits the hoop.
//!
//! **What isn't known counts as less.** A machine cuts its jump threads here only where its maker says so and from which length. A thread
//! that is planned for and then cut does no harm, and one that was to be cut and hangs loose does. Where the person sets how long a
//! jump has to be, from 5 to 50 mm, the shortest is taken. BERNINA gives its Midi hoop one field, and a clamp hoop of the same width 158
//! mm across on its 5 Series and 165 mm on the others, so the Midi has 158 mm there. Three hoops are left out. BERNINA's large one is an oval,
//! whose corners a design would run past, PFAFF's largest is sold for designs split in 2,
//! and a JEF file's name for the 200 × 280 mm hoop of the Memory Craft 500E isn't known. The stitch limits are the reference machine's.
//!
//! **How fast.** A machine's speed is the most its maker says it embroiders at, which isn't the speed it sews other seams at. A page that
//! gives only the latter leaves it unsaid.

use stitchcraft_core::{Mm, Size};

use super::brother::PE800 as REFERENCE_MACHINE;
use crate::profile::{FormatId, MachineProfile, PaletteId, TrimSupport};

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
    ("re36b") => {
        [2000, 3600]
    };
    ("sq20b") => {
        [2000, 2000]
    };
    ("re20b") => {
        [1400, 2000]
    };
    ("sq14b") => {
        [1400, 1400]
    };
    ("medium") => {
        [1000, 1300]
    };
    ("midi") => {
        [1650, 2650]
    };
    ("midi-158") => {
        [1580, 2650]
    };
    ("maxi") => {
        [2100, 4000]
    };
    ("jumbo") => {
        [2600, 4000]
    };
    ("supreme") => {
        [2600, 3600]
    };
    ("elite") => {
        [2000, 2600]
    };
    ("square") => {
        [1200, 1200]
    };
    ("regal") => {
        [2600, 4650]
    };
    ("royal") => {
        [2000, 3600]
    };
    ("jewel") => {
        [1500, 2400]
    };
}

/// Who makes a machine, the file it is given, and for the evidence who says that it reads it.
macro_rules! made {
    (maker brother) => {
        "Brother"
    };
    (maker baby_lock) => {
        "Baby Lock"
    };
    (maker bernina) => {
        "BERNINA"
    };
    (maker janome) => {
        "Janome"
    };
    (maker janome_jef) => {
        "Janome"
    };
    (maker pfaff) => {
        "PFAFF"
    };
    (maker viking) => {
        "Husqvarna Viking"
    };
    (file janome) => {
        FormatId::Dst
    };
    (file janome_jef) => {
        FormatId::Jef
    };
    (file $other:tt) => {
        FormatId::PesV1
    };
    (said bernina) => {
        " Reads PES: https://www.bernina.com/en-AU/Machines-AU/Embroidery-Machines (2026-12-29). Its own type is EXP."
    };
    (said janome) => {
        " Reads DST: https://www.janome.com/products/machines/?c=1 (2026-12-29). Its own type is JEF."
    };
    (said janome_jef) => {
        " Reads JEF: https://janome.com/machines/embroidery/memory-craft-500e (2026-12-29)."
    };
    (threads janome_jef) => {
        PaletteId::Janome
    };
    (threads $other:tt) => {
        PaletteId::BrotherPec
    };
    (said pfaff) => {
        " Reads PES: its user's guide, page 199 (2026-12-29). Its own type is VP3."
    };
    (said viking) => {
        " Reads PES: its user's guide, File Formats (2026-12-29). Its own type is VP4."
    };
    (said $other:tt) => {
        ""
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
    (set) => {
        TrimSupport::None
    };
    (said cuts) => {
        "The maker says that it cuts the jump threads within a colour. The person sets from which length, and the shortest, 5 mm, is taken."
    };
    (said set) => {
        "The maker says that the person can set it to cut the jump threads. From which length isn't said, so it is taken not to."
    };
    (said uncut) => {
        "The maker's page doesn't say that it cuts the jump threads within a colour, so it is taken not to."
    };
}

/// The most stitches a minute a machine embroiders at, with the maker's page or paper that says so, or `unsaid`.
macro_rules! speed {
    (($most:literal $source:literal)) => {
        Some($most)
    };
    (unsaid) => {
        None
    };
    (said ($most:literal $source:literal)) => {
        concat!(" Speed: ", $source, " (2026-12-30).")
    };
    (said unsaid) => {
        " Speed: the maker's page doesn't say how fast it embroiders."
    };
}

/// The profiles of the machines listed, one for each hoop.
macro_rules! machines {
    ($($made:tt $id:literal $name:literal $trims:tt $source:literal $speed:tt [$($hoop:tt $called:literal),+])+) => {
        /// A profile for each machine and hoop, as the table lists them.
        pub static MAKERS: &[MachineProfile] = &[$($(MachineProfile {
            listed_id: concat!($id, "-", $hoop),
            listed_name: concat!($name, " with its ", $called, " hoop"),
            maker: made!(maker $made),
            hoop: {
                let [across, down] = field!($hoop);
                Size::new(Mm::from_tenths(across), Mm::from_tenths(down))
            },
            format: made!(file $made),
            palette: made!(threads $made),
            trims: trims!($trims),
            speed: speed!($speed),
            evidence: concat!(
                "Not sewn yet. Hoop: ", $source, " (2026-12-29).", made!(said $made), " ", trims!(said $trims), speed!(said $speed), " Stitch limits: the reference machine's."
            ),
            ..REFERENCE_MACHINE
        },)+)+];
    };
}

machines! {
    brother "brother-se600" "Brother SE600" uncut "https://www.brother-usa.com/products/se600" (400 "https://www.brother-usa.com/products/rse600") ["4x4" "4 × 4 in"]
    brother "brother-se630" "Brother SE630" uncut "https://www.brother-usa.com/products/se630" unsaid ["4x4" "4 × 4 in"]
    brother "brother-se700" "Brother SE700" uncut "https://www.brother-usa.com/products/SE700" (400 "https://www.manualslib.com/manual/2936753/Brother-Se700.html") ["4x4" "4 × 4 in"]
    brother "brother-se725" "Brother SE725" uncut "https://www.brother-usa.com/support/se725" unsaid ["4x4" "4 × 4 in"]
    brother "brother-pe545" "Brother PE545" uncut "https://download.brother.com/welcome/doch102611/888p30_om01en.pdf" (400 "https://www.brother-usa.com/p/sewing-embroidery/PE545") ["4x4" "4 × 4 in", "small" "small"]
    brother "brother-se1900" "Brother SE1900" uncut "https://www.brother-usa.com/products/SE1900" unsaid ["5x7" "5 × 7 in"]
    brother "brother-se2000" "Brother SE2000" cuts "https://www.brother-usa.com/products/SE2000" (650 "https://download.brother.com/welcome/doch102507/888_k10_l11_l12_om01en.pdf") ["5x7" "5 × 7 in"]
    brother "brother-pe900" "Brother PE900" cuts "https://www.brother-usa.com/products/pe900" (650 "https://www.brother-usa.com/p/sewing-embroidery/PE900") ["5x7" "5 × 7 in"]
    brother "brother-nq1700e" "Brother NQ1700E" uncut "https://www.brother-usa.com/p/embroidery/NQ1700E" unsaid ["6x10" "6 × 10 in", "5x7" "5 × 7 in"]
    brother "brother-nq3600d" "Brother NQ3600D" uncut "https://www.brother-usa.com/products/NQ3600D" unsaid ["6x10" "6 × 10 in", "5x7" "5 × 7 in"]
    brother "brother-stellaire-xe1" "Brother Stellaire XE1" uncut "https://www.brother.com.au/en/sewing-machines/all-sewing-machines/stellaire-innov-is-xe1" (1050 "https://www.brother-usa.com/p/sewing-embroidery/XE1") ["9x14" "9½ × 14 in"]
    brother "brother-stellaire-xe2" "Brother Stellaire XE2" uncut "https://www.brother.com.au/en/sewing-machines/all-sewing-machines/stellaire2-innov-is-xe2" unsaid ["9x14" "9½ × 14 in"]
    brother "brother-luminaire-xp1" "Brother Luminaire XP1" cuts "https://www.brother.com.au/en/sewing-machines/all-sewing-machines/luminaire%20innov-is%20xp1" (1050 "https://www.brother.eu/-/media/product-downloads/bsme/uk/xp1_en.pdf") ["10x16" "10⅝ × 16 in", "9x9" "9½ × 9½ in", "5x7" "5 × 7 in", "4x4" "4 × 4 in"]
    brother "brother-luminaire-xp3" "Brother Luminaire XP3" cuts "https://www.brother.com.au/en/sewing-machines/all-sewing-machines/luminaire-3-innov-is-xp3" (1050 "https://download.brother.com/welcome/doch102490/xp3_omsew01usca_en.pdf") ["10x16" "10⅝ × 16 in", "10x10" "10⅝ × 10⅝ in"]
    brother "brother-pr1055x" "Brother PR1055X" uncut "https://www.brother.com.au/en/products/all-sewing-machines/sewing-machines/pr1055x" (1000 "https://www.brother-usa.com/products/pr1055x") ["8x14" "8 × 14 in", "4x4" "4 × 4 in", "2x2" "1½ × 2¼ in"]
    baby_lock "baby-lock-aurora" "Baby Lock Aurora" uncut "https://babylock.com/embroidery-comparison-charts" (400 "https://babylock.com/embroidery-comparison-charts") ["4x4" "4 × 4 in"]
    baby_lock "baby-lock-bloom" "Baby Lock Bloom" uncut "https://babylock.com/embroidery-comparison-charts" (650 "https://babylock.com/embroidery-comparison-charts") ["5x7" "5 × 7 in"]
    baby_lock "baby-lock-vesta" "Baby Lock Vesta" uncut "https://babylock.com/embroidery-comparison-charts" (850 "https://babylock.com/embroidery-comparison-charts") ["6x10" "6 × 10 in", "5x7" "5 × 7 in"]
    baby_lock "baby-lock-flare" "Baby Lock Flare" uncut "https://babylock.com/embroidery-comparison-charts" (850 "https://babylock.com/embroidery-comparison-charts") ["6x10" "6 × 10 in", "5x7" "5 × 7 in"]
    baby_lock "baby-lock-pathfinder" "Baby Lock Pathfinder" uncut "https://babylock.com/embroidery-comparison-charts" (1050 "https://babylock.com/embroidery-comparison-charts") ["8x12" "8 × 12 in", "5x7" "5 × 7 in"]
    baby_lock "baby-lock-capella" "Baby Lock Capella" uncut "https://babylock.com/embroidery-comparison-charts" (1000 "https://babylock.com/embroidery-comparison-charts") ["8x12" "8 × 12 in", "4x4" "4 × 4 in"]
    baby_lock "baby-lock-array" "Baby Lock Array" uncut "https://babylock.com/embroidery-comparison-charts" (1000 "https://babylock.com/embroidery-comparison-charts") ["8x12" "8 × 12 in", "5x7" "5 × 7 in", "4x4" "4 × 4 in"]
    baby_lock "baby-lock-luna" "Baby Lock Luna" uncut "https://babylock.com/embroidery-comparison-charts" (850 "https://babylock.com/embroidery-comparison-charts") ["8x14" "8 × 14 in", "5x7" "5 × 7 in"]
    baby_lock "baby-lock-venture" "Baby Lock Venture" uncut "https://babylock.com/embroidery-comparison-charts" (1000 "https://babylock.com/embroidery-comparison-charts") ["8x14" "8 × 14 in", "5x7" "5 × 7 in", "4x4" "4 × 4 in"]
    baby_lock "baby-lock-altair-2" "Baby Lock Altair 2" uncut "https://babylock.com/embroidery-comparison-charts" (1050 "https://babylock.com/embroidery-comparison-charts") ["9x14" "9½ × 14 in", "9x9" "9½ × 9½ in", "5x7" "5 × 7 in", "4x4" "4 × 4 in"]
    baby_lock "baby-lock-meridian-2" "Baby Lock Meridian 2" uncut "https://babylock.com/embroidery-comparison-charts" (1050 "https://babylock.com/embroidery-comparison-charts") ["9x14" "9½ × 14 in", "5x7" "5 × 7 in"]
    baby_lock "baby-lock-radiance" "Baby Lock Radiance" uncut "https://babylock.com/embroidery-comparison-charts" (1050 "https://babylock.com/embroidery-comparison-charts") ["11x18" "11⅝ × 18¼ in", "10x10" "10⅝ × 10⅝ in", "5x7" "5 × 7 in", "4x4" "4 × 4 in"]
    janome_jef "janome-memory-craft-500e" "Janome Memory Craft 500E" uncut "https://janome.com/machines/embroidery/memory-craft-500e" (860 "https://www.janome.com/wp-content/uploads/2015/08/memory-craft-500e-le-sell-sheet.pdf") ["sq20b" "SQ20b", "re20b" "RE20b", "sq14b" "SQ14b"]
    janome "janome-memory-craft-550e" "Janome Memory Craft 550E" set "https://janome.com.au/product/memory-craft-550e-limited-edition/" (860 "https://www.sewingmachinesplus.com/media/products/Janome/j-550e/brochure.pdf") ["re36b" "RE36b", "sq20b" "SQ20b", "re20b" "RE20b", "sq14b" "SQ14b"]
    bernina "bernina-b-500" "BERNINA B 500" uncut "https://bernina.com/Medium-hoop and the maker's pages of its other hoops" (1000 "https://www.bernina.com/en-US/Machines-US/Series-Overview/NEW-BERNINA-5-Series/BERNINA-500") ["midi-158" "Midi", "medium" "Medium"]
    bernina "bernina-b-535" "BERNINA B 535" uncut "https://bernina.com/Medium-hoop and the maker's pages of its other hoops" unsaid ["midi-158" "Midi", "medium" "Medium"]
    bernina "bernina-b-570-qe" "BERNINA B 570 QE" uncut "https://bernina.com/Medium-hoop and the maker's pages of its other hoops" (1000 "https://www.bernina.com/en-US/Machines-US/Series-Overview/NEW-BERNINA-5-Series/BERNINA-570-QE") ["midi-158" "Midi", "medium" "Medium"]
    bernina "bernina-b-590" "BERNINA B 590" uncut "https://bernina.com/Medium-hoop and the maker's pages of its other hoops" unsaid ["midi-158" "Midi", "medium" "Medium"]
    bernina "bernina-b-700" "BERNINA B 700" uncut "https://bernina.com/Medium-hoop and the maker's pages of its other hoops" (1000 "https://www.bernina.com/bernina/media/products/Sewing,%20Quilting%20and%20Embroidery/BERNINA%207%20Series/BERNINA%20790%20PRO/Brochures/B790-PRO_brochure_A4_EN-US_low-res.pdf") ["maxi" "Maxi", "midi" "Midi", "medium" "Medium"]
    bernina "bernina-b-735" "BERNINA B 735" uncut "https://bernina.com/Medium-hoop and the maker's pages of its other hoops" (1000 "https://www.bernina.com/bernina/media/products/Sewing,%20Quilting%20and%20Embroidery/Produktkatalog/BERNINA_Gesamtkatalog_EN.pdf") ["maxi" "Maxi", "midi" "Midi", "medium" "Medium"]
    bernina "bernina-b-770-qe" "BERNINA B 770 QE" uncut "https://bernina.com/Medium-hoop and the maker's pages of its other hoops" (1000 "https://www.bernina.com/en-US/Machines-US/Series-Overview/BERNINA-7-Series/BERNINA-770-QE") ["maxi" "Maxi", "midi" "Midi", "medium" "Medium"]
    bernina "bernina-b-790" "BERNINA B 790" uncut "https://bernina.com/Medium-hoop and the maker's pages of its other hoops" (1000 "https://www.bernina.com/bernina/media/products/Sewing,%20Quilting%20and%20Embroidery/BERNINA%207%20Series/BERNINA%20790%20PRO/Brochures/B790-PRO_brochure_A4_EN-US_low-res.pdf") ["maxi" "Maxi", "midi" "Midi", "medium" "Medium"]
    bernina "bernina-b-880" "BERNINA B 880" uncut "https://bernina.com/Medium-hoop and the maker's pages of its other hoops" (1000 "https://www.bernina.com/en-US/Machines-US/Series-Overview/BERNINA-8-Series/BERNINA-880") ["jumbo" "Jumbo", "maxi" "Maxi", "midi" "Midi", "medium" "Medium"]
    pfaff "pfaff-creative-icon" "PFAFF creative icon" uncut "https://www.manualslib.com/manual/1319655/Pfaff-Creative-Icon.html" unsaid ["supreme" "Supreme", "elite" "Elite", "square" "Square"]
    viking "husqvarna-viking-designer-epic-3" "Husqvarna Viking Designer Epic 3" set "https://cdn.shopify.com/s/files/1/1106/5488/files/Designer_Epic_3_Features_Benefits_8.5x11_Canada.pdf" (1000 "https://www.singer.com/products/husqvarnaviking-designer-epic-3-sewing-embroidery-machine") ["regal" "Regal", "royal" "Royal", "jewel" "Jewel", "square" "Square"]
}
