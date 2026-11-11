//! Token de sessão aleatório e o SHA-256 que é o único que vai ao banco.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::Rng;
use sha2::{Digest, Sha256};

#[must_use]
pub fn new_session_token() -> String {
    let mut bytes = [0_u8; 32];
    rand::rng().fill(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

#[must_use]
pub fn hash_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_random_and_hash_is_sha256() {
        let first = new_session_token();
        assert_eq!(first.len(), 43);
        assert_ne!(first, new_session_token());
        assert_eq!(hash_token(&first).len(), 32);
        assert_eq!(hash_token(&first), hash_token(&first));
    }
}
