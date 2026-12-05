#![allow(clippy::expect_used)]
use coded_cli::tui::files::{self, PREVIEW_BYTE_LIMIT, PreviewCache};
use serde_json::{Value, json};
use std::fs;

#[test]
fn file_catalog_mentions_matching_and_preview_match_original_node_oracle() {
    let fixture: Value = serde_json::from_str(include_str!("file-fixtures.json")).expect("oracle");
    let root = tempfile::tempdir().expect("workspace");
    for row in fixture["tree"].as_array().expect("tree") {
        let file = root.path().join(row["path"].as_str().expect("path"));
        fs::create_dir_all(file.parent().expect("parent")).expect("directory");
        let bytes = if let Some(values) = row["bytes"].as_array() {
            values
                .iter()
                .map(|v| v.as_u64().expect("byte") as u8)
                .collect::<Vec<_>>()
        } else {
            row["content"]
                .as_str()
                .expect("content")
                .as_bytes()
                .to_vec()
        };
        fs::write(file, bytes).expect("fixture");
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(root.path().join("README.md"), root.path().join("link.md"))
        .expect("symlink");
    let catalog = files::scan(root.path());
    assert_eq!(json!(catalog), fixture["files"]);
    for row in fixture["mentions"].as_array().expect("mentions") {
        let prefix = row["prefix"].as_str().expect("prefix");
        let actual = files::mention(prefix).map(
            |(start, query)| json!({"start":prefix[..start].encode_utf16().count(),"query":query}),
        );
        assert_eq!(json!(actual), row["output"], "{prefix:?}");
    }
    for row in fixture["matches"].as_array().expect("matches") {
        assert_eq!(
            json!(files::matches(
                &catalog,
                row["query"].as_str().expect("query")
            )),
            row["output"]
        );
    }
    for row in fixture["previews"].as_array().expect("previews") {
        let file = row["file"].as_str().expect("file");
        let preview = files::preview(root.path(), file).expect("preview");
        assert_eq!(
            json!({"file":preview.file,"lines":preview.lines,"truncated":preview.truncated}),
            *row
        );
        assert!(!preview.byte_limited);
    }
    let mut cache = PreviewCache::default();
    cache.update(root.path(), &catalog, "@src/", 0);
    assert_eq!(
        cache.value().expect("first candidate").file,
        "src/CARGO.LOCK"
    );
    cache.update(root.path(), &catalog, "@src/", 1);
    assert_eq!(
        cache.value().expect("selected candidate").lines[0],
        "fn main() {}"
    );
    cache.update(root.path(), &catalog, "@REA", 0);
    assert_eq!(cache.value().expect("cached preview").file, "README.md");
    fs::write(root.path().join("README.md"), "changed").expect("change");
    cache.update(root.path(), &catalog, "@REA", 0);
    assert_eq!(
        cache.value().expect("memoized preview").lines[0],
        "Preview line 1"
    );
    cache.update(root.path(), &catalog, "@READ", 0);
    assert_eq!(
        cache.value().expect("refreshed preview").lines[0],
        "changed"
    );
    let second_workspace = tempfile::tempdir().expect("second workspace");
    fs::write(second_workspace.path().join("README.md"), "Other workspace")
        .expect("second fixture");
    cache.update(second_workspace.path(), &catalog, "@READ", 0);
    assert_eq!(
        cache.value().expect("workspace refresh").lines[0],
        "Other workspace"
    );
    cache.update(root.path(), &catalog, "email@READ", 0);
    assert!(cache.value().is_none());
}

#[test]
fn preview_is_bounded_and_rejects_escape_missing_directory_and_symlink() {
    let root = tempfile::tempdir().expect("root");
    let workspace = root.path().join("workspace");
    fs::create_dir(&workspace).expect("workspace");
    fs::write(root.path().join("outside"), "outside").expect("outside");
    assert!(files::preview(&workspace, "../outside").is_none());
    assert!(files::preview(&workspace, "missing").is_none());
    assert!(files::preview(&workspace, ".").is_none());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.path().join("outside"), workspace.join("link"))
            .expect("link");
        assert!(files::preview(&workspace, "link").is_none());
    }
    fs::write(
        workspace.join("large.txt"),
        vec![b'x'; PREVIEW_BYTE_LIMIT + 32],
    )
    .expect("large");
    let preview = files::preview(&workspace, "large.txt").expect("bounded preview");
    assert!(preview.byte_limited && preview.truncated);
    assert_eq!(preview.lines[0].len(), PREVIEW_BYTE_LIMIT);
}

#[test]
fn catalog_keeps_the_first_four_thousand_sorted_paths_after_scanning() {
    let root = tempfile::tempdir().expect("root");
    for index in (0..4005).rev() {
        fs::write(root.path().join(format!("z{index:04}.txt")), b"").expect("entry");
    }
    fs::write(root.path().join("aa-first.txt"), b"").expect("early lexical entry");
    let files = files::scan(root.path());
    assert_eq!(files.len(), 4000);
    assert_eq!(files[0], "aa-first.txt");
    assert_eq!(files[3999], "z3998.txt");
}
