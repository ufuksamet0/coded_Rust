#![allow(clippy::expect_used)]
use coded_core::session::atomic_json;
use serde::{Serialize, Serializer, ser::SerializeMap};
use std::fs;

struct BrokenSerialization;
impl Serialize for BrokenSerialization {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("partial", "written before failure")?;
        Err(serde::ser::Error::custom("injected serialization failure"))
    }
}

#[test]
fn failed_atomic_serialization_preserves_old_data_and_cleans_temporary_file() {
    let root = tempfile::tempdir().expect("isolated root");
    let path = root.path().join("session.json");
    let old = serde_json::json!({"complete": true, "text": "İstanbul 😀"});
    atomic_json(&path, &old, false).expect("initial save");
    let original = fs::read(&path).expect("original bytes");
    assert!(atomic_json(&path, &BrokenSerialization, false).is_err());
    assert_eq!(fs::read(&path).expect("old file survives"), original);
    assert_eq!(fs::read_dir(root.path()).expect("directory").count(), 1);
    let new = serde_json::json!({"complete": true, "text": "recovered"});
    atomic_json(&path, &new, false).expect("subsequent save recovers");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&fs::read(path).expect("new file"))
            .expect("valid JSON"),
        new
    );
}

#[test]
fn failed_atomic_replace_preserves_existing_target_and_cleans_temporary_file() {
    let root = tempfile::tempdir().expect("isolated root");
    let target = root.path().join("session.json");
    fs::create_dir(&target).expect("blocking target");
    fs::write(target.join("keep"), b"preserve").expect("sentinel");
    assert!(atomic_json(&target, &serde_json::json!({"new": true}), false).is_err());
    assert_eq!(
        fs::read(target.join("keep")).expect("target survives"),
        b"preserve"
    );
    assert_eq!(fs::read_dir(root.path()).expect("directory").count(), 1);
    fs::remove_file(target.join("keep")).expect("remove sentinel");
    fs::remove_dir(&target).expect("unblock target");
    atomic_json(&target, &serde_json::json!({"new": true}), false).expect("save after recovery");
}
