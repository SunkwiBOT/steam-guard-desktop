use argon2::Argon2;
use subtle::ConstantTimeEq;

const SALT_BYTES: usize = 16;
const KEY_BYTES: usize = 32;

// ! Derived again at each start and never written anywhere: neither the
// password nor a digest quick to guess it from stays in memory.
pub struct Password {
    salt: [u8; SALT_BYTES],
    key: [u8; KEY_BYTES],
}

impl Password {
    pub fn new(value: &str) -> Self {
        let salt = rand::random();

        Self {
            key: derive(value, &salt),
            salt,
        }
    }

    // ! Slow and heavy on purpose: one at a time, away from the threads that answer requests.
    pub fn matches(&self, given: &str) -> bool {
        derive(given, &self.salt).ct_eq(&self.key).into()
    }
}

fn derive(value: &str, salt: &[u8; SALT_BYTES]) -> [u8; KEY_BYTES] {
    let mut key = [0u8; KEY_BYTES];
    Argon2::default()
        .hash_password_into(value.as_bytes(), salt, &mut key)
        .expect("Argon2id takes a salt and a key of these lengths");

    key
}
