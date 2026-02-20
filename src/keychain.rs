//! Secure key storage - macOS Keychain

use anyhow::{Result, anyhow};

#[cfg(target_os = "macos")]
use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};

#[cfg(target_os = "macos")]
const SERVICE: &str = "near-wallet-gui";
#[cfg(target_os = "macos")]
const ACCOUNT_KEY: &str = "private_key";

/// Save private key to secure storage
#[cfg(target_os = "macos")]
pub fn save_private_key(account_id: &str, private_key: &str) -> Result<()> {
    set_generic_password(
        SERVICE,
        &format!("{}:{}", ACCOUNT_KEY, account_id),
        private_key.as_bytes(),
    )
    .map_err(|e| anyhow!("Failed to save to Keychain: {}", e))
}

/// Save private key to secure storage (stub for non-macOS)
#[cfg(not(target_os = "macos"))]
pub fn save_private_key(_account_id: &str, _private_key: &str) -> Result<()> {
    Err(anyhow!("Keychain only available on macOS"))
}

/// Load private key from secure storage
#[cfg(target_os = "macos")]
pub fn load_private_key(account_id: &str) -> Result<Option<String>> {
    match get_generic_password(
        SERVICE,
        &format!("{}:{}", ACCOUNT_KEY, account_id),
    ) {
        Ok(bytes) => {
            let key = String::from_utf8(bytes.to_vec())
                .map_err(|e| anyhow!("Invalid key format: {}", e))?;
            Ok(Some(key))
        }
        Err(e) => {
            // Check if it's a "not found" error (errSecItemNotFound = -25300)
            if e.code() == -25300 {
                Ok(None)
            } else {
                Err(anyhow!("Failed to read from Keychain: {}", e))
            }
        }
    }
}

/// Load private key from secure storage (stub for non-macOS)
#[cfg(not(target_os = "macos"))]
pub fn load_private_key(_account_id: &str) -> Result<Option<String>> {
    Ok(None)
}

/// Delete private key from secure storage
#[cfg(target_os = "macos")]
pub fn delete_private_key(account_id: &str) -> Result<()> {
    match delete_generic_password(
        SERVICE,
        &format!("{}:{}", ACCOUNT_KEY, account_id),
    ) {
        Ok(()) => Ok(()),
        Err(e) => {
            // Ignore "not found" errors
            if e.code() == -25300 {
                Ok(())
            } else {
                Err(anyhow!("Failed to delete from Keychain: {}", e))
            }
        }
    }
}

/// Delete private key from secure storage (stub for non-macOS)
#[cfg(not(target_os = "macos"))]
pub fn delete_private_key(_account_id: &str) -> Result<()> {
    Ok(())
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_os = "macos")]
    fn test_keychain_save_load_delete() {
        let test_account = "test.near-wallet-gui.unit-test";
        let test_key = "ed25519:5L8J9fZzXPQFH5tHhA4mJL7VfVwXz3gT8vRqK6sNwYpD";
        
        // Clean up any existing test data
        let _ = delete_private_key(test_account);
        
        // Test save
        let save_result = save_private_key(test_account, test_key);
        assert!(save_result.is_ok(), "Failed to save: {:?}", save_result.err());
        
        // Test load
        let load_result = load_private_key(test_account);
        assert!(load_result.is_ok(), "Failed to load: {:?}", load_result.err());
        assert_eq!(load_result.unwrap(), Some(test_key.to_string()));
        
        // Test delete
        let delete_result = delete_private_key(test_account);
        assert!(delete_result.is_ok(), "Failed to delete: {:?}", delete_result.err());
        
        // Verify deleted
        let load_after = load_private_key(test_account);
        assert!(load_after.is_ok());
        assert_eq!(load_after.unwrap(), None);
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn test_keychain_load_nonexistent() {
        let fake_account = "nonexistent.fake-account-xyz-12345";
        
        // Should return None for non-existent key
        let result = load_private_key(fake_account);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), None);
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn test_keychain_delete_nonexistent() {
        let fake_account = "nonexistent.fake-account-xyz-67890";
        
        // Deleting non-existent should succeed (no-op)
        let result = delete_private_key(fake_account);
        assert!(result.is_ok());
    }
}
