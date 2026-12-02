//! The test files Gavia puts in every storage location (`resources/tests`)
//! show what their README says, through the real models. They are the first
//! thing many reviewers try, so a "2 loons" photo that finds one, or a file
//! the README forgets, fails here rather than in front of them.

mod common;

use std::path::{Path, PathBuf};

use common::*;
use gavia_lib::detection::DetectOptions;

/// Loons the loon model finds in each photo in `loons/`.
const LOONS: [(&str, usize); 4] = [
    ("loon_lily_pads.jpg", 1),
    ("loon_on_nest.jpg", 1),
    ("drone_two_loons.jpg", 2),
    ("no_loon_shoreline.jpg", 0),
];

/// The one species vegnet finds in each photo in `plants/`.
const PLANTS: [(&str, &str); 4] = [
    ("water_chestnut.jpg", "Water chestnut"),
    ("purple_loosestrife.jpg", "Purple loosestrife"),
    ("yellow_flag_iris.jpg", "Yellow flag iris"),
    ("common_reed.jpg", "Common reed"),
];

/// Separate loon calls (runs of windows over the threshold) in `calls/`.
const CALLS: [(&str, usize); 2] = [("loon_calls.mp3", 2), ("no_loon_bullfrog.mp3", 0)];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/tests")
}

fn read(folder: &str, name: &str) -> Vec<u8> {
    std::fs::read(root().join(folder).join(name)).unwrap()
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with('.'))
        .collect();
    names.sort();
    names
}

#[test]
fn every_file_is_checked_here_and_described_in_the_readme() {
    let readme = std::fs::read_to_string(root().join("README.txt")).unwrap();
    let expected: [(&str, Vec<&str>); 3] = [
        ("loons", LOONS.iter().map(|(n, _)| *n).collect()),
        ("plants", PLANTS.iter().map(|(n, _)| *n).collect()),
        ("calls", CALLS.iter().map(|(n, _)| *n).collect()),
    ];
    let mut folders: Vec<_> = expected.iter().map(|(f, _)| f.to_string()).collect();
    folders.push("README.txt".into());
    folders.sort();
    assert_eq!(names(&root()), folders);
    for (folder, files) in expected {
        let mut files: Vec<_> = files.iter().map(|f| f.to_string()).collect();
        files.sort();
        assert_eq!(names(&root().join(folder)), files, "{folder}/");
        for file in files {
            assert!(readme.contains(&file), "README.txt describes {file}");
        }
    }
}

#[test]
fn the_loon_model_finds_what_each_loon_photo_promises() {
    for (name, loons) in LOONS {
        let outcome = detector()
            .detect(&read("loons", name), DetectOptions::default())
            .unwrap();
        assert_eq!(outcome.predictions.len(), loons, "{name}");
    }
}

#[test]
fn vegnet_finds_the_species_each_plant_photo_is_named_for() {
    for (name, species) in PLANTS {
        let outcome = plant_detector()
            .detect(&read("plants", name), DetectOptions::default())
            .unwrap();
        let labels: Vec<_> = outcome.predictions.iter().map(|p| &p.label).collect();
        assert!(!labels.is_empty(), "{name}: nothing found");
        assert!(labels.iter().all(|l| *l == species), "{name}: {labels:?}");
    }
}

#[test]
fn the_call_model_hears_the_calls_each_recording_promises() {
    let detector = call_detector();
    let threshold = detector.info().threshold;
    for (name, calls) in CALLS {
        let heard = detector.listen(&read("calls", name), 3600.0).unwrap();
        let loud: Vec<bool> = heard
            .windows
            .iter()
            .map(|w| w.probability >= threshold)
            .collect();
        // A call starts wherever a window is over the threshold and the one
        // before it isn't, the way the UI merges them.
        let starts = (0..loud.len())
            .filter(|&i| loud[i] && (i == 0 || !loud[i - 1]))
            .count();
        assert_eq!(starts, calls, "{name}: {loud:?}");
    }
}
