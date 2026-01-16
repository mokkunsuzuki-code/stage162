# MIT License © 2025 Motohiro Suzuki

# QSP Stage162
## Interoperability Verification Harness

Stage162 provides a **language-independent verification harness**
for QSP (Quantum Secure Protocol).

It verifies QSP implementations **as black boxes**, using
predefined handshake vectors and deterministic checks.

---

## What Stage162 Does

- Verifies CHLO / SHLO TLV parsing
- Verifies canonical signature checks
- Derives session keys deterministically
- Enforces negative test cases
- Produces machine-readable JSON reports

---

## What Stage162 Does NOT Do

- Does not implement cryptography
- Does not define security strength
- Does not require implementation details

---

## Why Stage162 Matters

Stage162 enables:

- Cross-language interoperability testing
- Third-party verification
- Research-grade reproducibility
- Future standardization efforts

Any language that conforms to this harness
can be verified against the same vectors.

---

## Example (Python)

```bash
PYTHONPATH=. python3 interop/run_python.py \
  --vectors tests/vectors/stage161_vectors.json \
  --case-index 0
Example (Rust Skeleton)
bash
コードをコピーする
cargo run -- --vectors ../tests/vectors/stage161_vectors.json --case-index 0
Status
Stage162: ✅ Complete

Stage163: Rust / C++ reimplementation in progress

License
MIT License © 2025 Motohiro Suzuki