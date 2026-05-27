use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum EpubError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid ZIP/EPUB: {0}")]
    InvalidZip(#[from] zip::result::ZipError),

    #[error("File not found in EPUB: {0}")]
    FileNotFound(String),

    #[error("Missing META-INF/container.xml")]
    MissingContainer,

    #[error("No OPF rootfile found in container.xml")]
    MissingOpfRootfile,

    #[error("OPF not found in EPUB: {0}")]
    OpfNotFound(String),

    #[error("XML parse error: {0}")]
    XmlParse(String),

    #[error("HTML to Markdown conversion failed: {0}")]
    HtmlToMd(String),

    #[error("Encoding error: chapter `{path}` is not valid UTF-8 and encoding detection failed")]
    EncodingError { path: String },

    #[error("Path traversal detected: {0}")]
    PathTraversal(String),

    #[error("No readable content found in EPUB")]
    NoContent,

    #[error("DRM-protected EPUBs are unsupported")]
    DrmProtected,

    #[error("Failed to create output directory `{0}`: {1}")]
    CreateDirFailed(PathBuf, std::io::Error),
}

impl From<quick_xml::Error> for EpubError {
    fn from(e: quick_xml::Error) -> Self {
        EpubError::XmlParse(e.to_string())
    }
}
