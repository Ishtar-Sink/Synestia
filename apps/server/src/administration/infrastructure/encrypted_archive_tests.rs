//! Testes do arquivo cifrado: ida e volta, chave errada, adulteração e truncamento.

use super::*;

const KEY: [u8; 32] = [7; 32];

fn encrypt(payload: &[u8]) -> Vec<u8> {
    let mut writer = EncryptingWriter::new(Vec::new(), &KEY).expect("cabeçalho");
    writer.write_all(payload).expect("grava");
    writer.finish().expect("fecha")
}

fn decrypt(bytes: &[u8], key: &[u8; 32]) -> io::Result<Vec<u8>> {
    let mut plain = Vec::new();
    DecryptingReader::new(bytes, key)?.read_to_end(&mut plain)?;
    Ok(plain)
}

#[test]
fn round_trip_restores_same_bytes() {
    let mut payload = vec![0_u8; 3 * 1024 * 1024];
    OsRng.fill_bytes(&mut payload);

    assert_eq!(decrypt(&encrypt(&payload), &KEY).expect("decifra"), payload);
}

#[test]
fn empty_payload_round_trips() {
    let bytes = encrypt(&[]);

    assert!(bytes.starts_with(MAGIC));
    assert_eq!(decrypt(&bytes, &KEY).expect("decifra"), Vec::<u8>::new());
}

#[test]
fn wrong_key_is_rejected() {
    let error = decrypt(&encrypt(b"dados"), &[8; 32]).expect_err("chave errada");

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(error.to_string(), "backup corrompido ou chave errada");
}

#[test]
fn tampered_chunk_is_rejected() {
    let mut bytes = encrypt(&vec![1_u8; CHUNK * 2]);
    let middle = bytes.len() / 2;
    bytes[middle] ^= 0xff;

    assert!(decrypt(&bytes, &KEY).is_err());
}

#[test]
fn truncated_file_is_rejected() {
    let bytes = encrypt(&vec![1_u8; CHUNK * 3]);
    let cut = MAGIC.len() + NONCE_LEN + 2 * (CHUNK + TAG_LEN);

    assert!(decrypt(&bytes[..cut], &KEY).is_err());
}
