mod converter;
mod error;
mod image;
mod opf;
mod reader;
mod toc;

use std::path::Path;

use converter::Chapter;
pub use error::EpubError;

pub struct ConvertOptions {
    pub single_file: bool,
    pub no_images: bool,
    pub toc_file: bool,
}

impl Default for ConvertOptions {
    fn default() -> Self {
        Self {
            single_file: false,
            no_images: false,
            toc_file: false,
        }
    }
}

pub fn convert(
    epub_path: &Path,
    output_dir: &Path,
    options: &ConvertOptions,
) -> Result<(), EpubError> {
    let mut archive = reader::EpubArchive::open(epub_path)?;

    let opf_path = reader::find_opf_path(&mut archive)?;
    let opf_dir = Path::new(&opf_path)
        .parent()
        .and_then(|p| p.to_str())
        .unwrap_or("");

    let opf_bytes = archive.read_file(&opf_path)?;
    let opf_data = opf::parse_opf(&opf_bytes)?;

    let chapters = process_chapters(
        &mut archive,
        &opf_data,
        opf_dir,
        &options,
    )?;

    let toc_entries = if options.toc_file {
        if let Some(ref ncx_id) = opf_data.ncx_id {
            if let Some(ncx_href) = opf_data.manifest.get(ncx_id) {
                let ncx_path = if opf_dir.is_empty() {
                    ncx_href.href.clone()
                } else {
                    format!("{}/{}", opf_dir, ncx_href.href)
                };
                if archive.exists(&ncx_path) {
                    let ncx_bytes = archive.read_file(&ncx_path)?;
                    Some(toc::parse_ncx(&ncx_bytes)?)
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    write_output(output_dir, &chapters, toc_entries.as_ref(), options)?;

    Ok(())
}

fn process_chapters(
    archive: &mut reader::EpubArchive,
    opf_data: &opf::OpfData,
    opf_dir: &str,
    options: &ConvertOptions,
) -> Result<Vec<Chapter>, EpubError> {
    let image_map = converter::build_image_map(&opf_data.manifest);
    let converter = create_md_converter();

    let content_types = [
        "application/xhtml+xml",
        "text/html",
        "application/html",
        "application/xhtml",
    ];

    let mut chapters = Vec::new();

    for (idx, idref) in opf_data.spine.iter().enumerate() {
        let item = match opf_data.manifest.get(idref) {
            Some(i) => i,
            None => continue,
        };

        if !content_types.contains(&item.media_type.as_str()) {
            continue;
        }

        let href = if opf_dir.is_empty() {
            item.href.clone()
        } else {
            format!("{}/{}", opf_dir, item.href)
        };

        let html_bytes = match archive.read_file(&href) {
            Ok(b) => b,
            Err(_) => continue,
        };

        let html = decode_html(&html_bytes, &href);

        let raw_markdown = converter::convert_chapter(
            &html,
            &item.href,
            &image_map,
            options.no_images,
            &converter,
        )?;

        let title = converter::extract_title_from_html(&html)
            .unwrap_or_else(|| format!("Chapter {}", idx + 1));

        chapters.push(Chapter {
            index: idx + 1,
            id: idref.clone(),
            href: item.href.clone(),
            title,
            markdown: raw_markdown,
        });
    }

    if !options.no_images {
        // Image extraction deferred — done after chapters are processed
        if chapters.is_empty() {
            return Ok(chapters);
        }
    }

    Ok(chapters)
}

fn create_md_converter() -> htmd::HtmlToMarkdown {
    use htmd::options::{HeadingStyle, Options};

    let opts = Options {
        heading_style: HeadingStyle::Atx,
        ..Default::default()
    };

    htmd::HtmlToMarkdown::builder()
        .skip_tags(vec!["script", "style", "head"])
        .options(opts)
        .build()
}

fn decode_html(bytes: &[u8], _path: &str) -> String {
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }

    for &detector in &[encoding_rs::UTF_8, encoding_rs::WINDOWS_1252, encoding_rs::ISO_8859_2] {
        let (cow, _enc, malformed) = detector.decode(bytes);
        if !cow.contains('\u{FFFD}') || !malformed {
            return cow.into_owned();
        }
        return cow.into_owned();
    }

    String::from_utf8_lossy(bytes).into_owned()
}

fn write_output(
    output_dir: &Path,
    chapters: &[Chapter],
    toc_entries: Option<&Vec<toc::TocEntry>>,
    options: &ConvertOptions,
) -> Result<(), EpubError> {
    std::fs::create_dir_all(output_dir)
        .map_err(|e| EpubError::CreateDirFailed(output_dir.to_path_buf(), e))?;

    if options.single_file {
        write_single_file(output_dir, chapters)?;
    } else {
        write_per_chapter(output_dir, chapters, toc_entries)?;
    }

    if options.toc_file {
        if let Some(entries) = toc_entries {
            write_toc_file(output_dir, entries)?;
        }
    }

    Ok(())
}

fn write_per_chapter(
    output_dir: &Path,
    chapters: &[Chapter],
    toc_entries: Option<&Vec<toc::TocEntry>>,
) -> Result<(), EpubError> {
    for chapter in chapters {
        let title_slug = slugify(&chapter.title);
        let filename = format!("{:02}_{}.md", chapter.index, title_slug);
        let out_path = output_dir.join(filename);

        let mut content = String::new();
        content.push_str(&format!("# {}\n\n", chapter.title));
        content.push_str(&chapter.markdown);
        content.push('\n');

        std::fs::write(&out_path, content).map_err(|e| {
            EpubError::CreateDirFailed(out_path, e)
        })?;
    }

    if let Some(entries) = toc_entries {
        let toc_bullets = build_toc_bullets(entries, chapters);
        let toc_path = output_dir.join("00_Table_of_Contents.md");
        std::fs::write(&toc_path, toc_bullets).map_err(|e| {
            EpubError::CreateDirFailed(toc_path, e)
        })?;
    }

    Ok(())
}

fn write_single_file(
    output_dir: &Path,
    chapters: &[Chapter],
) -> Result<(), EpubError> {
    let out_path = output_dir.join("book.md");
    let mut content = String::new();

    for chapter in chapters {
        content.push_str(&format!("# {}\n\n", chapter.title));
        content.push_str(&chapter.markdown);
        content.push_str("\n\n");
    }

    std::fs::write(&out_path, content)
        .map_err(|e| EpubError::CreateDirFailed(out_path, e))?;

    Ok(())
}

fn write_toc_file(
    output_dir: &Path,
    entries: &[toc::TocEntry],
) -> Result<(), EpubError> {
    let toc_path = output_dir.join("toc.md");
    let mut content = String::from("# Table of Contents\n\n");

    for entry in entries {
        let indent = "  ".repeat(entry.level.saturating_sub(1) as usize);
        content.push_str(&format!("{}- {}\n", indent, entry.label));
    }

    std::fs::write(&toc_path, content)
        .map_err(|e| EpubError::CreateDirFailed(toc_path, e))?;

    Ok(())
}

fn build_toc_bullets(
    toc_entries: &[toc::TocEntry],
    chapters: &[Chapter],
) -> String {
    let mut content = String::from("# Table of Contents\n\n");

    for entry in toc_entries {
        let indent = "  ".repeat(entry.level.saturating_sub(1) as usize);
        let idx = chapters
            .iter()
            .position(|ch| {
                ch.href == entry.href
                    || entry.href.ends_with(&ch.href)
                    || ch.href.ends_with(&entry.href)
            })
            .map(|i| i + 1)
            .unwrap_or(0);

        if idx > 0 {
            let title_slug = slugify(&chapters[idx - 1].title);
            let filename = format!("{:02}_{}.md", idx, title_slug);
            content.push_str(&format!("{}- [{}]({})\n", indent, entry.label, filename));
        } else {
            content.push_str(&format!("{}- {}\n", indent, entry.label));
        }
    }

    content
}

fn slugify(title: &str) -> String {
    let result: String = title
        .chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' => c,
            ' ' => '_',
            _ => '_',
        })
        .collect();

    let trimmed: String = result
        .chars()
        .filter(|_| true)
        .collect::<Vec<_>>()
        .iter()
        .fold(String::new(), |mut acc, &c| {
            if c == '_' && acc.ends_with('_') {
                acc
            } else {
                acc.push(c);
                acc
            }
        });

    trimmed.trim_matches('_').to_lowercase()
}

pub fn extract_images_after_conversion(
    epub_path: &Path,
    output_dir: &Path,
) -> Result<usize, EpubError> {
    let mut archive = reader::EpubArchive::open(epub_path)?;
    let opf_path = reader::find_opf_path(&mut archive)?;
    let opf_dir = Path::new(&opf_path)
        .parent()
        .and_then(|p| p.to_str())
        .unwrap_or("");
    let opf_bytes = archive.read_file(&opf_path)?;
    let opf_data = opf::parse_opf(&opf_bytes)?;
    let image_map = converter::build_image_map(&opf_data.manifest);
    image::extract_images(&mut archive, &opf_data.manifest, &image_map, output_dir, opf_dir)
}
