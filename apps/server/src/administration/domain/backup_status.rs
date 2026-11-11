//! O backup fica velho depois de 7 dias, ou quando nunca houve um (RN-17).

use time::{Duration, OffsetDateTime};

pub const STALE_AFTER_DAYS: i64 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackupStatus {
    pub last_backup_at: Option<OffsetDateTime>,
    pub is_stale: bool,
}

impl BackupStatus {
    #[must_use]
    pub fn evaluate(last: Option<OffsetDateTime>, now: OffsetDateTime) -> Self {
        let is_stale = last.is_none_or(|at| now - at > Duration::days(STALE_AFTER_DAYS));
        Self {
            last_backup_at: last,
            is_stale,
        }
    }
}

#[cfg(test)]
mod tests {
    use time::macros::datetime;

    use super::*;

    const NOW: OffsetDateTime = datetime!(2026-11-11 12:00 UTC);

    fn stale_after(age: Duration) -> bool {
        BackupStatus::evaluate(Some(NOW - age), NOW).is_stale
    }

    #[test]
    fn never_backed_up_is_stale() {
        assert!(BackupStatus::evaluate(None, NOW).is_stale);
    }

    #[test]
    fn backup_made_6_days_ago_is_fresh() {
        assert!(!stale_after(Duration::days(6)));
    }

    #[test]
    fn backup_made_exactly_7_days_ago_is_fresh() {
        assert!(!stale_after(Duration::days(7)));
    }

    #[test]
    fn backup_made_7_days_and_1_second_ago_is_stale() {
        assert!(stale_after(Duration::days(7) + Duration::seconds(1)));
    }

    #[test]
    fn backup_made_8_days_ago_is_stale() {
        assert!(stale_after(Duration::days(8)));
    }
}
