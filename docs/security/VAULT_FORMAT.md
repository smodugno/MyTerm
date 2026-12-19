# MyTerm vault file, format v1

Status: **v1, implemented** in `crates/vault-format` (2026-11-28). Decision: ADR-0008. Threat model:
[`VAULT_THREAT_MODEL.md`](VAULT_THREAT_MODEL.md). Test vector: `crates/vault-format/tests/vectors/`.

This document is the specification. A reader or writer built only from it must interoperate with MyTerm; the test
vector (§12) is rebuilt byte for byte by an independent implementation to keep it that way.

## 1. Conventions

- All integers are unsigned and **little-endian**. `u8`, `u16`, `u32`, `u64` have 1, 2, 4, 8 bytes.
- Offsets are in bytes from the start of the file. `a || b` is concatenation.
- "Random" means from the operating system's cryptographic RNG, drawn fresh for every use.
- AEAD = XChaCha20-Poly1305 (draft-irtf-cfrg-xchacha-03): 32-byte key, 24-byte nonce, 16-byte tag appended after the
  ciphertext ("wrapped" values below are ciphertext || tag).
- CRC32 = CRC-32/ISO-HDLC (the zlib/IEEE 802.3 CRC; check value of `"123456789"` is `0xCBF43926`).

## 2. Key hierarchy

```
master password --NFC--> Argon2id(salt, m, t, p) --> KEK (32 B)     password slot: AEAD(KEK, DK)
device key (32 B, kept by the app in an OS store)                  device slot:   AEAD(device key, DK)
DK (random 32 B)                                                   payload:       AEAD(DK, framed + padded table)
```

- One DK per key generation. Every slot wraps the same DK. The KEK exists only while a slot is wrapped or unwrapped.
- `key_id` (16 random bytes) names the current DK. It changes whenever the DK changes (§10.3).

## 3. Preamble (every format version)

| Offset | Size | Field | Value |
|---|---|---|---|
| 0 | 8 | magic | ASCII `MYXVAULT` (`4d 59 58 56 41 55 4c 54`) |
| 8 | 2 | format | `u16`; this document: `1` |
| 10 | 2 | header_len | `u16`; number of header bytes before the checksum, so the checksum sits at offset `header_len`. `12 ≤ header_len ≤ 4096` |

These three fields keep their positions and meaning in every future format, so any reader can verify the checksum of
any version before it reports "newer format" (§9).

## 4. Format v1 header

### 4.1 Fixed part

| Offset | Size | Field | Rule |
|---|---|---|---|
| 0 | 12 | preamble | §3, format = 1 |
| 12 | 1 | suite | `1` = Argon2id (version 0x13) + XChaCha20-Poly1305. The only suite of format 1 |
| 13 | 1 | slot_count | `1..=4` |
| 14 | 16 | vault_id | Random at creation; kept for the life of the vault, including password changes |
| 30 | 16 | key_id | Random for each new DK (creation and every password change) |
| 46 | 8 | generation | `u64`; 1 after creation, +1 on every write |
| 54 | … | slots | `slot_count` slots, back to back |

### 4.2 Password slot (type 1), 114 bytes

| Offset in slot | Size | Field |
|---|---|---|
| 0 | 1 | type = `1` |
| 1 | 4 | m_kib (`u32`, Argon2 memory in KiB) |
| 5 | 4 | t (`u32`, passes) |
| 9 | 1 | p (`u8`, lanes) |
| 10 | 32 | salt (random) |
| 42 | 24 | wrap_nonce (random) |
| 66 | 48 | wrapped DK = AEAD(KEK, wrap_nonce, password-slot AAD, DK) |

### 4.3 Device slot (type 2), 89 bytes

| Offset in slot | Size | Field |
|---|---|---|
| 0 | 1 | type = `2` |
| 1 | 16 | device_key_id (random, chosen when the device key is made; not secret) |
| 17 | 24 | wrap_nonce (random) |
| 41 | 48 | wrapped DK = AEAD(device key, wrap_nonce, device-slot AAD, DK) |

### 4.4 Slot rules

- Slot 0 is the password slot. There is exactly one password slot, so opening with a password runs exactly one KDF.
- Slots 1..3 are device slots, at most 3, with distinct `device_key_id`s.
- Any other type, order, or a duplicate id makes the file **damaged**.
- `header_len` must equal `54 + 114 + 89 × (slot_count − 1)`. With one password slot it is 168; the maximum is 435.

## 5. Header checksum

At offset `header_len`: `u32` CRC32 over bytes `[0, header_len)`.

The checksum is **not** a security mechanism (anyone can recompute it). It exists to tell accidental damage
("damaged, use the backup") from a wrong password. Integrity against an attacker comes from the AEADs (§8).

## 6. Key derivation

- **Input**: the master password normalised to Unicode **NFC**, encoded as UTF-8. Without NFC, the same password typed
  on another OS (composed vs. decomposed accents) would fail. Empty passwords are refused; at most 4096 bytes before
  and after normalisation.
- **Function**: Argon2id, version 0x13 (RFC 9106), with `salt` from the slot, no secret, no associated data, output
  32 bytes = KEK. `p` lanes; `m_kib` KiB; `t` passes.
- **Ceiling (read and write)**: `m_kib ≤ 1048576` (1 GiB), `t ≤ 16`, `p ≤ 8`; and the Argon2 rules `p ≥ 1`, `t ≥ 1`,
  `m_kib ≥ 8 × p`. A header outside these is refused with **KDF settings out of range** before any KDF memory is
  allocated. A reader may apply tighter limits (policy, fuzzing), never looser.
- **Floor (write)**: a new vault or a password change uses at least `m_kib = 65536` (64 MiB) and `t = 3` (the RFC 9106
  low-memory profile). The writer refuses anything lower whatever the caller passes, including parameters read back
  from a file. A file below the floor (written elsewhere) still opens, is reported as below the floor, and the app
  re-keys it (§10.3) on the next password entry with fresh, calibrated parameters, never with the file's own.
- **Defaults** (proposed, see `docs/performance/VAULT_KDF.md`): `m = 256 MiB, t = 3, p = 1`; on machines with less than
  4 GiB of RAM `m = 64 MiB, t = 3, p = 1`. `p = 1` because the implementation computes lanes sequentially: more lanes
  cost the user time without costing an attacker more.
- **Calibration** (creation and password change only, never on open): keep `p`, raise `m` to the floor if it is
  below it; measure one derivation at
  `t = 3`; choose the smallest `t ≥ 3` with `t × (measured / 3) ≥ 500 ms`, capped at `t = 10`. The parameters travel in
  the file, so a vault made on a fast desktop opens on a slow laptop, just more slowly. Never below the floor.
- The derivation runs on a worker thread, never the UI thread. Its memory is wiped before it is freed.
- **Known limit: no cancellation.** A derivation cannot be interrupted once started; a file at the ceiling costs up to
  1 GiB and 16 passes. The app shows the parameters (`peek`) and asks before running anything well above the default,
  and "cancel" abandons the worker, whose memory stays allocated until it ends.
- **Unicode version.** NFC is stable for assigned code points, but a code point unassigned in the normaliser's Unicode
  version may normalise differently after an update, which would lock a user out. The normaliser's Unicode version is
  pinned by a test (currently 18.0.0), so an update is a deliberate change.

## 7. Body

| Offset | Size | Field |
|---|---|---|
| `H = header_len + 4` | 24 | payload_nonce (random, new for every write) |
| `H + 24` | `L − H − 40` | ciphertext of the framed plaintext |
| `L − 16` | 16 | tag |

where `L` is the file length. Rules:
- `L` is a multiple of **4096**, `L ≤ 64 MiB`, and `L ≥ H + 24 + 4 + 16`.
- Framed plaintext = `payload_len (u32) || payload || zero bytes`, exactly `L − H − 40` bytes long. The writer picks
  the smallest `L` that fits, so the file size reveals the payload size only to a 4 KiB granularity.
- After decryption: `payload_len ≤ plaintext length − 4`, and every padding byte is zero; otherwise **damaged**.
- The payload is opaque to the container. The store layer defines its contents (the versioned credential records,
  length-prefixed binary, never text formats that leave unwiped copies; provider pins of VAULT-102 when there is no
  keychain).

## 8. Associated data

- **Payload AAD** = header bytes `[0, header_len)` (everything before the checksum: magic, format, header_len, suite,
  slot_count, vault_id, key_id, generation and every slot byte). Any edit of the header, including adding, removing,
  reordering or editing a slot, or changing the generation, breaks the payload tag.
- **Slot AAD prefix** (43 bytes) = `magic (8) || format u16 (2) || suite u8 (1) || vault_id (16) || key_id (16)`.
- **Password-slot AAD** (85 bytes) = prefix `|| 0x01 || m_kib u32 || t u32 || p u8 || salt (32)`.
- **Device-slot AAD** (60 bytes) = prefix `|| 0x02 || device_key_id (16)`.
- Slot AADs leave out `header_len`, `slot_count` and `generation`, so a write (new generation) or a device-slot change
  does not need the KEK. They include `key_id`, so a slot cannot be moved to a header that names another DK.

## 9. Reading

A reader runs these checks in this order and stops at the first failure. Steps 1–7 touch no key material and allocate
nothing larger than the header, so the KDF never runs for a malformed file.

1. `L < 8`: if the bytes are a prefix of the magic → **damaged**, else → **not a vault**. Bytes 0–7 ≠ magic → **not a
   vault** (checked before the size, so a large file of another kind is "not a vault").
2. `L > 64 MiB` (or the caller's tighter limit) → **too large**.
3. `L < 12`, `header_len` outside `12..=4096`, or `L < header_len + 4` → **damaged**.
4. Checksum mismatch → **damaged**.
5. format = 0 → **damaged**; format > 1 → **newer format** (the file is never rewritten by this version).
6. Layout (§4: suite, slot_count, slot types and order, duplicate ids, `header_len` consistency) → **damaged**.
7. KDF parameters outside the ceiling (§6) → **KDF settings out of range**.
8. Length rules of §7 → **damaged**.
9. Unlock:
   - password: NFC → Argon2id → KEK → open the password slot; failure → **wrong password**; wipe the KEK.
   - device key: find the slot with this `device_key_id` and open it; no slot or failure → **wrong device key**.
10. Open the payload with the DK; failure → **damaged**. Framing (§7) wrong → **damaged**.

Never guess, never return part of a file. An unlocked vault that re-reads a file of the same vault with its DK checks
`vault_id` (other value → **other vault**) and `key_id` (other value → **re-keyed elsewhere, unlock again**) before
decrypting. Both are read from header bytes before any tag check, so anyone who can write the file can provoke them:
they choose a message, never an action (no dropped key, no deleted backup, no changed state). Re-reading also accepts
an authentic **older** generation; the store layer compares it with the last generation it saw (rollback, threat
model T4).

| Error class | Meaning for the user |
|---|---|
| not a vault | This is not a MyTerm vault file |
| damaged | The file is damaged; offer the backup copy. Also covers an edit, with a recomputed checksum, of a field that only the payload tag protects (generation, slot count, `header_len`, the slot list) |
| wrong password | The header checksum is intact and the master password does not unlock the password slot. An edit, with a recomputed checksum, of a slot-bound field (`vault_id`, `key_id`, KDF parameters, salt, wrap nonce, wrapped key) also lands here, so after repeated failures the app offers the backup too |
| wrong device key | The device key is not enrolled or does not unlock it; fall back to the password |
| newer format | Written by a newer MyTerm; update. Never rewritten |
| KDF settings out of range | Refused before allocating; the file asks for more than this reader allows |
| too large | Over 64 MiB |

## 10. Writing

### 10.1 Every write (seal)
- Same DK and slots; `generation` + 1; a new random `payload_nonce`; re-encrypt the whole framed plaintext. Sealing the
  same payload twice gives different bytes.
- The plaintext is written only into the pre-sized output buffer and encrypted there in place.
- A writer never writes an older format than it read.

### 10.2 Device slots
- Add: a new random `wrap_nonce`, wrap the current DK under the device key with the device-slot AAD, append the slot,
  `generation` + 1, re-seal (the header is the payload AAD).
- Remove: drop the slot, `generation` + 1, re-seal. This does not revoke a copy of the device key taken earlier; a
  re-key does.

### 10.3 Password change (re-key)
- **A new random DK, a new `key_id`, a new salt and a new `wrap_nonce`**, the new password slot, the payload re-encrypted
  under the new DK, `generation` + 1, `vault_id` kept.
- **Every device slot is dropped** (they wrap the old DK); the user enrols devices again.
- Reason: if only the KEK changed, an old copy of the file plus the old password would yield the DK, which would open
  every later file. With a new DK, neither the old password nor the old DK opens the new file. Old copies still open
  with the old password; the app says so, and deletes its own `.bak` after a successful re-key.
- A below-floor file (§6) is upgraded the same way, with the same password.

### 10.4 Randomness
Every salt, nonce, id and key is fresh from the OS RNG. XChaCha20's 24-byte nonce makes random nonces safe; there are
no counters to persist.

## 11. Limits

| Limit | Value |
|---|---|
| File size | ≤ 64 MiB, multiple of 4096 |
| Header (before checksum) | ≤ 4096 bytes in any format; v1: 168..435 |
| Slots | 1 password + up to 3 device |
| Argon2id | m ≤ 1 GiB, t ≤ 16, p ≤ 8 (read and write); write floor m ≥ 64 MiB, t ≥ 3 |
| Master password | 1..4096 UTF-8 bytes, before and after NFC |
| Payload | ≤ 64 MiB − `header_len` − 48 bytes (checksum 4, nonce 24, length prefix 4, tag 16) |

## 12. Test vector

`crates/vault-format/tests/vectors/v1.bin` (4096 bytes) with every input in `v1.json`: an NFD password
(`"…cafe\u0301"`, a decomposed é), floor parameters (64 MiB, t = 3, p = 1), one device slot, generation 3, and every value the writer
drew from its RNG (vault_id, key_id, salt, nonces, DK). `verify_vector.py` rebuilds the file from the JSON with
argon2-cffi (reference Argon2), libsodium (through PyNaCl) and zlib, and must produce identical bytes; it then reads the
file with a separate reader written from this document, with the password, the NFC password and the device key, and
checks the wrong-password, wrong-device-key, damaged and not-a-vault classes. CI runs it on every push and pull
request with hash-pinned wheels (`tests/vectors/requirements.txt`).

## 13. Future formats

- A new algorithm, a new KDF, or any layout change is a new `format` number. There is no negotiation inside a format.
- §3 is permanent: magic, `format` and `header_len` stay at offsets 0, 8 and 10, the checksum stays at `header_len`,
  and `header_len ≤ 4096`.
