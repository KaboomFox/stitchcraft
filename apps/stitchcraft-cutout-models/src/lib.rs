//! The 3 models of the subject cut-out, built into the program (ADR-0019, decision 5;
//! `docs/src/design/image-to-embroidery.md` › Subject cut-out).
//!
//! **Why they are here.** Nobody has to fetch a file before a photo's subject can be cut out: a person who
//! builds `stitch` from its source has the models with it, offline too. They are 49 MB, so they are in a
//! package of their own, which nothing brings in but the cut-out itself, `stitchcraft-cutout`'s `models`
//! feature. A program built without it doesn't hold a byte of them.
//!
//! **What is beside them.** `models/models.toml` pins each file's size and SHA-256 and says what it was made
//! from. The authors' licences and a notice are there too, with the script that exported MobileSAM's 2 files
//! and the record of how that was done.
//!
//! **Statics, and no code.** A static is in the program once, wherever it is used from, and the system reads
//! its pages from the program's file only when the cut-out runs. So a command that cuts nothing out starts as
//! fast, and in as much memory, as one without the models.
#![forbid(unsafe_code)]

/// U²-Net-p's ONNX file, `u2netp.onnx`, which finds the box round a photo's main subject.
pub static U2NETP: &[u8] = include_bytes!("../models/u2netp.onnx");
/// MobileSAM's encoder's ONNX file, `mobilesam-encoder.onnx`, which takes the photo once.
pub static ENCODER: &[u8] = include_bytes!("../models/mobilesam-encoder.onnx");
/// MobileSAM's decoder's ONNX file, `mobilesam-decoder.onnx`, which takes the box and the points.
pub static DECODER: &[u8] = include_bytes!("../models/mobilesam-decoder.onnx");
