use std::{array::TryFromSliceError, convert::Infallible};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    // Validation errors
    #[error("Amount underflow: {0}")]
    AmountUnderflow(u64),

    #[error("Amount overflow: {0}")]
    AmountOverflow(u64),

    #[error("Invalid language value: {0}")]
    InvalidLanguage(String),

    #[error("Hex parsing error: expected {expected} bytes, got {actual}")]
    HexLengthMismatch { expected: usize, actual: usize },

    #[error("Invalid hex string: {0}")]
    InvalidHexString(#[from] hex::FromHexError),

    /// A transparent public key must be 33 (compressed) or 65
    /// (uncompressed) bytes; carries the rejected length.
    #[error("Invalid transparent public key length: {0}")]
    InvalidTransparentPubKeyLength(usize),

    #[error("Slice conversion error: {0}")]
    TryFromSliceError(#[from] TryFromSliceError),

    // Container format errors
    /// The document is not framed by the expected CBOR tag: either the outer
    /// self-described-CBOR tag (RFC 8949 §3.4.6) or the ZeWIF tag is absent or
    /// carries the wrong value. Carries the expected and the found tag number.
    #[error("Unexpected CBOR tag: expected {expected}, found {found}")]
    UnexpectedTag { expected: u64, found: u64 },

    /// The tag content is not the expected `[version, payload]` array (wrong
    /// arity or indefinite length).
    #[error("Malformed ZeWIF container: {0}")]
    MalformedContainer(&'static str),

    /// The document declares a container version that this crate does not
    /// implement; carries the declared version.
    #[error("Unsupported ZeWIF container version: {0}")]
    UnsupportedVersion(u32),

    /// The payload is a well-formed CBOR item followed by additional bytes;
    /// the payload must be a single CBOR data item. Carries the number of
    /// unconsumed trailing bytes.
    #[error("Trailing data after ZeWIF payload: {0} bytes")]
    TrailingData(usize),

    /// The CBOR payload could not be decoded.
    #[error("CBOR decode error: {0}")]
    CborDecode(#[from] minicbor::decode::Error),

    /// The CBOR payload could not be encoded.
    #[error("CBOR encode error: {0}")]
    CborEncode(#[from] minicbor::encode::Error<Infallible>),
    /// Encryption of a secret store to the requested age recipients failed.
    #[cfg(feature = "encryption")]
    #[error("Secret store encryption failed: {0}")]
    SecretStoreEncryption(#[source] Box<age::EncryptError>),

    /// Decryption of an encrypted secret store failed.
    #[cfg(feature = "encryption")]
    #[error("Secret store decryption failed: {0}")]
    SecretStoreDecryption(#[from] age::DecryptError),

    /// The decrypted plaintext was not the CBOR encoding of a secret store.
    #[cfg(feature = "encryption")]
    #[error("Secret store decoding failed: {0}")]
    SecretStoreDecode(#[source] minicbor::decode::Error),
}

#[cfg(feature = "encryption")]
impl From<age::EncryptError> for Error {
    fn from(error: age::EncryptError) -> Self {
        Self::SecretStoreEncryption(Box::new(error))
    }
}

impl From<Infallible> for Error {
    fn from(e: Infallible) -> Self {
        match e {}
    }
}

pub type Result<T> = std::result::Result<T, Error>;
