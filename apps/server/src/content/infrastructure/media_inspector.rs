//! Tipo da mídia pelo conteúdo, nunca pela extensão (CB-04, RNF-10), e limite de tamanho.

use crate::content::domain::import_issue::{ImportIssue, IssueCode};

pub const MAX_MEDIA_BYTES: usize = 5 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaType {
    pub content_type: &'static str,
    pub extension: &'static str,
}

const WEBP: MediaType = MediaType {
    content_type: "image/webp",
    extension: "webp",
};
const AVIF: MediaType = MediaType {
    content_type: "image/avif",
    extension: "avif",
};

/// Aceita só WebP e AVIF, qualquer que seja a extensão do arquivo.
///
/// # Errors
///
/// `media_too_large` acima de 5 MiB e `media_type_mismatch` com o tipo detectado.
pub fn inspect(path: &str, bytes: &[u8]) -> Result<MediaType, ImportIssue> {
    if bytes.len() > MAX_MEDIA_BYTES {
        return Err(ImportIssue::new(
            path,
            "",
            IssueCode::MediaTooLarge,
            "a mídia passa de 5 MiB",
        ));
    }
    let detected = infer::get(bytes).map(|kind| kind.mime_type());
    match detected {
        Some("image/webp") => Ok(WEBP),
        Some("image/avif") => Ok(AVIF),
        other => Err(ImportIssue::new(
            path,
            "",
            IssueCode::MediaTypeMismatch,
            format!(
                "o conteúdo não é WebP nem AVIF (detectado: {})",
                other.unwrap_or("desconhecido")
            ),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn webp() -> Vec<u8> {
        let mut bytes = b"RIFF\x1a\x00\x00\x00WEBPVP8L".to_vec();
        bytes.extend_from_slice(&[0; 16]);
        bytes
    }

    #[test]
    fn rejects_executable_disguised_as_png() {
        let mut bytes = b"\x7fELF\x02\x01\x01\x00".to_vec();
        bytes.extend_from_slice(&[0; 56]);

        let issue = inspect("media/grafico.png", &bytes).expect_err("executável");

        assert_eq!(issue.code, IssueCode::MediaTypeMismatch);
        assert_eq!(issue.path, "media/grafico.png");
        assert!(
            issue.detail.contains("application/x-executable"),
            "{}",
            issue.detail
        );
    }

    #[test]
    fn accepts_webp_by_content() {
        assert_eq!(inspect("media/a.png", &webp()), Ok(WEBP));
    }

    #[test]
    fn rejects_media_above_the_limit() {
        let mut bytes = webp();
        bytes.resize(MAX_MEDIA_BYTES + 1, 0);

        let issue = inspect("media/grande.webp", &bytes).expect_err("grande");

        assert_eq!(issue.code, IssueCode::MediaTooLarge);
    }
}
