use std::collections::HashMap;

use crate::error::EpubError;

pub(crate) struct Chapter {
    pub index: usize,
    #[allow(dead_code)]
    pub id: String,
    pub href: String,
    pub title: String,
    pub markdown: String,
}

fn resolve_image_name(internal_path: &str, href: &str) -> String {
    let segments: Vec<&str> = internal_path.split('/').collect();

    if let Some(base_name) = segments.last() {
        let parts: Vec<&str> = base_name.rsplitn(2, '%').collect();
        if parts.len() == 2
            && parts[1].chars().all(|c| c.is_ascii_hexdigit())
            && parts[1].len() >= 2
        {
            parts[0].to_string()
        } else {
            base_name.to_string()
        }
    } else {
        format!("image_{}", href)
    }
}

pub(crate) fn build_image_map(
    manifest: &HashMap<String, crate::opf::ManifestItem>,
) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let mut used_names = HashMap::<String, usize>::new();

    let image_items: Vec<_> = manifest
        .iter()
        .filter(|(_, item)| item.media_type.starts_with("image/"))
        .collect();

    for (id, item) in &image_items {
        let raw_name = resolve_image_name(&item.href, &item.href);

        let normalized = raw_name
            .chars()
            .map(|c| if c == ' ' { '_' } else { c })
            .filter(|c| c.is_alphanumeric() || *c == '.' || *c == '_' || *c == '-')
            .collect::<String>();

            let count = used_names.entry(normalized.clone()).or_insert(0);
            if *count > 0 {
                *count += 1;
                let deduped = if let Some(pos) = normalized.rfind('.') {
                    let base = &normalized[..pos];
                    let ext = &normalized[pos..];
                    format!("{}_{}{}", base, *count - 1, ext)
                } else {
                    format!("{}_{}", normalized, *count - 1)
                };
                map.insert(item.href.clone(), deduped.clone());
                map.insert(format!("*{}", id), deduped);
            } else {
                *count = 1;
                map.insert(item.href.clone(), normalized.clone());
                map.insert(format!("*{}", id), normalized);
            }
    }

    map
}

fn resolve_src_to_output(
    src: &str,
    image_map: &HashMap<String, String>,
) -> Option<String> {
    if let Some(name) = image_map.get(src) {
        return Some(name.clone());
    }

    let src_file = src.rsplit('/').next().unwrap_or(src);

    for (href, out_name) in image_map {
        if href.starts_with('*') {
            continue;
        }
        let href_file = href.rsplit('/').next().unwrap_or(href);
        if href_file == src_file {
            return Some(out_name.clone());
        }
    }

    None
}

pub(crate) fn convert_chapter(
    html: &str,
    chapter_href: &str,
    image_map: &HashMap<String, String>,
    no_images: bool,
    converter: &htmd::HtmlToMarkdown,
) -> Result<String, EpubError> {
    let html = rewrite_img_srcs(html, chapter_href, image_map, no_images);
    Ok(converter.convert(&html)?)
}

fn rewrite_img_srcs(
    html: &str,
    _chapter_href: &str,
    image_map: &HashMap<String, String>,
    no_images: bool,
) -> String {
    let mut result = String::with_capacity(html.len());
    let mut cursor = 0usize;

    loop {
        let remaining = &html[cursor..];
        let tag_start = match remaining.find("<img") {
            Some(p) => p,
            None => {
                result.push_str(remaining);
                break;
            }
        };

        result.push_str(&remaining[..tag_start]);
        cursor += tag_start;

        let tag_slice = &html[cursor..];
        let end_bracket = match tag_slice.find('>') {
            Some(p) => p,
            None => {
                result.push_str(tag_slice);
                break;
            }
        };

        let raw_tag = &tag_slice[..=end_bracket];

        if no_images {
            result.push_str("<!-- image removed -->");
        } else {
            let rewritten = rewrite_single_img(raw_tag, image_map);
            result.push_str(&rewritten);
        }

        cursor += end_bracket + 1;
    }

    result
}

fn rewrite_single_img(tag: &str, image_map: &HashMap<String, String>) -> String {
    let lower = tag.to_lowercase();
    let src_start = match lower.find("src") {
        Some(p) => p,
        None => return tag.to_string(),
    };

    let rest = &tag[src_start..];
    let equals_pos = rest.find('=').unwrap_or(0);
    let after_eq = &rest[equals_pos + 1..].trim_start();
    if after_eq.is_empty() {
        return tag.to_string();
    }

    let delimiter = after_eq.chars().next().unwrap_or('"');
    if delimiter != '"' && delimiter != '\'' {
        return tag.to_string();
    }

    let inner = &after_eq[1..];
    let end_delim = match inner.find(delimiter) {
        Some(p) => p,
        None => return tag.to_string(),
    };

    let old_src = &inner[..end_delim];
    let before_src = &tag[..src_start];
    let after_src = &tag[src_start + equals_pos + 1 + 1 + end_delim + 1..];

    if let Some(out_name) = resolve_src_to_output(old_src, image_map) {
        let new_src_value = format!("images/{}", out_name);
        format!("{}src={}{}{}{}", before_src, delimiter, new_src_value, delimiter, after_src)
    } else {
        tag.to_string()
    }
}

pub(crate) fn extract_title_from_html(html: &str) -> Option<String> {
    if let Some(start) = html.find("<title") {
        if let Some(close) = html[start..].find('>') {
            let content_start = start + close + 1;
            if let Some(end) = html[content_start..].find("</title>") {
                return Some(
                    html[content_start..content_start + end]
                        .trim()
                        .to_string(),
                );
            }
        }
    }

    if let Some(start) = html.find("<h1") {
        if let Some(close) = html[start..].find('>') {
            let content_start = start + close + 1;
            if let Some(end) = html[content_start..].find("</h1>") {
                return Some(
                    html[content_start..content_start + end]
                        .trim()
                        .to_string(),
                );
            }
        }
    }

    None
}
