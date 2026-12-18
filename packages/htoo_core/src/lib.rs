pub mod ast;
mod options;
mod parsers;
pub mod plugin;
pub mod render;

use ast::{MarkAst, MarkDocument};
pub use options::MarkOptions;
use plugin::MarkPlugin;
use render::{RenderCache, ast_to_html};

pub struct Mark {
    opts: MarkOptions,
    mark_ast: ast::MarkAst,
    render_cache: RenderCache,
}
impl Mark {
    pub fn new(raw_md: String, options: Option<MarkOptions>) -> Self {
        let opts = options.unwrap_or(MarkOptions::default());
        let mark_ast = MarkAst::new(raw_md, Some(opts.clone()));
        Self {
            opts,
            mark_ast,
            render_cache: RenderCache::default(),
        }
    }
    pub fn ast(&mut self) -> MarkDocument {
        self.mark_ast.get_ast()
    }
    pub fn use_plugin(&mut self, plugin: MarkPlugin) {
        self.mark_ast.add_plugin(plugin);
        self.render_cache.invalidate();
    }
    pub fn set_html_cache_enabled(&mut self, enabled: bool) {
        self.render_cache.set_enabled(enabled);
    }
    pub fn html(&mut self) -> String {
        if let Some(html) = self.render_cache.get() {
            return html;
        }
        let doc = self.ast();
        let html = ast_to_html(doc, Some(self.opts.clone()));
        self.render_cache.store(&html);
        html
    }
}
