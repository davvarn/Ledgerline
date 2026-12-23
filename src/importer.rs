use crate::models::{auto_guess_category_id, parse_date_flexible, round2, Category, Transaction};
use calamine::{open_workbook_auto_from_rs, Data, Reader};
use chrono::NaiveDate;
use encoding_rs::WINDOWS_1252;
use regex::Regex;
use std::io::Cursor;
use uuid::Uuid;

pub fn import_file_bytes(
    filename: &str,
    bytes: &[u8],
    categories: &[Category],
) -> Result<Vec<Transaction>, String> {
    let ext = filename
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_lowercase();

    let txs = match ext.as_str() {
        "csv" | "tsv" | "txt" => parse_csv_bytes(filename, bytes, categories)?,
        "xlsx" | "xlsm" | "xlsb" | "xls" | "ods" => parse_excel_bytes(filename, bytes, categories)?,
        "pdf" => parse_pdf_bytes(filename, bytes, categories)?,
        other => {
            return Err(format!(
                "Filformatet '.{}' stöds inte. Använd CSV, Excel (.xlsx, .xls, .ods) eller PDF.",
                other
            ))
        }
    };

    if txs.is_empty() {
        return Err(format!(
            "Hittade inga giltiga transaktioner i '{}'. Kontrollera att filen har kolumner för datum, beskrivning och belopp.",
            filename
        ));
    }

    // Many Swedish bank PDFs / e-faktura / autogiro exports list outgoing payments as unsigned
    // positive numbers (no '-' sign). If >= 90% of parsed rows are positive and there are >= 3 rows,
    // normalize rows matched to expense/savings categories to negative automatically!
    let mut txs = txs;
    let pos_count = txs.iter().filter(|t| t.amount > 0.0).count();
    if txs.len() >= 3 && (pos_count as f64 / txs.len() as f64) >= 0.90 {
        for tx in &mut txs {
            let guessed = auto_guess_category_id(&tx.original_description, -tx.amount.abs(), categories);
            let is_income_cat = categories
                .iter()
                .find(|c| c.id == guessed)
                .map(|c| c.kind == "income")
                .unwrap_or(false);
            let lower = tx.original_description.to_lowercase();
            let looks_like_income = lower.contains("lön")
                || lower.contains("salary")
                || lower.contains("pension")
                || lower.contains("återbetalning")
                || lower.contains("insättning")
                || lower.contains("utdelning");
            if !is_income_cat && !looks_like_income && tx.amount > 0.0 {
                tx.amount = -tx.amount.abs();
                tx.category_id = guessed;
            }
        }
    }

    Ok(txs)
}

pub fn parse_amount_flexible(raw: &str) -> Option<f64> {
    let mut s = raw
        .trim()
        .trim_matches('"')
        .replace('\u{00A0}', "")
        .replace('\u{202F}', "")
        .replace('\u{2212}', "-") // Unicode minus
        .replace('\u{2013}', "-") // En-dash (common in Swedish bank PDFs)
        .replace('\u{2014}', "-") // Em-dash
        .replace('−', "-")
        .replace("SEK", "")
        .replace("sek", "")
        .replace("kr", "")
        .replace("KR", "")
        .replace("Kr", "")
        .replace(' ', "");

    if s.is_empty() {
        return None;
    }

    // Accounting format: (1234.50) -> -1234.50
    let mut negative = false;
    if s.starts_with('(') && s.ends_with(')') {
        negative = true;
        s = s[1..s.len() - 1].to_string();
    }
    if s.starts_with('+') {
        s = s[1..].to_string();
    }
    if s.ends_with('-') {
        negative = true;
        s = s[..s.len() - 1].to_string();
    }

    // Determine decimal separator vs thousands separator
    let has_comma = s.contains(',');
    let has_dot = s.contains('.');
    let normalized = match (has_comma, has_dot) {
        (true, true) => {
            // Whichever comes last is the decimal separator
            if s.rfind(',') > s.rfind('.') {
                s.replace('.', "").replace(',', ".")
            } else {
                s.replace(',', "")
            }
        }
        (true, false) => {
            // If comma has 1 or 2 digits after it, it's decimal (Swedish standard)
            let after = s.rsplit(',').next().unwrap_or("");
            if after.len() <= 2 {
                s.replace(',', ".")
            } else {
                s.replace(',', "")
            }
        }
        (false, true) => {
            // If multiple dots, they're thousands separators
            if s.matches('.').count() > 1 {
                s.replace('.', "")
            } else {
                s
            }
        }
        (false, false) => s,
    };

    let val: f64 = normalized.parse().ok()?;
    if !val.is_finite() {
        return None;
    }
    let val = if negative && val > 0.0 { -val } else { val };
    Some(round2(val))
}

fn decode_text(bytes: &[u8]) -> String {
    // Strip UTF-8 BOM if present
    let stripped = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match std::str::from_utf8(stripped) {
        Ok(s) => s.to_string(),
        Err(_) => {
            let (cow, _, _) = WINDOWS_1252.decode(stripped);
            cow.into_owned()
        }
    }
}

fn detect_delimiter(text: &str) -> u8 {
    let sample: Vec<&str> = text.lines().take(20).collect();
    let candidates = [b';', b',', b'\t'];
    let mut best = b';';
    let mut best_score = 0usize;

    for &delim in &candidates {
        let ch = delim as char;
        let counts: Vec<usize> = sample
            .iter()
            .map(|l| l.matches(ch).count())
            .filter(|&c| c > 0)
            .collect();
        if counts.is_empty() {
            continue;
        }
        let score: usize = counts.iter().sum();
        if score > best_score {
            best_score = score;
            best = delim;
        }
    }
    best
}

struct ColumnMapping {
    date_idx: usize,
    desc_idx: usize,
    amount_idx: Option<usize>,
    debit_idx: Option<usize>,
    credit_idx: Option<usize>,
}

fn find_column_mapping(headers: &[String]) -> Option<ColumnMapping> {
    let lower: Vec<String> = headers
        .iter()
        .map(|h| h.trim().to_lowercase().replace('\u{feff}', ""))
        .collect();

    let find_any = |needles: &[&str]| -> Option<usize> {
        // Exact match first
        for n in needles {
            if let Some(i) = lower.iter().position(|h| h == n) {
                return Some(i);
            }
        }
        // Contains match second
        for n in needles {
            if let Some(i) = lower.iter().position(|h| h.contains(n)) {
                return Some(i);
            }
        }
        None
    };

    let date_idx = find_any(&[
        "bokföringsdag",
        "bokföringsdatum",
        "transaktionsdag",
        "transaktionsdatum",
        "datum",
        "date",
        "booking date",
        "transaction date",
        "valutadag",
        "utförandedatum",
    ])?;

    let desc_idx = find_any(&[
        "beskrivning",
        "rubrik",
        "text",
        "mottagare",
        "meddelande",
        "transaktion",
        "description",
        "merchant",
        "namn",
        "name",
        "referens",
        "specifikation",
    ]);

    let amount_idx = find_any(&[
        "belopp",
        "belopp (sek)",
        "belopp sek",
        "summa",
        "amount",
        "kronor",
        "transaktionsbelopp",
        "värde",
    ]);

    let debit_idx = find_any(&["uttag", "utgift", "debit", "kostnad"]);
    let credit_idx = find_any(&["insättning", "inkomst", "credit", "intäkt"]);

    if amount_idx.is_none() && debit_idx.is_none() && credit_idx.is_none() {
        return None;
    }

    let resolved_desc = desc_idx.unwrap_or_else(|| {
        // Pick first column that isn't date or amount
        (0..lower.len())
            .find(|&i| Some(i) != Some(date_idx) && Some(i) != amount_idx)
            .unwrap_or(date_idx)
    });

    Some(ColumnMapping {
        date_idx,
        desc_idx: resolved_desc,
        amount_idx,
        debit_idx,
        credit_idx,
    })
}

fn parse_rows_generic(
    rows: &[Vec<String>],
    filename: &str,
    categories: &[Category],
) -> Vec<Transaction> {
    if rows.is_empty() {
        return Vec::new();
    }

    // 1. Scan first 25 rows for a recognized header row
    let mut header_row_idx: Option<usize> = None;
    let mut mapping: Option<ColumnMapping> = None;

    for (idx, row) in rows.iter().take(25).enumerate() {
        if let Some(m) = find_column_mapping(row) {
            header_row_idx = Some(idx);
            mapping = Some(m);
            break;
        }
    }

    let mut result = Vec::new();

    if let (Some(h_idx), Some(map)) = (header_row_idx, mapping) {
        for row in rows.iter().skip(h_idx + 1) {
            let date_raw = row.get(map.date_idx).map(|s| s.as_str()).unwrap_or("");
            let Some(date) = parse_date_flexible(date_raw) else {
                continue;
            };

            let amount = if let Some(a_idx) = map.amount_idx {
                let raw = row.get(a_idx).map(|s| s.as_str()).unwrap_or("");
                match parse_amount_flexible(raw) {
                    Some(v) => v,
                    None => continue,
                }
            } else {
                let deb = map
                    .debit_idx
                    .and_then(|i| row.get(i))
                    .and_then(|s| parse_amount_flexible(s))
                    .unwrap_or(0.0);
                let cred = map
                    .credit_idx
                    .and_then(|i| row.get(i))
                    .and_then(|s| parse_amount_flexible(s))
                    .unwrap_or(0.0);
                if deb == 0.0 && cred == 0.0 {
                    continue;
                }
                round2(cred.abs() - deb.abs())
            };

            if amount.abs() < 0.001 {
                continue;
            }

            let desc = row
                .get(map.desc_idx)
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Okänd transaktion".to_string());

            let cat_id = auto_guess_category_id(&desc, amount, categories);
            result.push(Transaction {
                id: Uuid::new_v4().to_string(),
                date,
                description: desc.clone(),
                original_description: desc,
                amount,
                category_id: cat_id,
                note: String::new(),
                is_recurring: false,
                source_file: filename.to_string(),
                splits: Vec::new(),
                user_share_pct: 100.0,
                sample_key: None,
            });
        }
        return result;
    }

    // 2. Headerless fallback: infer date, text, and amount columns per row
    for row in rows {
        let mut date_found: Option<(usize, String)> = None;
        let mut amount_found: Option<(usize, f64)> = None;
        for (i, cell) in row.iter().enumerate() {
            if date_found.is_none() {
                if let Some(d) = parse_date_flexible(cell) {
                    date_found = Some((i, d));
                    continue;
                }
            }
            if let Some(a) = parse_amount_flexible(cell) {
                // Prefer first amount-looking cell (not trailing running balance)
                if amount_found.is_none() && a.abs() >= 0.01 {
                    amount_found = Some((i, a));
                }
            }
        }
        if let (Some((di, date)), Some((ai, amount))) = (date_found, amount_found) {
            let desc = row
                .iter()
                .enumerate()
                .filter(|(i, s)| *i != di && *i != ai && !s.trim().is_empty())
                .map(|(_, s)| s.trim())
                .collect::<Vec<_>>()
                .join(" ");
            let desc = if desc.is_empty() {
                "Importerad post".to_string()
            } else {
                desc
            };
            let cat_id = auto_guess_category_id(&desc, amount, categories);
            result.push(Transaction {
                id: Uuid::new_v4().to_string(),
                date,
                description: desc.clone(),
                original_description: desc,
                amount,
                category_id: cat_id,
                note: String::new(),
                is_recurring: false,
                source_file: filename.to_string(),
                splits: Vec::new(),
                user_share_pct: 100.0,
                sample_key: None,
            });
        }
    }

    result
}

fn parse_csv_bytes(
    filename: &str,
    bytes: &[u8],
    categories: &[Category],
) -> Result<Vec<Transaction>, String> {
    let text = decode_text(bytes);
    let delimiter = detect_delimiter(&text);

    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());

    let mut rows: Vec<Vec<String>> = Vec::new();
    for rec in reader.records() {
        if let Ok(r) = rec {
            let cells: Vec<String> = r.iter().map(|c| c.trim().to_string()).collect();
            if cells.iter().any(|c| !c.is_empty()) {
                rows.push(cells);
            }
        }
    }

    Ok(parse_rows_generic(&rows, filename, categories))
}

fn excel_serial_to_date(serial: f64) -> Option<String> {
    if serial < 25000.0 || serial > 65000.0 {
        return None;
    }
    let epoch = NaiveDate::from_ymd_opt(1899, 12, 30)?;
    let days = serial.floor() as i64;
    let d = epoch + chrono::Duration::days(days);
    Some(d.format("%Y-%m-%d").to_string())
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.trim().to_string(),
        Data::Float(f) => {
            if (f.fract()).abs() < 1e-9 {
                format!("{:.0}", f)
            } else {
                format!("{:.2}", f)
            }
        }
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => excel_serial_to_date(dt.as_f64()).unwrap_or_default(),
        Data::DateTimeIso(s) => s.clone(),
        Data::DurationIso(s) => s.clone(),
        Data::Error(_) => String::new(),
    }
}

fn parse_excel_bytes(
    filename: &str,
    bytes: &[u8],
    categories: &[Category],
) -> Result<Vec<Transaction>, String> {
    let cursor = Cursor::new(bytes);
    let mut workbook = open_workbook_auto_from_rs(cursor)
        .map_err(|e| format!("Kunde inte läsa Excel/ODS-filen '{}': {}", filename, e))?;

    let sheet_names = workbook.sheet_names().to_vec();
    let mut best_txs: Vec<Transaction> = Vec::new();

    for name in sheet_names {
        if let Ok(range) = workbook.worksheet_range(&name) {
            let mut rows: Vec<Vec<String>> = Vec::new();
            for row in range.rows() {
                let cells: Vec<String> = row.iter().map(cell_to_string).collect();
                if cells.iter().any(|c| !c.is_empty()) {
                    rows.push(cells);
                }
            }
            let txs = parse_rows_generic(&rows, filename, categories);
            if txs.len() > best_txs.len() {
                best_txs = txs;
            }
        }
    }

    Ok(best_txs)
}

fn parse_pdf_bytes(
    filename: &str,
    bytes: &[u8],
    categories: &[Category],
) -> Result<Vec<Transaction>, String> {
    let text = pdf_extract::extract_text_from_mem(bytes)
        .map_err(|e| format!("Kunde inte läsa text ur PDF-filen '{}': {}", filename, e))?;

    // Match lines containing a date and at least one monetary amount
    // Supports -, − (\u{2212}), – (\u{2013}), — (\u{2014}), and trailing minus (e.g. "4 490,00-")
    let re_date =
        Regex::new(r"\b(\d{4}[-/.]\d{2}[-/.]\d{2}|\d{2}[-/.]\d{2}[-/.]\d{4}|\d{2}-\d{2}-\d{2})\b")
            .unwrap();
    let re_amount = Regex::new(
        r"([+\-−–—]?\s?\d{1,3}(?:[\s\u{00A0}.]\d{3})*[,.]\d{2}[+\-−–—]?|[+\-−–—]\s?\d{1,3}(?:[\s\u{00A0}]\d{3})*)\s*(?:kr|SEK)?",
    )
    .unwrap();

    let mut result = Vec::new();

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.len() < 10 {
            continue;
        }
        let Some(date_match) = re_date.find(line) else {
            continue;
        };
        let Some(date) = parse_date_flexible(date_match.as_str()) else {
            continue;
        };

        let after_date = &line[date_match.end()..];
        let amounts: Vec<(usize, usize, f64)> = re_amount
            .captures_iter(after_date)
            .filter_map(|cap| {
                let m = cap.get(0)?;
                let num_str = cap.get(1)?.as_str();
                let val = parse_amount_flexible(num_str)?;
                Some((m.start(), m.end(), val))
            })
            .collect();

        if amounts.is_empty() {
            continue;
        }

        // In bank PDF statements with [Description] [Amount] [Running Balance],
        // the transaction amount is the second-to-last number if there are >= 2 numbers,
        // otherwise the only number.
        let (amt_start, _, amount) = if amounts.len() >= 2 {
            amounts[amounts.len() - 2]
        } else {
            amounts[0]
        };

        if amount.abs() < 0.01 {
            continue;
        }

        let desc_raw = after_date[..amt_start].trim();
        // Also strip a second date if the bank prints both Bokföringsdag & Transaktionsdag
        let desc_clean = re_date.replace_all(desc_raw, "").trim().to_string();
        let desc = if desc_clean.is_empty() {
            "PDF-transaktion".to_string()
        } else {
            desc_clean
        };

        let cat_id = auto_guess_category_id(&desc, amount, categories);
        result.push(Transaction {
            id: Uuid::new_v4().to_string(),
            date,
            description: desc.clone(),
            original_description: desc,
            amount,
            category_id: cat_id,
            note: String::new(),
            is_recurring: false,
            source_file: filename.to_string(),
            splits: Vec::new(),
            user_share_pct: 100.0,
            sample_key: None,
        });
    }

    Ok(result)
}
