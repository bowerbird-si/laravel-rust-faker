//! Repo-wide synthetic-data scanner enforcing that fixtures, docs, and tests
//! never contain plaintext personal identifiers (IBANs, credit card numbers,
//! phone numbers, national IDs, or VAT numbers).
//!
//! IMPORTANT: Findings report ONLY file path, line, column, and category —
//! never the matched value.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use laravel_rust_faker_core::calculators::{
    iban, is_valid_be_rrn, is_valid_bsn, is_valid_fr_nir, is_valid_gb_vat, luhn,
};
use regex::Regex;

/// Documented well-known public test IBAN (ABN AMRO) permitted in docs/README only.
const ALLOWED_DOC_TEST_IBAN: &str = "NL00XXXX0000000000";

struct Finding {
    path: PathBuf,
    line: usize,
    col: usize,
    kind: &'static str,
}

fn scan_content(path: &Path, content: &str, allow_doc_test_iban: bool) -> Vec<Finding> {
    let re_iban = Regex::new(r"\b[A-Z]{2}\d{2}[A-Z0-9]{11,30}\b").unwrap();
    let re_card = Regex::new(r"\b(?:4\d{12}(?:\d{3})?|5[1-5]\d{14}|2(?:22[1-9]|2[3-9]\d|[3-6]\d{2}|7[01]\d|720)\d{12}|3[47]\d{13}|6011\d{12}|35(?:28|89)\d{12}|\d{4}[-\s]\d{4}[-\s]\d{4}[-\s]\d{3,4})\b").unwrap();
    let re_phone_e164 = Regex::new(r"(?:^|[^0-9A-Za-z_+])\+[1-9]\d{7,14}\b").unwrap();
    let re_phone_nanpa = Regex::new(r"\b(?:\(\d{3}\)\s*\d{3}-\d{4}|\d{3}-\d{3}-\d{4})\b").unwrap();
    let re_ssn = Regex::new(r"\b\d{3}-\d{2}-\d{4}\b").unwrap();
    let re_nino = Regex::new(r"\b[A-CEGHJ-PR-TW-Z]{2}\d{6}[A-D]\b").unwrap();
    let re_fr_nir =
        Regex::new(r"\b[12]\s?\d{2}\s?(?:0[1-9]|1[0-2])\s?(?:\d{2}|2[AB])\s?\d{3}\s?\d{3}\s?\d{2}\b")
            .unwrap();
    let re_vat = Regex::new(
        r"\b(?:NL\d{9}B\d{2}|BE\s?0\d{9}|FR\s?\d{2}\s?\d{3}\s?\d{3}\s?\d{3}|GB\d{3}\s\d{4}\s\d{2})\b",
    )
    .unwrap();
    let re_digits_9 = Regex::new(r"\b\d{9}\b").unwrap();
    let re_digits_11 = Regex::new(r"\b\d{11}\b").unwrap();

    let mut findings = Vec::new();
    let is_fixture = path.to_string_lossy().contains("conformance/fixtures/");

    for (line_idx, line) in content.lines().enumerate() {
        let line_no = line_idx + 1;

        for m in re_iban.find_iter(line) {
            let candidate = m.as_str();
            if allow_doc_test_iban && candidate == ALLOWED_DOC_TEST_IBAN {
                continue;
            }
            if iban::is_valid(candidate) {
                findings.push(Finding {
                    path: path.to_path_buf(),
                    line: line_no,
                    col: m.start() + 1,
                    kind: "iban",
                });
            }
        }

        for m in re_card.find_iter(line) {
            let digits: String = m.as_str().chars().filter(char::is_ascii_digit).collect();
            if (13..=19).contains(&digits.len()) && luhn::is_valid(&digits) {
                // Distinguish EAN-13 / ISBN-13 barcodes explicitly inside barcode fixture lines
                let is_barcode_field = is_fixture
                    && (line.contains("barcode-")
                        || line.contains("\"expected\": \"978")
                        || line.contains("\"expected\": \"979"));
                if !is_barcode_field {
                    findings.push(Finding {
                        path: path.to_path_buf(),
                        line: line_no,
                        col: m.start() + 1,
                        kind: "credit_card",
                    });
                }
            }
        }

        for m in re_phone_e164.find_iter(line) {
            findings.push(Finding {
                path: path.to_path_buf(),
                line: line_no,
                col: m.start() + 1,
                kind: "phone_e164",
            });
        }

        for m in re_phone_nanpa.find_iter(line) {
            findings.push(Finding {
                path: path.to_path_buf(),
                line: line_no,
                col: m.start() + 1,
                kind: "phone_nanpa",
            });
        }

        for m in re_ssn.find_iter(line) {
            findings.push(Finding {
                path: path.to_path_buf(),
                line: line_no,
                col: m.start() + 1,
                kind: "national_id_ssn",
            });
        }

        for m in re_nino.find_iter(line) {
            findings.push(Finding {
                path: path.to_path_buf(),
                line: line_no,
                col: m.start() + 1,
                kind: "national_id_nino",
            });
        }

        for m in re_fr_nir.find_iter(line) {
            if is_valid_fr_nir(m.as_str()) {
                findings.push(Finding {
                    path: path.to_path_buf(),
                    line: line_no,
                    col: m.start() + 1,
                    kind: "national_id_fr_nir",
                });
            }
        }

        for m in re_vat.find_iter(line) {
            let s = m.as_str();
            if !s.starts_with("GB") || is_valid_gb_vat(s) {
                findings.push(Finding {
                    path: path.to_path_buf(),
                    line: line_no,
                    col: m.start() + 1,
                    kind: "vat_number",
                });
            }
        }

        // Check standalone 9-digit BSNs / 11-digit Belgian RRNs in non-RNG fixtures & docs
        let is_rng_fixture = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n == "rng.json" || n == "base.json");
        if !is_rng_fixture && !line.contains("timestamp") && !line.contains("fixed_now") {
            for m in re_digits_9.find_iter(line) {
                let s = m.as_str();
                // Skip well-known non-BSN markers (e.g. git/issue numeric ids or coordinates)
                if is_valid_bsn(s)
                    && line.contains('"')
                    && !line.contains("latitude")
                    && !line.contains("longitude")
                {
                    findings.push(Finding {
                        path: path.to_path_buf(),
                        line: line_no,
                        col: m.start() + 1,
                        kind: "national_id_bsn_shaped",
                    });
                }
            }
            for m in re_digits_11.find_iter(line) {
                let s = m.as_str();
                if is_valid_be_rrn(s) {
                    // Check plausible YYMMDD prefix
                    let mm: u32 = s[2..4].parse().unwrap_or(99);
                    let dd: u32 = s[4..6].parse().unwrap_or(99);
                    if (1..=12).contains(&mm) && (1..=31).contains(&dd) {
                        findings.push(Finding {
                            path: path.to_path_buf(),
                            line: line_no,
                            col: m.start() + 1,
                            kind: "national_id_be_rrn_shaped",
                        });
                    }
                }
            }
        }
    }

    findings
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if matches!(
            name_str.as_ref(),
            ".git" | "target" | "vendor" | ".agents" | ".claude"
        ) {
            continue;
        }
        if path.is_dir() {
            collect_files(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

#[test]
fn repo_contains_no_plaintext_personal_identifiers() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let targets = [
        root.join("conformance/fixtures"),
        root.join("docs"),
        root.join("README.md"),
        root.join("crates/laravel-rust-faker-core/tests"),
        root.join("crates/laravel-rust-faker/tests"),
        root.join("crates/laravel-rust-faker/examples"),
    ];

    let mut files = Vec::new();
    for t in &targets {
        if t.is_file() {
            files.push(t.clone());
        } else if t.is_dir() {
            collect_files(t, &mut files);
        }
    }
    files.sort();

    let mut all_findings = Vec::new();
    for path in files {
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        let rel = path.strip_prefix(&root).unwrap_or(&path);
        let is_doc_or_scanner = rel.starts_with("docs")
            || rel == Path::new("README.md")
            || rel.ends_with("synthetic_data_scan.rs");
        all_findings.extend(scan_content(rel, &content, is_doc_or_scanner));
    }

    if !all_findings.is_empty() {
        // Report ONLY path, line, column, and category — NEVER the value!
        let mut report = String::from("Plaintext personal-identifier-shaped values detected:\n");
        for f in &all_findings {
            report.push_str(&format!(
                "  {}:{}:{} ({})\n",
                f.path.display(),
                f.line,
                f.col,
                f.kind
            ));
        }
        panic!("{report}");
    }
}

#[test]
fn scanner_catches_generated_identifiers_in_memory() {
    // Dynamically generate synthetic values in memory (never committed to disk)
    // and assert that scan_content flags every category while reporting only location + kind.
    let mut faker = laravel_rust_faker_core::Generator::seeded(42);
    let sample_iban = faker.iban(Some("NL"), "", None).unwrap();
    let sample_card = faker.credit_card_number(Some("Visa"), false, "-").unwrap();
    let sample_phone = faker.e164_phone_number().unwrap();
    let sample_ssn = faker.ssn();

    let synthetic_doc = format!(
        "a = \"{sample_iban}\"\nb = \"{sample_card}\"\nc = \"{sample_phone}\"\nd = \"{sample_ssn}\"\n"
    );
    let hits = scan_content(Path::new("<memory>"), &synthetic_doc, false);
    let kinds: Vec<&str> = hits.iter().map(|h| h.kind).collect();
    assert!(kinds.contains(&"iban"), "scanner must flag IBAN");
    assert!(kinds.contains(&"credit_card"), "scanner must flag credit card");
    assert!(kinds.contains(&"phone_e164"), "scanner must flag E.164 phone");
    assert!(kinds.contains(&"national_id_ssn"), "scanner must flag SSN");
}
