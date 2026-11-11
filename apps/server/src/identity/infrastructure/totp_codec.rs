//! Segredo TOTP, URI `otpauth`, QR code e conferência do código pelo relógio injetado.

use rand::Rng;
use totp_rs::{Algorithm, Secret, TOTP};

use crate::identity::domain::errors::IdentityError;

const STEP_SECONDS: u64 = 30;
const RECOVERY_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

fn internal(error: impl std::fmt::Display) -> IdentityError {
    IdentityError::Internal(error.to_string())
}

pub struct TotpEnrollment {
    pub secret_base32: String,
    pub otpauth_uri: String,
    pub qr_png_base64: String,
}

/// Gera um segredo novo de 160 bits com a URI e o QR code para o app autenticador.
///
/// # Errors
///
/// `Internal` quando a biblioteca de TOTP recusa os parâmetros.
pub fn enroll(email: &str) -> Result<TotpEnrollment, IdentityError> {
    let secret = Secret::generate_secret().to_bytes().map_err(internal)?;
    let totp = build(secret, email)?;
    Ok(TotpEnrollment {
        secret_base32: totp.get_secret_base32(),
        otpauth_uri: totp.get_url(),
        qr_png_base64: totp.get_qr_base64().map_err(internal)?,
    })
}

fn build(secret: Vec<u8>, email: &str) -> Result<TOTP, IdentityError> {
    TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        STEP_SECONDS,
        secret,
        Some("Synestia".to_owned()),
        email.to_owned(),
    )
    .map_err(internal)
}

/// Confere o código com 1 passo de tolerância e devolve o passo de 30 s que bateu,
/// para o chamador recusar o mesmo passo duas vezes.
///
/// # Errors
///
/// `Internal` quando o segredo guardado é inválido.
pub fn matching_step(
    secret: &[u8],
    email: &str,
    code: &str,
    unix_now: i64,
) -> Result<Option<i64>, IdentityError> {
    let totp = build(secret.to_vec(), email)?;
    let step_seconds = i64::try_from(STEP_SECONDS).map_err(internal)?;
    let current = unix_now.div_euclid(step_seconds);
    for step in [current - 1, current, current + 1] {
        let Ok(at) = u64::try_from(step * step_seconds) else {
            continue;
        };
        if totp.generate(at) == code.trim() {
            return Ok(Some(step));
        }
    }
    Ok(None)
}

/// Código de recuperação no formato `XXXX-XXXX`.
#[must_use]
pub fn new_recovery_code() -> String {
    let mut rng = rand::rng();
    let mut pick = || char::from(RECOVERY_ALPHABET[rng.random_range(0..RECOVERY_ALPHABET.len())]);
    let left: String = (0..4).map(|_| pick()).collect();
    let right: String = (0..4).map(|_| pick()).collect();
    format!("{left}-{right}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_matches_only_within_one_step() {
        let enrollment = enroll("a@b.co").expect("inscrição");
        let secret = Secret::Encoded(enrollment.secret_base32)
            .to_bytes()
            .expect("base32");
        let totp = build(secret.clone(), "a@b.co").expect("totp");
        let code = totp.generate(1_000_020);
        let step = matching_step(&secret, "a@b.co", &code, 1_000_020).expect("ok");
        assert_eq!(step, Some(33_334));
        assert_eq!(
            matching_step(&secret, "a@b.co", &code, 1_000_200).expect("ok"),
            None
        );
    }

    #[test]
    fn recovery_code_has_two_groups_of_four() {
        let code = new_recovery_code();
        assert_eq!(code.len(), 9);
        assert_eq!(code.as_bytes()[4], b'-');
    }
}
