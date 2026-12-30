//! Saved history: SQLite for metadata, files on disk for images.
//!
//! Originals are kept byte-for-byte in `images/`, WebP thumbnails in `thumbs/`
//! and metadata in `gavia.db`, all under [`crate::platform::data_dir`]. The
//! same folder holds `tests/`, sample files to try the app on, copied from
//! the bundle once (see [`install_test_files`]).

pub mod db;
pub mod images;
pub mod repository;

pub use db::Database;
pub use images::ImageStore;
pub use repository::{NewResult, Repository, SaveError, StoredDetection, StoredResult};

use std::path::{Path, PathBuf};

/// Open (creating if needed) the store rooted at `root`.
pub fn open(root: &Path) -> Result<Repository, String> {
    std::fs::create_dir_all(root)
        .map_err(|e| format!("Could not create {}: {e}", root.display()))?;
    let images =
        ImageStore::new(root).map_err(|e| format!("Could not create image folders: {e}"))?;
    let db = Database::open(&root.join("gavia.db"))?;
    Ok(Repository::new(db, images))
}

/// What Gavia keeps in a storage location, and so what a move carries along.
const LIBRARY_ENTRIES: [&str; 5] = ["gavia.db", "images", "thumbs", "models", TEST_FILES_DIR];

/// Files the operating system leaves in folders it has shown (Finder's
/// `.DS_Store`, Explorer's `Thumbs.db`). A folder holding only these is empty
/// as far as Gavia is concerned, so they never push a history into a nested
/// `Gavia` folder or keep an emptied location on disk.
const OS_CLUTTER: [&str; 4] = [".DS_Store", ".localized", "Thumbs.db", "desktop.ini"];

/// Whether `dir` holds nothing but [`OS_CLUTTER`]; a missing folder is empty.
fn is_empty(dir: &Path) -> bool {
    match std::fs::read_dir(dir) {
        Ok(entries) => entries.flatten().all(|entry| {
            OS_CLUTTER
                .iter()
                .any(|name| entry.file_name() == std::ffi::OsStr::new(name))
        }),
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

/// The folder of sample photos and recordings in a storage location.
pub const TEST_FILES_DIR: &str = "tests";

/// Which set of test files the app bundles. Raise it when the set changes,
/// so the new files reach people who already have the old ones.
pub const TEST_FILES_VERSION: u32 = 1;

/// Copy the bundled test files into `root/tests`, skipping any already there.
///
/// Never overwrites: a file the reviewer changed is theirs, and a set that
/// was half copied (a full disk, say) is finished by the next call.
pub fn install_test_files(bundled: &Path, root: &Path) -> std::io::Result<()> {
    copy_missing(bundled, &root.join(TEST_FILES_DIR))
}

fn copy_missing(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_missing(&entry.path(), &target)?;
        } else if !target.exists() {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// Where history ends up when the user picks `folder` as its new home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Destination {
    /// The folder already holds a Gavia history: switch to it, move nothing.
    Existing(PathBuf),
    /// An empty (or new) folder: move the current history into it.
    Empty(PathBuf),
}

impl Destination {
    pub fn path(&self) -> &Path {
        match self {
            Destination::Existing(p) | Destination::Empty(p) => p,
        }
    }
}

/// Decide where a history chosen as `folder` should live.
///
/// Picking a folder that already has a history reopens it. Picking an empty
/// folder uses it directly. Picking a folder with other things in it — say
/// Documents — puts the history in a `Gavia` folder inside, rather than
/// scattering `gavia.db` and `images/` among the user's own files.
pub fn resolve_destination(folder: &Path) -> Result<Destination, String> {
    let is_library = |dir: &Path| dir.join("gavia.db").is_file();

    if is_library(folder) {
        return Ok(Destination::Existing(folder.to_path_buf()));
    }
    if is_empty(folder) {
        return Ok(Destination::Empty(folder.to_path_buf()));
    }
    let nested = folder.join("Gavia");
    if is_library(&nested) {
        return Ok(Destination::Existing(nested));
    }
    if is_empty(&nested) {
        return Ok(Destination::Empty(nested));
    }
    Err(format!(
        "{} already has a Gavia folder that isn't a Gavia AI history. Choose another folder.",
        folder.display()
    ))
}

/// The folder to use as the default storage location, after moving a history
/// left at `legacy` (an earlier default) to `default`, so that changing the
/// default doesn't orphan anyone's history.
///
/// Nothing moves if `default` already has a history or `legacy` has none. The
/// move is a rename, so it is all or nothing; if it fails the history stays
/// put and `legacy` is returned, so it is still the history that opens.
pub fn adopt_legacy_library(default: &Path, legacy: Option<&Path>) -> PathBuf {
    let is_library = |dir: &Path| dir.join("gavia.db").is_file();
    let Some(legacy) = legacy else {
        return default.to_path_buf();
    };
    if is_library(default) || !is_library(legacy) {
        return default.to_path_buf();
    }
    let moved = default
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::rename(legacy, default));
    match moved {
        Ok(()) => {
            log::info!(
                "moved history from {} to {}",
                legacy.display(),
                default.display()
            );
            default.to_path_buf()
        }
        Err(e) => {
            log::warn!(
                "could not move history from {} to {}, so it stays where it is: {e}",
                legacy.display(),
                default.display()
            );
            legacy.to_path_buf()
        }
    }
}

/// Copy a history from `from` into the empty folder `to`.
///
/// Copies rather than renames: if anything fails partway, the original is
/// untouched and the partial copy is removed. The caller checkpoints the
/// database first so `gavia.db` is complete on its own.
pub fn copy_library(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    let copied = (|| {
        for name in LIBRARY_ENTRIES {
            let source = from.join(name);
            if source.is_dir() {
                copy_dir(&source, &to.join(name))?;
            } else if source.is_file() {
                std::fs::copy(&source, to.join(name))?;
            }
        }
        Ok(())
    })();
    if copied.is_err() {
        remove_library(to);
    }
    copied
}

/// Delete Gavia's own files from `dir`, and `dir` itself if that empties it
/// (leftover [`OS_CLUTTER`] goes with it). Anything else the user keeps there
/// is left alone.
pub fn remove_library(dir: &Path) {
    for name in LIBRARY_ENTRIES
        .iter()
        .chain(&["gavia.db-wal", "gavia.db-shm"])
    {
        let path = dir.join(name);
        let removed = if path.is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        if let Err(e) = removed
            && e.kind() != std::io::ErrorKind::NotFound
        {
            log::warn!("could not remove {}: {e}", path.display());
        }
    }
    if is_empty(dir) {
        for name in OS_CLUTTER {
            let _ = std::fs::remove_file(dir.join(name));
        }
        let _ = std::fs::remove_dir(dir);
    }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_existing_history_is_reopened() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("gavia.db"), b"").unwrap();
        assert_eq!(
            resolve_destination(dir.path()),
            Ok(Destination::Existing(dir.path().into()))
        );
    }

    #[test]
    fn empty_and_missing_folders_are_used_directly() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            resolve_destination(dir.path()),
            Ok(Destination::Empty(dir.path().into()))
        );
        let missing = dir.path().join("new");
        assert_eq!(
            resolve_destination(&missing),
            Ok(Destination::Empty(missing))
        );
    }

    #[test]
    fn a_busy_folder_gets_a_gavia_folder_inside() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("notes.txt"), b"mine").unwrap();
        assert_eq!(
            resolve_destination(dir.path()),
            Ok(Destination::Empty(dir.path().join("Gavia")))
        );
        std::fs::create_dir(dir.path().join("Gavia")).unwrap();
        std::fs::write(dir.path().join("Gavia/gavia.db"), b"").unwrap();
        assert_eq!(
            resolve_destination(dir.path()),
            Ok(Destination::Existing(dir.path().join("Gavia")))
        );
    }

    #[test]
    fn a_folder_holding_only_os_clutter_counts_as_empty() {
        let dir = tempfile::tempdir().unwrap();
        for name in OS_CLUTTER {
            std::fs::write(dir.path().join(name), b"x").unwrap();
        }
        assert_eq!(
            resolve_destination(dir.path()),
            Ok(Destination::Empty(dir.path().into()))
        );
    }

    #[test]
    fn removing_a_history_takes_os_clutter_and_the_folder_too() {
        let parent = tempfile::tempdir().unwrap();
        let dir = parent.path().join("lib");
        std::fs::create_dir_all(dir.join("images")).unwrap();
        std::fs::write(dir.join("gavia.db"), b"db").unwrap();
        std::fs::write(dir.join(".DS_Store"), b"finder").unwrap();

        remove_library(&dir);
        assert!(!dir.exists());

        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(".DS_Store"), b"finder").unwrap();
        std::fs::write(dir.join("keep.txt"), b"user file").unwrap();
        remove_library(&dir);
        assert!(
            dir.join(".DS_Store").exists(),
            "clutter stays beside user files"
        );
    }

    #[test]
    fn refuses_a_gavia_folder_that_is_not_a_history() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("notes.txt"), b"mine").unwrap();
        std::fs::create_dir(dir.path().join("Gavia")).unwrap();
        std::fs::write(dir.path().join("Gavia/other.txt"), b"x").unwrap();
        assert!(resolve_destination(dir.path()).is_err());
    }

    #[test]
    fn copies_and_removes_only_gavia_files() {
        let from = tempfile::tempdir().unwrap();
        let to = tempfile::tempdir().unwrap();
        let target = to.path().join("lib");
        std::fs::write(from.path().join("gavia.db"), b"db").unwrap();
        std::fs::create_dir_all(from.path().join("images")).unwrap();
        std::fs::write(from.path().join("images/a.jpg"), b"img").unwrap();
        std::fs::write(from.path().join("keep.txt"), b"user file").unwrap();

        copy_library(from.path(), &target).unwrap();
        assert_eq!(std::fs::read(target.join("images/a.jpg")).unwrap(), b"img");
        assert!(!target.join("keep.txt").exists());

        remove_library(from.path());
        assert!(!from.path().join("gavia.db").exists());
        assert!(!from.path().join("images").exists());
        assert!(from.path().join("keep.txt").exists());
    }

    #[test]
    fn test_files_fill_in_what_is_missing_and_overwrite_nothing() {
        let bundled = tempfile::tempdir().unwrap();
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(bundled.path().join("loons")).unwrap();
        std::fs::write(bundled.path().join("README.txt"), b"readme").unwrap();
        std::fs::write(bundled.path().join("loons/a.jpg"), b"bundled").unwrap();
        std::fs::write(bundled.path().join("loons/b.jpg"), b"bundled").unwrap();
        std::fs::create_dir_all(root.path().join("tests/loons")).unwrap();
        std::fs::write(root.path().join("tests/loons/a.jpg"), b"theirs").unwrap();

        install_test_files(bundled.path(), root.path()).unwrap();
        let tests = root.path().join("tests");
        assert_eq!(std::fs::read(tests.join("README.txt")).unwrap(), b"readme");
        assert_eq!(std::fs::read(tests.join("loons/a.jpg")).unwrap(), b"theirs");
        assert_eq!(
            std::fs::read(tests.join("loons/b.jpg")).unwrap(),
            b"bundled"
        );
    }

    #[test]
    fn test_files_move_with_the_library() {
        let from = tempfile::tempdir().unwrap();
        let to = tempfile::tempdir().unwrap();
        let target = to.path().join("lib");
        std::fs::write(from.path().join("gavia.db"), b"db").unwrap();
        std::fs::create_dir_all(from.path().join("tests/calls")).unwrap();
        std::fs::write(from.path().join("tests/calls/a.mp3"), b"mp3").unwrap();

        copy_library(from.path(), &target).unwrap();
        assert_eq!(
            std::fs::read(target.join("tests/calls/a.mp3")).unwrap(),
            b"mp3"
        );
        remove_library(from.path());
        assert!(!from.path().join("tests").exists());
    }

    fn make_library(dir: &Path, db: &[u8]) {
        std::fs::create_dir_all(dir.join("images")).unwrap();
        std::fs::write(dir.join("gavia.db"), db).unwrap();
        std::fs::write(dir.join("images/a.jpg"), b"img").unwrap();
    }

    #[test]
    fn a_legacy_history_moves_to_the_default() {
        let root = tempfile::tempdir().unwrap();
        let legacy = root.path().join("Application Support/Gavia");
        let default = root.path().join("Gavia");
        make_library(&legacy, b"old");

        assert_eq!(adopt_legacy_library(&default, Some(&legacy)), default);
        assert_eq!(std::fs::read(default.join("gavia.db")).unwrap(), b"old");
        assert_eq!(std::fs::read(default.join("images/a.jpg")).unwrap(), b"img");
        assert!(!legacy.exists());
    }

    #[test]
    fn nothing_moves_without_a_legacy_history() {
        let root = tempfile::tempdir().unwrap();
        let legacy = root.path().join("old");
        let default = root.path().join("new");
        std::fs::create_dir_all(&legacy).unwrap();

        assert_eq!(adopt_legacy_library(&default, None), default);
        assert_eq!(adopt_legacy_library(&default, Some(&legacy)), default);
        assert!(!default.exists());
    }

    #[test]
    fn a_history_at_the_default_wins() {
        let root = tempfile::tempdir().unwrap();
        let legacy = root.path().join("old");
        let default = root.path().join("new");
        make_library(&legacy, b"old");
        make_library(&default, b"new");

        assert_eq!(adopt_legacy_library(&default, Some(&legacy)), default);
        assert_eq!(std::fs::read(default.join("gavia.db")).unwrap(), b"new");
        assert_eq!(std::fs::read(legacy.join("gavia.db")).unwrap(), b"old");
    }

    #[test]
    fn a_failed_move_keeps_using_the_legacy_history() {
        let root = tempfile::tempdir().unwrap();
        let legacy = root.path().join("old");
        let default = root.path().join("new");
        make_library(&legacy, b"old");
        // Something that isn't a history is in the way.
        std::fs::create_dir_all(&default).unwrap();
        std::fs::write(default.join("notes.txt"), b"mine").unwrap();

        assert_eq!(adopt_legacy_library(&default, Some(&legacy)), legacy);
        assert_eq!(std::fs::read(legacy.join("gavia.db")).unwrap(), b"old");
        assert_eq!(std::fs::read(default.join("notes.txt")).unwrap(), b"mine");
    }
}
