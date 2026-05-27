use std::collections::HashMap;
use std::path::Path;

use crate::error::EpubError;
use crate::reader::EpubArchive;
use crate::opf::ManifestItem;

pub(crate) fn extract_images(
    archive: &mut EpubArchive,
    manifest: &HashMap<String, ManifestItem>,
    image_map: &HashMap<String, String>,
    output_dir: &Path,
    opf_dir: &str,
) -> Result<usize, EpubError> {
    let images_dir = output_dir.join("images");
    std::fs::create_dir_all(&images_dir)
        .map_err(|e| EpubError::CreateDirFailed(images_dir.clone(), e))?;

    let mut extracted = 0usize;

    for (_id, item) in manifest.iter() {
        if !item.media_type.starts_with("image/") {
            continue;
        }

        let out_name = match image_map.get(&item.href) {
            Some(n) => n,
            None => continue,
        };

        let out_path = images_dir.join(out_name);
        if out_path.exists() {
            extracted += 1;
            continue;
        }

        let zip_path = if opf_dir.is_empty() {
            item.href.clone()
        } else {
            format!("{}/{}", opf_dir, item.href)
        };

        let data = match archive.read_file(&zip_path) {
            Ok(d) => d,
            Err(_) => continue,
        };

        std::fs::write(&out_path, &data)
            .map_err(|e| EpubError::CreateDirFailed(out_path.clone(), e))?;

        extracted += 1;
    }

    Ok(extracted)
}
