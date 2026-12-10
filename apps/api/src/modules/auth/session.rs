// Session token and cookie helpers. The raw token exists only in the cookie.
// The database stores only its SHA-256 hash, so a database leak cannot be replayed as logins.
use argon2::password_hash::rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};

pub const COOKIE_NAME: &str = "setuva_session";
pub const SESSION_DAYS: i32 = 7;

// 32 random bytes from the operating system, written as 64 hex characters.
pub fn new_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    hex::encode(bytes)
}

// The value stored in the database. Deterministic, so lookups work.
pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

// The Secure flag is on when COOKIE_SECURE=true (production over HTTPS).
fn secure_attr() -> &'static str {
    match std::env::var("COOKIE_SECURE") {
        Ok(v) if v == "true" => "; Secure",
        _ => "",
    }
}

// HttpOnly keeps the cookie away from page scripts. SameSite=Lax blocks it on cross-site POSTs.
pub fn set_cookie_value(token: &str) -> String {
    format!(
        "{}={}; HttpOnly; SameSite=Lax; Path=/; Max-Age={}{}",
        COOKIE_NAME,
        token,
        i64::from(SESSION_DAYS) * 86_400,
        secure_attr()
    )
}

// Expires the cookie immediately.
pub fn clear_cookie_value() -> String {
    format!(
        "{}=; HttpOnly; SameSite=Lax; Path=/; Max-Age=0{}",
        COOKIE_NAME,
        secure_attr()
    )
}

// Finds our cookie inside a Cookie header such as "a=1; setuva_session=abc; b=2".
pub fn token_from_cookie_header(header: &str) -> Option<&str> {
    header.split(';').find_map(|pair| {
        let (name, value) = pair.trim().split_once('=')?;
        if name == COOKIE_NAME && !value.is_empty() {
            Some(value)
        } else {
            None
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_long_and_unique() {
        let a = new_token();
        let b = new_token();
        assert_eq!(a.len(), 64);
        assert_ne!(a, b);
    }

    #[test]
    fn hash_is_stable_and_differs_from_token() {
        let t = new_token();
        assert_eq!(hash_token(&t), hash_token(&t));
        assert_ne!(hash_token(&t), t);
    }

    #[test]
    fn finds_cookie_among_others() {
        let header = "theme=dark; setuva_session=abc123; other=1";
        assert_eq!(token_from_cookie_header(header), Some("abc123"));
    }

    #[test]
    fn missing_or_empty_cookie_gives_none() {
        assert_eq!(token_from_cookie_header("theme=dark"), None);
        assert_eq!(token_from_cookie_header("setuva_session="), None);
    }

    #[test]
    fn cookie_is_http_only_and_lax() {
        let c = set_cookie_value("tok");
        assert!(c.contains("HttpOnly"));
        assert!(c.contains("SameSite=Lax"));
    }
}
