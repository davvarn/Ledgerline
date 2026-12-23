use crate::models::{
    auto_guess_category_id, round2, BudgetProject, RecurringSuggestion, Transaction,
};
use chrono::NaiveDate;
use regex::Regex;
use std::collections::{HashMap, HashSet};

/// Normalizes a bank description into a stable merchant/payment key so that
/// e.g. "AUTOGIRO HSB BOSTADSRÄTT 4410" and "AUTOGIRO HSB BOSTADSRÄTT 4411"
/// or "SPOTIFY AB 2026-09-15" group together cleanly.
pub fn normalize_match_key(desc: &str) -> String {
    let lower = desc.to_lowercase();
    let re_dates = Regex::new(r"\b\d{2,4}[-/.]\d{1,2}[-/.]\d{1,4}\b").unwrap();
    let re_nums = Regex::new(r"\b\d{3,}\b").unwrap();
    let re_spaces = Regex::new(r"\s+").unwrap();

    let s = re_dates.replace_all(&lower, " ");
    let s = re_nums.replace_all(&s, " ");
    let s = s
        .replace("autogiro", "")
        .replace("kortköp", "")
        .replace("kortkop", "")
        .replace("bg ", "")
        .replace("pg ", "")
        .replace('*', " ");
    let s = re_spaces.replace_all(s.trim(), " ");
    s.trim().to_string()
}

fn friendly_display_name(raw: &str) -> String {
    let re_nums = Regex::new(r"\b\d{4,}\b").unwrap();
    let cleaned = re_nums.replace_all(raw, "");
    let cleaned = cleaned
        .replace("AUTOGIRO ", "")
        .replace("Autogiro ", "")
        .replace("autogiro ", "")
        .replace("KORTKÖP ", "")
        .trim()
        .to_string();
    if cleaned.is_empty() {
        return raw.trim().to_string();
    }

    // If all uppercase, convert to nice Title Case while preserving short acronyms (HSB, SBAB, SL, ICA, AB)
    let is_all_upper = cleaned
        .chars()
        .filter(|c| c.is_alphabetic())
        .all(|c| c.is_uppercase());
    if is_all_upper {
        let acronyms = ["HSB", "SBAB", "SL", "ICA", "CSN", "ISK", "AB", "SATS", "BRF"];
        cleaned
            .split_whitespace()
            .map(|word| {
                if acronyms.contains(&word) {
                    word.to_string()
                } else {
                    let mut chars = word.chars();
                    match chars.next() {
                        Some(first) => {
                            format!("{}{}", first.to_uppercase(), chars.as_str().to_lowercase())
                        }
                        None => String::new(),
                    }
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    } else {
        cleaned
    }
}

/// Payment processors, peer-to-peer transfers, and everyday retail stores
/// that frequently appear across months with different amounts and should NOT
/// be suggested as recurring bills unless the exact same amount repeats monthly.
const VARIABLE_MERCHANTS: &[&str] = &[
    "klarna",
    "swish",
    "paypal",
    "qliro",
    "walley",
    "svea",
    "zettle",
    "izettle",
    "sumup",
    "stripe",
    "vipps",
    "mobilepay",
    "ica",
    "willys",
    "coop",
    "lidl",
    "hemköp",
    "hemkop",
    "city gross",
    "tempo",
    "systembolaget",
    "foodora",
    "wolt",
    "uber",
    "bolt",
    "pressbyrån",
    "pressbyran",
    "7-eleven",
    "circle k",
    "okq8",
    "preem",
    "st1",
    "ingo",
    "amazon",
    "ikea",
    "clas ohlson",
    "biltema",
    "jula",
    "apotek",
    "mcdonald",
    "burger king",
    "max burgers",
    "espresso house",
    "h&m",
    "zalando",
    "elgiganten",
    "netonnet",
];

/// Known recurring bill / utility / subscription / salary keywords where moderate
/// month-to-month variance (e.g. electricity bills) is still a genuine recurring bill.
const KNOWN_BILL_KEYWORDS: &[&str] = &[
    "hyra",
    "hsb",
    "riksbyggen",
    "heimstaden",
    "wallenstam",
    "brf",
    "bostad",
    "sbab",
    "bolån",
    "bolan",
    "dnb",
    "csn",
    "lån",
    "vattenfall",
    "fortum",
    "ellevio",
    "e.on",
    "eon",
    "tibber",
    "tekniska verken",
    "elhandel",
    "elnät",
    "telia",
    "tele2",
    "telenor",
    "tre ",
    "bahnhof",
    "comviq",
    "hallon",
    "vimla",
    "bredband",
    "spotify",
    "netflix",
    "disney",
    "viaplay",
    "hbo",
    "icloud",
    "youtube",
    "storytel",
    "bookbeat",
    "trygg-hansa",
    "trygg hansa",
    "folksam",
    "svedea",
    "länsförsäkringar",
    "if skade",
    "hedvig",
    "försäkring",
    "a-kassa",
    "akassa",
    "arbetslöshetskassan",
    "unionen",
    "sats",
    "friskis",
    "nordic wellness",
    "fitness24",
    "sl ",
    "västtrafik",
    "skånetrafiken",
    "avanza",
    "nordnet",
    "lysa",
    "lön",
    "salary",
    "pension",
];

fn is_variable_merchant(norm_key: &str) -> bool {
    VARIABLE_MERCHANTS.iter().any(|m| norm_key.contains(m))
}

fn is_known_bill(norm_key: &str) -> bool {
    KNOWN_BILL_KEYWORDS.iter().any(|k| norm_key.contains(k))
}

pub fn detect_recurring_suggestions(project: &BudgetProject) -> Vec<RecurringSuggestion> {
    let confirmed_keys: HashSet<String> = project
        .recurring_rules
        .iter()
        .map(|r| r.match_key.clone())
        .collect();
    let dismissed_keys: HashSet<String> = project
        .dismissed_recurring_keys
        .iter()
        .cloned()
        .collect();

    // 1. Group by normalized description key + sign (income vs expense)
    let mut by_key: HashMap<String, Vec<&Transaction>> = HashMap::new();
    for tx in &project.transactions {
        let norm = normalize_match_key(&tx.original_description);
        if norm.len() < 2 {
            continue;
        }
        let sign = if tx.amount >= 0.0 { "+" } else { "-" };
        let key = format!("{}|{}", sign, norm);
        by_key.entry(key).or_default().push(tx);
    }

    let mut suggestions: Vec<RecurringSuggestion> = Vec::new();
    let mut used_tx_ids: HashSet<String> = HashSet::new();

    for (key, mut txs) in by_key {
        if txs.len() < 2 || confirmed_keys.contains(&key) || dismissed_keys.contains(&key) {
            continue;
        }

        // Sort by date ascending
        txs.sort_by(|a, b| a.date.cmp(&b.date));

        // Count distinct YYYY-MM months
        let distinct_months: HashSet<&str> = txs
            .iter()
            .filter_map(|t| t.date.get(..7))
            .collect();
        if distinct_months.len() < 2 {
            continue;
        }

        // Compute average amount and amount consistency
        let sum: f64 = txs.iter().map(|t| t.amount).sum();
        let avg = sum / (txs.len() as f64);
        let max_dev = txs
            .iter()
            .map(|t| (t.amount - avg).abs())
            .fold(0.0_f64, f64::max);
        let rel_dev = if avg.abs() > 0.01 {
            max_dev / avg.abs()
        } else {
            1.0
        };

        // Smart recurring heuristics:
        // 1. Variable processors / retail (Klarna, Swish, ICA, etc.) must have EXACT same
        //    amount (<= 1 kr variance) and ~1x/month cadence to be considered a fixed installment.
        // 2. Known utilities/bills (Vattenfall, Tekniska Verken, etc.) allow up to 35% variance.
        // 3. Other merchants must have tight amount consistency (<= 5 kr or <= 4% variance)
        //    and ~1x/month cadence (<= 1.35x/month).
        let avg_per_month = (txs.len() as f64) / (distinct_months.len() as f64);
        let norm_desc = key.split_once('|').map(|(_, n)| n).unwrap_or(&key);
        let is_var_merchant = is_variable_merchant(norm_desc);
        let is_bill = is_known_bill(norm_desc);

        let is_exact = max_dev <= 1.0 && avg_per_month <= 1.25;
        let is_exact_or_stable = (max_dev <= 5.0 || rel_dev <= 0.04) && avg_per_month <= 1.35;
        let is_known_utility_bill = is_bill && avg_per_month <= 1.35 && rel_dev <= 0.35;

        if is_var_merchant {
            if !is_exact {
                continue;
            }
        } else if !is_exact_or_stable && !is_known_utility_bill {
            continue;
        }

        let frequency = infer_frequency(&txs);
        let sample_tx = txs.last().unwrap();
        let suggested_cat_id =
            infer_recurring_category(&sample_tx.original_description, avg, project);
        let suggested_cat_name = project
            .categories
            .iter()
            .find(|c| c.id == suggested_cat_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Övrigt".to_string());

        let reason = if max_dev <= 1.0 {
            format!(
                "Exakt samma belopp ({:.0} kr) i {} olika månader",
                avg.abs(),
                distinct_months.len()
            )
        } else if is_exact_or_stable {
            format!(
                "Nästan samma belopp (snitt {:.0} kr) i {} månader",
                avg.abs(),
                distinct_months.len()
            )
        } else {
            format!(
                "Återkommande månadsbetalning (snitt {:.0} kr) i {} månader",
                avg.abs(),
                distinct_months.len()
            )
        };

        let tx_ids: Vec<String> = txs.iter().map(|t| t.id.clone()).collect();
        for id in &tx_ids {
            used_tx_ids.insert(id.clone());
        }

        suggestions.push(RecurringSuggestion {
            match_key: key,
            suggested_name: friendly_display_name(&sample_tx.description),
            suggested_category_id: suggested_cat_id,
            suggested_category_name: suggested_cat_name,
            avg_amount: round2(avg),
            frequency,
            occurrences: txs.len(),
            last_date: sample_tx.date.clone(),
            transaction_ids: tx_ids,
            reason,
        });
    }

    // 2. Fallback: exact same amount repeating in >= 2 distinct months even if description changed
    let mut by_amount: HashMap<i64, Vec<&Transaction>> = HashMap::new();
    for tx in &project.transactions {
        if used_tx_ids.contains(&tx.id) || tx.is_recurring {
            continue;
        }
        // Skip variable payment processors / retail in amount-only fallback too
        let norm = normalize_match_key(&tx.original_description);
        if is_variable_merchant(&norm) {
            continue;
        }
        // Only meaningful amounts (>= 50 kr)
        if tx.amount.abs() < 50.0 {
            continue;
        }
        let rounded_kr = tx.amount.round() as i64;
        by_amount.entry(rounded_kr).or_default().push(tx);
    }

    for (amt_kr, mut txs) in by_amount {
        let distinct_months: HashSet<&str> = txs.iter().filter_map(|t| t.date.get(..7)).collect();
        if distinct_months.len() < 2 {
            continue;
        }
        let key = format!("amt|{}", amt_kr);
        if confirmed_keys.contains(&key) || dismissed_keys.contains(&key) {
            continue;
        }
        txs.sort_by(|a, b| a.date.cmp(&b.date));
        let avg = txs.iter().map(|t| t.amount).sum::<f64>() / (txs.len() as f64);
        let sample_tx = txs.last().unwrap();
        let suggested_cat_id =
            infer_recurring_category(&sample_tx.original_description, avg, project);
        let suggested_cat_name = project
            .categories
            .iter()
            .find(|c| c.id == suggested_cat_id)
            .map(|c| c.name.clone())
            .unwrap_or_else(|| "Övrigt".to_string());

        suggestions.push(RecurringSuggestion {
            match_key: key,
            suggested_name: friendly_display_name(&sample_tx.description),
            suggested_category_id: suggested_cat_id,
            suggested_category_name: suggested_cat_name,
            avg_amount: round2(avg),
            frequency: infer_frequency(&txs),
            occurrences: txs.len(),
            last_date: sample_tx.date.clone(),
            transaction_ids: txs.iter().map(|t| t.id.clone()).collect(),
            reason: format!(
                "Samma belopp ({} kr) upprepas i {} olika månader",
                amt_kr.abs(),
                distinct_months.len()
            ),
        });
    }

    // Sort by absolute amount descending so the biggest items (Lön, Hyra, Lån) appear first!
    suggestions.sort_by(|a, b| {
        b.avg_amount
            .abs()
            .partial_cmp(&a.avg_amount.abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    suggestions
}

fn infer_frequency(txs: &[&Transaction]) -> String {
    let dates: Vec<NaiveDate> = txs
        .iter()
        .filter_map(|t| NaiveDate::parse_from_str(&t.date, "%Y-%m-%d").ok())
        .collect();
    if dates.len() < 2 {
        return "Månadsvis".to_string();
    }
    let mut diffs = Vec::new();
    for w in dates.windows(2) {
        let d = (w[1] - w[0]).num_days().abs();
        if d > 0 {
            diffs.push(d);
        }
    }
    if diffs.is_empty() {
        return "Månadsvis".to_string();
    }
    let avg_days = (diffs.iter().sum::<i64>() as f64) / (diffs.len() as f64);
    if avg_days <= 10.0 {
        "Veckovis".to_string()
    } else if avg_days <= 45.0 {
        "Månadsvis".to_string()
    } else if avg_days <= 115.0 {
        "Kvartalsvis".to_string()
    } else {
        "Årlig".to_string()
    }
}

fn infer_recurring_category(desc: &str, avg_amount: f64, project: &BudgetProject) -> String {
    let guessed = auto_guess_category_id(desc, avg_amount, &project.categories);
    if guessed != "cat_ovrigt" && guessed != "cat_ovrig_inkomst" {
        return guessed;
    }
    let has_cat = |id: &str| project.categories.iter().any(|c| c.id == id);

    // Extra heuristics specifically for recurring amounts (hyra, lön, lån, abonnemang)
    if avg_amount >= 10000.0 && has_cat("cat_lon") {
        return "cat_lon".to_string();
    }
    if avg_amount <= -5500.0 && has_cat("cat_hyra") {
        return "cat_hyra".to_string();
    }
    if avg_amount <= -1500.0 && avg_amount > -5500.0 && has_cat("cat_lan") {
        return "cat_lan".to_string();
    }
    if avg_amount < 0.0 && avg_amount >= -350.0 && has_cat("cat_abonnemang") {
        return "cat_abonnemang".to_string();
    }
    guessed
}
