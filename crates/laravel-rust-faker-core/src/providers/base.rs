//! Base provider matching `Faker\Provider\Base` and `Faker\Core\Number`.

use crate::error::{FakerError, Result};
use crate::generator::Generator;
use crate::rng::MT_RAND_MAX;

/// Maximum input length accepted by wildcard/pattern helpers (`numerify`, `lexify`, `bothify`, `asciify`, `regexify`).
pub const MAX_PATTERN_LEN: usize = 4_096;

/// Maximum single repetition count allowed in `regexify` quantifiers (for example `{0,1000}`).
pub const MAX_REGEX_REPEAT: usize = 1_000;

/// Maximum generated string length permitted by `regexify`.
pub const MAX_REGEX_OUTPUT_LEN: usize = 16_384;

impl Generator {
    /// Returns a random digit between `0` and `9` (`Base::randomDigit`).
    pub fn random_digit(&mut self) -> i64 {
        self.number_between(0, 9)
    }

    /// Returns a random digit between `1` and `9` (`Base::randomDigitNotNull`).
    pub fn random_digit_not_null(&mut self) -> i64 {
        self.number_between(1, 9)
    }

    /// Returns a random digit between `1` and `9` (`Number::randomDigitNotZero`).
    pub fn random_digit_not_zero(&mut self) -> i64 {
        self.number_between(1, 9)
    }

    /// Returns a random digit in `0..=9` excluding `except` (`Base::randomDigitNot`).
    pub fn random_digit_not(&mut self, except: i64) -> i64 {
        let mut result = self.number_between(0, 8);
        if result >= except {
            result += 1;
        }
        result
    }

    /// Returns a random integer between `int1` and `int2` inclusive, in either order (`Base::numberBetween`).
    pub fn number_between(&mut self, int1: i64, int2: i64) -> i64 {
        self.rng.mt_rand_range(int1, int2)
    }

    /// Returns a random integer with `0` to `nb_digits` digits (`Base::randomNumber`).
    ///
    /// When `nb_digits` is `None`, picks a digit count between `1` and `9`.
    /// When `strict` is `true`, returns an integer with exactly `nb_digits` digits.
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] if `nb_digits` is `0` or produces a bound exceeding `MT_RAND_MAX` (`> 9`).
    pub fn random_number(&mut self, nb_digits: Option<u32>, strict: bool) -> Result<i64> {
        let digits = match nb_digits {
            Some(d) => d,
            None => self.random_digit_not_zero() as u32,
        };
        if digits == 0 || digits > 9 {
            return Err(FakerError::invalid_argument(
                "randomNumber() can only generate numbers with 1 to 9 digits (up to mt_getrandmax())",
            ));
        }
        let max = 10_i64.pow(digits) - 1;
        if strict {
            let min = 10_i64.pow(digits - 1);
            Ok(self.number_between(min, max))
        } else {
            Ok(self.number_between(0, max))
        }
    }

    /// Returns a random floating-point number (`Core\Number::randomFloat`).
    ///
    /// Matches PHP's `round($min + numberBetween(0, MT_RAND_MAX) / MT_RAND_MAX * ($max - $min), $nbMaxDecimals)`.
    pub fn random_float(&mut self, nb_max_decimals: Option<u32>, mut min: f64, max: Option<f64>) -> f64 {
        let decimals = match nb_max_decimals {
            Some(d) => d.min(15),
            None => self.random_digit() as u32,
        };

        let mut max_val = match max {
            Some(m) => m,
            None => {
                let generated = self.random_number(None, false).unwrap_or(0) as f64;
                if min > generated { min } else { generated }
            }
        };

        if min > max_val {
            std::mem::swap(&mut min, &mut max_val);
        }

        let unit = (self.number_between(0, MT_RAND_MAX) as f64) / (MT_RAND_MAX as f64);
        let raw = min + unit * (max_val - min);
        php_round(raw, decimals)
    }

    /// Internal `Provider\Base::randomFloat` variant using `mt_rand()` (`>> 1`), called by
    /// `Provider\Color::rgbaCssColor` and `Provider\Address::latitude`/`longitude`.
    pub(crate) fn random_float_base(
        &mut self,
        nb_max_decimals: Option<u32>,
        mut min: f64,
        max: Option<f64>,
    ) -> f64 {
        let decimals = match nb_max_decimals {
            Some(d) => d.min(15),
            None => self.random_digit() as u32,
        };
        let mut max_val = match max {
            Some(m) => m,
            None => {
                let generated = self.random_number(None, false).unwrap_or(0) as f64;
                if min > generated { min } else { generated }
            }
        };
        if min > max_val {
            std::mem::swap(&mut min, &mut max_val);
        }
        let unit = (self.rng.mt_rand() as f64) / (MT_RAND_MAX as f64);
        let raw = min + unit * (max_val - min);
        php_round(raw, decimals)
    }

    /// Returns the passed value unchanged (`Base::passthrough`).
    #[must_use]
    pub fn passthrough<T>(&self, value: T) -> T {
        value
    }

    /// Returns a random lowercase ASCII letter `'a'..='z'` (`Base::randomLetter`).
    pub fn random_letter(&mut self) -> char {
        char::from(self.number_between(97, 122) as u8)
    }

    /// Returns a random printable ASCII character `'!'..='~'` (`Base::randomAscii`).
    pub fn random_ascii(&mut self) -> char {
        char::from(self.number_between(33, 126) as u8)
    }

    /// Returns a random element from `slice`, or `None` if `slice` is empty (`Base::randomElement`).
    pub fn random_element<'a, T>(&mut self, slice: &'a [T]) -> Option<&'a T> {
        if slice.is_empty() {
            return None;
        }
        let idx = self.number_between(0, (slice.len() - 1) as i64) as usize;
        slice.get(idx)
    }

    /// Returns a random subsequence of `count` elements from `slice` (`Base::randomElements`).
    ///
    /// When `count` is `None`, selects between `1` and `slice.len()` elements.
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] when `allow_duplicates` is `false` and `count > slice.len()`,
    /// or when `slice` is empty and a non-zero count is requested.
    pub fn random_elements<T: Clone>(
        &mut self,
        slice: &[T],
        count: Option<usize>,
        allow_duplicates: bool,
    ) -> Result<Vec<T>> {
        let n = slice.len();
        if !allow_duplicates
            && let Some(c) = count
            && n < c
        {
            return Err(FakerError::invalid_argument(format!(
                "Cannot get {c} elements, only {n} in array"
            )));
        }
        if n == 0 {
            if matches!(count, Some(0)) {
                return Ok(Vec::new());
            }
            return Err(FakerError::invalid_argument(
                "Cannot pick elements from an empty slice",
            ));
        }

        let target = match count {
            Some(c) => c,
            None => self.number_between(1, n as i64) as usize,
        };

        if target > 1_000_000 {
            return Err(FakerError::InputLimitExceeded {
                limit: 1_000_000,
                actual: target,
                context: "random_elements",
            });
        }
        let mut selected_flags = vec![false; n];
        let mut out = Vec::with_capacity(target);
        let max_index = (n - 1) as i64;

        while out.len() < target {
            let idx = self.number_between(0, max_index) as usize;
            if !allow_duplicates {
                if selected_flags[idx] {
                    continue;
                }
                selected_flags[idx] = true;
            }
            out.push(slice[idx].clone());
        }

        Ok(out)
    }

    /// Returns a random key from an ordered key-value slice (`Base::randomKey`).
    pub fn random_key<'a, K, V>(&mut self, entries: &'a [(K, V)]) -> Option<&'a K> {
        if entries.is_empty() {
            return None;
        }
        let idx = self.number_between(0, (entries.len() - 1) as i64) as usize;
        entries.get(idx).map(|(k, _)| k)
    }

    /// Returns a Fisher-Yates shuffled copy of `slice` (`Base::shuffleArray`).
    pub fn shuffle_slice<T: Clone>(&mut self, slice: &[T]) -> Vec<T> {
        let mut out: Vec<T> = Vec::with_capacity(slice.len());
        for (i, item) in slice.iter().enumerate() {
            let j = if i == 0 {
                0
            } else {
                self.number_between(0, i as i64) as usize
            };
            if j == i {
                out.push(item.clone());
            } else {
                let prev = out[j].clone();
                out.push(prev);
                out[j] = item.clone();
            }
        }
        out
    }

    /// Returns a UTF-8 safe shuffled copy of `input` (`Base::shuffleString`).
    pub fn shuffle_string(&mut self, input: &str) -> String {
        let chars: Vec<char> = input.chars().collect();
        self.shuffle_slice(&chars).into_iter().collect()
    }

    /// Replaces `'#'` with random digits `0..=9` and `'%'` with `1..=9` (`Base::numerify`).
    ///
    /// Matches PHP's batched 9-digit draw strategy for `'#'` followed by left-to-right `'%'` replacement.
    ///
    /// # Errors
    /// Returns [`FakerError::InputLimitExceeded`] if `pattern.len() > MAX_PATTERN_LEN`.
    pub fn numerify(&mut self, pattern: &str) -> Result<String> {
        check_pattern_len(pattern, "numerify")?;
        let mut bytes = pattern.as_bytes().to_vec();

        let hash_positions: Vec<usize> = bytes
            .iter()
            .enumerate()
            .filter_map(|(idx, &b)| (b == b'#').then_some(idx))
            .collect();

        let nb_replacements = hash_positions.len();
        if nb_replacements > 0 {
            // strlen((string) mt_getrandmax()) - 1 == 9
            let max_at_once: usize = 9;
            let mut numbers = String::with_capacity(nb_replacements);
            let mut i = 0;
            while i < nb_replacements {
                let size = (nb_replacements - i).min(max_at_once);
                let num = self.random_number(Some(size as u32), false)?;
                let chunk = format!("{num:0size$}");
                numbers.push_str(&chunk);
                i += size;
            }
            let num_bytes = numbers.as_bytes();
            for (pos, &digit_byte) in hash_positions.iter().zip(num_bytes.iter()) {
                bytes[*pos] = digit_byte;
            }
        }

        for b in &mut bytes {
            if *b == b'%' {
                *b = b'0' + (self.random_digit_not_null() as u8);
            }
        }

        // Replacing ASCII '#' and '%' with ASCII digits preserves valid UTF-8.
        String::from_utf8(bytes).map_err(|_| FakerError::invalid_argument("numerify produced invalid UTF-8"))
    }

    /// Replaces `'?'` with random lowercase ASCII letters (`Base::lexify`).
    ///
    /// # Errors
    /// Returns [`FakerError::InputLimitExceeded`] if `pattern.len() > MAX_PATTERN_LEN`.
    pub fn lexify(&mut self, pattern: &str) -> Result<String> {
        check_pattern_len(pattern, "lexify")?;
        let mut bytes = pattern.as_bytes().to_vec();
        for b in &mut bytes {
            if *b == b'?' {
                *b = self.random_letter() as u8;
            }
        }
        String::from_utf8(bytes).map_err(|_| FakerError::invalid_argument("lexify produced invalid UTF-8"))
    }

    /// Replaces `'*'` with `'#'` or `'?'`, then applies `numerify` and `lexify` (`Base::bothify`).
    ///
    /// # Errors
    /// Returns [`FakerError::InputLimitExceeded`] if `pattern.len() > MAX_PATTERN_LEN`.
    pub fn bothify(&mut self, pattern: &str) -> Result<String> {
        check_pattern_len(pattern, "bothify")?;
        let mut bytes = pattern.as_bytes().to_vec();
        for b in &mut bytes {
            if *b == b'*' {
                *b = if self.number_between(0, 1) == 1 {
                    b'#'
                } else {
                    b'?'
                };
            }
        }
        let expanded = String::from_utf8(bytes)
            .map_err(|_| FakerError::invalid_argument("bothify produced invalid UTF-8"))?;
        let numerified = self.numerify(&expanded)?;
        self.lexify(&numerified)
    }

    /// Replaces `'*'` with random printable ASCII characters (`Base::asciify`).
    ///
    /// # Errors
    /// Returns [`FakerError::InputLimitExceeded`] if `pattern.len() > MAX_PATTERN_LEN`.
    pub fn asciify(&mut self, pattern: &str) -> Result<String> {
        check_pattern_len(pattern, "asciify")?;
        let mut out = String::with_capacity(pattern.len());
        for ch in pattern.chars() {
            if ch == '*' {
                out.push(self.random_ascii());
            } else {
                out.push(ch);
            }
        }
        Ok(out)
    }

    /// Generates a random string satisfying a basic regular expression (`Base::regexify`).
    ///
    /// Reproduces `Faker\Provider\Base::regexify()`'s rewrite pipeline with safety bounds on
    /// input length (`MAX_PATTERN_LEN`), quantifier repetitions (`MAX_REGEX_REPEAT`), and
    /// total output length (`MAX_REGEX_OUTPUT_LEN`).
    ///
    /// # Errors
    /// Returns [`FakerError::InputLimitExceeded`] if the input pattern, quantifier repetition,
    /// or intermediate expansion exceeds the configured safety limits.
    pub fn regexify(&mut self, pattern: &str) -> Result<String> {
        check_pattern_len(pattern, "regexify")?;

        // Pass 1-2: strip optional /.../ delimiters and ^...$ anchors
        let mut s = pattern;
        if let Some(rest) = s.strip_prefix('/') {
            s = rest;
        }
        if let Some(rest) = s.strip_prefix('^') {
            s = rest;
        }
        if let Some(rest) = s.strip_suffix('/') {
            s = rest;
        }
        if let Some(rest) = s.strip_suffix('$') {
            s = rest;
        }
        // PHP runs preg_replace('/\$?\/?$/', '', $regex) which strips optional $ then optional /
        let mut work = s.to_owned();

        // Pass 3: {N} -> {N,N}
        work = replace_exact_quantifiers(&work)?;

        // Pass 4: unescaped ? -> {0,1}
        work = replace_unescaped_char(&work, '?', "{0,1}");

        // Pass 5-6: PHP ALWAYS evaluates randomDigitNotNull() for * and + even if absent!
        let star_max = self.random_digit_not_null();
        work = replace_unescaped_char(&work, '*', &format!("{{0,{star_max}}}"));
        let plus_max = self.random_digit_not_null();
        work = replace_unescaped_char(&work, '+', &format!("{{1,{plus_max}}}"));

        // Pass 7: [class]{min,max}
        work = self.expand_bracket_quantifiers(&work, '[', ']')?;

        // Pass 8: (group){min,max}
        work = self.expand_bracket_quantifiers(&work, '(', ')')?;

        // Pass 9: (\?.) {min,max}
        work = self.expand_atom_quantifiers(&work)?;

        // Pass 10: (a|b|c)
        work = self.expand_alternations(&work)?;

        // Pass 11: expand ranges inside [...]
        work = expand_char_class_ranges(&work)?;

        // Pass 12: pick one character from each [...]
        work = self.pick_char_classes(&work)?;

        // Pass 13: \w -> randomLetter
        work = self.replace_escaped_token(&work, 'w', |g| g.random_letter().to_string());

        // Pass 14: \d -> randomDigit
        work = self.replace_escaped_token(&work, 'd', |g| g.random_digit().to_string());

        // Pass 15: unescaped . -> asciify('*') (doubling '\' to '\\')
        work = self.replace_unescaped_dot(&work);

        // Pass 16: collapse remaining backslashes (\\ -> \, single \ -> empty)
        let mut final_out = String::with_capacity(work.len());
        let mut chars = work.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\\' {
                if chars.peek() == Some(&'\\') {
                    chars.next();
                    final_out.push('\\');
                }
            } else {
                final_out.push(c);
            }
        }

        if final_out.len() > MAX_REGEX_OUTPUT_LEN {
            return Err(FakerError::InputLimitExceeded {
                limit: MAX_REGEX_OUTPUT_LEN,
                actual: final_out.len(),
                context: "regexify output",
            });
        }
        Ok(final_out)
    }

    /// Converts a string to Unicode lowercase (`Base::toLower`).
    #[must_use]
    pub fn to_lower(input: &str) -> String {
        input.to_lowercase()
    }

    /// Converts a string to Unicode uppercase (`Base::toUpper`).
    #[must_use]
    pub fn to_upper(input: &str) -> String {
        input.to_uppercase()
    }

    // ---- internal helpers for regexify ----

    fn pick_range_count(&mut self, a: usize, b: usize) -> Result<usize> {
        let max_val = a.max(b);
        if max_val > MAX_REGEX_REPEAT {
            return Err(FakerError::InputLimitExceeded {
                limit: MAX_REGEX_REPEAT,
                actual: max_val,
                context: "regexify quantifier",
            });
        }
        // Matches PHP Base::randomElement(range($a, $b))
        let len = a.abs_diff(b) + 1;
        let idx = self.number_between(0, (len - 1) as i64) as usize;
        if a <= b { Ok(a + idx) } else { Ok(a - idx) }
    }

    fn expand_bracket_quantifiers(&mut self, input: &str, open: char, close: char) -> Result<String> {
        let bytes = input.as_bytes();
        let mut out = String::with_capacity(input.len());
        let mut i = 0;

        while i < bytes.len() {
            if bytes[i] == open as u8
                && let Some(rel_close) = input[i + 1..].find(close)
            {
                let close_idx = i + 1 + rel_close;
                if close_idx > i + 1
                    && let Some((a, b, end_idx)) = parse_quantifier(input, close_idx + 1)
                {
                    let unit = &input[i..=close_idx];
                    let repeat = self.pick_range_count(a, b)?;
                    let added = unit.len().saturating_mul(repeat);
                    if out.len().saturating_add(added) > MAX_REGEX_OUTPUT_LEN {
                        return Err(FakerError::InputLimitExceeded {
                            limit: MAX_REGEX_OUTPUT_LEN,
                            actual: out.len().saturating_add(added),
                            context: "regexify output",
                        });
                    }
                    for _ in 0..repeat {
                        out.push_str(unit);
                    }
                    i = end_idx;
                    continue;
                }
            }
            let ch = input[i..].chars().next().unwrap_or('\0');
            out.push(ch);
            i += ch.len_utf8();
        }
        Ok(out)
    }

    fn expand_atom_quantifiers(&mut self, input: &str) -> Result<String> {
        let mut out = String::with_capacity(input.len());
        let mut i = 0;

        while i < input.len() {
            let mut atom_end = i;
            let mut chars = input[i..].chars();
            let Some(first) = chars.next() else {
                break;
            };
            if first == '\\' {
                atom_end += 1;
                if let Some(second) = chars.next()
                    && second != '\n'
                {
                    atom_end += second.len_utf8();
                }
            } else if first != '\n' {
                atom_end += first.len_utf8();
            } else {
                out.push(first);
                i += 1;
                continue;
            }

            if atom_end > i
                && let Some((a, b, end_idx)) = parse_quantifier(input, atom_end)
            {
                let unit = &input[i..atom_end];
                let repeat = self.pick_range_count(a, b)?;
                let added = unit.len().saturating_mul(repeat);
                if out.len().saturating_add(added) > MAX_REGEX_OUTPUT_LEN {
                    return Err(FakerError::InputLimitExceeded {
                        limit: MAX_REGEX_OUTPUT_LEN,
                        actual: out.len().saturating_add(added),
                        context: "regexify output",
                    });
                }
                for _ in 0..repeat {
                    out.push_str(unit);
                }
                i = end_idx;
                continue;
            }

            out.push_str(&input[i..i + first.len_utf8()]);
            i += first.len_utf8();
        }
        Ok(out)
    }

    fn expand_alternations(&mut self, input: &str) -> Result<String> {
        let mut out = String::with_capacity(input.len());
        let mut i = 0;
        while i < input.len() {
            if input.as_bytes()[i] == b'('
                && let Some(rel_close) = input[i + 1..].find(')')
            {
                let inner = &input[i + 1..i + 1 + rel_close];
                let cleaned = inner.replace(['(', ')'], "");
                let options: Vec<&str> = cleaned.split('|').collect();
                if let Some(&picked) = self.random_element(&options) {
                    out.push_str(picked);
                }
                i = i + 1 + rel_close + 1;
                continue;
            }
            let ch = input[i..].chars().next().unwrap_or('\0');
            out.push(ch);
            i += ch.len_utf8();
        }
        if out.len() > MAX_REGEX_OUTPUT_LEN {
            return Err(FakerError::InputLimitExceeded {
                limit: MAX_REGEX_OUTPUT_LEN,
                actual: out.len(),
                context: "regexify output",
            });
        }
        Ok(out)
    }

    fn pick_char_classes(&mut self, input: &str) -> Result<String> {
        let mut out = String::with_capacity(input.len());
        let mut i = 0;
        while i < input.len() {
            if input.as_bytes()[i] == b'['
                && let Some(rel_close) = input[i + 1..].find(']')
                && rel_close > 0
            {
                let inner = &input[i + 1..i + 1 + rel_close];
                // Strip single backslashes not followed by backslash
                let mut unescaped = Vec::with_capacity(inner.len());
                let ib = inner.as_bytes();
                let mut k = 0;
                while k < ib.len() {
                    if ib[k] == b'\\' && ib.get(k + 1) != Some(&b'\\') {
                        k += 1;
                        continue;
                    }
                    unescaped.push(ib[k]);
                    k += 1;
                }
                if let Some(&picked) = self.random_element(&unescaped) {
                    if picked == b'.' {
                        out.push_str("\\.");
                    } else {
                        out.push(char::from(picked));
                    }
                }
                i = i + 1 + rel_close + 1;
                continue;
            }
            let ch = input[i..].chars().next().unwrap_or('\0');
            out.push(ch);
            i += ch.len_utf8();
        }
        Ok(out)
    }

    fn replace_escaped_token(
        &mut self,
        input: &str,
        token: char,
        mut f: impl FnMut(&mut Self) -> String,
    ) -> String {
        let mut out = String::with_capacity(input.len());
        let mut chars = input.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\\' && chars.peek() == Some(&token) {
                chars.next();
                out.push_str(&f(self));
            } else {
                out.push(c);
            }
        }
        out
    }

    fn replace_unescaped_dot(&mut self, input: &str) -> String {
        let mut out = String::with_capacity(input.len());
        let mut prev_was_backslash = false;
        for c in input.chars() {
            if c == '.' && !prev_was_backslash {
                let ch = self.random_ascii();
                if ch == '\\' {
                    out.push_str("\\\\");
                } else {
                    out.push(ch);
                }
                prev_was_backslash = false;
            } else {
                out.push(c);
                prev_was_backslash = c == '\\';
            }
        }
        out
    }
}

pub(crate) fn check_pattern_len(pattern: &str, context: &'static str) -> Result<()> {
    if pattern.len() > MAX_PATTERN_LEN {
        return Err(FakerError::InputLimitExceeded {
            limit: MAX_PATTERN_LEN,
            actual: pattern.len(),
            context,
        });
    }
    Ok(())
}

/// Rounds `value` to `decimals` decimal places using half-away-from-zero (`PHP_ROUND_HALF_UP`).
#[must_use]
pub(crate) fn php_round(value: f64, decimals: u32) -> f64 {
    if decimals == 0 {
        return value.round();
    }
    let factor = 10_f64.powi(decimals as i32);
    (value * factor).round() / factor
}

fn replace_exact_quantifiers(input: &str) -> Result<String> {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len() + 8);
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && j < bytes.len() && bytes[j] == b'}' {
                let digits = &input[i + 1..j];
                out.push('{');
                out.push_str(digits);
                out.push(',');
                out.push_str(digits);
                out.push('}');
                i = j + 1;
                continue;
            }
        }
        let ch = input[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }
    if out.len() > MAX_REGEX_OUTPUT_LEN {
        return Err(FakerError::InputLimitExceeded {
            limit: MAX_REGEX_OUTPUT_LEN,
            actual: out.len(),
            context: "regexify output",
        });
    }
    Ok(out)
}

fn replace_unescaped_char(input: &str, target: char, replacement: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    let mut prev_backslash = false;
    for c in input.chars() {
        if c == target && !prev_backslash {
            out.push_str(replacement);
            prev_backslash = false;
        } else {
            out.push(c);
            prev_backslash = c == '\\';
        }
    }
    out
}

fn parse_quantifier(input: &str, start: usize) -> Option<(usize, usize, usize)> {
    let bytes = input.as_bytes();
    if bytes.get(start) != Some(&b'{') {
        return None;
    }
    let mut j = start + 1;
    let a_start = j;
    while j < bytes.len() && bytes[j].is_ascii_digit() {
        j += 1;
    }
    if j == a_start || bytes.get(j) != Some(&b',') {
        return None;
    }
    let a = input[a_start..j].parse::<usize>().ok()?;
    j += 1;
    let b_start = j;
    while j < bytes.len() && bytes[j].is_ascii_digit() {
        j += 1;
    }
    if j == b_start || bytes.get(j) != Some(&b'}') {
        return None;
    }
    let b = input[b_start..j].parse::<usize>().ok()?;
    Some((a, b, j + 1))
}

fn expand_char_class_ranges(input: &str) -> Result<String> {
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        if input.as_bytes()[i] == b'['
            && let Some(rel_close) = input[i + 1..].find(']')
            && rel_close > 0
        {
            let inner = &input[i + 1..i + 1 + rel_close];
            let ib = inner.as_bytes();
            out.push('[');
            let mut k = 0;
            while k < ib.len() {
                if k + 2 < ib.len() && ib[k + 1] == b'-' && is_word_byte(ib[k]) && is_word_byte(ib[k + 2]) {
                    let start = ib[k];
                    let end = ib[k + 2];
                    if start <= end {
                        for b in start..=end {
                            out.push(char::from(b));
                        }
                    } else {
                        for b in (end..=start).rev() {
                            out.push(char::from(b));
                        }
                    }
                    k += 3;
                } else {
                    let ch = inner[k..].chars().next().unwrap_or('\0');
                    out.push(ch);
                    k += ch.len_utf8();
                }
            }
            out.push(']');
            i = i + 1 + rel_close + 1;
            continue;
        }
        let ch = input[i..].chars().next().unwrap_or('\0');
        out.push(ch);
        i += ch.len_utf8();
    }
    if out.len() > MAX_REGEX_OUTPUT_LEN {
        return Err(FakerError::InputLimitExceeded {
            limit: MAX_REGEX_OUTPUT_LEN,
            actual: out.len(),
            context: "regexify output",
        });
    }
    Ok(out)
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
