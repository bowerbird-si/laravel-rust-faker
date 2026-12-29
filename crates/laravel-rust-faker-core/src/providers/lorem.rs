//! Lorem ipsum provider matching `Faker\Provider\Lorem`.

use crate::data::core_tables::LOREM_WORDS;
use crate::error::{FakerError, Result};
use crate::generator::Generator;

/// Maximum number of items in a Lorem collection.
pub const MAX_LOREM_COUNT: usize = 10_000;

/// Maximum requested length for Lorem and Markov text.
pub const MAX_TEXT_CHARS: usize = 1_000_000;

pub(crate) fn check_text_length(actual: usize) -> Result<()> {
    if actual > MAX_TEXT_CHARS {
        return Err(FakerError::InputLimitExceeded {
            limit: MAX_TEXT_CHARS,
            actual,
            context: "text length",
        });
    }
    Ok(())
}

impl Generator {
    /// Returns a single lorem ipsum word (`Lorem::word`).
    pub fn word(&mut self) -> String {
        self.random_element(LOREM_WORDS)
            .copied()
            .unwrap_or("lorem")
            .to_owned()
    }

    /// Returns `nb` random lorem ipsum words (`Lorem::words($nb, false)`).
    pub fn words(&mut self, nb: usize) -> Vec<String> {
        let nb = nb.min(MAX_LOREM_COUNT);
        let mut out = Vec::with_capacity(nb);
        for _ in 0..nb {
            out.push(self.word());
        }
        out
    }

    /// Returns `nb` random lorem ipsum words joined by spaces (`Lorem::words($nb, true)`).
    pub fn words_text(&mut self, nb: usize) -> String {
        self.words(nb).join(" ")
    }

    /// Generates a random sentence (`Lorem::sentence`).
    ///
    /// When `variable_nb_words` is `true`, varies the word count by `+/-40%` (`(nb * mt_rand(60, 140) / 100) + 1`).
    pub fn sentence(&mut self, nb_words: usize, variable_nb_words: bool) -> String {
        if nb_words == 0 {
            return String::new();
        }
        let count = if variable_nb_words {
            self.randomize_nb_elements(nb_words)
        } else {
            nb_words
        };
        let mut words = self.words(count);
        if let Some(first) = words.first_mut() {
            *first = ucwords_ascii(first);
        }
        let mut out = words.join(" ");
        out.push('.');
        out
    }

    /// Returns `nb` random sentences (`Lorem::sentences($nb, false)`).
    pub fn sentences(&mut self, nb: usize) -> Vec<String> {
        let nb = nb.min(MAX_LOREM_COUNT);
        let mut out = Vec::with_capacity(nb);
        for _ in 0..nb {
            out.push(self.sentence(6, true));
        }
        out
    }

    /// Returns `nb` random sentences joined by spaces (`Lorem::sentences($nb, true)`).
    pub fn sentences_text(&mut self, nb: usize) -> String {
        self.sentences(nb).join(" ")
    }

    /// Generates a random paragraph (`Lorem::paragraph`).
    pub fn paragraph(&mut self, nb_sentences: usize, variable_nb_sentences: bool) -> String {
        if nb_sentences == 0 {
            return String::new();
        }
        let count = if variable_nb_sentences {
            self.randomize_nb_elements(nb_sentences)
        } else {
            nb_sentences
        };
        self.sentences(count).join(" ")
    }

    /// Returns `nb` random paragraphs (`Lorem::paragraphs($nb, false)`).
    pub fn paragraphs(&mut self, nb: usize) -> Vec<String> {
        let nb = nb.min(MAX_LOREM_COUNT);
        let mut out = Vec::with_capacity(nb);
        for _ in 0..nb {
            out.push(self.paragraph(3, true));
        }
        out
    }

    /// Returns `nb` random paragraphs separated by double newlines (`Lorem::paragraphs($nb, true)`).
    pub fn paragraphs_text(&mut self, nb: usize) -> String {
        self.paragraphs(nb).join("\n\n")
    }

    /// Generates lorem text up to `max_nb_chars` characters (`Lorem::text`).
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] if `max_nb_chars < 5`.
    pub fn text(&mut self, max_nb_chars: usize) -> Result<String> {
        check_text_length(max_nb_chars)?;
        if max_nb_chars < 5 {
            return Err(FakerError::invalid_argument(
                "text() can only generate text of at least 5 characters",
            ));
        }

        let kind = if max_nb_chars < 25 {
            0 // word
        } else if max_nb_chars < 100 {
            1 // sentence
        } else {
            2 // paragraph
        };

        let mut parts: Vec<String> = Vec::new();
        while parts.is_empty() {
            let mut size = 0usize;
            while size < max_nb_chars {
                let piece = match kind {
                    0 => self.word(),
                    1 => self.sentence(6, true),
                    _ => self.paragraph(3, true),
                };
                let entry = if size > 0 { format!(" {piece}") } else { piece };
                size += entry.len();
                parts.push(entry);
            }
            parts.pop();
        }

        if kind == 0 {
            if let Some(first) = parts.first_mut() {
                *first = ucwords_ascii(first);
            }
            if let Some(last) = parts.last_mut() {
                last.push('.');
            }
        }

        Ok(parts.concat())
    }

    pub(crate) fn randomize_nb_elements(&mut self, nb: usize) -> usize {
        let factor = self.number_between(60, 140) as usize;
        (nb.min(MAX_LOREM_COUNT) * factor / 100) + 1
    }
}

pub(crate) fn ucwords_ascii(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_space = true;
    for ch in s.chars() {
        if prev_space && ch.is_ascii_lowercase() {
            out.push(ch.to_ascii_uppercase());
        } else {
            out.push(ch);
        }
        prev_space = matches!(ch, ' ' | '\t' | '\r' | '\n' | '\x0b' | '\x0c');
    }
    out
}
