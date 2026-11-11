//! Um problema encontrado no pacote, com o arquivo, o ponteiro JSON e um código estável.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueCode {
    ZipUnreadable,
    ZipLimitsExceeded,
    UnsafePath,
    UnknownFile,
    YamlSyntax,
    SchemaViolation,
    DuplicateItem,
    MissingReference,
    MediaTypeMismatch,
    MediaTooLarge,
    ManifestMissing,
    IdMismatch,
}

impl IssueCode {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ZipUnreadable => "zip_unreadable",
            Self::ZipLimitsExceeded => "zip_limits_exceeded",
            Self::UnsafePath => "unsafe_path",
            Self::UnknownFile => "unknown_file",
            Self::YamlSyntax => "yaml_syntax",
            Self::SchemaViolation => "schema_violation",
            Self::DuplicateItem => "duplicate_item",
            Self::MissingReference => "missing_reference",
            Self::MediaTypeMismatch => "media_type_mismatch",
            Self::MediaTooLarge => "media_too_large",
            Self::ManifestMissing => "manifest_missing",
            Self::IdMismatch => "id_mismatch",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportIssue {
    /// Caminho do arquivo dentro do pacote, como `questions/divisao-001.yaml`.
    pub path: String,
    /// Ponteiro JSON dentro do arquivo, como `/options/2`; vazio para o arquivo inteiro.
    pub pointer: String,
    pub code: IssueCode,
    pub detail: String,
}

impl ImportIssue {
    #[must_use]
    pub fn new(
        path: impl Into<String>,
        pointer: impl Into<String>,
        code: IssueCode,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            pointer: pointer.into(),
            code,
            detail: detail.into(),
        }
    }
}
