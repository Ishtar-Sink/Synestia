//! Relatório da importação: as etapas, na ordem, e as contagens de cada tipo de item (RF-12).

use super::package::ParsedPackage;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Read,
    Validate,
    Media,
    Store,
}

impl Stage {
    pub const ALL: [Self; 4] = [Self::Read, Self::Validate, Self::Media, Self::Store];

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Validate => "validate",
            Self::Media => "media",
            Self::Store => "store",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageStatus {
    Done,
    Failed,
}

impl StageStatus {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StageResult {
    pub stage: Stage,
    pub status: StageStatus,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ItemCounts {
    pub themes: usize,
    pub topics: usize,
    pub lessons: usize,
    pub questions: usize,
    pub cards: usize,
    pub essays: usize,
    pub mock_exams: usize,
    pub media: usize,
}

impl ItemCounts {
    #[must_use]
    pub fn of(package: &ParsedPackage) -> Self {
        Self {
            themes: package.themes.len(),
            topics: package.themes.iter().map(|t| t.doc.topics.len()).sum(),
            lessons: package.lessons.len(),
            questions: package.questions.len(),
            cards: package.cards.len(),
            essays: package.essays.len(),
            mock_exams: package.mock_exams.len(),
            media: package.media.len(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportReport {
    pub package_key: String,
    pub version: String,
    pub title: String,
    pub stages: Vec<StageResult>,
    pub counts: ItemCounts,
}

impl ImportReport {
    /// Relatório de um pacote gravado: as quatro etapas concluídas, na ordem.
    #[must_use]
    pub fn completed(package: &ParsedPackage) -> Self {
        Self {
            package_key: package.manifest.package_id.clone(),
            version: package.manifest.version.clone(),
            title: package.manifest.title.clone(),
            stages: Stage::ALL
                .iter()
                .map(|&stage| StageResult {
                    stage,
                    status: StageStatus::Done,
                })
                .collect(),
            counts: ItemCounts::of(package),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::domain::references::tests::consistent_package;

    #[test]
    fn report_counts_every_item_type() {
        let report = ImportReport::completed(&consistent_package());

        assert_eq!(
            report.counts,
            ItemCounts {
                themes: 1,
                topics: 1,
                lessons: 1,
                questions: 1,
                cards: 1,
                essays: 0,
                mock_exams: 1,
                media: 1,
            }
        );
        assert_eq!(report.package_key, "exemplo");
        assert_eq!(report.version, "1.0.0");
    }

    #[test]
    fn report_lists_stages_in_order() {
        let report = ImportReport::completed(&consistent_package());

        let stages: Vec<_> = report
            .stages
            .iter()
            .map(|s| (s.stage.as_str(), s.status.as_str()))
            .collect();
        assert_eq!(
            stages,
            vec![
                ("read", "done"),
                ("validate", "done"),
                ("media", "done"),
                ("store", "done"),
            ]
        );
    }
}
