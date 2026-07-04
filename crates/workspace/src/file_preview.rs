use base64::{Engine, engine::general_purpose::STANDARD as B64};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilePreviewKind {
    Text,
    Image,
    Binary,
}

impl FilePreviewKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Image => "image",
            Self::Binary => "binary",
        }
    }
}

pub fn mime_for_extension(ext: &str) -> Option<&'static str> {
    match ext {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "svg" => Some("image/svg+xml"),
        "ico" => Some("image/x-icon"),
        "bmp" => Some("image/bmp"),
        _ => None,
    }
}

fn is_image_extension(ext: &str) -> bool {
    mime_for_extension(ext).is_some()
}

fn is_binary_extension(ext: &str) -> bool {
    matches!(
        ext,
        "zip"
            | "gz"
            | "tar"
            | "7z"
            | "rar"
            | "exe"
            | "dll"
            | "so"
            | "dylib"
            | "pdf"
            | "doc"
            | "docx"
            | "xls"
            | "xlsx"
            | "woff"
            | "woff2"
            | "ttf"
            | "otf"
            | "class"
            | "jar"
            | "wasm"
    )
}

fn looks_like_binary(data: &[u8]) -> bool {
    if data.is_empty() {
        return false;
    }
    if data.contains(&0) {
        return true;
    }
    let sample = &data[..data.len().min(8192)];
    let printable = sample
        .iter()
        .filter(|&&b| b == b'\n' || b == b'\r' || b == b'\t' || (32..=126).contains(&b))
        .count();
    printable * 100 / sample.len() < 85
}

pub struct ClassifiedPreview {
    pub kind: FilePreviewKind,
    pub mime_type: Option<String>,
    pub content_base64: Option<String>,
}

pub fn classify_file_preview(data: &[u8], extension: &str) -> ClassifiedPreview {
    if is_image_extension(extension) {
        return ClassifiedPreview {
            kind: FilePreviewKind::Image,
            mime_type: mime_for_extension(extension).map(str::to_string),
            content_base64: Some(B64.encode(data)),
        };
    }
    if is_binary_extension(extension) || looks_like_binary(data) {
        return ClassifiedPreview {
            kind: FilePreviewKind::Binary,
            mime_type: None,
            content_base64: None,
        };
    }
    ClassifiedPreview {
        kind: FilePreviewKind::Text,
        mime_type: None,
        content_base64: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn png_is_image() {
        let c = classify_file_preview(&[0x89, b'P', b'N', b'G'], "png");
        assert_eq!(c.kind, FilePreviewKind::Image);
        assert!(c.content_base64.is_some());
    }

    #[test]
    fn cbl_is_text() {
        let c = classify_file_preview(b"       IDENTIFICATION DIVISION.", "cbl");
        assert_eq!(c.kind, FilePreviewKind::Text);
    }

    #[test]
    fn zip_ext_is_binary() {
        let c = classify_file_preview(b"PK\x03\x04", "zip");
        assert_eq!(c.kind, FilePreviewKind::Binary);
    }
}
