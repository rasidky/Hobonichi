use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use argon2::Argon2;
use rand::RngCore;

use crate::core::error::{AppError, AppResult};

pub const ENCRYPTED_MAGIC: &[u8; 8] = b"MHBKENC1";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const VERSION: u8 = 1;

fn derive_key(password: &str, salt: &[u8]) -> AppResult<[u8; 32]> {
    let mut key = [0u8; 32];
    Argon2::default()
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| AppError::msg(format!("key derivation failed: {e}")))?;
    Ok(key)
}

pub fn is_encrypted_archive(path: &Path) -> bool {
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(_) => return false,
    };
    let mut magic = [0u8; 8];
    if file.read_exact(&mut magic).is_err() {
        return false;
    }
    magic == *ENCRYPTED_MAGIC
}

pub fn encrypt_file(plain_path: &Path, encrypted_path: &Path, password: &str) -> AppResult<()> {
    if password.trim().len() < 8 {
        return Err(AppError::validation(
            "encryption password must be at least 8 characters",
        ));
    }
    let plain = std::fs::read(plain_path)?;
    let mut salt = [0u8; SALT_LEN];
    rand::thread_rng().fill_bytes(&mut salt);
    let mut nonce_bytes = [0u8; NONCE_LEN];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);

    let key = derive_key(password, &salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| AppError::msg(format!("cipher init: {e}")))?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plain.as_ref())
        .map_err(|e| AppError::msg(format!("encrypt failed: {e}")))?;

    let parent = encrypted_path
        .parent()
        .ok_or_else(|| AppError::msg("invalid encrypted path"))?;
    std::fs::create_dir_all(parent)?;
    let tmp = encrypted_path.with_extension("enc.part");
    let mut out = File::create(&tmp)?;
    out.write_all(ENCRYPTED_MAGIC)?;
    out.write_all(&[VERSION])?;
    out.write_all(&salt)?;
    out.write_all(&nonce_bytes)?;
    out.write_all(&ciphertext)?;
    out.sync_all()?;
    drop(out);
    std::fs::rename(&tmp, encrypted_path)?;
    Ok(())
}

pub fn decrypt_file(encrypted_path: &Path, plain_path: &Path, password: &str) -> AppResult<()> {
    let data = std::fs::read(encrypted_path)?;
    if data.len() < ENCRYPTED_MAGIC.len() + 1 + SALT_LEN + NONCE_LEN + 16 {
        return Err(AppError::validation("encrypted backup file is too small"));
    }
    if &data[..8] != ENCRYPTED_MAGIC {
        return Err(AppError::validation("not an encrypted MyHobonichi backup"));
    }
    if data[8] != VERSION {
        return Err(AppError::validation("unsupported encrypted backup version"));
    }
    let salt = &data[9..9 + SALT_LEN];
    let nonce_bytes = &data[9 + SALT_LEN..9 + SALT_LEN + NONCE_LEN];
    let ciphertext = &data[9 + SALT_LEN + NONCE_LEN..];

    let key = derive_key(password, salt)?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| AppError::msg(format!("cipher init: {e}")))?;
    let nonce = Nonce::from_slice(nonce_bytes);
    let plain = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| AppError::validation("incorrect password or corrupted encrypted backup"))?;

    let parent = plain_path.parent().ok_or_else(|| AppError::msg("invalid path"))?;
    std::fs::create_dir_all(parent)?;
    let tmp = plain_path.with_extension("dec.part");
    std::fs::write(&tmp, &plain)?;
    std::fs::rename(&tmp, plain_path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn encrypt_decrypt_roundtrip() {
        let dir = tempdir().unwrap();
        let plain = dir.path().join("plain.zip");
        let enc = dir.path().join("enc.bin");
        let out = dir.path().join("out.zip");
        std::fs::write(&plain, b"zip payload for crypto test").unwrap();
        let pwd = "phase-9c-test-pass";
        encrypt_file(&plain, &enc, pwd).expect("encrypt");
        assert!(is_encrypted_archive(&enc));
        decrypt_file(&enc, &out, pwd).expect("decrypt");
        let read = std::fs::read(&out).unwrap();
        assert_eq!(read, b"zip payload for crypto test");
    }

    #[test]
    fn decrypt_wrong_password_fails() {
        let dir = tempdir().unwrap();
        let plain = dir.path().join("plain.zip");
        let enc = dir.path().join("enc.bin");
        let out = dir.path().join("out.zip");
        std::fs::write(&plain, b"secret").unwrap();
        encrypt_file(&plain, &enc, "correct-password").unwrap();
        let err = decrypt_file(&enc, &out, "wrong-password").unwrap_err();
        assert!(err.to_string().contains("incorrect password"));
    }
}