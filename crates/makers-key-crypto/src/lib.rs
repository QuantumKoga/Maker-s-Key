use std::fmt;

use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use zeroize::Zeroizing;

// -----------------------------------------------------------------------------
// Encrypted payload format
// -----------------------------------------------------------------------------

const MAGIC: &[u8; 4] = b"MKEY";
const FORMAT_VERSION: u8 = 1;

const HEADER_LEN: usize = MAGIC.len() + 1;
const NONCE_LEN: usize = 24;
const KEY_LEN: usize = 32;
const AUTH_TAG_LEN: usize = 16;

const HEADER: [u8; HEADER_LEN] = [MAGIC[0], MAGIC[1], MAGIC[2], MAGIC[3], FORMAT_VERSION];

// -----------------------------------------------------------------------------
// Errors
// -----------------------------------------------------------------------------

#[derive(Debug, PartialEq, Eq)]
pub enum CryptoError {
    RandomnessFailed,
    InvalidKey,
    InvalidPayload,
    UnsupportedFormatVersion(u8),
    AuthenticationFailed,
}

impl fmt::Display for CryptoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RandomnessFailed => {
                write!(f, "cryptographically secure randomness generation failed")
            }
            Self::InvalidKey => write!(f, "invalid encryption key"),
            Self::InvalidPayload => write!(f, "invalid encrypted payload format"),
            Self::UnsupportedFormatVersion(version) => {
                write!(f, "unsupported encrypted payload version: {version}")
            }
            Self::AuthenticationFailed => {
                write!(f, "payload authentication failed")
            }
        }
    }
}

impl std::error::Error for CryptoError {}

// -----------------------------------------------------------------------------
// Vault key
// -----------------------------------------------------------------------------

/// A 256-bit data encryption key.
///
/// The key is zeroized when this value is dropped.
/// It intentionally does not implement Clone or expose its raw bytes.
pub struct VaultKey {
    bytes: Zeroizing<[u8; KEY_LEN]>,
}

impl VaultKey {
    /// Generates a new cryptographically random vault key.
    pub fn generate() -> Result<Self, CryptoError> {
        let mut bytes = Zeroizing::new([0u8; KEY_LEN]);

        getrandom::getrandom(&mut bytes[..]).map_err(|_| CryptoError::RandomnessFailed)?;

        Ok(Self { bytes })
    }

    /// Constructs a vault key from existing key material.
    ///
    /// The caller is responsible for ensuring that the input contains
    /// cryptographically secure random key material.
    pub fn from_bytes(bytes: [u8; KEY_LEN]) -> Self {
        Self {
            bytes: Zeroizing::new(bytes),
        }
    }

    fn cipher(&self) -> Result<XChaCha20Poly1305, CryptoError> {
        XChaCha20Poly1305::new_from_slice(&self.bytes[..]).map_err(|_| CryptoError::InvalidKey)
    }

    /// Encrypts arbitrary bytes into a versioned encrypted payload.
    ///
    /// Payload layout:
    ///
    /// - 4 bytes: magic identifier
    /// - 1 byte: format version
    /// - 24 bytes: random XChaCha20 nonce
    /// - remaining bytes: ciphertext and authentication tag
    ///
    /// The header is authenticated as additional authenticated data.
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let cipher = self.cipher()?;

        let mut nonce = Zeroizing::new([0u8; NONCE_LEN]);

        getrandom::getrandom(&mut nonce[..]).map_err(|_| CryptoError::RandomnessFailed)?;

        let ciphertext = cipher
            .encrypt(
                XNonce::from_slice(&nonce[..]),
                Payload {
                    msg: plaintext,
                    aad: &HEADER,
                },
            )
            .map_err(|_| CryptoError::AuthenticationFailed)?;

        let mut payload = Vec::with_capacity(HEADER_LEN + NONCE_LEN + ciphertext.len());

        payload.extend_from_slice(&HEADER);
        payload.extend_from_slice(&nonce[..]);
        payload.extend_from_slice(&ciphertext);

        Ok(payload)
    }

    /// Decrypts and authenticates a previously encrypted payload.
    pub fn decrypt(&self, payload: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if payload.len() < HEADER_LEN + NONCE_LEN + AUTH_TAG_LEN {
            return Err(CryptoError::InvalidPayload);
        }

        if &payload[..MAGIC.len()] != MAGIC {
            return Err(CryptoError::InvalidPayload);
        }

        let version = payload[MAGIC.len()];

        if version != FORMAT_VERSION {
            return Err(CryptoError::UnsupportedFormatVersion(version));
        }

        let nonce_start = HEADER_LEN;
        let nonce_end = nonce_start + NONCE_LEN;

        let nonce = XNonce::from_slice(&payload[nonce_start..nonce_end]);
        let ciphertext = &payload[nonce_end..];

        let cipher = self.cipher()?;

        cipher
            .decrypt(
                nonce,
                Payload {
                    msg: ciphertext,
                    aad: &payload[..HEADER_LEN],
                },
            )
            .map_err(|_| CryptoError::AuthenticationFailed)
    }
}

impl fmt::Debug for VaultKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("VaultKey").field(&"[REDACTED]").finish()
    }
}

// -----------------------------------------------------------------------------
// Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_vault_key() {
        let key = VaultKey::generate().unwrap();

        assert_eq!(std::mem::size_of_val(&key.bytes[..]), KEY_LEN);
    }

    #[test]
    fn encrypts_and_decrypts_payload() {
        let key = VaultKey::generate().unwrap();
        let plaintext = b"secret vault contents";

        let encrypted = key.encrypt(plaintext).unwrap();
        let decrypted = key.decrypt(&encrypted).unwrap();

        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn encrypts_empty_payload() {
        let key = VaultKey::generate().unwrap();

        let encrypted = key.encrypt(b"").unwrap();
        let decrypted = key.decrypt(&encrypted).unwrap();

        assert!(decrypted.is_empty());
    }

    #[test]
    fn uses_different_nonce_for_each_encryption() {
        let key = VaultKey::generate().unwrap();
        let plaintext = b"same plaintext";

        let first = key.encrypt(plaintext).unwrap();
        let second = key.encrypt(plaintext).unwrap();

        assert_ne!(first, second);

        assert_eq!(key.decrypt(&first).unwrap(), plaintext);

        assert_eq!(key.decrypt(&second).unwrap(), plaintext);
    }

    #[test]
    fn rejects_payload_encrypted_with_another_key() {
        let first_key = VaultKey::generate().unwrap();
        let second_key = VaultKey::generate().unwrap();

        let encrypted = first_key.encrypt(b"secret").unwrap();

        let result = second_key.decrypt(&encrypted);

        assert_eq!(result, Err(CryptoError::AuthenticationFailed));
    }

    #[test]
    fn rejects_modified_ciphertext() {
        let key = VaultKey::generate().unwrap();
        let mut encrypted = key.encrypt(b"secret").unwrap();

        let last_index = encrypted.len() - 1;
        encrypted[last_index] ^= 0x01;

        let result = key.decrypt(&encrypted);

        assert_eq!(result, Err(CryptoError::AuthenticationFailed));
    }

    #[test]
    fn rejects_modified_nonce() {
        let key = VaultKey::generate().unwrap();
        let mut encrypted = key.encrypt(b"secret").unwrap();

        encrypted[HEADER_LEN] ^= 0x01;

        let result = key.decrypt(&encrypted);

        assert_eq!(result, Err(CryptoError::AuthenticationFailed));
    }

    #[test]
    fn rejects_invalid_magic() {
        let key = VaultKey::generate().unwrap();
        let mut encrypted = key.encrypt(b"secret").unwrap();

        encrypted[0] ^= 0x01;

        let result = key.decrypt(&encrypted);

        assert_eq!(result, Err(CryptoError::InvalidPayload));
    }

    #[test]
    fn rejects_unsupported_format_version() {
        let key = VaultKey::generate().unwrap();
        let mut encrypted = key.encrypt(b"secret").unwrap();

        encrypted[MAGIC.len()] = 2;

        let result = key.decrypt(&encrypted);

        assert_eq!(result, Err(CryptoError::UnsupportedFormatVersion(2)));
    }

    #[test]
    fn rejects_truncated_payload() {
        let key = VaultKey::generate().unwrap();

        let result = key.decrypt(b"MKEY");

        assert_eq!(result, Err(CryptoError::InvalidPayload));
    }

    #[test]
    fn debug_does_not_expose_key_material() {
        let key = VaultKey::generate().unwrap();

        let debug_output = format!("{key:?}");

        assert!(debug_output.contains("REDACTED"));
    }
}
