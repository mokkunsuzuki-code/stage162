# MIT License © 2025 Motohiro Suzuki

# QSP Stage162 Specification
## Interoperability Verification Harness (Research Grade)

---

## 1. Overview

Stage162 defines an **interoperability verification harness** for QSP
(Quantum Secure Protocol).

The purpose of this stage is to verify that a QSP implementation
behaves correctly **as a black box**, based solely on:

- Serialized handshake transcripts
- Fixed test vectors
- Deterministic verification rules

This stage intentionally **does not implement cryptography**.
Instead, it provides a language-independent correctness oracle.

---

## 2. Design Goals

Stage162 is designed to satisfy the following goals:

1. Treat implementations as black boxes
2. Verify correctness using only input/output behavior
3. Produce machine-readable verification results (JSON)
4. Support negative test cases explicitly
5. Enable cross-language reimplementation (Python, Rust, C++, etc.)

---

## 3. Inputs

The harness accepts inputs in JSON format.

### 3.1 Vector Source

Inputs are provided either as:

- A JSON file (`--vectors <path>`)
- Standard input (`--stdin`)

The JSON may contain:

- A single test case
- A list of test cases
- A wrapper object containing `vectors`, `cases`, or `tests`

---

### 3.2 Handshake Structure

Each test case contains a `handshake` section with:

- `fixed_inputs`
  - `client_nonce_hex`
  - `session_id_u64`
- `transcript`
  - `chlo_hex`
  - `shlo_hex`
- `derived`
  - `session_key_hex` (expected result)

---

## 4. Verification Steps

The harness performs the following checks:

1. TLV parsing of CHLO and SHLO
2. Sanity checks against fixed inputs
3. Signature verification using canonical TLV body bytes
4. Session key derivation using:
   - toy KEM rule
   - optional QKD material
   - HKDF-SHA256

---

## 5. Negative Test Cases (Mandatory)

Each vector MUST include a `negative` section.

The following failures MUST be detected:

1. Tampered signature must not verify
2. Truncated TLV must fail parsing
3. Invalid wire magic header must fail decoding

Failure to detect any negative case results in verification failure.

---

## 6. Output Format

The harness outputs a single JSON object:

```json
{
  "ok": true | false,
  "stage": "162",
  "source": { ... },
  "checks": [
    { "name": "...", "ok": true | false, "detail": "..." }
  ],
  "derived": { "session_key_hex": "..." },
  "errors": [ "..." ]
}
7. Security Notes
This stage is not a security proof.

Cryptographic primitives may be stubbed

KEM rules are simplified

QKD material may be simulated

Stage162 exists solely to establish behavioral correctness
and interoperability guarantees.

8. Status
Stage162 is complete.

Subsequent stages (Stage163+) may reimplement the same harness
in other programming languages.