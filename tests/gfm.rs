use htoo::{Mark, MarkOptions};

fn gfm_parser(code: &str) -> String {
    let options = MarkOptions {
        fragment: Some(true),
        heading_ids: Some(false),
        file_name: None,
        gfm: Some(true),
        kramdown: Some(true),
    };
    let mut peisar = Mark::new(format!("\n{code}"), Some(options));
    peisar.html()
}

#[test]
fn parses_strikethrough() {
    assert!(gfm_parser("~~removed~~").contains("<del>removed</del>"));
}

#[test]
fn parses_tables() {
    assert!(gfm_parser("| A | B |\n| - | - |\n| 1 | 2 |").contains("<table>"));
}

#[test]
fn parses_task_lists() {
    assert!(gfm_parser("- [x] done").contains("type=\"checkbox\""));
}

#[test]
fn renders_gfm_extensions() {
    let html = gfm_parser(
        "~~gone~~ and https://example.com\n\n- [x] done\n\n| A | B |\n| --- | ---: |\n| one | two |\n",
    );

    assert!(html.contains("<del>gone</del>"));
    assert!(html.contains("<a href=\"https://example.com\">https://example.com</a>"));
    assert!(html.contains("class=\"task-list-item\""));
    assert!(html.contains("<table>"));
    assert!(html.contains("<td style=\"text-align: right\">two</td>"));
}

#[test]
fn gfm_is_enabled_by_default_and_can_be_disabled() {
    let mut defaults = Mark::new(
        "~~gone~~ https://example.com\n\n- [x] done\n\n| A |\n| --- |\n| one |".to_string(),
        None,
    );
    let html = defaults.html();
    assert!(html.contains("<del>gone</del>"));
    assert!(html.contains("<a href=\"https://example.com\">"));
    assert!(html.contains("type=\"checkbox\""));
    assert!(html.contains("<table>"));

    let options = MarkOptions {
        gfm: Some(false),
        ..MarkOptions::default()
    };
    let mut disabled = Mark::new(
        "~~gone~~ https://example.com\n\n- [x] done\n\n| A |\n| --- |\n| one |".to_string(),
        Some(options),
    );
    let html = disabled.html();
    assert!(!html.contains("<del>"));
    assert!(!html.contains("<a href=\"https://example.com\">"));
    assert!(!html.contains("type=\"checkbox\""));
    assert!(!html.contains("<table>"));
}
