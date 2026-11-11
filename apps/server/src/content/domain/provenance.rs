//! Procedência de cada item do pacote (RF-13, RN-15).

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provenance {
    Authored,
    Imported,
    AiReviewed,
    AiUnreviewed,
}

impl Provenance {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Authored => "authored",
            Self::Imported => "imported",
            Self::AiReviewed => "ai_reviewed",
            Self::AiUnreviewed => "ai_unreviewed",
        }
    }

    /// Conteúdo gerado por IA sem revisão humana leva um selo na interface (RN-15).
    #[must_use]
    pub fn needs_flag(self) -> bool {
        matches!(self, Self::AiUnreviewed)
    }
}

impl fmt::Display for Provenance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct UnknownProvenance(pub String);

impl FromStr for Provenance {
    type Err = UnknownProvenance;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "authored" => Ok(Self::Authored),
            "imported" => Ok(Self::Imported),
            "ai_reviewed" => Ok(Self::AiReviewed),
            "ai_unreviewed" => Ok(Self::AiUnreviewed),
            other => Err(UnknownProvenance(other.to_owned())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_four_provenances() {
        for (text, expected) in [
            ("authored", Provenance::Authored),
            ("imported", Provenance::Imported),
            ("ai_reviewed", Provenance::AiReviewed),
            ("ai_unreviewed", Provenance::AiUnreviewed),
        ] {
            assert_eq!(text.parse::<Provenance>(), Ok(expected));
            assert_eq!(expected.as_str(), text);
        }
    }

    #[test]
    fn rejects_unknown_provenance() {
        assert_eq!(
            "ai".parse::<Provenance>(),
            Err(UnknownProvenance("ai".to_owned()))
        );
    }

    #[test]
    fn ai_unreviewed_is_flagged_for_the_learner() {
        assert!(Provenance::AiUnreviewed.needs_flag());
        assert!(!Provenance::AiReviewed.needs_flag());
        assert!(!Provenance::Authored.needs_flag());
        assert!(!Provenance::Imported.needs_flag());
    }
}
