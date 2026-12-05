//! Independently hash single-bit and segmented test inputs using RustCrypto GHASH.
use ghash::{GHash, universal_hash::UniversalHash};
fn main() {
    for case in 0usize..384 {
        let mut key = [0u8; 16];
        let mut block = [0u8; 16];
        let bytes = core::array::from_fn::<_, 81, _>(|j| (j * 37 + case * 71 + 109) as u8);
        if case < 128 {
            key[case / 8] = 1 << (case % 8);
        } else {
            key = core::array::from_fn(|j| (j * 19 + case + 149) as u8);
        }
        if (128..256).contains(&case) {
            block[(case - 128) / 8] = 1 << (case % 8);
        } else {
            block = core::array::from_fn(|j| (j * 59 + case + 73) as u8);
        }
        let mut state = GHash::new(&key.into());
        state.update(&[block.into()]);
        if case >= 256 {
            let split = case - 256;
            state.update_padded(&bytes[3..3 + split % 66]);
            state.update_padded(&bytes[7..7 + (split * 7) % 66]);
            state.update_padded(&block);
        }
        println!(
            "{}",
            state
                .finalize()
                .iter()
                .map(u8::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
}
