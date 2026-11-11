//! Criptografia do segredo TOTP em repouso, com a chave de `SYNESTIA_ENCRYPTION_KEY_FILE`.

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use rand::Rng;
use sha2::{Digest, Sha256};

use crate::config::Config;
use crate::identity::domain::errors::IdentityError;

const NONCE_LEN: usize = 24;
const KEY_CONTEXT: &[u8] = b"synestia/identity/totp";

pub struct SecretBox {
    cipher: XChaCha20Poly1305,
}

impl SecretBox {
    /// # Errors
    ///
    /// `Internal` quando o arquivo da chave não pode ser lido.
    pub fn from_config(config: &Config) -> Result<Self, IdentityError> {
        let content = std::fs::read(&config.encryption_key_file)
            .map_err(|e| IdentityError::Internal(format!("chave de criptografia: {e}")))?;
        Ok(Self::from_key_material(&content))
    }

    #[must_use]
    pub fn from_key_material(content: &[u8]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(KEY_CONTEXT);
        hasher.update(content);
        let key = Key::from(<[u8; 32]>::from(hasher.finalize()));
        Self {
            cipher: XChaCha20Poly1305::new(&key),
        }
    }

    /// # Errors
    ///
    /// `Internal` quando a cifra falha.
    pub fn seal(&self, plain: &[u8]) -> Result<Vec<u8>, IdentityError> {
        let mut nonce_bytes = [0_u8; NONCE_LEN];
        rand::rng().fill(&mut nonce_bytes);
        let nonce = XNonce::from(nonce_bytes);
        let sealed = self
            .cipher
            .encrypt(&nonce, plain)
            .map_err(|_| IdentityError::Internal("falha ao cifrar".to_owned()))?;
        let mut out = nonce_bytes.to_vec();
        out.extend(sealed);
        Ok(out)
    }

    /// # Errors
    ///
    /// `Internal` quando o conteúdo está corrompido ou a chave mudou.
    pub fn open(&self, sealed: &[u8]) -> Result<Vec<u8>, IdentityError> {
        let corrupted = || IdentityError::Internal("falha ao decifrar".to_owned());
        let (nonce_bytes, body) = sealed.split_at_checked(NONCE_LEN).ok_or_else(corrupted)?;
        let nonce_array = <[u8; NONCE_LEN]>::try_from(nonce_bytes).map_err(|_| corrupted())?;
        self.cipher
            .decrypt(&XNonce::from(nonce_array), body)
            .map_err(|_| corrupted())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_then_open_returns_the_secret() {
        let secret_box = SecretBox::from_key_material(b"chave");
        let sealed = secret_box.seal(b"segredo").expect("cifra");
        assert_ne!(&sealed[NONCE_LEN..], b"segredo");
        assert_eq!(secret_box.open(&sealed).expect("decifra"), b"segredo");
    }

    #[test]
    fn another_key_cannot_open() {
        let sealed = SecretBox::from_key_material(b"a")
            .seal(b"x")
            .expect("cifra");
        assert!(SecretBox::from_key_material(b"b").open(&sealed).is_err());
    }
}
