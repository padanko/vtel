use sha2::{Digest, Sha512};

pub fn sha512(string: &str) -> String {
    let mut hasher = Sha512::new();

    hasher.update(string.as_bytes());

    let fin = hasher.finalize();

    hex::encode(fin)
}