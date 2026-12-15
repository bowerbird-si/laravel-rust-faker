//! Image placeholder URL provider matching `Faker\Provider\Image` without network access.

use crate::error::{FakerError, Result};
use crate::generator::Generator;

/// Base placeholder URL used by `Faker\Provider\Image::BASE_URL`.
pub const IMAGE_BASE_URL: &str = "https://via.placeholder.com";

/// Supported placeholder image formats (`Image::getFormats`).
pub const IMAGE_FORMATS: &[&str] = &["jpg", "jpeg", "png"];

impl Generator {
    /// Returns the supported placeholder image format names (`Image::getFormats`).
    #[must_use]
    pub const fn image_formats() -> &'static [&'static str] {
        IMAGE_FORMATS
    }

    /// Generates a placeholder image URL without performing any network calls (`Image::imageUrl`).
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] if `format` is not one of `"jpg"`, `"jpeg"`, `"png"`.
    #[allow(clippy::too_many_arguments)]
    pub fn image_url(
        &mut self,
        width: u32,
        height: u32,
        category: Option<&str>,
        randomize: bool,
        word: Option<&str>,
        gray: bool,
        format: &str,
    ) -> Result<String> {
        let lower_fmt = format.to_ascii_lowercase();
        if !IMAGE_FORMATS.contains(&lower_fmt.as_str()) {
            return Err(FakerError::invalid_argument(format!(
                "Invalid image format \"{format}\". Allowable formats are: {}",
                IMAGE_FORMATS.join(", ")
            )));
        }

        let size = format!("{width}x{height}.{format}");
        let mut parts: Vec<String> = Vec::new();
        if let Some(cat) = category {
            parts.push(cat.to_owned());
        }
        if let Some(w) = word {
            parts.push(w.to_owned());
        }
        if randomize {
            parts.push(self.word());
        }

        let bg = if gray {
            "CCCCCC".to_owned()
        } else {
            self.safe_hex_color().trim_start_matches('#').to_owned()
        };

        let query = if parts.is_empty() {
            String::new()
        } else {
            format!("?text={}", php_urlencode(&parts.join(" ")))
        };

        Ok(format!("{IMAGE_BASE_URL}/{size}/{bg}{query}"))
    }

    /// Deliberately disabled network download method (`Image::image`).
    ///
    /// This port never performs network I/O. Always returns [`FakerError::NetworkDisabled`];
    /// call [`Self::image_url`] to obtain a placeholder URL instead.
    ///
    /// # Errors
    /// Always returns [`FakerError::NetworkDisabled`].
    pub fn image(&self) -> Result<String> {
        Err(FakerError::NetworkDisabled {
            operation: "Image::image",
        })
    }
}

/// Encodes a string matching PHP's `urlencode()` (application/x-www-form-urlencoded).
fn php_urlencode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for &b in input.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                out.push(char::from(b));
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
