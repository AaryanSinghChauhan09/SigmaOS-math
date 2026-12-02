#![forbid(unsafe_code)]
#![allow(non_snake_case)]

//! SigmaOS Math integration component
//!
//! Provides LibreOffice Math configuration and equation management for SigmaOS.

use std::path::PathBuf;

/// Math configuration
#[derive(Debug, Clone)]
pub struct MathConfig {
    pub config_path: PathBuf,
    pub symbol_path: PathBuf,
}

impl Default for MathConfig {
    fn default() -> Self {
        Self {
            config_path: PathBuf::from("~/.config/libreoffice/4/user"),
            symbol_path: PathBuf::from("/usr/share/libreoffice/share/math"),
        }
    }
}

impl MathConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_config_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.config_path = path.into();
        self
    }
}

/// Check if LibreOffice Math is installed
pub fn is_math_installed() -> bool {
    std::process::Command::new("libreoffice")
        .arg("--math")
        .arg("--version")
        .output()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_math_config_default() {
        let config = MathConfig::new();
        assert_eq!(
            config.config_path,
            PathBuf::from("~/.config/libreoffice/4/user")
        );
    }
}
