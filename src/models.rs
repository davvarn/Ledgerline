use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub color: String,
    /// "expense", "income", or "savings"
    pub kind: String,
    pub monthly_budget: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitPart {
    pub category_id: String,
    pub amount: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    /// YYYY-MM-DD
    pub date: String,
    pub description: String,
    pub original_description: String,
    /// Positive = income, Negative = expense
    pub amount: f64,
    pub category_id: String,
    pub note: String,
    pub is_recurring: bool,
    pub source_file: String,
    /// Optional split across multiple categories (positive amounts summing to |amount|)
    #[serde(default)]
    pub splits: Vec<SplitPart>,
    /// Shared household split: user's share percentage (100.0 = personal, 50.0 = 50/50 split)
    #[serde(default = "default_share_pct")]
    pub user_share_pct: f64,
    /// Optional i18n key for demo/seed transactions so switching language updates them live
    #[serde(default)]
    pub sample_key: Option<String>,
}

fn default_share_pct() -> f64 {
    100.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerchantRule {
    pub id: String,
    pub pattern: String,
    pub display_name: String,
    pub category_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetWorthAccount {
    pub id: String,
    pub name: String,
    /// "asset" or "liability"
    pub kind: String,
    pub balance: f64,
    /// Optional annual interest rate (%) for liabilities/assets
    #[serde(default)]
    pub interest_rate: f64,
    /// Optional monthly payoff payment for liabilities
    #[serde(default)]
    pub monthly_payment: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurringRule {
    pub id: String,
    pub match_key: String,
    pub display_name: String,
    pub category_id: String,
    pub avg_amount: f64,
    pub frequency: String,
    pub occurrences: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecurringSuggestion {
    pub match_key: String,
    pub suggested_name: String,
    pub suggested_category_id: String,
    pub suggested_category_name: String,
    pub avg_amount: f64,
    pub frequency: String,
    pub occurrences: usize,
    pub last_date: String,
    pub transaction_ids: Vec<String>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavingsGoal {
    pub id: String,
    pub name: String,
    pub target_amount: f64,
    pub saved_amount: f64,
    pub monthly_contribution: f64,
    pub target_date: String,
    pub color: String,
}

fn default_lang() -> String {
    "sv".to_string()
}

fn default_budget_mode() -> String {
    "503020".to_string()
}

fn default_fx_rate() -> f64 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetProject {
    pub name: String,
    pub currency: String,
    #[serde(default = "default_lang")]
    pub language: String,
    /// "503020", "zero_based", or "safe_to_spend"
    #[serde(default = "default_budget_mode")]
    pub budgeting_mode: String,
    /// Optional secondary display currency (e.g. "EUR", "USD", "")
    #[serde(default)]
    pub secondary_currency: String,
    /// Exchange rate from primary currency -> secondary currency
    #[serde(default = "default_fx_rate")]
    pub secondary_fx_rate: f64,
    pub categories: Vec<Category>,
    pub transactions: Vec<Transaction>,
    pub recurring_rules: Vec<RecurringRule>,
    pub dismissed_recurring_keys: Vec<String>,
    #[serde(default)]
    pub savings_goals: Vec<SavingsGoal>,
    #[serde(default)]
    pub merchant_rules: Vec<MerchantRule>,
    #[serde(default = "default_sample_accounts")]
    pub accounts: Vec<NetWorthAccount>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthlySummary {
    pub month: String,
    pub income: f64,
    pub expense: f64,
    pub net: f64,
    pub savings_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategorySummary {
    pub category_id: String,
    pub name: String,
    pub color: String,
    pub kind: String,
    pub total: f64,
    pub monthly_avg: f64,
    pub monthly_budget: f64,
    pub budget_diff: f64,
    pub share_pct: f64,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryReport {
    pub total_income: f64,
    pub total_expense: f64,
    pub net_balance: f64,
    pub savings_rate: f64,
    pub months_count: usize,
    pub avg_monthly_income: f64,
    pub avg_monthly_expense: f64,
    pub avg_monthly_net: f64,
    pub recurring_monthly_income: f64,
    pub recurring_monthly_expense: f64,
    pub date_from: String,
    pub date_to: String,
    pub needs_pct: f64,
    pub wants_pct: f64,
    pub savings_pct: f64,
    pub projected_annual_net: f64,
    pub total_budgeted_monthly: f64,
    pub left_to_assign_monthly: f64,
    pub safe_to_spend_monthly: f64,
    pub shared_partner_total: f64,
    pub total_assets: f64,
    pub total_liabilities: f64,
    pub net_worth: f64,
    pub monthly: Vec<MonthlySummary>,
    pub categories: Vec<CategorySummary>,
}

impl Default for BudgetProject {
    fn default() -> Self {
        Self {
            name: "Min Budgetplan".to_string(),
            currency: "kr".to_string(),
            language: "sv".to_string(),
            budgeting_mode: "503020".to_string(),
            secondary_currency: String::new(),
            secondary_fx_rate: 1.0,
            categories: default_categories(),
            transactions: Vec::new(),
            recurring_rules: Vec::new(),
            dismissed_recurring_keys: Vec::new(),
            savings_goals: default_sample_goals(),
            merchant_rules: Vec::new(),
            accounts: default_sample_accounts(),
        }
    }
}

pub fn default_sample_accounts() -> Vec<NetWorthAccount> {
    vec![
        NetWorthAccount {
            id: "acc_checking".into(),
            name: "Lönekonto".into(),
            kind: "asset".into(),
            balance: 28500.0,
            interest_rate: 0.0,
            monthly_payment: 0.0,
        },
        NetWorthAccount {
            id: "acc_savings".into(),
            name: "Sparkonto & Indexfonder".into(),
            kind: "asset".into(),
            balance: 145000.0,
            interest_rate: 6.5,
            monthly_payment: 0.0,
        },
        NetWorthAccount {
            id: "acc_mortgage".into(),
            name: "Bolån".into(),
            kind: "liability".into(),
            balance: 1250000.0,
            interest_rate: 3.4,
            monthly_payment: 4120.0,
        },
        NetWorthAccount {
            id: "acc_student".into(),
            name: "Studielån (CSN)".into(),
            kind: "liability".into(),
            balance: 82000.0,
            interest_rate: 1.2,
            monthly_payment: 950.0,
        },
    ]
}

pub fn default_sample_goals() -> Vec<SavingsGoal> {
    vec![
        SavingsGoal {
            id: "goal_buffert".into(),
            name: "Buffert".into(),
            target_amount: 50000.0,
            saved_amount: 18500.0,
            monthly_contribution: 3000.0,
            target_date: "2027-10-01".into(),
            color: "#1B5E4B".into(),
        },
        SavingsGoal {
            id: "goal_semester".into(),
            name: "Semesterresa".into(),
            target_amount: 20000.0,
            saved_amount: 7500.0,
            monthly_contribution: 1500.0,
            target_date: "2027-07-01".into(),
            color: "#3B6E8C".into(),
        },
        SavingsGoal {
            id: "goal_car".into(),
            name: "Bilservice & Däck (Sinking Fund)".into(),
            target_amount: 12000.0,
            saved_amount: 4200.0,
            monthly_contribution: 800.0,
            target_date: "2027-05-01".into(),
            color: "#D97724".into(),
        },
    ]
}

pub fn default_categories() -> Vec<Category> {
    vec![
        Category {
            id: "cat_lon".into(),
            name: "Lön".into(),
            color: "#16794C".into(),
            kind: "income".into(),
            monthly_budget: 0.0,
        },
        Category {
            id: "cat_ovrig_inkomst".into(),
            name: "Övrig inkomst".into(),
            color: "#2E9E6B".into(),
            kind: "income".into(),
            monthly_budget: 0.0,
        },
        Category {
            id: "cat_hyra".into(),
            name: "Hyra & Boende".into(),
            color: "#1B5E4B".into(),
            kind: "expense".into(),
            monthly_budget: 10000.0,
        },
        Category {
            id: "cat_lan".into(),
            name: "Lån & Amortering".into(),
            color: "#3B6E8C".into(),
            kind: "expense".into(),
            monthly_budget: 4500.0,
        },
        Category {
            id: "cat_mat".into(),
            name: "Mat & Dagligvaror".into(),
            color: "#D97724".into(),
            kind: "expense".into(),
            monthly_budget: 5500.0,
        },
        Category {
            id: "cat_el".into(),
            name: "El & Drift".into(),
            color: "#C49A1A".into(),
            kind: "expense".into(),
            monthly_budget: 1500.0,
        },
        Category {
            id: "cat_mobil".into(),
            name: "Mobil & Bredband".into(),
            color: "#5C6BC0".into(),
            kind: "expense".into(),
            monthly_budget: 900.0,
        },
        Category {
            id: "cat_transport".into(),
            name: "Transport & Bil".into(),
            color: "#00897B".into(),
            kind: "expense".into(),
            monthly_budget: 2000.0,
        },
        Category {
            id: "cat_abonnemang".into(),
            name: "Abonnemang".into(),
            color: "#7E57C2".into(),
            kind: "expense".into(),
            monthly_budget: 600.0,
        },
        Category {
            id: "cat_restaurang".into(),
            name: "Restaurang & Café".into(),
            color: "#D85A4A".into(),
            kind: "expense".into(),
            monthly_budget: 1800.0,
        },
        Category {
            id: "cat_forsakring".into(),
            name: "Försäkring".into(),
            color: "#455A64".into(),
            kind: "expense".into(),
            monthly_budget: 800.0,
        },
        Category {
            id: "cat_halsa".into(),
            name: "Träning & Hälsa".into(),
            color: "#26A69A".into(),
            kind: "expense".into(),
            monthly_budget: 800.0,
        },
        Category {
            id: "cat_shopping".into(),
            name: "Shopping & Hem".into(),
            color: "#AD5D7E".into(),
            kind: "expense".into(),
            monthly_budget: 2000.0,
        },
        Category {
            id: "cat_sparande".into(),
            name: "Sparande".into(),
            color: "#2E7D32".into(),
            kind: "savings".into(),
            monthly_budget: 4000.0,
        },
        Category {
            id: "cat_ovrigt".into(),
            name: "Övrigt".into(),
            color: "#78909C".into(),
            kind: "expense".into(),
            monthly_budget: 1500.0,
        },
    ]
}

pub fn auto_guess_category_id(description: &str, amount: f64, categories: &[Category]) -> String {
    let lower = description.to_lowercase();
    let has_cat = |id: &str| categories.iter().any(|c| c.id == id);

    if amount > 0.0 {
        if lower.contains("lön")
            || lower.contains("lon ")
            || lower.contains("salary")
            || lower.contains("arbetsgivare")
            || lower.contains("pension")
            || (amount >= 14000.0 && !lower.contains("swish") && !lower.contains("återbetalning"))
        {
            if has_cat("cat_lon") {
                return "cat_lon".into();
            }
        }
        if has_cat("cat_ovrig_inkomst") {
            return "cat_ovrig_inkomst".into();
        }
    }

    let rules: &[(&[&str], &str)] = &[
        (
            &[
                "hyra", "brf", "hsb", "riksbyggen", "heimstaden", "wallenstam", "balder",
                "stena fast", "boende", "bostadsrätt", "bostad", "fastighet", "hyresavi",
            ],
            "cat_hyra",
        ),
        (
            &[
                "bolån", "bolan", "sbab", "csn", "amortering", "ränta", "ranta", "lån",
                "kredit", "klarna", "collector", "resurs", "santander", "ikanobank",
            ],
            "cat_lan",
        ),
        (
            &[
                "ica", "willys", "coop", "hemköp", "hemkop", "lidl", "city gross", "tempo",
                "mathem", "livs", "pressbyrån", "7-eleven", "systembolaget", "maxi",
            ],
            "cat_mat",
        ),
        (
            &[
                "vattenfall", "fortum", "ellevio", "e.on", "eon ", "tibber", "greenely",
                "elnät", "elhandel", "fjärrvärme", "va-avgift", "sophämtning",
            ],
            "cat_el",
        ),
        (
            &[
                "telia", "tele2", "telenor", "tre ", "3 sverige", "bahnhof", "comviq",
                "hallon", "vimla", "bredband", "fiber", "halebop",
            ],
            "cat_mobil",
        ),
        (
            &[
                "sl ", "västtrafik", "vasttrafik", "skånetrafiken", "sj ", "circle k",
                "preem", "okq8", "st1", "ingo", "parkering", "easypark", "aimo",
                "transportstyrelsen", "trängselskatt", "uber", "bolt", "voi",
            ],
            "cat_transport",
        ),
        (
            &[
                "spotify", "netflix", "disney", "viaplay", "hbo", "max ", "apple.com",
                "icloud", "google one", "youtube", "storytel", "bookbeat", "audible",
                "amazon prime", "playstation", "xbox", "steam", "patreon", "chatgpt",
                "openai", "adobe",
            ],
            "cat_abonnemang",
        ),
        (
            &[
                "restaurang", "café", "cafe", "espresso house", "wayne", "max burgers",
                "mcdonald", "burger king", "sushi", "pizza", "foodora", "wolt", "uber eats",
                "bageri", "krog", "bar ", "pub ", "lunch",
            ],
            "cat_restaurang",
        ),
        (
            &[
                "trygg-hansa", "trygg hansa", "folksam", "länsförsäkringar", "if skade",
                "hedvig", "moderna försäk", "försäkring", "akassa", "a-kassa", "unionen",
                "fackavgift",
            ],
            "cat_forsakring",
        ),
        (
            &[
                "sats", "friskis", "nordic wellness", "fitness24", "stc ", "gym",
                "apotek", "kronans", "hjärtat", "vårdcentral", "tandläkare", "folktandvården",
                "kry ", "mindoktor",
            ],
            "cat_halsa",
        ),
        (
            &[
                "ikea", "clas ohlson", "biltema", "jula", "bauhaus", "hornbach", "hm ",
                "h&m", "zara", "åhléns", "elgiganten", "netonnet", "webhallen", "inet",
                "kjell", "amazon", "zalando", "boozt", "stadium", "xxl",
            ],
            "cat_shopping",
        ),
        (
            &[
                "avanza", "nordnet", "lysafond", "lysa", "sparande", "isk", "fond",
                "månadsspar", "sparkonto",
            ],
            "cat_sparande",
        ),
    ];

    for (keywords, cat_id) in rules {
        if has_cat(cat_id) && keywords.iter().any(|kw| lower.contains(kw)) {
            return (*cat_id).to_string();
        }
    }

    if has_cat("cat_ovrigt") {
        "cat_ovrigt".into()
    } else {
        categories
            .first()
            .map(|c| c.id.clone())
            .unwrap_or_else(|| "cat_ovrigt".into())
    }
}

pub fn compute_summary(project: &BudgetProject) -> SummaryReport {
    compute_summary_for_month(project, None)
}

pub fn compute_summary_for_month(project: &BudgetProject, month_filter: Option<&str>) -> SummaryReport {
    let mut total_income = 0.0;
    let mut total_expense = 0.0;
    let mut monthly_map: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    let mut cat_totals: HashMap<String, (f64, usize)> = HashMap::new();

    let mut min_date: Option<String> = None;
    let mut max_date: Option<String> = None;

    let mut shared_partner_total = 0.0;

    for tx in &project.transactions {
        if let Some(mf) = month_filter {
            if !mf.is_empty() && !tx.date.starts_with(mf) {
                continue;
            }
        }
        let share_frac = (tx.user_share_pct.clamp(0.0, 100.0)) / 100.0;
        let effective_amt = tx.amount * share_frac;
        if tx.amount < 0.0 && share_frac < 0.999 {
            shared_partner_total += tx.amount.abs() * (1.0 - share_frac);
        }

        if effective_amt >= 0.0 {
            total_income += effective_amt;
        } else {
            total_expense += effective_amt.abs();
        }

        let month_key = if tx.date.len() >= 7 {
            tx.date[..7].to_string()
        } else {
            "Okänd".to_string()
        };

        let entry = monthly_map.entry(month_key).or_insert((0.0, 0.0));
        if effective_amt >= 0.0 {
            entry.0 += effective_amt;
        } else {
            entry.1 += effective_amt.abs();
        }

        if !tx.splits.is_empty() {
            for sp in &tx.splits {
                let centry = cat_totals.entry(sp.category_id.clone()).or_insert((0.0, 0));
                centry.0 += sp.amount.abs() * share_frac;
                centry.1 += 1;
            }
        } else {
            let centry = cat_totals.entry(tx.category_id.clone()).or_insert((0.0, 0));
            centry.0 += effective_amt.abs();
            centry.1 += 1;
        }

        if !tx.date.is_empty() {
            if min_date.as_ref().map_or(true, |m| &tx.date < m) {
                min_date = Some(tx.date.clone());
            }
            if max_date.as_ref().map_or(true, |m| &tx.date > m) {
                max_date = Some(tx.date.clone());
            }
        }
    }

    let months_count = monthly_map.len().max(1);
    let net_balance = total_income - total_expense;
    let savings_rate = if total_income > 0.0 {
        ((net_balance / total_income) * 100.0).clamp(-999.0, 100.0)
    } else {
        0.0
    };

    let monthly: Vec<MonthlySummary> = monthly_map
        .into_iter()
        .map(|(month, (inc, exp))| {
            let net = inc - exp;
            let sr = if inc > 0.0 { (net / inc) * 100.0 } else { 0.0 };
            MonthlySummary {
                month,
                income: round2(inc),
                expense: round2(exp),
                net: round2(net),
                savings_rate: round2(sr),
            }
        })
        .collect();

    let mut categories: Vec<CategorySummary> = project
        .categories
        .iter()
        .map(|cat| {
            let (total, count) = cat_totals.get(&cat.id).copied().unwrap_or((0.0, 0));
            let monthly_avg = total / (months_count as f64);
            let budget_diff = if cat.monthly_budget > 0.0 {
                cat.monthly_budget - monthly_avg
            } else {
                0.0
            };
            let denom = if cat.kind == "income" {
                total_income
            } else {
                total_expense
            };
            let share_pct = if denom > 0.0 {
                (total / denom) * 100.0
            } else {
                0.0
            };
            CategorySummary {
                category_id: cat.id.clone(),
                name: cat.name.clone(),
                color: cat.color.clone(),
                kind: cat.kind.clone(),
                total: round2(total),
                monthly_avg: round2(monthly_avg),
                monthly_budget: round2(cat.monthly_budget),
                budget_diff: round2(budget_diff),
                share_pct: round2(share_pct),
                count,
            }
        })
        .collect();

    categories.sort_by(|a, b| {
        b.total
            .partial_cmp(&a.total)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let mut recurring_monthly_income = 0.0;
    let mut recurring_monthly_expense = 0.0;
    for rule in &project.recurring_rules {
        let factor = match rule.frequency.as_str() {
            "Veckovis" => 4.33,
            "Kvartalsvis" => 1.0 / 3.0,
            "Årlig" => 1.0 / 12.0,
            _ => 1.0,
        };
        let monthly_val = rule.avg_amount * factor;
        if monthly_val >= 0.0 {
            recurring_monthly_income += monthly_val;
        } else {
            recurring_monthly_expense += monthly_val.abs();
        }
    }

    // 50/30/20 Breakdown (Needs / Wants / Savings as % of income, or % of total outflow if no income)
    let needs_ids = [
        "cat_hyra",
        "cat_lan",
        "cat_mat",
        "cat_el",
        "cat_mobil",
        "cat_transport",
        "cat_forsakring",
    ];
    let mut needs_sum = 0.0;
    let mut savings_cat_sum = 0.0;
    let mut wants_sum = 0.0;

    for c in &categories {
        if c.kind == "income" {
            continue;
        }
        if c.kind == "savings" {
            savings_cat_sum += c.total;
        } else if needs_ids.contains(&c.category_id.as_str()) {
            needs_sum += c.total;
        } else {
            wants_sum += c.total;
        }
    }
    let effective_savings = (savings_cat_sum + net_balance.max(0.0)).max(0.0);
    let denom_503020 = if total_income > 0.0 {
        total_income
    } else {
        (needs_sum + wants_sum + effective_savings).max(1.0)
    };
    let needs_pct = round2((needs_sum / denom_503020) * 100.0);
    let wants_pct = round2((wants_sum / denom_503020) * 100.0);
    let savings_pct = round2((effective_savings / denom_503020) * 100.0);
    let avg_monthly_income = total_income / months_count as f64;
    let avg_monthly_net = net_balance / months_count as f64;
    let projected_annual_net = round2(avg_monthly_net * 12.0);

    let total_budgeted_monthly: f64 = project
        .categories
        .iter()
        .filter(|c| c.kind != "income")
        .map(|c| c.monthly_budget)
        .sum();
    let goal_monthly_sum: f64 = project
        .savings_goals
        .iter()
        .map(|g| g.monthly_contribution)
        .sum();
    let left_to_assign_monthly = round2(avg_monthly_income - total_budgeted_monthly - goal_monthly_sum);
    let safe_to_spend_monthly = round2(
        (avg_monthly_income - recurring_monthly_expense - goal_monthly_sum).max(0.0),
    );

    let mut total_assets = 0.0;
    let mut total_liabilities = 0.0;
    for acc in &project.accounts {
        if acc.kind == "liability" {
            total_liabilities += acc.balance.abs();
        } else {
            total_assets += acc.balance.max(0.0);
        }
    }
    let net_worth = round2(total_assets - total_liabilities);

    SummaryReport {
        total_income: round2(total_income),
        total_expense: round2(total_expense),
        net_balance: round2(net_balance),
        savings_rate: round2(savings_rate),
        months_count,
        avg_monthly_income: round2(avg_monthly_income),
        avg_monthly_expense: round2(total_expense / months_count as f64),
        avg_monthly_net: round2(avg_monthly_net),
        recurring_monthly_income: round2(recurring_monthly_income),
        recurring_monthly_expense: round2(recurring_monthly_expense),
        date_from: min_date.unwrap_or_default(),
        date_to: max_date.unwrap_or_default(),
        needs_pct,
        wants_pct,
        savings_pct,
        projected_annual_net,
        total_budgeted_monthly: round2(total_budgeted_monthly),
        left_to_assign_monthly,
        safe_to_spend_monthly,
        shared_partner_total: round2(shared_partner_total),
        total_assets: round2(total_assets),
        total_liabilities: round2(total_liabilities),
        net_worth,
        monthly,
        categories,
    }
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn parse_date_flexible(raw: &str) -> Option<String> {
    let s = raw.trim().trim_matches('"');
    if s.is_empty() {
        return None;
    }
    let formats = [
        "%Y-%m-%d",
        "%Y/%m/%d",
        "%Y.%m.%d",
        "%d-%m-%Y",
        "%d/%m/%Y",
        "%d.%m.%Y",
        "%Y%m%d",
        "%m/%d/%Y",
        "%y-%m-%d",
        "%d.%m.%y",
    ];
    // Handle timestamps like "2026-01-25 14:22:00" or "2026-01-25T14:22:00"
    let date_part = s
        .split(|c| c == ' ' || c == 'T')
        .next()
        .unwrap_or(s)
        .trim();

    for fmt in formats {
        if let Ok(d) = NaiveDate::parse_from_str(date_part, fmt) {
            return Some(d.format("%Y-%m-%d").to_string());
        }
    }
    None
}

pub fn generate_sample_transactions(categories: &[Category]) -> Vec<Transaction> {
    // (date, raw_desc, amount, sample_key)
    let rows: &[(&str, &str, f64, &str)] = &[
        // September 2026
        ("2026-09-25", "LÖN NORDIC TECH AB", 36500.0, "demo_salary"),
        ("2026-09-28", "AUTOGIRO HSB BOSTADSRÄTT 4410", -9450.0, "demo_rent"),
        ("2026-09-28", "AUTOGIRO SBAB BOLÅN 9921", -4120.0, "demo_mortgage"),
        ("2026-09-29", "AUTOGIRO VATTENFALL ELHANDEL", -890.0, "demo_electric"),
        ("2026-09-28", "AUTOGIRO TELIA SVERIGE AB", -549.0, "demo_internet"),
        ("2026-09-15", "SPOTIFY AB STOCKHOLM", -119.0, "demo_spotify"),
        ("2026-09-12", "NETFLIX.COM", -179.0, "demo_netflix"),
        ("2026-09-01", "AUTOGIRO TRYGG-HANSA HEMFÖRSÄKRING", -415.0, "demo_insurance"),
        ("2026-09-02", "AUTOGIRO SATS SVERIGE AB", -599.0, "demo_gym"),
        ("2026-09-03", "SL MÅNADSKORT", -1020.0, "demo_transit"),
        ("2026-09-26", "AVANZA MÅNADSSPARANDE ISK", -4000.0, "demo_savings"),
        ("2026-09-04", "ICA MAXI STORMARKNAD", -1245.50, "demo_groceries_1"),
        ("2026-09-11", "WILLYS HEMMA", -842.0, "demo_groceries_2"),
        ("2026-09-18", "COOP FORUM", -1120.0, "demo_groceries_1"),
        ("2026-09-24", "ICA NÄRA", -695.0, "demo_groceries_2"),
        ("2026-09-14", "ESPRESSO HOUSE", -118.0, "demo_cafe"),
        ("2026-09-19", "RESTAURANG LILLA TORGET", -685.0, "demo_dining"),
        ("2026-09-21", "CLAS OHLSON", -449.0, "demo_home"),
        // Oktober 2026
        ("2026-10-25", "LÖN NORDIC TECH AB", 36500.0, "demo_salary"),
        ("2026-10-28", "AUTOGIRO HSB BOSTADSRÄTT 4410", -9450.0, "demo_rent"),
        ("2026-10-28", "AUTOGIRO SBAB BOLÅN 9921", -4120.0, "demo_mortgage"),
        ("2026-10-29", "AUTOGIRO VATTENFALL ELHANDEL", -1045.0, "demo_electric"),
        ("2026-10-28", "AUTOGIRO TELIA SVERIGE AB", -549.0, "demo_internet"),
        ("2026-10-15", "SPOTIFY AB STOCKHOLM", -119.0, "demo_spotify"),
        ("2026-10-12", "NETFLIX.COM", -179.0, "demo_netflix"),
        ("2026-10-01", "AUTOGIRO TRYGG-HANSA HEMFÖRSÄKRING", -415.0, "demo_insurance"),
        ("2026-10-02", "AUTOGIRO SATS SVERIGE AB", -599.0, "demo_gym"),
        ("2026-10-03", "SL MÅNADSKORT", -1020.0, "demo_transit"),
        ("2026-10-26", "AVANZA MÅNADSSPARANDE ISK", -4000.0, "demo_savings"),
        ("2026-10-05", "ICA MAXI STORMARKNAD", -1410.0, "demo_groceries_1"),
        ("2026-10-13", "WILLYS HEMMA", -965.50, "demo_groceries_2"),
        ("2026-10-20", "COOP FORUM", -1085.0, "demo_groceries_1"),
        ("2026-10-09", "SUSHI BAREN", -245.0, "demo_dining"),
        ("2026-10-17", "IKEA VARUHUS", -1690.0, "demo_home"),
        // November 2026
        ("2026-11-25", "LÖN NORDIC TECH AB", 36500.0, "demo_salary"),
        ("2026-11-10", "ÅTERBETALNING SKATTEVERKET", 1450.0, "demo_refund"),
        ("2026-11-28", "AUTOGIRO HSB BOSTADSRÄTT 4410", -9450.0, "demo_rent"),
        ("2026-11-28", "AUTOGIRO SBAB BOLÅN 9921", -4120.0, "demo_mortgage"),
        ("2026-11-29", "AUTOGIRO VATTENFALL ELHANDEL", -1290.0, "demo_electric"),
        ("2026-11-28", "AUTOGIRO TELIA SVERIGE AB", -549.0, "demo_internet"),
        ("2026-11-15", "SPOTIFY AB STOCKHOLM", -119.0, "demo_spotify"),
        ("2026-11-12", "NETFLIX.COM", -179.0, "demo_netflix"),
        ("2026-11-01", "AUTOGIRO TRYGG-HANSA HEMFÖRSÄKRING", -415.0, "demo_insurance"),
        ("2026-11-02", "AUTOGIRO SATS SVERIGE AB", -599.0, "demo_gym"),
        ("2026-11-03", "SL MÅNADSKORT", -1020.0, "demo_transit"),
        ("2026-11-26", "AVANZA MÅNADSSPARANDE ISK", -4000.0, "demo_savings"),
        ("2026-11-06", "ICA MAXI STORMARKNAD", -1380.0, "demo_groceries_1"),
        ("2026-11-14", "WILLYS HEMMA", -1120.0, "demo_groceries_2"),
        ("2026-11-15", "BISTRO NORD", -890.0, "demo_dining"),
        ("2026-11-24", "IKEA VARUHUS", -1299.0, "demo_home"),
        // December 2026
        ("2026-12-23", "LÖN NORDIC TECH AB", 36500.0, "demo_salary"),
        ("2026-12-28", "AUTOGIRO HSB BOSTADSRÄTT 4410", -9450.0, "demo_rent"),
        ("2026-12-28", "AUTOGIRO SBAB BOLÅN 9921", -4120.0, "demo_mortgage"),
        ("2026-12-29", "AUTOGIRO VATTENFALL ELHANDEL", -1420.0, "demo_electric"),
        ("2026-12-28", "AUTOGIRO TELIA SVERIGE AB", -549.0, "demo_internet"),
        ("2026-12-15", "SPOTIFY AB STOCKHOLM", -119.0, "demo_spotify"),
        ("2026-12-12", "NETFLIX.COM", -179.0, "demo_netflix"),
        ("2026-12-01", "AUTOGIRO TRYGG-HANSA HEMFÖRSÄKRING", -415.0, "demo_insurance"),
        ("2026-12-02", "AUTOGIRO SATS SVERIGE AB", -599.0, "demo_gym"),
        ("2026-12-03", "SL MÅNADSKORT", -1020.0, "demo_transit"),
        ("2026-12-26", "AVANZA MÅNADSSPARANDE ISK", -4000.0, "demo_savings"),
        ("2026-12-05", "ICA MAXI STORMARKNAD", -1890.0, "demo_groceries_1"),
        ("2026-12-12", "WILLYS HEMMA", -1340.0, "demo_groceries_2"),
        ("2026-12-20", "RESTAURANG HAMNEN", -940.0, "demo_dining"),
    ];

    rows.iter()
        .map(|(date, desc, amt, key)| {
            let cat_id = auto_guess_category_id(desc, *amt, categories);
            Transaction {
                id: Uuid::new_v4().to_string(),
                date: (*date).to_string(),
                description: (*desc).to_string(),
                original_description: (*desc).to_string(),
                amount: *amt,
                category_id: cat_id,
                note: String::new(),
                is_recurring: false,
                source_file: "Demo".to_string(),
                splits: Vec::new(),
                user_share_pct: 100.0,
                sample_key: Some((*key).to_string()),
            }
        })
        .collect()
}

pub fn export_transactions_csv(project: &BudgetProject) -> String {
    let cat_map: HashMap<&str, &str> = project
        .categories
        .iter()
        .map(|c| (c.id.as_str(), c.name.as_str()))
        .collect();
    let mut out = String::from("Date;Description;Category;Amount;Currency;Recurring;UserSharePct;Note\n");
    for tx in &project.transactions {
        let cat = cat_map.get(tx.category_id.as_str()).copied().unwrap_or("Other");
        let esc = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
        out.push_str(&format!(
            "{};{};{};{:.2};{};{};{:.0};{}\n",
            tx.date,
            esc(&tx.description),
            esc(cat),
            tx.amount,
            project.currency,
            if tx.is_recurring { "Yes" } else { "No" },
            tx.user_share_pct,
            esc(&tx.note)
        ));
    }
    out
}
