use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use marksi_core::table_model::{parse_tables, TableModel};

use crate::app_state::StudioApp;
use crate::editor::markdown_parse::{
    collect_link_references, compute_line_ranges, scan_footnote_definitions, FootnoteIndex,
};

/// Parsed markdown artifacts shared by Live Preview and Reading View. Cached
/// per `(doc_id, buffer_revision)` so cursor moves, scrolling, and theme
/// changes do not re-parse the whole document on every frame.
#[derive(Debug)]
pub struct ViewParseCache {
    pub line_ranges: Vec<Range<usize>>,
    pub tables: Vec<TableModel>,
    pub footnotes: FootnoteIndex,
    pub link_refs: HashMap<String, String>,
}

impl ViewParseCache {
    fn from_source(source: &str) -> Self {
        Self {
            line_ranges: compute_line_ranges(source),
            tables: parse_tables(source),
            footnotes: scan_footnote_definitions(source),
            link_refs: collect_link_references(source),
        }
    }
}

impl StudioApp {
    /// Returns the active document text as a cheap-to-clone snapshot, reusing
    /// the cached copy while the buffer revision is unchanged so renders do
    /// not re-copy the Rope on every frame.
    pub fn cached_source(&mut self) -> Rc<str> {
        let (doc_id, revision) = {
            let tab = self.active_tab();
            (tab.id, tab.buffer.revision())
        };
        if let Some((cached_id, cached_rev, text)) = &self.editor_ui.source_cache {
            if *cached_id == doc_id && *cached_rev == revision {
                return text.clone();
            }
        }
        let text: Rc<str> = Rc::from(self.active_tab().buffer.text());
        self.editor_ui.source_cache = Some((doc_id, revision, text.clone()));
        text
    }
}

/// Returns the cached parse results for the active document, rebuilding them
/// only when the buffer revision changes.
pub fn cached_view_parse(app: &mut StudioApp) -> Rc<ViewParseCache> {
    let (doc_id, revision) = {
        let tab = app.active_tab();
        (tab.id, tab.buffer.revision())
    };
    if let Some((cached_id, cached_rev, cache)) = &app.editor_ui.parse_cache {
        if *cached_id == doc_id && *cached_rev == revision {
            return cache.clone();
        }
    }
    let source = app.cached_source();
    let cache = Rc::new(ViewParseCache::from_source(&source));
    app.editor_ui.parse_cache = Some((doc_id, revision, cache.clone()));
    cache
}
