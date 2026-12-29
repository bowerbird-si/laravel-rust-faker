//! Markov-chain real text provider matching `Faker\Provider\Text`.

use std::collections::{HashMap, VecDeque};

use crate::error::{FakerError, Result};
use crate::generator::Generator;

/// Insertion-ordered Markov transition table matching PHP's associative array key order.
#[derive(Clone, Debug)]
pub(crate) struct MarkovTable {
    keys: Vec<String>,
    map: HashMap<String, Vec<String>>,
}

impl MarkovTable {
    pub(crate) fn build(base_text: &str, index_size: usize) -> Self {
        let collapsed = collapse_unicode_whitespace(base_text);
        let mut parts: VecDeque<&str> = collapsed.split(' ').collect();

        let mut keys: Vec<String> = Vec::new();
        let mut map: HashMap<String, Vec<String>> = HashMap::new();
        let mut window: VecDeque<&str> = VecDeque::with_capacity(index_size);

        for _ in 0..index_size {
            if let Some(first) = parts.pop_front() {
                window.push_back(first);
            }
        }

        for word in parts {
            let key = join_deque(&window);
            if let Some(list) = map.get_mut(&key) {
                list.push(word.to_owned());
            } else {
                keys.push(key.clone());
                map.insert(key, vec![word.to_owned()]);
            }
            window.pop_front();
            window.push_back(word);
        }

        Self { keys, map }
    }
}

impl Generator {
    /// Generates realistic Markov-chain text up to `max_nb_chars` characters (`Text::realText`).
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] for invalid bounds/index size or [`FakerError::Overflow`]
    /// if no text satisfies the length bounds within 100 retries.
    pub fn real_text(&mut self, max_nb_chars: usize, index_size: usize) -> Result<String> {
        let min_nb_chars = ((max_nb_chars as f64) * 0.8).round() as usize;
        self.real_text_between(min_nb_chars, max_nb_chars, index_size)
    }

    /// Generates realistic Markov-chain text with character length in `(min_nb_chars, max_nb_chars]`
    /// (`Text::realTextBetween`).
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] when arguments violate PHP's constraints or
    /// [`FakerError::Overflow`] after 100 retries.
    pub fn real_text_between(
        &mut self,
        min_nb_chars: usize,
        max_nb_chars: usize,
        index_size: usize,
    ) -> Result<String> {
        super::lorem::check_text_length(max_nb_chars)?;
        if min_nb_chars < 1 {
            return Err(FakerError::invalid_argument("minNbChars must be at least 1"));
        }
        if max_nb_chars < 10 {
            return Err(FakerError::invalid_argument("maxNbChars must be at least 10"));
        }
        if index_size < 1 {
            return Err(FakerError::invalid_argument("indexSize must be at least 1"));
        }
        if index_size > 5 {
            return Err(FakerError::invalid_argument("indexSize must be at most 5"));
        }
        if min_nb_chars >= max_nb_chars {
            return Err(FakerError::invalid_argument(
                "minNbChars must be smaller than maxNbChars",
            ));
        }

        let base_text = self.locale.data().base_text;
        let table = self
            .markov_cache
            .entry(index_size)
            .or_insert_with(|| std::sync::Arc::new(MarkovTable::build(base_text, index_size)))
            .clone();

        for iteration in 1..=100 {
            if iteration >= 100 {
                return Err(FakerError::Overflow {
                    max_retries: iteration,
                    kind: "real text",
                });
            }
            let candidate = self.generate_markov_text(max_nb_chars, &table);
            if candidate.chars().count() > min_nb_chars {
                return Ok(candidate);
            }
        }

        Err(FakerError::Overflow {
            max_retries: 100,
            kind: "real text",
        })
    }

    fn generate_markov_text(&mut self, max_nb_chars: usize, table: &MarkovTable) -> String {
        if table.keys.is_empty() {
            return ".".to_owned();
        }
        let mut result: Vec<String> = Vec::new();
        let mut result_len: usize = 0;

        let start_idx = self.number_between(0, (table.keys.len() - 1) as i64) as usize;
        let mut next = table.keys[start_idx].clone();

        while result_len < max_nb_chars {
            let Some(followers) = table.map.get(&next) else {
                break;
            };
            let word = self.random_element(followers).cloned().unwrap_or_default();

            let mut current_words: Vec<&str> = next.split(' ').collect();
            current_words.push(&word);
            if !current_words.is_empty() {
                current_words.remove(0);
            }
            next = current_words.join(" ");

            if result_len == 0 && !is_valid_start(&word) {
                continue;
            }

            result_len += word.chars().count() + 1;
            result.push(word);
        }

        result.pop();
        let joined = result.join(" ");
        append_end(&joined)
    }
}

fn collapse_unicode_whitespace(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_ws = false;
    for ch in input.chars() {
        if ch.is_whitespace() {
            if !in_ws {
                out.push(' ');
                in_ws = true;
            }
        } else {
            out.push(ch);
            in_ws = false;
        }
    }
    out
}

fn join_deque(deque: &VecDeque<&str>) -> String {
    let mut out = String::new();
    for (idx, part) in deque.iter().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        out.push_str(part);
    }
    out
}

fn is_valid_start(word: &str) -> bool {
    word.chars().next().is_some_and(char::is_uppercase)
}

fn append_end(text: &str) -> String {
    // Matches PHP preg_replace("/([ ,-:;\x{2013}\x{2014}]+$)/us", '', $text) . '.'
    // Note: in PCRE, `,-:` is the ASCII range 0x2C..=0x3A (',' through ':').
    let trimmed = text.trim_end_matches(|c: char| {
        c == ' ' || (','..=':').contains(&c) || c == ';' || c == '\u{2013}' || c == '\u{2014}'
    });
    format!("{trimmed}.")
}
