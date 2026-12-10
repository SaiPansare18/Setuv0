// Input rules for accounts. The backend is the authority; the frontend only helps the user.

// Emails are stored trimmed and lowercase.
pub fn normalize_email(raw: &str) -> String {
    raw.trim().to_lowercase()
}

// Deliberately simple: one @, a non-empty local part, a dotted domain, no spaces.
pub fn valid_email(email: &str) -> bool {
    if email.len() > 254 || email.chars().any(char::is_whitespace) {
        return false;
    }
    let mut parts = email.split('@');
    let (Some(local), Some(domain), None) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    !local.is_empty()
        && local.len() <= 64
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

// Length matters more than complexity. 10 to 128 characters.
pub fn valid_password(password: &str) -> bool {
    (10..=128).contains(&password.chars().count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_is_trimmed_and_lowercased() {
        assert_eq!(normalize_email("  Sai@Example.COM "), "sai@example.com");
    }

    #[test]
    fn accepts_normal_emails() {
        assert!(valid_email("sai@example.com"));
        assert!(valid_email("a.b+c@sub.example.co.in"));
    }

    #[test]
    fn rejects_bad_emails() {
        assert!(!valid_email(""));
        assert!(!valid_email("no-at-sign"));
        assert!(!valid_email("two@@example.com"));
        assert!(!valid_email("@example.com"));
        assert!(!valid_email("a@nodot"));
        assert!(!valid_email("a b@example.com"));
        assert!(!valid_email("a@example."));
    }

    #[test]
    fn password_length_limits() {
        assert!(!valid_password("short"));
        assert!(valid_password("exactly-10"));
        assert!(!valid_password(&"x".repeat(129)));
    }
}
