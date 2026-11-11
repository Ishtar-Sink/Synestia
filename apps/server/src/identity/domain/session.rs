//! Expiração da sessão por inatividade (RF-06).

use time::OffsetDateTime;

use super::account::IdleTimeout;

#[must_use]
pub fn is_idle_expired(
    last_seen_at: OffsetDateTime,
    now: OffsetDateTime,
    idle: IdleTimeout,
) -> bool {
    now - last_seen_at >= idle.duration()
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::datetime;

    fn five() -> IdleTimeout {
        IdleTimeout::parse(5).expect("5 é válido")
    }

    #[test]
    fn session_expires_after_idle_minutes() {
        let seen = datetime!(2026-11-10 12:00 UTC);
        assert!(is_idle_expired(
            seen,
            datetime!(2026-11-10 12:05 UTC),
            five()
        ));
    }

    #[test]
    fn session_stays_alive_within_idle_minutes() {
        let seen = datetime!(2026-11-10 12:00 UTC);
        assert!(!is_idle_expired(
            seen,
            datetime!(2026-11-10 12:04 UTC),
            five()
        ));
    }
}
