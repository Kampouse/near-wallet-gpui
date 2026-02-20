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
