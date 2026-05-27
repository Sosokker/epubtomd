use scraper::{Html, Selector};

use crate::error::EpubError;
use crate::toc::TocEntry;

pub(crate) fn parse_nav(html_bytes: &[u8]) -> Result<Vec<TocEntry>, EpubError> {
    let html = crate::lib_decode_html(html_bytes, "nav.xhtml");
    let doc = Html::parse_document(&html);

    let nav_el = find_toc_nav(&doc).ok_or_else(|| {
        EpubError::XmlParse("no EPUB3 nav element found (epub:type=toc)".into())
    })?;

    let mut entries = Vec::new();
    walk_children(&nav_el, &mut entries, 1);
    Ok(entries)
}

fn find_toc_nav(doc: &Html) -> Option<scraper::ElementRef<'_>> {
    let nav_sel = Selector::parse("nav").ok()?;

    for nav in doc.select(&nav_sel) {
        for (name, value) in nav.value().attrs() {
            if name == "type" && value == "toc" {
                return Some(nav);
            }

            if name == "type" && value == "doc-toc" {
                return Some(nav);
            }
        }
    }

    let role_sel = Selector::parse("*[role='doc-toc']").ok()?;
    doc.select(&role_sel).next()
}

fn walk_children(el: &scraper::ElementRef, entries: &mut Vec<TocEntry>, depth: u32) {
    for child in el.children() {
        if let Some(el_ref) = scraper::ElementRef::wrap(child) {
            let tag = el_ref.value().name();

            if tag == "ol" || tag == "ul" {
                for li in el_ref.children().filter_map(|c| scraper::ElementRef::wrap(c)) {
                    if li.value().name() == "li" {
                        process_list_item(&li, entries, depth);
                    }
                }
            }
        }
    }
}

fn process_list_item(li: &scraper::ElementRef, entries: &mut Vec<TocEntry>, depth: u32) {
    let mut href = String::new();
    let mut label = String::new();

    for child in li.children() {
        if let Some(el_ref) = scraper::ElementRef::wrap(child) {
            let tag = el_ref.value().name();

            if tag == "a" {
                if href.is_empty() {
                    if let Some(h) = el_ref.value().attr("href") {
                        href = h.to_string();
                    }
                }
                label = collect_text(el_ref);
            } else if tag == "span" {
                if label.is_empty() {
                    label = collect_text(el_ref);
                }
            } else if tag == "ol" || tag == "ul" {
                walk_children(&el_ref, entries, depth + 1);
            }
        }
    }

    if !label.is_empty() {
        entries.push(TocEntry {
            level: depth,
            label: label.trim().to_string(),
            href,
        });
    }
}

fn collect_text(el: scraper::ElementRef) -> String {
    let mut text = String::new();
    for child in el.children() {
        match child.value() {
            scraper::Node::Text(t) => {
                text.push_str(&t.text);
            }
            scraper::Node::Element(_) => {
                if let Some(el_ref) = scraper::ElementRef::wrap(child) {
                    text.push_str(&collect_text(el_ref));
                }
            }
            _ => {}
        }
    }
    text
}
