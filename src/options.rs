use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkOptions {
    /// Optional file name to attach to the parsed document.
    pub file_name: Option<String>,
    /// If `true`, emit only the body content (no `<!DOCTYPE>`, `<html>`,
    /// `<head>`, or `<body>` wrapper).  If `false`, emit a full HTML
    /// document.  Default: `true` (fragment).
    pub fragment: Option<bool>,
    /// Generate slug IDs for headings (`h1` through `h6`) that do not already
    /// have an explicit ID.  Default: `false`.
    pub heading_ids: Option<bool>,
    /// Enable GitHub Flavored Markdown extensions. Default: `true`.
    pub gfm: Option<bool>,
    /// Enable Kramdown attribute syntax. Default: `true`.
    pub kramdown: Option<bool>,
}

impl Default for MarkOptions {
    fn default() -> Self {
        Self {
            file_name: None,
            fragment: Some(true),
            heading_ids: Some(true),
            gfm: Some(true),
            kramdown: Some(true),
        }
    }
}
