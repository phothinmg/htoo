<div align="center">
  <img src="https://pub-0b5f055a3f0e452ba96109b650cfd7ca.r2.dev/htoo_128.svg" width="128" height="128" alt="Htoo" />
  <h1>Htoo</h1>
  <p>A Markdown parser and HTML renderer written in Rust.</p>
</div>

---

Htoo parses Markdown into a structured AST and can render it as an HTML fragment
or a complete HTML document. The project is under active development.

## Features

- Common Markdown blocks and inline elements, including headings, lists, links,
  images, code, and block quotes.
- GitHub Flavored Markdown (GFM) extensions: tables, task lists, strikethrough,
  and URL autolinks.
- Kramdown attribute syntax.
- Configurable parsing and rendering with `MarkOptions`.
- Access to the parsed AST, as well as HTML output.

GFM and Kramdown extensions are enabled by default. Heading IDs are generated
by default, and HTML output is a fragment unless configured otherwise.

## Usage

Add Htoo to your `Cargo.toml`:

```toml
[dependencies]
htoo = { git = "https://gitlab.com/phothinmg/htoo" }
```

Parse Markdown and render it to an HTML fragment:

```rust
use htoo::Mark;

fn main() {
    let mut markdown = Mark::new("# Hello, Htoo!".to_string(), None);
    println!("{}", markdown.html());
}
```

To customize parsing or request a complete HTML document, pass `MarkOptions`:

```rust
use htoo::{Mark, MarkOptions};

fn main() {
    let options = MarkOptions {
        fragment: Some(false),
        gfm: Some(false),
        ..MarkOptions::default()
    };

    let mut markdown = Mark::new("# Hello, Htoo!".to_string(), Some(options));
    println!("{}", markdown.html());
}
```

Call `markdown.ast()` to get the parsed document tree instead of rendering it.

## Development

Run the test suite with:

```sh
cargo test
```

## License

Htoo is distributed under the Apache-2.0 license. See [LICENSE](LICENSE).
