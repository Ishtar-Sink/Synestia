//! Hash de senha com Argon2id (RNF-08).

use std::sync::OnceLock;

use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use rand::Rng;

use crate::identity::domain::errors::IdentityError;

const DUMMY_PASSWORD: &str = "senha-ficticia-contra-enumeracao";

fn internal(error: impl std::fmt::Display) -> IdentityError {
    IdentityError::Internal(error.to_string())
}

/// # Errors
///
/// `Internal` quando o Argon2 falha.
pub fn hash_password(password: &str) -> Result<String, IdentityError> {
    let mut bytes = [0_u8; 16];
    rand::rng().fill(&mut bytes);
    let salt = SaltString::encode_b64(&bytes).map_err(internal)?;
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(internal)?;
    Ok(hash.to_string())
}

#[must_use]
pub fn verify_password(password: &str, stored_hash: &str) -> bool {
    PasswordHash::new(stored_hash).is_ok_and(|parsed| {
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
}

/// Gasta o mesmo tempo de uma conferência real quando o e-mail não existe,
/// para a resposta não revelar quais contas existem (CB-02).
pub fn verify_against_dummy(password: &str) {
    static DUMMY_HASH: OnceLock<Option<String>> = OnceLock::new();
    let hash = DUMMY_HASH.get_or_init(|| hash_password(DUMMY_PASSWORD).ok());
    if let Some(hash) = hash {
        let _ = verify_password(password, hash);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_verifies_only_the_right_password() {
        let hash = hash_password("uma-senha-bem-longa").expect("hash");
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_password("uma-senha-bem-longa", &hash));
        assert!(!verify_password("outra-senha-qualquer", &hash));
    }
}
