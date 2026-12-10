// Password hashing with Argon2id (the crate default). Never log or return passwords or hashes.
use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use std::sync::OnceLock;

// Hash with a fresh random salt each time.
pub fn hash(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    Ok(Argon2::default()
        .hash_password(password.as_bytes(), &salt)?
        .to_string())
}

// Returns false for a wrong password or a malformed stored hash.
pub fn verify(password: &str, stored_hash: &str) -> bool {
    match PasswordHash::new(stored_hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

// A valid hash of a random value. Login checks against it when the email is unknown,
// so unknown and known accounts take about the same time.
pub fn dummy_hash() -> &'static str {
    static DUMMY: OnceLock<String> = OnceLock::new();
    DUMMY.get_or_init(|| hash("dummy-password-for-timing").expect("dummy hash"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_password_verifies() {
        let h = hash("a-long-enough-password").unwrap();
        assert!(verify("a-long-enough-password", &h));
    }

    #[test]
    fn wrong_password_fails() {
        let h = hash("a-long-enough-password").unwrap();
        assert!(!verify("another-password-value", &h));
    }

    #[test]
    fn same_password_gives_different_hashes() {
        let a = hash("a-long-enough-password").unwrap();
        let b = hash("a-long-enough-password").unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn malformed_hash_fails_safely() {
        assert!(!verify("anything", "not-a-hash"));
    }
}
