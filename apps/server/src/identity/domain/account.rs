//! Valores da conta, validados na construção.

use time::{Date, Duration};
use time_tz::timezones;

use super::errors::IdentityError;

const MIN_PASSWORD: usize = 12;
const MAX_PASSWORD: usize = 128;
const MAX_NAME: usize = 80;

/// Texto aparado, de 1 a 80 caracteres.
fn bounded_text(raw: &str, field: &'static str) -> Result<String, IdentityError> {
    let value = raw.trim();
    if (1..=MAX_NAME).contains(&value.chars().count()) {
        Ok(value.to_owned())
    } else {
        Err(IdentityError::InvalidInput { field })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    /// # Errors
    ///
    /// `InvalidInput` quando o texto não parece um e-mail.
    pub fn parse(raw: &str) -> Result<Self, IdentityError> {
        let value = raw.trim().to_lowercase();
        let well_formed = value.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
                && !domain.contains('@')
                && value.len() <= 254
                && !value.chars().any(char::is_whitespace)
        });
        if well_formed {
            Ok(Self(value))
        } else {
            Err(IdentityError::InvalidInput { field: "email" })
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayName(String);

impl DisplayName {
    /// # Errors
    ///
    /// `InvalidInput` quando o nome é vazio ou passa de 80 caracteres.
    pub fn parse(raw: &str) -> Result<Self, IdentityError> {
        bounded_text(raw, "name").map(Self)
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Password(String);

impl Password {
    /// # Errors
    ///
    /// `InvalidInput` quando a senha tem menos de 12 ou mais de 128 caracteres.
    pub fn parse(raw: &str) -> Result<Self, IdentityError> {
        let length = raw.chars().count();
        if !(MIN_PASSWORD..=MAX_PASSWORD).contains(&length) {
            return Err(IdentityError::InvalidInput { field: "password" });
        }
        Ok(Self(raw.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdleTimeout(i16);

impl IdleTimeout {
    /// # Errors
    ///
    /// `InvalidInput` quando os minutos não são 5, 15, 30 ou 60.
    pub fn parse(minutes: i32) -> Result<Self, IdentityError> {
        match i16::try_from(minutes) {
            Ok(m @ (5 | 15 | 30 | 60)) => Ok(Self(m)),
            _ => Err(IdentityError::InvalidInput { field: "minutes" }),
        }
    }

    /// Valor vindo do banco, onde a coluna já garante os quatro valores.
    #[must_use]
    pub fn from_stored(minutes: i16) -> Self {
        Self(minutes)
    }

    #[must_use]
    pub fn minutes(self) -> i16 {
        self.0
    }

    #[must_use]
    pub fn duration(self) -> Duration {
        Duration::minutes(i64::from(self.0))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeZoneName(String);

impl TimeZoneName {
    /// # Errors
    ///
    /// `InvalidInput` quando o nome não está no banco de fusos IANA.
    pub fn parse(raw: &str) -> Result<Self, IdentityError> {
        timezones::get_by_name(raw)
            .map(|_| Self(raw.to_owned()))
            .ok_or(IdentityError::InvalidInput { field: "time_zone" })
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetDate {
    pub exam_name: String,
    pub date: Date,
}

impl TargetDate {
    /// # Errors
    ///
    /// `InvalidInput` quando o nome da prova é vazio ou passa de 80 caracteres.
    pub fn parse(exam_name: &str, date: Date) -> Result<Self, IdentityError> {
        let exam_name = bounded_text(exam_name, "exam_name")?;
        Ok(Self { exam_name, date })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_is_normalized_to_lowercase() {
        let email = Email::parse("  Ana@Exemplo.COM ").expect("válido");
        assert_eq!(email.as_str(), "ana@exemplo.com");
    }

    #[test]
    fn rejects_invalid_email() {
        for raw in ["", "sem-arroba", "a@b", "@x.com", "a b@x.com", "a@@x.com"] {
            assert!(Email::parse(raw).is_err(), "{raw}");
        }
    }

    #[test]
    fn rejects_short_password() {
        assert!(Password::parse("curta").is_err());
        assert!(Password::parse(&"a".repeat(129)).is_err());
        assert!(Password::parse(&"a".repeat(12)).is_ok());
        assert!(Password::parse(&"a".repeat(128)).is_ok());
    }

    #[test]
    fn idle_timeout_accepts_only_known_values() {
        for minutes in [5, 15, 30, 60] {
            assert!(IdleTimeout::parse(minutes).is_ok());
        }
        for minutes in [0, 7, 61, -5, 70_000] {
            assert!(IdleTimeout::parse(minutes).is_err());
        }
    }

    #[test]
    fn rejects_unknown_time_zone() {
        assert!(TimeZoneName::parse("America/Sao_Paulo").is_ok());
        assert!(TimeZoneName::parse("Marte/Olympus").is_err());
    }
}
