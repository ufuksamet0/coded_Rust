use coded_cli::{args::CliOptions, routing, tui::editor::Editor};
#[test]
fn grapheme_editing_preserves_combining_and_emoji_clusters() {
    let mut editor = Editor::default();
    editor.insert("a🇹🇷e\u{301}😀");
    editor.left();
    editor.backspace();
    assert_eq!(editor.text, "a🇹🇷😀");
    editor.backspace();
    assert_eq!(editor.text, "a😀");
    editor.delete();
    assert_eq!(editor.text, "a");
    editor.home();
    editor.insert("İ");
    assert_eq!(editor.text, "İa");
}
#[test]
fn multiline_navigation_and_word_deletion() {
    let mut editor = Editor::default();
    editor.set("one two\nİstanbul\nshort".into());
    assert!(editor.vertical(false));
    assert_eq!(&editor.text[..editor.cursor], "one two\nİstan");
    editor.home();
    editor.delete_end();
    assert_eq!(editor.text, "one two\n\nshort");
    editor.set("hello  world".into());
    editor.delete_word();
    assert_eq!(editor.text, "hello  ");
    editor.delete_start();
    assert_eq!(editor.text, "");
    editor.insert("A\r\nB");
    assert_eq!(editor.text, "A\nB");
}
#[test]
fn display_columns_account_for_unicode_width() {
    let mut editor = Editor::default();
    editor.insert("界a\n😀x");
    assert_eq!(editor.row_col(10), (1, 3));
    editor.set("abcd".into());
    assert_eq!(editor.row_col(4), (1, 0));
}
#[test]
fn original_stdin_join_and_routing_contract() {
    assert_eq!(
        routing::join_stdin(Some("review".into()), "  file\n "),
        Some("review\n\nfile".into())
    );
    assert_eq!(
        routing::join_stdin(Some("-".into()), "  file "),
        Some("file".into())
    );
    assert_eq!(routing::join_stdin(None, "  "), None);
    let options = CliOptions {
        prompt: Some("hello".into()),
        ..Default::default()
    };
    assert!(!routing::headless(&options, &options.prompt, true, false));
    assert!(routing::headless(&options, &options.prompt, false, false));
    assert!(routing::headless(
        &options,
        &Some("hello\n\nstdin".into()),
        true,
        true
    ));
}
