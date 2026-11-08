//! Cryptopals Set 1, Challenge 3: Single-byte XOR cipher
//!
//! # Overall Strategy
//! 1. **Observe**: Look at the ciphertext for structure, such as repeated bytes.
//! 2. **Hypothesize**: Assume something about the plaintext (here: that the most
//!    frequent byte is a space).
//! 3. **Derive the key** from that assumption using XOR's self-inverse property.
//! 4. **Decrypt & verify**: Apply the key to the whole ciphertext and check whether the
//!    result looks like the expected plaintext.
//!
//! # Core Cypherpunk Lessons Learned
//! 1. **Small key space**: Few keys means brute force is trivial. The hard part is
//!    recognizing the right answer among the candidates.
//! 2. **Statistics survive the cipher**: A fixed key leaves the plaintext's statistical
//!    fingerprint intact in the ciphertext, and that leak is what we exploit.
//! 3. **Known plaintext reveals the key**: XOR undoes itself, so one known
//!    plaintext/ciphertext pair is enough to recover the key. Predictable
//!    messages are a weakness in real systems too.
//! 4. **Judge by degree, not by hard rules**: Telling right from wrong is better done
//!    with a graded score of how plausible a candidate is than with fixed yes/no rules.
//! 5. **The attack rests on an assumption**: Our success depended on knowing what kind
//!    of plaintext to expect. Without that prior there is nothing to compare against.
//! 6. **Kerckhoffs's principle**: The attack used only the algorithm and the
//!    ciphertext, so security has to rest on the key alone.
//! 7. **Bytes vs. representations**: Bits are the data. Hex, chars and numbers are just
//!    different views of them.

use crate::set1::challenge1::hex_to_bytes;

const ENCODED_STRING: &str = "1b37373331363f78151b7f2b783431333d78397828372d363c78373e783a393b3736";

pub fn single_byte_xor(bytes: &[u8], key: u8) -> Vec<u8> {
    bytes.iter().map(|byte| byte ^ key).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn explore_assumed_space_key() {
        let mut count_map = HashMap::new();
        for chunk in ENCODED_STRING.as_bytes().chunks(2) {
            count_map.entry(chunk).and_modify(|count| {*count += 1}).or_insert(1);
            print!("{}{} ", chunk[0] as char, chunk[1] as char);
        }
        println!();
        println!("{:?}", count_map);

        let cipher_bytes = hex_to_bytes(ENCODED_STRING);

        // Assumption: the cipher byte 0x78 stands for the plaintext char ' '
        let assumed_cipher_byte: u8 = 0x78;
        let assumed_plain_byte = b' ';

        let key = assumed_cipher_byte ^ assumed_plain_byte;
        println!("assumed key: {:#04x}", key);

        let plain_bytes = single_byte_xor(&cipher_bytes, key);
        println!("{}", String::from_utf8_lossy(&plain_bytes));

        for candidate_key in [0x00, 0x01, 0x41, 0x77, key] {
            let candidate = single_byte_xor(&cipher_bytes, candidate_key);
            println!("{:#04x}: {:?}", candidate_key, String::from_utf8_lossy(&candidate));
        }
    }
}
