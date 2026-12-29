//! File provider matching `Faker\Provider\File` and `Faker\Core\File`.

use std::path::{Path, PathBuf};

use crate::data::core_tables::MIME_TYPES;
use crate::error::{FakerError, Result};
use crate::generator::Generator;

impl Generator {
    /// Returns a random MIME type (`File::mimeType`).
    pub fn mime_type(&mut self) -> String {
        self.random_element(MIME_TYPES)
            .map_or("application/octet-stream", |&(mime, _)| mime)
            .to_owned()
    }

    /// Returns a random file extension without leading dot (`File::fileExtension`).
    pub fn file_extension(&mut self) -> String {
        let exts = self
            .random_element(MIME_TYPES)
            .map_or(&["bin"][..], |&(_, list)| list);
        if exts.len() == 1 {
            exts[0].to_owned()
        } else {
            self.random_element(exts).copied().unwrap_or("bin").to_owned()
        }
    }

    /// Returns a synthetic temporary file path without touching disk (`Core\File::filePath` safe equivalent).
    pub fn file_path(&mut self) -> String {
        let dir = self.word();
        let name = self.word();
        let ext = self.file_extension();
        format!("/tmp/{dir}/{name}.{ext}")
    }

    /// Copies a random regular file from `source_dir` into `target_dir` under a UUID filename (`File::file`).
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] if either directory is missing, identical, or empty,
    /// or [`FakerError::Io`] on filesystem failure.
    pub fn file(&mut self, source_dir: &Path, target_dir: &Path, full_path: bool) -> Result<PathBuf> {
        if !source_dir.is_dir() {
            return Err(FakerError::invalid_argument(format!(
                "Source directory {} does not exist or is not a directory.",
                source_dir.display()
            )));
        }
        if !target_dir.is_dir() {
            return Err(FakerError::invalid_argument(format!(
                "Target directory {} does not exist or is not a directory.",
                target_dir.display()
            )));
        }
        if source_dir.canonicalize()? == target_dir.canonicalize()? {
            return Err(FakerError::invalid_argument(
                "Source and target directories must differ.",
            ));
        }

        let mut files: Vec<String> = Vec::new();
        for entry in std::fs::read_dir(source_dir)? {
            let entry = entry?;
            if entry.file_type()?.is_file()
                && let Some(name) = entry.file_name().to_str()
            {
                files.push(name.to_owned());
            }
        }
        // PHP scandir() sorts entries lexicographically by default.
        files.sort();

        if files.is_empty() {
            return Err(FakerError::invalid_argument(format!(
                "Source directory {} is empty.",
                source_dir.display()
            )));
        }

        let picked = self.random_element(&files).cloned().unwrap_or_default();
        let src_path = source_dir.join(&picked);
        let ext = src_path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let dest_name = if ext.is_empty() {
            format!("{}.", self.uuid())
        } else {
            format!("{}.{ext}", self.uuid())
        };
        let dest_path = target_dir.join(&dest_name);
        let mut input = std::fs::File::open(src_path)?;
        let mut output = std::fs::File::create_new(&dest_path)?;
        if let Err(err) = std::io::copy(&mut input, &mut output) {
            drop(output);
            let _ = std::fs::remove_file(&dest_path);
            return Err(err.into());
        }

        if full_path {
            Ok(dest_path)
        } else {
            Ok(PathBuf::from(dest_name))
        }
    }
}
