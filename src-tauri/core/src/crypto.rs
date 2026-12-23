//! Primitif untuk cadangan terenkripsi, diimplementasikan sendiri agar tidak
//! menambah dependensi: ChaCha20 (RFC 8439, nonce 96-bit) dan HMAC-SHA256
//! (RFC 2104) di atas sha2 yang sudah dipakai. Skema: PBKDF2-HMAC-SHA256
//! menurunkan 64 byte kunci (32 enkripsi + 32 MAC), lalu encrypt-then-MAC.

use sha2::{Digest, Sha256};

fn quarter_round(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    s[a] = s[a].wrapping_add(s[b]); s[d] = (s[d] ^ s[a]).rotate_left(16);
    s[c] = s[c].wrapping_add(s[d]); s[b] = (s[b] ^ s[c]).rotate_left(12);
    s[a] = s[a].wrapping_add(s[b]); s[d] = (s[d] ^ s[a]).rotate_left(8);
    s[c] = s[c].wrapping_add(s[d]); s[b] = (s[b] ^ s[c]).rotate_left(7);
}

fn chacha20_block(key: &[u8; 32], nonce: &[u8; 12], counter: u32) -> [u8; 64] {
    let word = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let mut state = [0u32; 16];
    state[0..4].copy_from_slice(&[0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574]); // "expand 32-byte k"
    for i in 0..8 { state[4 + i] = word(&key[i * 4..i * 4 + 4]); }
    state[12] = counter;
    for i in 0..3 { state[13 + i] = word(&nonce[i * 4..i * 4 + 4]); }
    let mut work = state;
    for _ in 0..10 {
        quarter_round(&mut work, 0, 4, 8, 12);
        quarter_round(&mut work, 1, 5, 9, 13);
        quarter_round(&mut work, 2, 6, 10, 14);
        quarter_round(&mut work, 3, 7, 11, 15);
        quarter_round(&mut work, 0, 5, 10, 15);
        quarter_round(&mut work, 1, 6, 11, 12);
        quarter_round(&mut work, 2, 7, 8, 13);
        quarter_round(&mut work, 3, 4, 9, 14);
    }
    let mut out = [0u8; 64];
    for i in 0..16 {
        out[i * 4..i * 4 + 4].copy_from_slice(&work[i].wrapping_add(state[i]).to_le_bytes());
    }
    out
}

/// XOR data dengan aliran kunci ChaCha20 (enkripsi = dekripsi). Penghitung blok mulai dari 0.
pub fn chacha20_xor(key: &[u8; 32], nonce: &[u8; 12], data: &mut [u8]) {
    for (i, chunk) in data.chunks_mut(64).enumerate() {
        let stream = chacha20_block(key, nonce, i as u32);
        for (b, k) in chunk.iter_mut().zip(stream.iter()) { *b ^= k; }
    }
}

pub fn hmac_sha256(key: &[u8], parts: &[&[u8]]) -> [u8; 32] {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        block[..32].copy_from_slice(&Sha256::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let mut inner = Sha256::new();
    inner.update(block.map(|b| b ^ 0x36));
    for p in parts { inner.update(p); }
    let mut outer = Sha256::new();
    outer.update(block.map(|b| b ^ 0x5c));
    outer.update(inner.finalize());
    outer.finalize().into()
}

/// Perbandingan waktu-tetap untuk MAC.
pub fn same_bytes(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Dekode base64 standar (dengan padding); None bila ada karakter asing / bentuk salah.
pub fn base64_decode(s: &str) -> Option<Vec<u8>> {
    let bytes = s.as_bytes();
    if bytes.is_empty() || bytes.len() % 4 != 0 { return None; }
    let val = |b: u8| -> Option<u32> {
        match b {
            b'A'..=b'Z' => Some((b - b'A') as u32),
            b'a'..=b'z' => Some((b - b'a' + 26) as u32),
            b'0'..=b'9' => Some((b - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for (i, chunk) in bytes.chunks(4).enumerate() {
        let last = (i + 1) * 4 == bytes.len();
        let pad = if last { chunk.iter().filter(|&&b| b == b'=').count() } else { 0 };
        if pad > 2 || (pad > 0 && chunk[4 - pad..].iter().any(|&b| b != b'=')) { return None; }
        let mut n: u32 = 0;
        for (j, &b) in chunk.iter().enumerate() {
            n = (n << 6) | if j >= 4 - pad && pad > 0 { 0 } else { val(b)? };
        }
        out.push((n >> 16) as u8);
        if pad < 2 { out.push((n >> 8) as u8); }
        if pad < 1 { out.push(n as u8); }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chacha20_zero_vector_and_roundtrip() {
        // Vektor aliran kunci ChaCha20 kunci/nonce/penghitung serba nol.
        let mut data = [0u8; 32];
        chacha20_xor(&[0; 32], &[0; 12], &mut data);
        assert_eq!(crate::util::hex(&data),
                   "76b8e0ada0f13d90405d6ae55386bd28bdd219b8a08ded1aa836efcc8b770dc7");
        let key = [7u8; 32];
        let nonce = [3u8; 12];
        let plain = b"cadangan SakuArtha yang cukup panjang untuk melewati satu blok ChaCha20 penuh!!".to_vec();
        let mut buf = plain.clone();
        chacha20_xor(&key, &nonce, &mut buf);
        assert_ne!(buf, plain);
        chacha20_xor(&key, &nonce, &mut buf);
        assert_eq!(buf, plain);
    }

    #[test]
    fn hmac_sha256_rfc4231_case1() {
        let mac = hmac_sha256(&[0x0b; 20], &[b"Hi There"]);
        assert_eq!(crate::util::hex(&mac),
                   "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7");
    }

    #[test]
    fn base64_decode_strict() {
        assert_eq!(base64_decode("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(base64_decode("aGk=").unwrap(), b"hi");
        assert_eq!(base64_decode("aGk"), None);
        assert_eq!(base64_decode("aG!="), None);
        assert_eq!(base64_decode(""), None);
    }
}
