use std::collections::HashMap;

use quick_xml::events::Event;
use quick_xml::Reader;

use crate::error::EpubError;

#[derive(Debug, Clone)]
pub(crate) struct ManifestItem {
    pub href: String,
    pub media_type: String,
}

#[derive(Debug)]
pub(crate) struct OpfData {
    #[allow(dead_code)]
    pub title: Option<String>,
    #[allow(dead_code)]
    pub author: Option<String>,
    pub spine: Vec<String>,
    pub manifest: HashMap<String, ManifestItem>,
    pub ncx_id: Option<String>,
    pub nav_id: Option<String>,
    #[allow(dead_code)]
    pub epub_version: String,
}

pub(crate) fn parse_opf(xml_bytes: &[u8]) -> Result<OpfData, EpubError> {
    let xml_str = String::from_utf8_lossy(xml_bytes);
    let mut reader = Reader::from_str(&xml_str);
    reader.config_mut().trim_text(true);

    let mut manifest: HashMap<String, ManifestItem> = HashMap::new();
    let mut spine: Vec<String> = Vec::new();
    let mut title: Option<String> = None;
    let mut author: Option<String> = None;
    let ncx_id: Option<String>;
    let mut nav_id: Option<String> = None;
    let mut spine_toc: Option<String> = None;
    let mut epub_version = String::from("2.0");

    let mut buf = Vec::new();
    let mut in_metadata = false;
    let mut in_manifest = false;
    let mut in_spine = false;
    let mut current_tag = String::new();
    let mut text_buf = String::new();
    let mut collecting_text = false;

    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Start(ref e) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                current_tag = name.clone();

                if name == "metadata" || name.ends_with(":metadata") {
                    in_metadata = true;
                } else if name == "manifest" {
                    in_manifest = true;
                } else if name == "spine" {
                    in_spine = true;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"toc" {
                            spine_toc = Some(String::from_utf8_lossy(&attr.value).into_owned());
                        }
                    }
                } else if name == "package" || name.ends_with(":package") {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"version" {
                            epub_version = String::from_utf8_lossy(&attr.value).into_owned();
                        }
                    }
                }

                if in_manifest && name == "item" {
                    let mut id = String::new();
                    let mut href = String::new();
                    let mut media_type = String::new();
                    let mut properties = String::new();

                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"id" => {
                                id = String::from_utf8_lossy(&attr.value).into_owned();
                            }
                            b"href" => {
                                href = String::from_utf8_lossy(&attr.value).into_owned();
                            }
                            b"media-type" => {
                                media_type = String::from_utf8_lossy(&attr.value).into_owned();
                            }
                            b"properties" => {
                                properties = String::from_utf8_lossy(&attr.value).into_owned();
                            }
                            _ => {}
                        }
                    }

                    if !id.is_empty() {
                        if properties == "nav" {
                            nav_id = Some(id.clone());
                        }
                        manifest.insert(id, ManifestItem { href, media_type });
                    }
                }

                if in_spine && name == "itemref" {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"idref" {
                            spine.push(
                                String::from_utf8_lossy(&attr.value).into_owned(),
                            );
                        }
                    }
                }

                if in_metadata {
                    if name == "dc:title" || name.ends_with(":title") {
                        collecting_text = true;
                        text_buf.clear();
                    } else if name == "dc:creator" || name.ends_with(":creator") {
                        collecting_text = true;
                        text_buf.clear();
                    }
                }
            }
            Event::Text(ref e) => {
                if collecting_text {
                    text_buf.push_str(
                        &e.unescape()?.into_owned(),
                    );
                }
            }
            Event::End(ref e) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();

                if collecting_text {
                    match current_tag.as_str() {
                        "dc:title" | "title" => {
                            title = Some(text_buf.trim().to_string());
                        }
                        "dc:creator" | "creator" => {
                            author = Some(text_buf.trim().to_string());
                        }
                        _ => {}
                    }
                    collecting_text = false;
                    text_buf.clear();
                }

                if name == "metadata" || name.ends_with(":metadata") {
                    in_metadata = false;
                } else if name == "manifest" {
                    in_manifest = false;
                } else if name == "spine" {
                    in_spine = false;
                }
            }
            Event::Empty(ref e) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).into_owned();
                if in_manifest && name == "item" {
                    let mut id = String::new();
                    let mut href = String::new();
                    let mut media_type = String::new();
                    let mut properties = String::new();

                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"id" => {
                                id = String::from_utf8_lossy(&attr.value).into_owned();
                            }
                            b"href" => {
                                href = String::from_utf8_lossy(&attr.value).into_owned();
                            }
                            b"media-type" => {
                                media_type = String::from_utf8_lossy(&attr.value).into_owned();
                            }
                            b"properties" => {
                                properties = String::from_utf8_lossy(&attr.value).into_owned();
                            }
                            _ => {}
                        }
                    }

                    if !id.is_empty() {
                        if properties == "nav" {
                            nav_id = Some(id.clone());
                        }
                        manifest.insert(id, ManifestItem { href, media_type });
                    }
                }

                if in_spine && name == "itemref" {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"idref" {
                            spine.push(
                                String::from_utf8_lossy(&attr.value).into_owned(),
                            );
                        }
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    ncx_id = spine_toc.or_else(|| {
        manifest
            .iter()
            .find(|(_, item)| item.media_type == "application/x-dtbncx+xml")
            .map(|(id, _)| id.clone())
    });

    if spine.is_empty() {
        return Err(EpubError::NoContent);
    }

    Ok(OpfData {
        title,
        author,
        spine,
        manifest,
        ncx_id,
        nav_id,
        epub_version,
    })
}
