//! Argon2id parameters, the read ceiling, the creation floor, calibration and the derivation itself
//! (VAULT_FORMAT.md §6).

use crate::{Error, Key32, MAX_PASSWORD_BYTES, new_key};
use argon2::{Algorithm, Argon2, Block, Params, Version};
use std::time::Duration;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};
use zeroize::Zeroizing;

/// Creation floor: memory in KiB (64 MiB, the RFC 9106 low-memory profile).
pub const FLOOR_M_KIB: u32 = 64 * 1024;
/// Creation floor: passes.
pub const FLOOR_T: u32 = 3;
/// Read and creation ceiling: memory in KiB (1 GiB).
pub const CEILING_M_KIB: u32 = 1024 * 1024;
/// Read and creation ceiling: passes.
pub const CEILING_T: u32 = 16;
/// Read and creation ceiling: lanes.
pub const CEILING_P: u8 = 8;
/// Calibration target for one derivation on the creating machine.
pub const CALIBRATION_TARGET: Duration = Duration::from_millis(500);
/// Calibration never raises the passes above this.
pub const CALIBRATION_MAX_T: u32 = 10;

/// Argon2id cost parameters as stored in a password slot.
///
/// A value from [`KdfParams::new`], the constants or [`KdfParams::calibrated`] is always at or above the creation
/// floor. A value read from a file ([`crate::peek`], [`crate::Unlocked::info`]) can be anything up to the ceiling;
/// [`crate::create`] and [`crate::Unlocked::rekey`] refuse it if it is below the floor.
#[derive(Debug, Clone, Copy)]
pub struct KdfParams {
    m_kib: u32,
    t: u32,
    p: u8,
    /// Set only by the test-only constructor: lets `create`/`rekey` accept below-floor values in tests.
    test_only: bool,
}

/// Equality compares the Argon2id parameters only.
impl PartialEq for KdfParams {
    fn eq(&self, other: &Self) -> bool {
        (self.m_kib, self.t, self.p) == (other.m_kib, other.t, other.p)
    }
}

impl Eq for KdfParams {}

impl KdfParams {
    /// Default for new vaults: 256 MiB, 3 passes, 1 lane (proposed; see docs/performance/VAULT_KDF.md).
    pub const DEFAULT: KdfParams = KdfParams {
        m_kib: 256 * 1024,
        t: 3,
        p: 1,
        test_only: false,
    };
    /// Default on machines with less than 4 GiB of RAM: 64 MiB, 3 passes, 1 lane (the floor).
    pub const LOW_MEMORY: KdfParams = KdfParams {
        m_kib: FLOOR_M_KIB,
        t: FLOOR_T,
        p: 1,
        test_only: false,
    };

    /// Parameters for a new vault or a password change. Refused below the floor (64 MiB, t = 3) or above the
    /// ceiling (1 GiB, t = 16, p = 8).
    pub fn new(m_kib: u32, t: u32, p: u8) -> Result<KdfParams, Error> {
        let params = KdfParams::from_raw(m_kib, t, p);
        if m_kib < FLOOR_M_KIB || t < FLOOR_T || !params.within(&Limits::default()) {
            return Err(Error::ParamsNotAllowed);
        }
        Ok(params)
    }

    /// Test-only: any valid Argon2id parameters up to the ceiling, including far below the floor, so tests run fast.
    /// Only values made here pass the floor check of `create`/`rekey`.
    #[cfg(feature = "insecure-test-hooks")]
    pub fn insecure_for_tests(m_kib: u32, t: u32, p: u8) -> KdfParams {
        let params = KdfParams {
            m_kib,
            t,
            p,
            test_only: true,
        };
        assert!(
            params.within(&Limits::default()),
            "invalid Argon2id parameters"
        );
        params
    }

    /// [`KdfParams::DEFAULT`], or [`KdfParams::LOW_MEMORY`] when the machine has less than 4 GiB of RAM.
    pub fn for_total_memory(total_ram_bytes: u64) -> KdfParams {
        if total_ram_bytes < 4 << 30 {
            KdfParams::LOW_MEMORY
        } else {
            KdfParams::DEFAULT
        }
    }

    /// Calibration (creation and password change only): keep `p`, raise `m` to the floor if it is below it, and raise
    /// the passes from 3 so that one derivation takes at least [`CALIBRATION_TARGET`] on this machine, capped at
    /// [`CALIBRATION_MAX_T`]. `elapsed_at_t3` is the measured time of one derivation with the resulting `m`/`p` and
    /// t = 3 (the caller owns the clock; see [`kdf_probe`]). Argon2 time is linear in the passes. The result is never
    /// below the floor, whatever `self` was (for example parameters read from a weak file).
    pub fn calibrated(self, elapsed_at_t3: Duration) -> KdfParams {
        let target = CALIBRATION_TARGET.as_nanos();
        let base = elapsed_at_t3.as_nanos().max(1);
        let t = (3 * target).div_ceil(base);
        let t = u32::try_from(t)
            .unwrap_or(u32::MAX)
            .clamp(FLOOR_T, CALIBRATION_MAX_T);
        KdfParams {
            t,
            m_kib: self.m_kib.max(FLOOR_M_KIB),
            ..self
        }
    }

    /// Memory in KiB.
    pub fn m_kib(&self) -> u32 {
        self.m_kib
    }

    /// Passes.
    pub fn t(&self) -> u32 {
        self.t
    }

    /// Lanes.
    pub fn p(&self) -> u8 {
        self.p
    }

    /// True when the parameters are below the creation floor (a file written elsewhere with weaker settings). Such a
    /// file opens; the app re-keys it on the next password entry with fresh parameters
    /// (`KdfParams::for_total_memory(..).calibrated(..)`), never with the file's own.
    pub fn below_floor(&self) -> bool {
        self.m_kib < FLOOR_M_KIB || self.t < FLOOR_T
    }

    /// Valid Argon2id parameters within `limits` (the absolute rules: p ≥ 1, t ≥ 1, m ≥ 8·p KiB).
    pub(crate) fn within(&self, limits: &Limits) -> bool {
        let limits = limits.clamped();
        (1..=limits.max_p).contains(&self.p)
            && (1..=limits.max_t).contains(&self.t)
            && self.m_kib >= 8 * u32::from(self.p)
            && self.m_kib <= limits.max_m_kib
    }

    pub(crate) fn from_raw(m_kib: u32, t: u32, p: u8) -> KdfParams {
        KdfParams {
            m_kib,
            t,
            p,
            test_only: false,
        }
    }

    /// May `create`/`rekey` write these parameters? At or above the floor and within the ceiling; below the floor
    /// only for values from the test-only constructor.
    pub(crate) fn allowed_for_writing(&self) -> bool {
        self.within(&Limits::default()) && (!self.below_floor() || self.test_only)
    }
}

/// What a reader accepts. The defaults are the format's ceiling; a caller may only tighten them (for example a
/// policy, or a fuzz target that must stay within a small memory budget). Looser values are clamped to the ceiling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Largest accepted Argon2 memory in KiB.
    pub max_m_kib: u32,
    /// Largest accepted number of passes.
    pub max_t: u32,
    /// Largest accepted number of lanes.
    pub max_p: u8,
    /// Largest accepted file length in bytes.
    pub max_file_len: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_m_kib: CEILING_M_KIB,
            max_t: CEILING_T,
            max_p: CEILING_P,
            max_file_len: crate::MAX_FILE_LEN,
        }
    }
}

impl Limits {
    pub(crate) fn clamped(&self) -> Limits {
        Limits {
            max_m_kib: self.max_m_kib.min(CEILING_M_KIB),
            max_t: self.max_t.min(CEILING_T),
            max_p: self.max_p.min(CEILING_P),
            max_file_len: self.max_file_len.min(crate::MAX_FILE_LEN),
        }
    }
}

/// The master password as the KDF sees it: NFC-normalised UTF-8, at most [`MAX_PASSWORD_BYTES`]. Built in one
/// pre-sized zeroizing buffer, so growing it never leaves an unwiped copy. `None` if empty or too long.
pub(crate) fn normalize(password: &str) -> Option<Zeroizing<String>> {
    if password.is_empty() || password.len() > MAX_PASSWORD_BYTES {
        return None;
    }
    // Almost every real password is already NFC: copy it as is, without the normalising iterator (whose small
    // internal buffers are not wiped).
    if is_nfc_quick(password.chars()) == IsNormalized::Yes {
        let mut out = Zeroizing::new(String::with_capacity(password.len()));
        out.push_str(password);
        return Some(out);
    }
    // NFC expands UTF-8 by at most a factor of 3 (Unicode normalization stability bound).
    let mut out = Zeroizing::new(String::with_capacity(password.len() * 3));
    for c in password.nfc() {
        if out.len() + c.len_utf8() > out.capacity() {
            return None;
        }
        out.push(c);
    }
    (out.len() <= MAX_PASSWORD_BYTES).then_some(out)
}

/// Argon2id(NFC password, salt, params) → 32-byte KEK. The Argon2 memory is our own zeroizing buffer, wiped before
/// it is freed (the crate does not wipe its own allocation).
pub(crate) fn derive(
    password_nfc: &[u8],
    salt: &[u8; 32],
    params: &KdfParams,
) -> Result<Key32, Error> {
    if !params.within(&Limits::default()) {
        return Err(Error::ParamsOutOfRange);
    }
    let argon_params = Params::new(params.m_kib, params.t, u32::from(params.p), Some(32))
        .map_err(|_| Error::ParamsOutOfRange)?;
    let blocks_len = argon_params.block_count();
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, argon_params);
    let mut blocks: Vec<Block> = Vec::new();
    blocks
        .try_reserve_exact(blocks_len)
        .map_err(|_| Error::OutOfMemory)?;
    blocks.resize(blocks_len, Block::new());
    let mut blocks = Zeroizing::new(blocks);
    let mut kek = new_key();
    argon
        .hash_password_into_with_memory(password_nfc, salt, &mut kek[..], &mut blocks[..])
        .map_err(|_| Error::ParamsOutOfRange)?;
    Ok(kek)
}

/// One derivation with `params` on a fixed dummy password and salt, for timing (calibration, benchmarks). The
/// output is wiped. The caller measures the elapsed time.
pub fn kdf_probe(params: &KdfParams) -> Result<(), Error> {
    derive(b"MyTerm calibration probe", &[0x5a; 32], params).map(drop)
}
