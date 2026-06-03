use crate::error::AppError;

/// Normalise and validate an ISO 14443-A NFC UID.
/// Valid lengths: 4 bytes (8 hex), 7 bytes (14 hex), 10 bytes (20 hex).
pub fn validate(raw: &str) -> Result<String, AppError> {
    let uid = raw.trim().to_lowercase();
    let all_hex = !uid.is_empty() && uid.chars().all(|c| c.is_ascii_hexdigit());
    let valid_len = matches!(uid.len(), 8 | 14 | 20);
    if !all_hex || !valid_len {
        return Err(AppError::Unprocessable(
            "uid must be 8, 14, or 20 hex chars (ISO 14443-A: 4, 7, or 10 bytes)".into(),
        ));
    }
    Ok(uid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_uids() {
        assert!(validate("deadbeef").is_ok());              // 4-byte  = 8 hex
        assert!(validate("deadbeefcafe01").is_ok());        // 7-byte  = 14 hex
        assert!(validate("deadbeefcafe01020304").is_ok());  // 10-byte = 20 hex
    }

    #[test]
    fn accepts_uppercase_and_trims_whitespace() {
        assert!(validate("  DEADBEEF  ").is_ok());
        assert_eq!(validate("DEADBEEF").unwrap(), "deadbeef");
    }

    #[test]
    fn rejects_non_hex() {
        assert!(validate("xyz12345").is_err());
    }

    #[test]
    fn rejects_wrong_length() {
        assert!(validate("dead").is_err());   // 4 chars — too short
        assert!(validate("deadbeef00").is_err()); // 10 chars — not a valid length
    }
}
