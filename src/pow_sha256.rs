use sha2::{Digest, Sha256};

pub fn f1(message: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(message);
    hasher.finalize().into()
}

pub fn f2(message: &[u8], nonce: u32) -> [u8; 32] {
    let mut m = Vec::with_capacity(message.len() + 4);
    m.extend_from_slice(message);
    m.extend_from_slice(&nonce.to_be_bytes());
    f1(&m)
}

/// Retourne (nonce, hash) tel que les N bits forts de `hash` valent 0.
/// Recherche depuis `start_nonce`, en 32 bits, avec wrap-around.
pub fn f3(message: &[u8], n: u32, start_nonce: u32) -> (u32, [u8; 32]) {
    assert!(n <= 256);
    let mut nonce = start_nonce;

    loop {
        let h = f2(message, nonce);
        if has_leading_zero_bits(&h, n) {
            return (nonce, h);
        }
        nonce = nonce.wrapping_add(1);
        if nonce == start_nonce {
            panic!("exhausted 32-bit nonce space");
        }
    }
}

/// Teste si les `n` bits de poids fort (big-endian) sont à 0.
fn has_leading_zero_bits(hash: &[u8; 32], n: u32) -> bool {
    if n == 0 {
        return true;
    }
    let full = (n / 8) as usize;  // nombre d’octets entiers à 0
    let rem  = (n % 8) as u8;     // nombre de bits restants (dans l’octet suivant)

    // Tous les octets complets doivent être 0
    for i in 0..full {
        if hash[i] != 0 {
            return false;
        }
    }

    // S’il n’y a pas de reste, c’est bon
    if rem == 0 {
        return true;
    }

    // Sinon, les `rem` bits de poids fort de l’octet suivant doivent être 0
    (hash[full] >> (8 - rem)) == 0
}
