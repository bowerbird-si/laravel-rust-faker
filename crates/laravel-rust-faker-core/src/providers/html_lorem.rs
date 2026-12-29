//! HTML lorem provider matching `Faker\Provider\HtmlLorem`.

use std::collections::HashSet;

use crate::error::{FakerError, Result};
use crate::generator::Generator;

/// Maximum HTML tree depth permitted by [`Generator::random_html`].
pub const MAX_HTML_DEPTH: usize = 10;

/// Maximum sibling width permitted by [`Generator::random_html`].
pub const MAX_HTML_WIDTH: usize = 20;

impl Generator {
    /// Generates a synthetic HTML document matching PHP `HtmlLorem::randomHtml($maxDepth, $maxWidth)` byte-for-byte.
    ///
    /// # Errors
    /// Returns [`FakerError::InputLimitExceeded`] if `max_depth > MAX_HTML_DEPTH` or `max_width > MAX_HTML_WIDTH`.
    pub fn random_html(&mut self, max_depth: usize, max_width: usize) -> Result<String> {
        if max_depth > MAX_HTML_DEPTH {
            return Err(FakerError::InputLimitExceeded {
                limit: MAX_HTML_DEPTH,
                actual: max_depth,
                context: "random_html max_depth",
            });
        }
        if max_width > MAX_HTML_WIDTH {
            return Err(FakerError::InputLimitExceeded {
                limit: MAX_HTML_WIDTH,
                actual: max_width,
                context: "random_html max_width",
            });
        }

        let mut seen_ids: HashSet<i64> = HashSet::new();
        let mut out = String::from("<html><head><title>");

        // head -> title
        let title_words = self.number_between(1, 10) as usize;
        push_html_text(&mut out, &self.sentence(title_words, true));
        out.push_str("</title></head><body>");

        // body -> login form (matches PHP's exact RNG consumption order, including unused submit value!)
        let user_label = self.word();
        let pass_label = self.word();
        let _unused_submit_value = self.word();
        let action = self.safe_email_domain();

        out.push_str("<form action=\"");
        push_html_attr(&mut out, &action);
        out.push_str("\" method=\"POST\"><label for=\"username\">");
        push_html_text(&mut out, &user_label);
        out.push_str("</label><input type=\"text\" id=\"username\"><label for=\"password\">");
        push_html_text(&mut out, &pass_label);
        out.push_str("</label><input type=\"password\" id=\"password\"></form>");

        // body -> random subtree
        self.append_random_subtree(&mut out, max_depth, max_width, &mut seen_ids)?;

        out.push_str("</body></html>\n");
        Ok(out)
    }

    fn append_random_subtree(
        &mut self,
        out: &mut String,
        max_depth: usize,
        max_width: usize,
        seen_ids: &mut HashSet<i64>,
    ) -> Result<()> {
        let Some(depth) = max_depth.checked_sub(1) else {
            return Ok(());
        };
        if depth == 0 {
            return Ok(());
        }

        let siblings = if max_width == 0 {
            0
        } else {
            self.number_between(1, max_width as i64) as usize
        };

        for _ in 0..siblings {
            if out.len() >= 4_194_304 {
                return Err(FakerError::InputLimitExceeded {
                    limit: 4_194_304,
                    actual: out.len(),
                    context: "HTML subtree",
                });
            }
            if depth == 1 {
                self.append_random_leaf(out);
            } else {
                out.push_str("<div ");
                self.append_random_attribute(out, seen_ids)?;
                out.push('>');
                let child_depth = self.number_between(0, depth as i64) as usize;
                self.append_random_subtree(out, child_depth, max_width, seen_ids)?;
                out.push_str("</div>");
            }
        }
        Ok(())
    }

    fn append_random_attribute(&mut self, out: &mut String, seen_ids: &mut HashSet<i64>) -> Result<()> {
        match self.number_between(1, 2) {
            1 => {
                let cls = self.word();
                out.push_str("class=\"");
                push_html_attr(out, &cls);
                out.push('"');
            }
            _ => {
                let mut found = None;
                for _ in 0..10_000 {
                    let n = self.random_number(Some(5), false)?;
                    if seen_ids.insert(n) {
                        found = Some(n);
                        break;
                    }
                }
                let id = found.ok_or(FakerError::Overflow {
                    max_retries: 10_000,
                    kind: "unique",
                })?;
                out.push_str(&format!("id=\"{id}\""));
            }
        }
        Ok(())
    }

    fn append_random_leaf(&mut self, out: &mut String) {
        match self.number_between(1, 10) {
            1 => {
                let n = self.number_between(1, 10) as usize;
                out.push_str("<p>");
                push_html_text(out, &self.sentence(n, true));
                out.push_str("</p>");
            }
            2 => {
                let n = self.number_between(1, 10) as usize;
                let text = self.sentence(n, true);
                let href = self.safe_email_domain();
                out.push_str("<a href=\"");
                push_html_attr(out, &href);
                out.push_str("\">");
                push_html_text(out, &text);
                out.push_str("</a>");
            }
            3 => {
                let n = self.number_between(1, 10) as usize;
                out.push_str("<span>");
                push_html_text(out, &self.sentence(n, true));
                out.push_str("</span>");
            }
            4 => {
                let num = self.number_between(1, 11) as usize;
                out.push_str("<ul>");
                for _ in 0..num {
                    let n = self.number_between(1, 4) as usize;
                    out.push_str("<li>");
                    push_html_text(out, &self.sentence(n, true));
                    out.push_str("</li>");
                }
                out.push_str("</ul>");
            }
            5 => {
                let level = self.number_between(1, 3);
                let n = self.number_between(1, 10) as usize;
                out.push_str(&format!("<h{level}>"));
                push_html_text(out, &self.sentence(n, true));
                out.push_str(&format!("</h{level}>"));
            }
            6 => {
                let n = self.number_between(1, 10) as usize;
                out.push_str("<b>");
                push_html_text(out, &self.sentence(n, true));
                out.push_str("</b>");
            }
            7 => {
                let n = self.number_between(1, 10) as usize;
                out.push_str("<i>");
                push_html_text(out, &self.sentence(n, true));
                out.push_str("</i>");
            }
            8 => {
                let rows = self.number_between(1, 10) as usize;
                let cols = self.number_between(1, 6) as usize;
                out.push_str("<table><thead><tr>");
                for _ in 0..cols {
                    let n = self.number_between(1, 4) as usize;
                    out.push_str("<th>");
                    push_html_text(out, &self.sentence(n, true));
                    out.push_str("</th>");
                }
                out.push_str("</tr></thead><tbody>");
                for _ in 0..rows {
                    out.push_str("<tr>");
                    for _ in 0..cols {
                        let n = self.number_between(1, 10) as usize;
                        out.push_str("<td>");
                        push_html_text(out, &self.sentence(n, true));
                        out.push_str("</td>");
                    }
                    out.push_str("</tr>");
                }
                out.push_str("</tbody></table>");
            }
            _ => {
                let n = self.number_between(1, 10) as usize;
                push_html_text(out, &self.sentence(n, true));
            }
        }
    }
}

fn push_html_text(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
}

fn push_html_attr(out: &mut String, val: &str) {
    for ch in val.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
}
