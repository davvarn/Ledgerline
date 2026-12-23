use crate::exporter_excel::build_excel_report;
use crate::exporter_pdf::build_pdf_report;
use crate::importer::import_file_bytes;
use crate::models::{compute_summary, generate_sample_transactions, BudgetProject};
use crate::recurring::detect_recurring_suggestions;

#[test]
fn test_csv_import_swedish_format() {
    let project = BudgetProject::default();
    let csv_data = "\
Kontoutdrag Swedbank\n\
Bokföringsdag;Beskrivning;Belopp;Saldo\n\
2026-09-25;LÖN NORDIC TECH AB;36 500,00;45 000,00\n\
2026-09-28;AUTOGIRO HSB BOSTADSRÄTT;-9 450,00;35 550,00\n\
2026-09-29;ICA MAXI STORMARKNAD;-1 245,50;34 304,50\n";

    let txs = import_file_bytes("kontoutdrag.csv", csv_data.as_bytes(), &project.categories)
        .expect("CSV import ska lyckas");
    assert_eq!(txs.len(), 3);
    assert_eq!(txs[0].category_id, "cat_lon");
    assert!((txs[0].amount - 36500.0).abs() < 0.01);
    assert_eq!(txs[1].category_id, "cat_hyra");
    assert!((txs[1].amount - (-9450.0)).abs() < 0.01);
    assert_eq!(txs[2].category_id, "cat_mat");
    assert!((txs[2].amount - (-1245.50)).abs() < 0.01);
}

#[test]
fn test_recurring_detection_on_sample_data() {
    let mut project = BudgetProject::default();
    project.transactions = generate_sample_transactions(&project.categories);

    let suggestions = detect_recurring_suggestions(&project);
    assert!(
        suggestions.len() >= 8,
        "Förväntade minst 8 återkommande förslag, fick {}",
        suggestions.len()
    );

    let has_lon = suggestions.iter().any(|s| s.suggested_category_id == "cat_lon");
    let has_hyra = suggestions.iter().any(|s| s.suggested_category_id == "cat_hyra");
    let has_lan = suggestions.iter().any(|s| s.suggested_category_id == "cat_lan");
    assert!(has_lon, "Ska föreslå Lön som återkommande");
    assert!(has_hyra, "Ska föreslå Hyra & Boende som återkommande");
    assert!(has_lan, "Ska föreslå Lån & Amortering som återkommande");
}

#[test]
fn test_excel_and_pdf_export_and_reimport() {
    let mut project = BudgetProject::default();
    project.name = "Household Budget 2026".to_string();
    project.transactions = generate_sample_transactions(&project.categories);

    let summary = compute_summary(&project);
    assert!(summary.total_income > 140000.0);
    assert!(summary.total_expense > 80000.0);
    assert_eq!(summary.months_count, 4);

    // 1. Build Excel with native charts
    let xlsx_bytes = build_excel_report(&project).expect("Excel-export ska lyckas");
    assert!(xlsx_bytes.starts_with(b"PK"), "Excel-fil ska vara en giltig ZIP/XLSX");
    assert!(xlsx_bytes.len() > 8000);

    // 2. Verify we can re-import the exported Excel file via calamine!
    let reimported = import_file_bytes("budget.xlsx", &xlsx_bytes, &project.categories)
        .expect("Ska kunna läsa tillbaka exporterad Excel-fil");
    assert_eq!(
        reimported.len(),
        project.transactions.len(),
        "Alla exporterade transaktioner ska kunna läsas in igen"
    );

    // 3. Build PDF report
    let pdf_bytes = build_pdf_report(&project).expect("PDF-export ska lyckas");
    assert!(pdf_bytes.starts_with(b"%PDF-"), "PDF-fil ska börja med %PDF-");
    assert!(pdf_bytes.len() > 2000);

    // 4. Verify PDF importer can read transactions back from our generated PDF!
    let pdf_txs = import_file_bytes("rapport.pdf", &pdf_bytes, &project.categories)
        .expect("PDF-import ska kunna läsa transaktioner ur genererad PDF");
    assert!(
        pdf_txs.len() >= 10,
        "Förväntade minst 10 transaktioner från PDF, fick {}",
        pdf_txs.len()
    );
}

#[test]
fn test_5_language_i18n_and_demo_localization() {
    use crate::i18n::{
        localize_category_name, localize_demo_account, localize_demo_goal, localize_demo_tx, tr,
        Lang,
    };

    for lang in Lang::ALL {
        assert!(!tr(lang, "nav_overview").is_empty());
        assert!(!tr(lang, "nav_settings").is_empty());
        assert!(!tr(lang, "nav_forecast").is_empty());
        assert!(!tr(lang, "whatif_title").is_empty());
        assert!(!localize_category_name(lang, "cat_hyra", "Hyra & Boende").is_empty());
        assert!(!localize_demo_tx(lang, Some("demo_salary"), "LÖN").is_empty());
        assert!(!localize_demo_goal(lang, "goal_buffert", "Buffert").is_empty());
        assert!(!localize_demo_account(lang, "acc_checking", "Lönekonto").is_empty());
    }
    assert_eq!(localize_demo_tx(Lang::Es, Some("demo_rent"), "x"), "Alquiler — Vivienda");
    assert_eq!(localize_demo_tx(Lang::De, Some("demo_rent"), "x"), "Miete — Wohnungsbau");
    assert_eq!(localize_demo_tx(Lang::Fr, Some("demo_rent"), "x"), "Loyer — Résidence");
}

#[test]
fn test_split_shared_and_csv_export() {
    use crate::models::{export_transactions_csv, SplitPart, Transaction};

    let mut project = BudgetProject::default();
    project.transactions.push(Transaction {
        id: "t1".into(),
        date: "2026-12-01".into(),
        description: "Supermarket".into(),
        original_description: "Supermarket".into(),
        amount: -1000.0,
        category_id: "cat_mat".into(),
        note: String::new(),
        is_recurring: false,
        source_file: "Manual".into(),
        splits: vec![
            SplitPart { category_id: "cat_mat".into(), amount: 700.0 },
            SplitPart { category_id: "cat_shopping".into(), amount: 300.0 },
        ],
        user_share_pct: 50.0,
        sample_key: None,
    });

    let summary = compute_summary(&project);
    assert!((summary.total_expense - 500.0).abs() < 0.01);
    assert!((summary.shared_partner_total - 500.0).abs() < 0.01);

    let csv = export_transactions_csv(&project);
    assert!(csv.contains("Supermarket"));
    assert!(csv.contains("-1000.00"));
}

#[test]
fn test_klarna_variable_payments_not_flagged_as_recurring() {
    use crate::models::Transaction;

    let mut project = BudgetProject::default();
    let mk = |date: &str, desc: &str, amt: f64| Transaction {
        id: uuid::Uuid::new_v4().to_string(),
        date: date.into(),
        description: desc.into(),
        original_description: desc.into(),
        amount: amt,
        category_id: "cat_shopping".into(),
        note: String::new(),
        is_recurring: false,
        source_file: "bank.csv".into(),
        splits: Vec::new(),
        user_share_pct: 100.0,
        sample_key: None,
    };

    // Variable Klarna purchases across 3 months -> should NOT be flagged as recurring!
    project.transactions.push(mk("2026-09-10", "KLARNA*ORDER 1122", -349.0));
    project.transactions.push(mk("2026-10-14", "KLARNA*ORDER 3344", -415.0));
    project.transactions.push(mk("2026-11-08", "KLARNA*ORDER 5566", -289.0));
    // True recurring rent -> SHOULD be flagged!
    project.transactions.push(mk("2026-09-28", "RIKSBYGGEN", -4490.0));
    project.transactions.push(mk("2026-10-28", "RIKSBYGGEN", -4490.0));
    project.transactions.push(mk("2026-11-28", "RIKSBYGGEN", -4490.0));

    let sugs = detect_recurring_suggestions(&project);
    assert!(
        !sugs.iter().any(|s| s.suggested_name.to_lowercase().contains("klarna")),
        "Variable Klarna payments should NOT be suggested as recurring"
    );
    assert!(
        sugs.iter().any(|s| s.suggested_name.to_lowercase().contains("riksbyggen")),
        "Fixed Riksbyggen rent SHOULD be suggested as recurring"
    );
}
