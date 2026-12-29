//! Settings through `Service`: choosing where history lives and which model
//! runs. These move real files between real folders, so they use temporary
//! directories for everything, including the "default" location.

mod common;

use std::path::{Path, PathBuf};

use common::*;
use gavia_lib::config::Config;
use gavia_lib::service::{DetectRequest, Library, SaveRequest, Service};

struct Fixture {
    _root: tempfile::TempDir,
    root: PathBuf,
    service: Service,
}

impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().to_path_buf();
        let service = open(&path);
        Self {
            _root: root,
            root: path,
            service,
        }
    }

    fn default_dir(&self) -> PathBuf {
        self.root.join("default")
    }
}

fn library(root: &Path) -> Library {
    Library {
        settings_file: root.join("config/settings.json"),
        bundled_models: Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/models"),
        call_model: Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/calls/looncall_v1.onnx"),
        bundled_tests: Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/tests"),
        default_data_dir: root.join("default"),
        env_data_dir: None,
    }
}

/// Opens the app's Service the way `lib.rs` does, model included.
fn open(root: &Path) -> Service {
    let service = Service::open(library(root), Config::default()).unwrap();
    service.load_selected_model();
    service
}

fn save_one(service: &Service) -> String {
    let bytes = jpeg(640, 480);
    let request = DetectRequest {
        file_name: Some("a.jpg".into()),
        ..Default::default()
    };
    let checked = service.detect(&request, &bytes).unwrap();
    let save: SaveRequest = serde_json::from_value(serde_json::json!({
        "id": checked.id, "fileName": "a.jpg", "detections": checked.detections,
        "processingTime": checked.processing_time, "imageWidth": checked.image_width,
        "imageHeight": checked.image_height, "modelName": checked.model_name,
        "tilesProcessed": checked.tiles_processed,
    }))
    .unwrap();
    service.save(&save, &bytes).unwrap().id
}

#[test]
fn starts_in_the_default_location_with_the_bundled_model() {
    let f = Fixture::new();
    let view = f.service.settings().unwrap();
    assert!(view.is_default_data_dir);
    assert!(!view.data_dir_locked);
    assert_eq!(PathBuf::from(&view.data_dir), f.default_dir());
    assert_eq!(view.model, "loon_v1");
    let offered: Vec<_> = view.models.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(offered, vec!["loon_v1", "veg_v1"]);
    assert_eq!(view.model_status, "ok");
    assert_eq!(view.saved_checks, 0);
    assert!(view.models_dir.ends_with("models"));
}

#[test]
fn moving_to_an_empty_folder_carries_history_along() {
    let f = Fixture::new();
    let id = save_one(&f.service);
    let target = f.root.join("elsewhere");

    let view = f.service.set_data_dir(Some(target.clone())).unwrap();

    assert_eq!(PathBuf::from(&view.data_dir), target);
    assert!(!view.is_default_data_dir);
    assert_eq!(view.saved_checks, 1);
    assert!(target.join("gavia.db").exists());
    assert!(target.join(format!("images/{id}.jpg")).exists());
    assert!(
        !f.default_dir().join("gavia.db").exists(),
        "the original is removed once moved"
    );
    // Still usable, and images are served from the new place.
    assert_eq!(f.service.get(&id).unwrap().id, id);
    assert_eq!(
        f.service.asset(&format!("/results/{id}/image")).unwrap().1,
        "image/jpeg"
    );
}

#[test]
fn the_choice_survives_a_restart() {
    let f = Fixture::new();
    save_one(&f.service);
    let target = f.root.join("elsewhere");
    f.service.set_data_dir(Some(target.clone())).unwrap();

    let reopened = open(&f.root);
    let view = reopened.settings().unwrap();
    assert_eq!(PathBuf::from(&view.data_dir), target);
    assert_eq!(view.saved_checks, 1);
}

#[test]
fn a_folder_with_other_files_gets_a_gavia_folder_inside() {
    let f = Fixture::new();
    let documents = f.root.join("Documents");
    std::fs::create_dir_all(&documents).unwrap();
    std::fs::write(documents.join("thesis.docx"), b"mine").unwrap();

    let view = f.service.set_data_dir(Some(documents.clone())).unwrap();

    assert_eq!(PathBuf::from(&view.data_dir), documents.join("Gavia"));
    assert!(documents.join("thesis.docx").exists());
}

#[test]
fn choosing_an_existing_history_switches_to_it_without_moving() {
    let f = Fixture::new();
    save_one(&f.service);
    // A second library somewhere else, with two checks of its own.
    let other = f.root.join("other");
    {
        let other_service =
            Service::new(gavia_lib::storage::open(&other).unwrap(), Config::default());
        other_service.set_model(Ok(fresh_detector(&Config::default())));
        save_one(&other_service);
        save_one(&other_service);
    }

    let view = f.service.set_data_dir(Some(other.clone())).unwrap();

    assert_eq!(view.saved_checks, 2);
    assert!(
        f.default_dir().join("gavia.db").exists(),
        "the first history is left where it was"
    );
}

#[test]
fn reset_returns_to_the_default() {
    let f = Fixture::new();
    save_one(&f.service);
    f.service
        .set_data_dir(Some(f.root.join("elsewhere")))
        .unwrap();

    let view = f.service.set_data_dir(None).unwrap();

    assert!(view.is_default_data_dir);
    assert_eq!(view.saved_checks, 1);
    assert!(!f.root.join("elsewhere/gavia.db").exists());
}

#[test]
fn reset_ignores_a_finder_file_left_in_the_default() {
    let f = Fixture::new();
    save_one(&f.service);
    // Finder writes .DS_Store into any folder it has shown, as Open folder does.
    std::fs::write(f.default_dir().join(".DS_Store"), b"finder").unwrap();
    f.service
        .set_data_dir(Some(f.root.join("elsewhere")))
        .unwrap();

    let view = f.service.set_data_dir(None).unwrap();

    assert!(view.is_default_data_dir);
    assert_eq!(PathBuf::from(&view.data_dir), f.default_dir());
    assert_eq!(view.saved_checks, 1);
    assert!(!f.default_dir().join("Gavia").exists());
}

#[test]
fn refuses_relative_paths_and_folders_inside_the_current_one() {
    let f = Fixture::new();
    save_one(&f.service);
    let relative = f
        .service
        .set_data_dir(Some("relative/dir".into()))
        .unwrap_err();
    assert_eq!(relative.code, "INVALID_REQUEST");
    let inside = f
        .service
        .set_data_dir(Some(f.default_dir().join("images/nested")))
        .unwrap_err();
    assert_eq!(inside.code, "INVALID_REQUEST");
    assert_eq!(f.service.settings().unwrap().saved_checks, 1);
}

#[test]
fn the_location_is_locked_when_set_by_the_environment() {
    let root = tempfile::tempdir().unwrap();
    let mut lib = library(root.path());
    lib.env_data_dir = Some(root.path().join("from-env"));
    let service = Service::open(lib, Config::default()).unwrap();

    let view = service.settings().unwrap();
    assert!(view.data_dir_locked);
    assert!(view.data_dir.ends_with("from-env"));
    assert_eq!(
        service
            .set_data_dir(Some(root.path().join("x")))
            .unwrap_err()
            .code,
        "INVALID_REQUEST"
    );
}

#[test]
fn custom_models_can_be_chosen_and_the_choice_is_remembered() {
    let f = Fixture::new();
    let models = f.default_dir().join("models");
    std::fs::create_dir_all(&models).unwrap();
    let bundled = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/models");
    std::fs::copy(
        bundled.join("loon_v1.onnx"),
        models.join("loon_retrained.onnx"),
    )
    .unwrap();
    std::fs::copy(
        bundled.join("loon_v1.json"),
        models.join("loon_retrained.json"),
    )
    .unwrap();

    let view = f.service.select_model("loon_retrained").unwrap();
    assert_eq!(view.model, "loon_retrained");
    assert_eq!(view.model_status, "starting");
    f.service.load_selected_model();
    assert_eq!(f.service.settings().unwrap().model_status, "ok");

    let reopened = open(&f.root);
    let view = reopened.settings().unwrap();
    assert_eq!(view.model, "loon_retrained");
    assert!(
        view.models
            .iter()
            .any(|m| m.id == "loon_retrained" && m.custom)
    );
}

#[test]
fn the_plant_model_finds_plants_and_history_keeps_each_models_words() {
    let f = Fixture::new();
    let loon_id = save_one(&f.service);

    f.service.select_model("veg_v1").unwrap();
    f.service.load_selected_model();
    let bytes = plant_fixture("water_chestnut.jpg");
    let request = DetectRequest {
        file_name: Some("water_chestnut.jpg".into()),
        ..Default::default()
    };
    let checked = f.service.detect(&request, &bytes).unwrap();
    assert_eq!(checked.model_name, "Vegnet 1.0");
    assert_eq!(checked.subject.one, "invasive plant");
    assert!(
        checked
            .detections
            .iter()
            .any(|d| d.label == "Water chestnut"),
        "found {:?}",
        checked.detections
    );

    let save: SaveRequest = serde_json::from_value(serde_json::json!({
        "id": checked.id, "fileName": "water_chestnut.jpg", "detections": checked.detections,
        "processingTime": checked.processing_time, "imageWidth": checked.image_width,
        "imageHeight": checked.image_height, "modelName": checked.model_name,
        "tilesProcessed": checked.tiles_processed,
    }))
    .unwrap();
    let saved = f.service.save(&save, &bytes).unwrap();
    assert_eq!(saved.subject.many, "invasive plants");

    // Switching model doesn't change what an earlier check was looking for.
    let history = f.service.list(None, None).unwrap();
    let subject_of = |id: &str| {
        history
            .iter()
            .find(|r| r.id == id)
            .map(|r| r.subject.one.clone())
    };
    assert_eq!(subject_of(&loon_id).as_deref(), Some("loon"));
    assert_eq!(subject_of(&saved.id).as_deref(), Some("invasive plant"));
    assert_eq!(f.service.get(&loon_id).unwrap().subject.one, "loon");
}

#[test]
fn an_unknown_model_is_refused_and_a_vanished_one_falls_back() {
    let f = Fixture::new();
    assert_eq!(
        f.service.select_model("nope").unwrap_err().code,
        "NOT_FOUND"
    );

    std::fs::create_dir_all(f.root.join("config")).unwrap();
    std::fs::write(
        f.root.join("config/settings.json"),
        r#"{"model":"deleted_one"}"#,
    )
    .unwrap();
    let reopened = open(&f.root);
    let view = reopened.settings().unwrap();
    assert_eq!(view.model, "loon_v1");
    assert_eq!(view.model_status, "ok");
}

#[test]
fn the_call_model_loads_from_the_bundle_on_first_use() {
    let fixture = Fixture::new();
    let request = gavia_lib::service::CallRequest {
        file_name: Some("lake.mp3".into()),
        content_type: Some("audio/mpeg".into()),
    };
    let heard = fixture
        .service
        .detect_calls(&request, &audio_fixture("loon.mp3"))
        .unwrap();
    assert_eq!(heard.windows.len(), 3);
    // It is not one of the photo models on offer.
    assert!(
        fixture
            .service
            .models()
            .iter()
            .all(|m| m.id != "looncall_v1")
    );
}

#[test]
fn a_missing_call_model_leaves_listening_unavailable() {
    let root = tempfile::tempdir().unwrap();
    let mut library = library(root.path());
    library.call_model = root.path().join("nowhere/looncall_v1.onnx");
    let service = Service::open(library, Config::default()).unwrap();
    let request = gavia_lib::service::CallRequest::default();
    let error = service
        .detect_calls(&request, &audio_fixture("loon.mp3"))
        .unwrap_err();
    assert_eq!(error.code, "MODEL_UNAVAILABLE");
}

#[test]
fn test_files_arrive_once_and_a_deleted_folder_stays_deleted() {
    let f = Fixture::new();
    let tests = f.default_dir().join("tests");
    for file in ["README.txt", "loons", "plants", "calls"] {
        assert!(tests.join(file).exists(), "{file} is installed");
    }
    let settings = std::fs::read_to_string(f.root.join("config/settings.json")).unwrap();
    assert!(settings.contains(r#""testFiles": 1"#), "{settings}");

    std::fs::remove_dir_all(&tests).unwrap();
    open(&f.root);
    assert!(!tests.exists(), "a deleted folder doesn't come back");
}

#[test]
fn a_newer_set_of_test_files_fills_in_what_is_missing() {
    let f = Fixture::new();
    let tests = f.default_dir().join("tests");
    std::fs::remove_file(tests.join("calls/loon_calls.mp3")).unwrap();
    std::fs::write(tests.join("README.txt"), "my notes").unwrap();
    std::fs::write(f.root.join("config/settings.json"), r#"{"testFiles":0}"#).unwrap();

    open(&f.root);
    assert!(tests.join("calls/loon_calls.mp3").exists());
    assert_eq!(
        std::fs::read_to_string(tests.join("README.txt")).unwrap(),
        "my notes"
    );
}

#[test]
fn test_files_move_with_the_history() {
    let f = Fixture::new();
    let target = f.root.join("elsewhere");
    f.service.set_data_dir(Some(target.clone())).unwrap();
    assert!(target.join("tests/loons/drone_two_loons.jpg").exists());
    assert!(!f.default_dir().join("tests").exists());
}

#[test]
fn missing_test_files_never_stop_the_app() {
    let root = tempfile::tempdir().unwrap();
    let mut library = library(root.path());
    library.bundled_tests = root.path().join("nowhere");
    let service = Service::open(library, Config::default()).unwrap();
    assert_eq!(service.settings().unwrap().saved_checks, 0);
    // Not noted as installed, so the next launch tries again.
    assert!(!root.path().join("config/settings.json").exists());
}

#[test]
fn a_location_from_the_environment_gets_test_files_without_noting_them() {
    let root = tempfile::tempdir().unwrap();
    let mut lib = library(root.path());
    lib.env_data_dir = Some(root.path().join("from-env"));
    Service::open(lib, Config::default()).unwrap();
    assert!(root.path().join("from-env/tests/README.txt").exists());
    // The usual history still gets them the next time the app opens it.
    assert!(!root.path().join("config/settings.json").exists());
    open(root.path());
    assert!(root.path().join("default/tests/README.txt").exists());
}
