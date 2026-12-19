//! Error classes. Opening a file reports exactly one of them and never guesses (VAULT_FORMAT.md §9).

use std::fmt;

/// Why an operation on a vault file failed.
///
/// The classes the app must tell apart when opening are [`Error::NotAVault`], [`Error::Damaged`],
/// [`Error::WrongPassword`], [`Error::NewerFormat`], [`Error::ParamsOutOfRange`] and [`Error::TooLarge`]. None of
/// them carries secret material, a length of a secret, or timing information.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The bytes do not start with the vault magic: this is not a MyTerm vault file.
    NotAVault,
    /// The file is a vault but is damaged: truncated, header checksum wrong, layout invalid, or the payload does not
    /// authenticate under a key that did unwrap. Offer the backup copy.
    Damaged,
    /// The header checksum is intact but the master password does not unwrap the data key. An edit of a slot-bound
    /// header field with a recomputed checksum also lands here, so repeated failures should offer the backup too.
    WrongPassword,
    /// The header is intact but no device slot with this device key's id exists, or the key does not unwrap it.
    WrongDeviceKey,
    /// The header is intact and was written by a newer format version. Never rewritten by this version.
    NewerFormat {
        /// The format number in the file.
        format: u16,
    },
    /// The header is intact but its KDF parameters are outside what this reader accepts (above the ceiling, or not
    /// valid Argon2id parameters). Refused before any KDF memory is allocated.
    ParamsOutOfRange,
    /// The file or the payload is larger than the format allows (64 MiB file).
    TooLarge,
    /// The file belongs to a different vault (another `vault_id`) than the unlocked one. Unauthenticated: read from
    /// header bytes before any tag check, so it is a hint for the message, never a reason to change stored state.
    OtherVault,
    /// The file was re-keyed (new data key) after this vault was unlocked; unlock it again. Unauthenticated, like
    /// [`Error::OtherVault`].
    StaleKey,
    /// The new master password is empty or longer than [`crate::MAX_PASSWORD_BYTES`] after NFC normalisation.
    InvalidPassword,
    /// The requested KDF parameters are below the creation floor or above the ceiling.
    ParamsNotAllowed,
    /// All device slots are in use ([`crate::MAX_DEVICE_SLOTS`]).
    SlotsFull,
    /// A device slot with this device key id already exists.
    DuplicateDeviceSlot,
    /// No device slot with this device key id exists.
    NoSuchDeviceSlot,
    /// The generation counter would overflow.
    GenerationOverflow,
    /// The operating system's random number generator failed.
    Rng,
    /// The KDF memory could not be reserved.
    OutOfMemory,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Error::NotAVault => "not a MyTerm vault file",
            Error::Damaged => "the vault file is damaged",
            Error::WrongPassword => "wrong master password",
            Error::WrongDeviceKey => "this device key does not unlock the vault",
            Error::NewerFormat { format } => {
                return write!(
                    f,
                    "the vault file uses format {format}, which is newer than this version of MyTerm supports"
                );
            }
            Error::ParamsOutOfRange => {
                "the vault file asks for key-derivation settings outside the accepted range"
            }
            Error::TooLarge => "the vault file is too large",
            Error::OtherVault => "the file belongs to a different vault",
            Error::StaleKey => "the vault was re-keyed since it was unlocked; unlock it again",
            Error::InvalidPassword => "the master password is empty or too long",
            Error::ParamsNotAllowed => {
                "the key-derivation settings are outside the allowed range for a new vault"
            }
            Error::SlotsFull => "all device slots are in use",
            Error::DuplicateDeviceSlot => "this device is already enrolled",
            Error::NoSuchDeviceSlot => "this device is not enrolled",
            Error::GenerationOverflow => "the vault generation counter is exhausted",
            Error::Rng => "the system random number generator failed",
            Error::OutOfMemory => "not enough memory for the key derivation",
        };
        f.write_str(text)
    }
}

impl std::error::Error for Error {}
