use htoo::{Mark, MarkOptions};

#[test]
fn parses_block_attributes() {
    let mut parser = Mark::new("# Heading\n{:#custom}".to_string(), None);

    assert!(parser.html().contains("<h1 id=\"custom\">Heading</h1>"));
}

#[test]
fn kramdown_attributes_can_be_disabled() {
    let options = MarkOptions {
        kramdown: Some(false),
        ..MarkOptions::default()
    };
    let mut parser = Mark::new("# Heading\n{:#custom}".to_string(), Some(options));

    assert!(!parser.html().contains("id=\"custom\""));
}
