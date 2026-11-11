//! Chave mestra de `SYNESTIA_ENCRYPTION_KEY_FILE` e a subchave do backup, derivada com HKDF.

use std::fmt;
use std::path::{Path, PathBuf};

use hkdf::Hkdf;
use sha2::Sha256;

const BACKUP_INFO: &[u8] = b"synestia backup v1";

#[derive(Debug, thiserror::Error)]
pub enum KeyError {
    #[error("chave de criptografia ilegível em {}", path.display())]
    Unreadable {
        path: PathBuf,
        source: std::io::Error,
    },
    /// O conteúdo nunca entra na mensagem ([project/security-12]).
    #[error("a chave de criptografia precisa ter 64 caracteres hexadecimais")]
    Malformed,
}

pub struct MasterKey([u8; 32]);

impl fmt::Debug for MasterKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MasterKey(***)")
    }
}

impl MasterKey {
    /// Lê 64 caracteres hexadecimais, com ou sem quebra de linha no fim.
    ///
    /// # Errors
    ///
    /// `Unreadable` quando o arquivo não abre; `Malformed` com outro formato.
    pub fn read(path: &Path) -> Result<Self, KeyError> {
        let content = std::fs::read_to_string(path).map_err(|source| KeyError::Unreadable {
            path: path.to_path_buf(),
            source,
        })?;
        Self::parse(content.trim())
    }

    fn parse(text: &str) -> Result<Self, KeyError> {
        let mut key = [0_u8; 32];
        hex::decode_to_slice(text, &mut key).map_err(|_| KeyError::Malformed)?;
        Ok(Self(key))
    }

    /// Subchave só do backup: a chave mestra nunca cifra o arquivo diretamente.
    #[must_use]
    pub fn backup_key(&self) -> [u8; 32] {
        let mut key = [0_u8; 32];
        Hkdf::<Sha256>::new(None, &self.0)
            .expand(BACKUP_INFO, &mut key)
            .unwrap_or_else(|_| unreachable!("32 bytes cabem no HKDF-SHA256"));
        key
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEX: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";

    fn read(content: &str) -> Result<MasterKey, KeyError> {
        let dir = tempfile::tempdir().expect("pasta");
        let path = dir.path().join("chave");
        std::fs::write(&path, content).expect("grava");
        MasterKey::read(&path)
    }

    #[test]
    fn reads_64_hex_chars_with_trailing_newline() {
        assert!(read(&format!("{HEX}\n")).is_ok());
    }

    #[test]
    fn reads_64_hex_chars_without_newline() {
        assert!(read(HEX).is_ok());
    }

    #[test]
    fn rejects_short_key() {
        assert!(matches!(read(&HEX[..62]), Err(KeyError::Malformed)));
    }

    #[test]
    fn rejects_non_hex_key() {
        let text = HEX.replace('a', "z");
        assert!(matches!(read(&text), Err(KeyError::Malformed)));
    }

    #[test]
    fn backup_key_differs_from_master_key() {
        let key = read(HEX).expect("chave");
        assert_ne!(key.backup_key(), key.0);
        assert_eq!(format!("{key:?}"), "MasterKey(***)");
    }
}
