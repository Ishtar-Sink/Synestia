//! Bloqueio progressivo de tentativas (RF-04).

use time::Duration;

const FREE_FAILURES: u32 = 3;
const MAX_WAIT_SECONDS: i64 = 15 * 60;

/// Espera após a `failures`-ésima falha seguida: nenhuma abaixo de 3,
/// depois `2^(falhas-3)` segundos, no máximo 15 minutos.
#[must_use]
pub fn lockout_after(failures: u32) -> Option<Duration> {
    if failures < FREE_FAILURES {
        return None;
    }
    let exponent = (failures - FREE_FAILURES).min(20);
    let seconds = (1_i64 << exponent).min(MAX_WAIT_SECONDS);
    Some(Duration::seconds(seconds))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_wait_before_third_failure() {
        assert_eq!(lockout_after(0), None);
        assert_eq!(lockout_after(2), None);
    }

    #[test]
    fn wait_doubles_after_each_failure() {
        assert_eq!(lockout_after(3), Some(Duration::seconds(1)));
        assert_eq!(lockout_after(4), Some(Duration::seconds(2)));
        assert_eq!(lockout_after(10), Some(Duration::seconds(128)));
    }

    #[test]
    fn wait_is_capped_at_fifteen_minutes() {
        assert_eq!(lockout_after(40), Some(Duration::minutes(15)));
        assert_eq!(lockout_after(u32::MAX), Some(Duration::minutes(15)));
    }
}
