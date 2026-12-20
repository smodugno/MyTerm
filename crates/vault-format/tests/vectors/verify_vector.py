#!/usr/bin/env python3
"""Independent check of the MyTerm vault format v1 test vector (docs/security/VAULT_FORMAT.md).

Second implementation, written from the spec, sharing no code with the Rust crate:
  - Argon2id: argon2-cffi (the reference C implementation)
  - XChaCha20-Poly1305: libsodium through PyNaCl
  - CRC-32: zlib; NFC: unicodedata

It (1) rebuilds v1.bin byte for byte from the inputs in v1.json and (2) parses and decrypts v1.bin as a reader.

Setup (a throw-away virtual environment, nothing installed system-wide):
    python3 -m venv target/vault-vectors-venv
    target/vault-vectors-venv/bin/pip install argon2-cffi pynacl
    target/vault-vectors-venv/bin/python -I crates/vault-format/tests/vectors/verify_vector.py
"""

import json
import os
import struct
import sys
import unicodedata
import zlib

from argon2.low_level import Type, hash_secret_raw
from nacl.bindings import (
    crypto_aead_xchacha20poly1305_ietf_decrypt as xdecrypt,
    crypto_aead_xchacha20poly1305_ietf_encrypt as xencrypt,
)
from nacl.exceptions import CryptoError

MAGIC = b"MYXVAULT"
FORMAT = 1
SUITE = 1
PAD = 4096
FIXED_LEN = 54
PASSWORD_SLOT_LEN = 114
DEVICE_SLOT_LEN = 89

HERE = os.path.dirname(os.path.abspath(__file__))


def kek(password: str, kdf: dict, salt: bytes) -> bytes:
    nfc = unicodedata.normalize("NFC", password).encode("utf-8")
    assert kdf["algorithm"] == "argon2id" and kdf["version"] == 19
    return hash_secret_raw(
        nfc, salt, time_cost=kdf["t"], memory_cost=kdf["m_kib"], parallelism=kdf["p"],
        hash_len=32, type=Type.ID, version=19,
    )


def slot_aad_prefix(vault_id: bytes, key_id: bytes) -> bytes:
    return MAGIC + struct.pack("<HB", FORMAT, SUITE) + vault_id + key_id


def password_aad(vault_id, key_id, kdf, salt) -> bytes:
    return slot_aad_prefix(vault_id, key_id) + struct.pack("<BIIB", 1, kdf["m_kib"], kdf["t"], kdf["p"]) + salt


def device_aad(vault_id, key_id, dev_id) -> bytes:
    return slot_aad_prefix(vault_id, key_id) + bytes([2]) + dev_id


def build(j: dict) -> bytes:
    h = lambda k: bytes.fromhex(k)  # noqa: E731
    vault_id, key_id, dk = h(j["vault_id"]), h(j["key_id"]), h(j["data_key"])
    kdf = j["kdf"]
    salt, pw_nonce = h(j["password_slot"]["salt"]), h(j["password_slot"]["wrap_nonce"])
    dev_id, dev_key, dev_nonce = (h(j["device_slot"][k]) for k in ("id", "key", "wrap_nonce"))

    header_len = FIXED_LEN + PASSWORD_SLOT_LEN + DEVICE_SLOT_LEN
    header = MAGIC + struct.pack("<HHBB", FORMAT, header_len, SUITE, 2) + vault_id + key_id
    header += struct.pack("<Q", j["generation"])
    wrapped = xencrypt(dk, password_aad(vault_id, key_id, kdf, salt), pw_nonce, kek(j["password"], kdf, salt))
    header += struct.pack("<BIIB", 1, kdf["m_kib"], kdf["t"], kdf["p"]) + salt + pw_nonce + wrapped
    wrapped = xencrypt(dk, device_aad(vault_id, key_id, dev_id), dev_nonce, dev_key)
    header += bytes([2]) + dev_id + dev_nonce + wrapped
    assert len(header) == header_len
    head = header + struct.pack("<I", zlib.crc32(header))

    payload = h(j["payload"])
    minimum = len(head) + 24 + 4 + len(payload) + 16
    total = -(-minimum // PAD) * PAD
    plaintext = struct.pack("<I", len(payload)) + payload
    plaintext += bytes(total - len(head) - 24 - 16 - len(plaintext))
    nonce = h(j["payload_nonce"])
    return head + nonce + xencrypt(plaintext, header, nonce, dk)


def read(data: bytes, password: str = None, device: tuple = None) -> bytes:
    """A reader written from the spec. Returns the payload or raises ValueError(class)."""
    if len(data) < 8:
        raise ValueError("Damaged" if MAGIC.startswith(data) else "NotAVault")
    if data[:8] != MAGIC:
        raise ValueError("NotAVault")
    if len(data) > 64 << 20:
        raise ValueError("TooLarge")
    if len(data) < 12:
        raise ValueError("Damaged")
    fmt, header_len = struct.unpack_from("<HH", data, 8)
    if not 12 <= header_len <= 4096 or len(data) < header_len + 4:
        raise ValueError("Damaged")
    if zlib.crc32(data[:header_len]) != struct.unpack_from("<I", data, header_len)[0]:
        raise ValueError("Damaged")
    if fmt != FORMAT:
        raise ValueError("Damaged" if fmt == 0 else "NewerFormat")
    suite, slots = data[12], data[13]
    vault_id, key_id = data[14:30], data[30:46]
    if suite != SUITE or not 1 <= slots <= 4 or data[54] != 1:
        raise ValueError("Damaged")
    m_kib, t, p = struct.unpack_from("<IIB", data, 55)
    if not (1 <= p <= 8 and 1 <= t <= 16 and 8 * p <= m_kib <= 1 << 20):
        raise ValueError("ParamsOutOfRange")
    kdf = {"algorithm": "argon2id", "version": 19, "m_kib": m_kib, "t": t, "p": p}
    salt, pw_nonce, pw_wrapped = data[64:96], data[96:120], data[120:168]
    devices, at = [], 168
    for _ in range(slots - 1):
        if data[at] != 2:
            raise ValueError("Damaged")
        devices.append((data[at + 1: at + 17], data[at + 17: at + 41], data[at + 41: at + 89]))
        at += DEVICE_SLOT_LEN
    if at != header_len:
        raise ValueError("Damaged")
    body = header_len + 4
    if len(data) % PAD or len(data) < body + 24 + 4 + 16:
        raise ValueError("Damaged")
    try:
        if password is not None:
            dk = xdecrypt(pw_wrapped, password_aad(vault_id, key_id, kdf, salt), pw_nonce,
                          kek(password, kdf, salt))
        else:
            dev_id, dev_key = device
            slot = next((s for s in devices if s[0] == dev_id), None)
            if slot is None:
                raise ValueError("WrongDeviceKey")
            dk = xdecrypt(slot[2], device_aad(vault_id, key_id, dev_id), slot[1], dev_key)
    except CryptoError:
        raise ValueError("WrongPassword" if password is not None else "WrongDeviceKey")
    try:
        plaintext = xdecrypt(data[body + 24:], data[:header_len], data[body: body + 24], dk)
    except CryptoError:
        raise ValueError("Damaged")
    (n,) = struct.unpack_from("<I", plaintext, 0)
    if n > len(plaintext) - 4 or any(plaintext[4 + n:]):
        raise ValueError("Damaged")
    return plaintext[4: 4 + n]


def main() -> int:
    with open(os.path.join(HERE, "v1.json"), encoding="utf-8") as f:
        j = json.load(f)
    with open(os.path.join(HERE, "v1.bin"), "rb") as f:
        pinned = f.read()

    rebuilt = build(j)
    assert len(rebuilt) == j["file_len"] == len(pinned), (len(rebuilt), len(pinned))
    assert rebuilt == pinned, "rebuilt file differs from v1.bin"
    print(f"rebuild: OK ({len(pinned)} bytes, byte-identical to v1.bin)")

    payload = bytes.fromhex(j["payload"])
    assert read(pinned, password=j["password"]) == payload
    assert read(pinned, password=unicodedata.normalize("NFC", j["password"])) == payload
    print("read with master password (NFD and NFC input): OK")
    dev = (bytes.fromhex(j["device_slot"]["id"]), bytes.fromhex(j["device_slot"]["key"]))
    assert read(pinned, device=dev) == payload
    print("read with device key: OK")

    def expect(data, cls, **kw):
        try:
            read(data, **kw)
        except ValueError as e:
            assert str(e) == cls, (str(e), cls)
            return
        raise AssertionError("expected " + cls)

    expect(pinned, "WrongPassword", password="wrong password")
    expect(pinned, "WrongDeviceKey", device=(dev[0], bytes(32)))
    flipped = bytearray(pinned)
    flipped[20] ^= 1
    expect(bytes(flipped), "Damaged", password=j["password"])
    flipped = bytearray(pinned)
    flipped[-1] ^= 1
    expect(bytes(flipped), "Damaged", device=dev)
    expect(pinned[:-1], "Damaged", device=dev)
    expect(b"PK\x03\x04" + pinned[4:], "NotAVault", device=dev)
    print("negative checks (wrong password, wrong device key, flipped header, flipped tag, truncation, magic): OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
