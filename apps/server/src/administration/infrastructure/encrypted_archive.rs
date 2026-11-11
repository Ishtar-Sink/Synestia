//! Arquivo cifrado em blocos com XChaCha20-Poly1305 em fluxo ([project/privacy-09]).
//!
//! Formato: `SYNBAK01`, o nonce de 19 bytes e blocos de 64 KiB de texto claro, cada um com a
//! etiqueta de autenticação; o último bloco é marcado, então um arquivo truncado é recusado.

use std::io::{self, Read, Write};

use chacha20poly1305::aead::rand_core::RngCore;
use chacha20poly1305::aead::stream::{DecryptorBE32, EncryptorBE32};
use chacha20poly1305::aead::{KeyInit, OsRng};
use chacha20poly1305::{Key, XChaCha20Poly1305};

pub const MAGIC: &[u8; 8] = b"SYNBAK01";
const NONCE_LEN: usize = 19;
const CHUNK: usize = 64 * 1024;
const TAG_LEN: usize = 16;

fn corrupted() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "backup corrompido ou chave errada",
    )
}

fn cipher(key: &[u8; 32]) -> XChaCha20Poly1305 {
    XChaCha20Poly1305::new(Key::from_slice(key))
}

pub struct EncryptingWriter<W: Write> {
    inner: W,
    encryptor: Option<EncryptorBE32<XChaCha20Poly1305>>,
    buffer: Vec<u8>,
}

impl<W: Write> EncryptingWriter<W> {
    /// # Errors
    ///
    /// Erro ao gravar o cabeçalho.
    pub fn new(mut inner: W, key: &[u8; 32]) -> io::Result<Self> {
        let mut nonce = [0_u8; NONCE_LEN];
        OsRng.fill_bytes(&mut nonce);
        inner.write_all(MAGIC)?;
        inner.write_all(&nonce)?;
        let encryptor = EncryptorBE32::from_aead(cipher(key), (&nonce).into());
        Ok(Self {
            inner,
            encryptor: Some(encryptor),
            buffer: Vec::with_capacity(CHUNK * 2),
        })
    }

    /// Cifra o último bloco, mesmo vazio, e devolve o escritor de baixo.
    ///
    /// # Errors
    ///
    /// Erro ao gravar ou ao cifrar.
    pub fn finish(mut self) -> io::Result<W> {
        let encryptor = self.encryptor.take().ok_or_else(corrupted)?;
        let last = encryptor
            .encrypt_last(self.buffer.as_slice())
            .map_err(|_| corrupted())?;
        self.inner.write_all(&last)?;
        self.inner.flush()?;
        Ok(self.inner)
    }
}

impl<W: Write> Write for EncryptingWriter<W> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.buffer.extend_from_slice(data);
        // O bloco cheio só é cifrado quando há mais dados: o último fica para o `finish`.
        while self.buffer.len() > CHUNK {
            let encryptor = self.encryptor.as_mut().ok_or_else(corrupted)?;
            let block = encryptor
                .encrypt_next(&self.buffer[..CHUNK])
                .map_err(|_| corrupted())?;
            self.inner.write_all(&block)?;
            self.buffer.drain(..CHUNK);
        }
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

pub struct DecryptingReader<R: Read> {
    inner: R,
    decryptor: Option<DecryptorBE32<XChaCha20Poly1305>>,
    ahead: Vec<u8>,
    plain: Vec<u8>,
    position: usize,
}

fn read_block(reader: &mut impl Read) -> io::Result<Vec<u8>> {
    let mut block = Vec::with_capacity(CHUNK + TAG_LEN);
    reader
        .take((CHUNK + TAG_LEN) as u64)
        .read_to_end(&mut block)?;
    Ok(block)
}

impl<R: Read> DecryptingReader<R> {
    /// # Errors
    ///
    /// `InvalidData` quando o cabeçalho não é de um backup do Synestia.
    pub fn new(mut inner: R, key: &[u8; 32]) -> io::Result<Self> {
        let mut header = [0_u8; MAGIC.len() + NONCE_LEN];
        inner.read_exact(&mut header).map_err(|_| corrupted())?;
        let (magic, nonce) = header.split_at(MAGIC.len());
        if magic != MAGIC {
            return Err(corrupted());
        }
        let decryptor = DecryptorBE32::from_aead(cipher(key), nonce.into());
        let ahead = read_block(&mut inner)?;
        Ok(Self {
            inner,
            decryptor: Some(decryptor),
            ahead,
            plain: Vec::new(),
            position: 0,
        })
    }

    /// Decifra o próximo bloco; lê um à frente para saber se o atual é o último.
    fn fill(&mut self) -> io::Result<()> {
        let Some(mut decryptor) = self.decryptor.take() else {
            return Ok(());
        };
        let current = std::mem::take(&mut self.ahead);
        let following = read_block(&mut self.inner)?;
        self.plain = if following.is_empty() {
            decryptor.decrypt_last(current.as_slice())
        } else {
            let plain = decryptor.decrypt_next(current.as_slice());
            self.decryptor = Some(decryptor);
            self.ahead = following;
            plain
        }
        .map_err(|_| corrupted())?;
        self.position = 0;
        Ok(())
    }
}

impl<R: Read> Read for DecryptingReader<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        while self.position == self.plain.len() && self.decryptor.is_some() {
            self.fill()?;
        }
        let available = &self.plain[self.position..];
        let count = available.len().min(out.len());
        out[..count].copy_from_slice(&available[..count]);
        self.position += count;
        Ok(count)
    }
}

#[cfg(test)]
#[path = "encrypted_archive_tests.rs"]
mod tests;
