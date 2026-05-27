use quick_xml::events::Event;
use quick_xml::Reader;

use crate::error::EpubError;

#[derive(Debug, Clone)]
pub(crate) struct TocEntry {
    pub level: u32,
    pub label: String,
    pub href: String,
}

pub(crate) fn parse_ncx(xml_bytes: &[u8]) -> Result<Vec<TocEntry>, EpubError> {
    let xml_str = String::from_utf8_lossy(xml_bytes);
    let mut reader = Reader::from_str(&xml_str);
    reader.config_mut().trim_text(true);

    let mut entries = Vec::new();
    let mut buf = Vec::new();
    let mut depth = 0u32;
    let mut current_label = String::new();
    let mut current_src = String::new();
    let mut in_label = false;
    let mut collecting_text = false;

    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Start(ref e) => {
                let name_bytes = e.name().into_inner().to_vec();
                let name = String::from_utf8_lossy(&name_bytes);

                match name.as_ref() {
                    "navPoint" => {
                        current_label.clear();
                        current_src.clear();
                        depth += 1;
                    }
                    "navLabel" => {
                        in_label = true;
                    }
                    "text" if in_label => {
                        collecting_text = true;
                    }
                    "content" => {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"src" {
                                current_src = String::from_utf8_lossy(&attr.value)
                                    .into_owned();
                            }
                        }
                    }
                    _ => {}
                }
            }
            Event::Text(ref e) => {
                if collecting_text {
                    let text = e.unescape()?.into_owned();
                    current_label.push_str(&text);
                }
            }
            Event::End(ref e) => {
                let name_bytes = e.name().into_inner().to_vec();
                let name = String::from_utf8_lossy(&name_bytes);

                match name.as_ref() {
                    "navPoint" => {
                        if !current_label.is_empty() {
                            entries.push(TocEntry {
                                level: depth,
                                label: current_label.clone(),
                                href: current_src.clone(),
                            });
                        }
                        depth = depth.saturating_sub(1);
                        current_label.clear();
                        current_src.clear();
                    }
                    "text" => {
                        collecting_text = false;
                        current_label = current_label.trim().to_string();
                    }
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    Ok(entries)
}
