//! The models built in are the files pinned beside them, with their licences (`REQ-CLI-016`).
//!
//! **Why not in `src/`.** The package has 3 statics and no code, so it has no line coverage to hold a floor for.
// The tests read the files beside the models, and test code may unwrap.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]

use sha2::{Digest, Sha256};
use stitchcraft_cutout_models::{DECODER, ENCODER, U2NETP};

/// The text of the file `name` beside the models.
fn beside(name: &str) -> String {
    std::fs::read_to_string(format!("{}/models/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn req_cli_016_each_model_built_in_has_the_size_and_the_sha256_it_is_pinned_with() {
    let pins: toml::Table = toml::from_str(&beside("models.toml")).unwrap();
    let models = pins["model"].as_table().unwrap();
    assert_eq!(models.len(), 3);
    for (name, bytes) in [("u2netp", U2NETP), ("encoder", ENCODER), ("decoder", DECODER)] {
        let pin = &models[name];
        let sum: String = Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(
            (i64::try_from(bytes.len()).unwrap(), sum.as_str()),
            (pin["size"].as_integer().unwrap(), pin["sha256"].as_str().unwrap()),
            "{name}"
        );
    }
}

#[test]
fn req_cli_016_the_models_licences_and_notice_are_beside_them() {
    let notice = beside("NOTICE.txt");
    let pins: toml::Table = toml::from_str(&beside("models.toml")).unwrap();
    for model in pins["model"].as_table().unwrap().values() {
        let file = model["file"].as_str().unwrap();
        assert!(notice.contains(file), "NOTICE.txt names {file}");
    }
    for (licence, says) in [
        ("LICENSE-U-2-Net.txt", "Apache License"),
        ("LICENSE-MobileSAM.txt", "Apache License"),
        ("LICENSE-rembg.txt", "Copyright (c) 2020 Daniel Gatis"),
    ] {
        assert!(notice.contains(licence), "NOTICE.txt names {licence}");
        assert!(beside(licence).contains(says), "{licence}");
    }
}
