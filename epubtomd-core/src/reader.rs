use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;

use crate::error::EpubError;

pub(crate) struct EpubArchive {
    zip_file: zip::ZipArchive<File>,
    name_to_idx: HashMap<String, usize>,
}

impl EpubArchive {
    pub fn open(path: &Path) -> Result<Self, EpubError> {
        let file = File::open(path)?;
        let archive = zip::ZipArchive::new(file)?;
        let mut name_to_idx = HashMap::new();

        for i in 0..archive.len() {
            let Some(name) = archive.name_for_index(i).map(|s| s.to_string()) else {
                continue;
            };
            if name.contains("..") {
                continue;
            }
            name_to_idx.insert(name, i);
        }

        Ok(Self {
            zip_file: archive,
            name_to_idx,
        })
    }

    pub fn exists(&self, name: &str) -> bool {
        self.name_to_idx.contains_key(name)
    }

    pub fn read_file(&mut self, name: &str) -> Result<Vec<u8>, EpubError> {
        let &idx = self
            .name_to_idx
            .get(name)
            .ok_or_else(|| EpubError::FileNotFound(name.to_string()))?;
        let mut file = self.zip_file.by_index(idx)?;
        let mut buf = Vec::new();
        file.read_to_end(&mut buf)?;
        Ok(buf)
    }
}

pub(crate) fn find_opf_path(archive: &mut EpubArchive) -> Result<String, EpubError> {
    if !archive.exists("META-INF/container.xml") {
        return Err(EpubError::MissingContainer);
    }

    let xml_bytes = archive.read_file("META-INF/container.xml")?;
    let xml_str = String::from_utf8_lossy(&xml_bytes);

    let mut reader = Reader::from_str(&xml_str);
    reader.config_mut().trim_text(true);

    let mut buf = Vec::new();
    let mut opf_path: Option<String> = None;

    loop {
        match reader.read_event_into(&mut buf)? {
            Event::Empty(e) | Event::Start(e)
                if e.name().as_ref() == b"rootfile" =>
            {
                let mut path = None;
                let mut media_type = None;

                for attr in e.attributes().flatten() {
                    match attr.key.as_ref() {
                        b"full-path" => {
                            path = Some(String::from_utf8_lossy(&attr.value).into_owned());
                        }
                        b"media-type" => {
                            media_type = Some(String::from_utf8_lossy(&attr.value).into_owned());
                        }
                        _ => {}
                    }
                }

                if let (Some(p), Some(mt)) = (path, media_type) {
                    if mt == "application/oebps-package+xml" {
                        opf_path = Some(p);
                    }
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }

    opf_path.ok_or(EpubError::MissingOpfRootfile)
}
