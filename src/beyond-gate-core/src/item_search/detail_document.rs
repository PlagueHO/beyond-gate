//! Source-scoped item markup checks using scraper's existing HTML5 parser.

use super::SearchError;
use html5ever::{
    LocalName,
    buffer_queue::BufferQueue,
    tokenizer::{TagKind, Token, TokenSink, TokenSinkResult, Tokenizer},
    tree_builder::{TreeBuilder, TreeSink},
};
use scraper::{Html, HtmlTreeSink, Selector};
use std::cell::{Cell, RefCell};

/// Uses the same node handles as scraper without a separate DOM implementation.
type Handle = <HtmlTreeSink as TreeSink>::Handle;

/// Checks original item tokens and records the subtree before surrounding HTML can repair it.
struct ItemSink {
    builder: TreeBuilder<Handle, HtmlTreeSink>,
    selector: Selector,
    boundary_class: &'static str,
    identity_class: &'static str,
    boundary: RefCell<Option<(LocalName, usize)>>,
    seen: Cell<bool>,
    pending_error: Cell<bool>,
    invalid: Cell<bool>,
    limited: Cell<bool>,
    snapshot: RefCell<Option<String>>,
}

impl TokenSink for ItemSink {
    type Handle = Handle;

    /// Retains original errors except the approved magic-item empty-paragraph repair.
    fn process_token(&self, token: Token, line_number: u64) -> TokenSinkResult<Handle> {
        let mut closing = false;
        let mut canonical = false;
        {
            let mut boundary = self.boundary.borrow_mut();
            if let Token::TagToken(tag) = &token {
                canonical = tag.kind == TagKind::StartTag
                    && &*tag.name == "link"
                    && tag.attrs.iter().any(|attribute| {
                        &*attribute.name.local == "rel"
                            && attribute
                                .value
                                .split_ascii_whitespace()
                                .any(|r| r == "canonical")
                    });
                canonical |= tag.kind == TagKind::StartTag
                    && tag.attrs.iter().any(|attribute| {
                        &*attribute.name.local == "class"
                            && attribute
                                .value
                                .split_ascii_whitespace()
                                .any(|class| class == self.identity_class)
                    });
                let starts_item = tag.kind == TagKind::StartTag
                    && tag.attrs.iter().any(|attribute| {
                        &*attribute.name.local == "class"
                            && attribute
                                .value
                                .split_ascii_whitespace()
                                .any(|c| c == self.boundary_class)
                    });
                let first_item = starts_item && !self.seen.replace(true);
                if starts_item && !first_item {
                    self.invalid.set(true);
                }
                if let Some((name, depth)) = boundary.as_mut() {
                    if tag.name == *name {
                        match tag.kind {
                            TagKind::StartTag => *depth += 1,
                            TagKind::EndTag => {
                                *depth -= 1;
                                closing = *depth == 0;
                            }
                        }
                    }
                } else if first_item {
                    *boundary = Some((tag.name.clone(), 1));
                }
            }
        }
        let inside = canonical || self.boundary.borrow().is_some();
        let parse_error = matches!(&token, Token::ParseError(_));
        let pending = self.pending_error.replace(false);
        let empty_paragraph_repair = self.boundary_class == "item-details"
            && matches!(&token, Token::TagToken(tag)
                if tag.kind == TagKind::EndTag && &*tag.name == "p");
        let result = self.builder.process_token(token, line_number);
        let mut document = self.builder.sink.0.borrow_mut();
        let failed = document
            .errors
            .iter()
            .any(|error| !empty_paragraph_repair || error.as_ref() != "No <p> tag to close");
        if inside && (pending || failed) {
            self.invalid.set(true);
        }
        self.pending_error.set(parse_error && (pending || failed));
        document.errors.clear();
        if closing {
            if crate::record_html::page::bounds(&document).is_err() {
                self.limited.set(true);
            } else if let Some(container) = document.select(&self.selector).next() {
                *self.snapshot.borrow_mut() = Some(container.html());
            } else {
                self.invalid.set(true);
            }
            self.boundary.borrow_mut().take();
        }
        result
    }

    /// Finishes the underlying tree builder without executing any script.
    fn end(&self) {
        self.builder.end();
    }

    /// Preserves the parser's handling of foreign markup rather than retokenizing it.
    fn adjusted_current_node_present_but_not_in_html_namespace(&self) -> bool {
        self.builder
            .adjusted_current_node_present_but_not_in_html_namespace()
    }
}

/// Parses original item markup strictly while excluding errors in unrelated page UI.
pub(super) fn parse(body: &str, magic: bool) -> Result<Html, SearchError> {
    let boundary_class = if magic {
        "item-details"
    } else {
        "details-container-content-description"
    };
    parse_boundary(
        body,
        boundary_class,
        if magic {
            "item-details"
        } else {
            "details-container"
        },
    )
}

/// Checks the original tooltip title without using its incomplete description as content.
pub(super) fn tooltip(body: &str) -> Result<Html, SearchError> {
    parse_boundary(
        &format!("<!doctype html><html><head></head><body>{body}</body></html>"),
        "tooltip-header-title",
        "tooltip",
    )
}

/// Retains original selected markup and identity checks for one fixed internal boundary.
fn parse_boundary(
    body: &str,
    boundary_class: &'static str,
    identity_class: &'static str,
) -> Result<Html, SearchError> {
    let selector =
        Selector::parse(&format!(".{boundary_class}")).map_err(|_| SearchError::InvalidResponse)?;
    let sink = ItemSink {
        builder: TreeBuilder::new(HtmlTreeSink::new(Html::new_document()), Default::default()),
        selector,
        boundary_class,
        identity_class,
        boundary: RefCell::new(None),
        seen: Cell::new(false),
        pending_error: Cell::new(false),
        invalid: Cell::new(false),
        limited: Cell::new(false),
        snapshot: RefCell::new(None),
    };
    let tokenizer = Tokenizer::new(sink, Default::default());
    let input = BufferQueue::default();
    input.push_back(body.into());
    while !input.is_empty() {
        let _ = tokenizer.feed(&input);
    }
    tokenizer.end();
    let sink = tokenizer.sink;
    if sink.limited.get() {
        return Err(SearchError::LimitExceeded);
    }
    let unclosed = sink.boundary.borrow().is_some();
    let snapshot = sink.snapshot.into_inner();
    let mut document = sink.builder.sink.finish();
    crate::record_html::page::bounds(&document).map_err(|_| SearchError::LimitExceeded)?;
    let unchanged = document
        .select(&sink.selector)
        .next()
        .zip(snapshot)
        .is_some_and(|(container, snapshot)| container.html() == snapshot);
    document.errors.clear();
    if sink.invalid.get() || unclosed || !unchanged {
        document
            .errors
            .push("Malformed selected item markup".into());
    }
    Ok(document)
}
