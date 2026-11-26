use sha2::{Digest, Sha256};

pub fn xor_crypt(data: &[u8], password: &str) -> Vec<u8> {
    if password.is_empty() {
        return data.to_vec();
    }

    let mut out = Vec::with_capacity(data.len());
    let mut counter: u64 = 0;

    while out.len() < data.len() {
        let mut hasher = Sha256::new();
        hasher.update(password.as_bytes());
        hasher.update(counter.to_le_bytes());
        let keystream = hasher.finalize();

        for &k_byte in keystream.iter() {
            if out.len() >= data.len() {
                break;
            }
            out.push(data[out.len()] ^ k_byte);
        }
        counter += 1;
    }

    out
}
