use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

// ! Two digests compare in the same time whatever is given, its
// length included, and the password does not stay in memory.
pub struct Password([u8; 32]);

impl Password {
    pub fn new(value: &str) -> Self {
        Self(Sha256::digest(value.as_bytes()).into())
    }

    pub fn matches(&self, given: &str) -> bool {
        let given: [u8; 32] = Sha256::digest(given.as_bytes()).into();

        self.0.ct_eq(&given).into()
    }
}
