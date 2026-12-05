# Makoto GHASH

This Kamotsu library computes GHASH for GCM over GF(2¹²⁸), using the bit order and reduction polynomial in NIST SP 800-38D. The portable Makoto implementation processes each 16-byte block in 128 fixed iterations, using two 64-bit words for each field element. It requires no I/O capabilities or runtime dependencies.

Initialize a state with `ghash::new(&subkey)` and absorb full blocks with `ghash::update(&mut state, &block)`. To absorb an independently padded byte string, call `ghash::update_padded(&mut state, &bytes)`. The range form takes a half-open interval, returns its acceptance status, and preserves the accumulator when a range is invalid. `ghash::finalize(&state)` returns the raw 16-byte GHASH value, keeping the caller-owned state available for further updates.

For GCM, pad AAD and ciphertext in separate calls, then absorb the single block containing their original bit lengths in big-endian order. The cipher supplies the subkey and masks the final tag.

## Verification

```sh
kamotsu --package conformance test --native
python3 conformance/compare.py
```

The tests cover the published GCM field product and length block, empty ranges and invalid range handling. The differential harness compares both Makoto backends against the locked RustCrypto `ghash = 0.6.0` for every single key bit, every single block bit and 128 separately padded segment pairs. The reference Cargo package is only used by the tests.

Licensed under Apache-2.0.
