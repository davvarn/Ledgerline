use crate::models::{compute_summary, BudgetProject};
use crate::recurring::detect_recurring_suggestions;
use chrono::Local;
use rust_xlsxwriter::{
    Chart, ChartType, Color, Format, FormatAlign, FormatBorder, Workbook,
};
use std::collections::HashMap;

pub fn build_excel_report(project: &BudgetProject) -> Result<Vec<u8>, String> {
    let summary = compute_summary(project);
    let suggestions = detect_recurring_suggestions(project);
    let cat_names: HashMap<&str, &str> = project
        .categories
        .iter()
        .map(|c| (c.id.as_str(), c.name.as_str()))
        .collect();

    let mut workbook = Workbook::new();

    // Shared Nordic styles
    let forest = Color::RGB(0x1B5E4B);
    let forest_light = Color::RGB(0xE9F2EE);
    let paper = Color::RGB(0xF6F7F5);
    let ink = Color::RGB(0x18221D);
    let muted = Color::RGB(0x526058);
    let border_col = Color::RGB(0xD5DDD8);
    let green_text = Color::RGB(0x16794C);
    let red_text = Color::RGB(0xC0392B);

    let title_fmt = Format::new()
        .set_bold()
        .set_font_size(18)
        .set_font_color(Color::White)
        .set_background_color(forest)
        .set_align(FormatAlign::VerticalCenter);

    let subtitle_fmt = Format::new()
        .set_font_size(10)
        .set_font_color(Color::RGB(0xDDECE6))
        .set_background_color(forest)
        .set_align(FormatAlign::VerticalCenter);

    let section_fmt = Format::new()
        .set_bold()
        .set_font_size(12)
        .set_font_color(forest)
        .set_border_bottom(FormatBorder::Medium)
        .set_border_bottom_color(forest);

    let th_fmt = Format::new()
        .set_bold()
        .set_font_size(10)
        .set_font_color(Color::White)
        .set_background_color(forest)
        .set_align(FormatAlign::VerticalCenter)
        .set_border(FormatBorder::Thin)
        .set_border_color(forest);

    let kpi_label_fmt = Format::new()
        .set_font_size(9)
        .set_font_color(muted)
        .set_background_color(forest_light)
        .set_border_top(FormatBorder::Thin)
        .set_border_left(FormatBorder::Thin)
        .set_border_right(FormatBorder::Thin)
        .set_border_color(border_col);

    let kpi_kr_fmt = Format::new()
        .set_bold()
        .set_font_size(14)
        .set_font_color(ink)
        .set_background_color(forest_light)
        .set_num_format("#,##0 \"kr\"")
        .set_border_bottom(FormatBorder::Thin)
        .set_border_left(FormatBorder::Thin)
        .set_border_right(FormatBorder::Thin)
        .set_border_color(border_col);

    let kpi_pct_fmt = Format::new()
        .set_bold()
        .set_font_size(14)
        .set_font_color(forest)
        .set_background_color(forest_light)
        .set_num_format("0.0%")
        .set_border_bottom(FormatBorder::Thin)
        .set_border_left(FormatBorder::Thin)
        .set_border_right(FormatBorder::Thin)
        .set_border_color(border_col);

    let cell_text = Format::new()
        .set_font_size(10)
        .set_font_color(ink)
        .set_border(FormatBorder::Thin)
        .set_border_color(border_col);

    let cell_kr = Format::new()
        .set_font_size(10)
        .set_font_color(ink)
        .set_num_format("#,##0.00 \"kr\"")
        .set_border(FormatBorder::Thin)
        .set_border_color(border_col);

    let cell_kr_pos = Format::new()
        .set_font_size(10)
        .set_font_color(green_text)
        .set_num_format("+#,##0.00 \"kr\";-#,##0.00 \"kr\";0.00 \"kr\"")
        .set_border(FormatBorder::Thin)
        .set_border_color(border_col);

    let cell_kr_neg = Format::new()
        .set_font_size(10)
        .set_font_color(red_text)
        .set_num_format("#,##0.00 \"kr\"")
        .set_border(FormatBorder::Thin)
        .set_border_color(border_col);

    let cell_pct = Format::new()
        .set_font_size(10)
        .set_font_color(ink)
        .set_num_format("0.0%")
        .set_border(FormatBorder::Thin)
        .set_border_color(border_col);

    let total_label_fmt = Format::new()
        .set_bold()
        .set_font_size(10)
        .set_font_color(ink)
        .set_background_color(paper)
        .set_border_top(FormatBorder::Medium)
        .set_border_bottom(FormatBorder::Double)
        .set_border_color(forest);

    let total_kr_fmt = Format::new()
        .set_bold()
        .set_font_size(10)
        .set_font_color(ink)
        .set_background_color(paper)
        .set_num_format("#,##0.00 \"kr\"")
        .set_border_top(FormatBorder::Medium)
        .set_border_bottom(FormatBorder::Double)
        .set_border_color(forest);

    // =========================================================================
    // SHEET 1: Översikt (Overview + Native Charts)
    // =========================================================================
    {
        let sheet = workbook.add_worksheet();
        sheet.set_name("Översikt").map_err(|e| e.to_string())?;
        sheet.set_screen_gridlines(false);

        sheet.set_column_width(0, 26).map_err(|e| e.to_string())?;
        sheet.set_column_width(1, 16).map_err(|e| e.to_string())?;
        sheet.set_column_width(2, 16).map_err(|e| e.to_string())?;
        sheet.set_column_width(3, 16).map_err(|e| e.to_string())?;
        sheet.set_column_width(4, 16).map_err(|e| e.to_string())?;
        sheet.set_column_width(5, 13).map_err(|e| e.to_string())?;

        // Title banner
        sheet.set_row_height(0, 32).map_err(|e| e.to_string())?;
        sheet.set_row_height(1, 20).map_err(|e| e.to_string())?;
        sheet
            .merge_range(0, 0, 0, 5, &format!("  {}", project.name), &title_fmt)
            .map_err(|e| e.to_string())?;
        let period_str = if !summary.date_from.is_empty() {
            format!(
                "  Period: {} till {}  |  Skapad: {}",
                summary.date_from,
                summary.date_to,
                Local::now().format("%Y-%m-%d")
            )
        } else {
            format!("  Skapad: {}", Local::now().format("%Y-%m-%d"))
        };
        sheet
            .merge_range(1, 0, 1, 5, &period_str, &subtitle_fmt)
            .map_err(|e| e.to_string())?;

        // KPI Row
        sheet.set_row_height(3, 18).map_err(|e| e.to_string())?;
        sheet.set_row_height(4, 28).map_err(|e| e.to_string())?;
        sheet.write_string_with_format(3, 0, "Totala inkomster", &kpi_label_fmt).map_err(|e| e.to_string())?;
        sheet.write_number_with_format(4, 0, summary.total_income, &kpi_kr_fmt).map_err(|e| e.to_string())?;

        sheet.write_string_with_format(3, 1, "Totala utgifter", &kpi_label_fmt).map_err(|e| e.to_string())?;
        sheet.write_number_with_format(4, 1, summary.total_expense, &kpi_kr_fmt).map_err(|e| e.to_string())?;

        sheet.write_string_with_format(3, 2, "Nettoresultat", &kpi_label_fmt).map_err(|e| e.to_string())?;
        sheet.write_number_with_format(4, 2, summary.net_balance, &kpi_kr_fmt).map_err(|e| e.to_string())?;

        sheet.write_string_with_format(3, 3, "Snitt / månad (utgift)", &kpi_label_fmt).map_err(|e| e.to_string())?;
        sheet.write_number_with_format(4, 3, summary.avg_monthly_expense, &kpi_kr_fmt).map_err(|e| e.to_string())?;

        sheet.write_string_with_format(3, 4, "Fasta utgifter / mån", &kpi_label_fmt).map_err(|e| e.to_string())?;
        sheet.write_number_with_format(4, 4, summary.recurring_monthly_expense, &kpi_kr_fmt).map_err(|e| e.to_string())?;

        sheet.write_string_with_format(3, 5, "Sparkvot", &kpi_label_fmt).map_err(|e| e.to_string())?;
        sheet.write_number_with_format(4, 5, summary.savings_rate / 100.0, &kpi_pct_fmt).map_err(|e| e.to_string())?;

        // Category breakdown table (Expenses & Savings)
        sheet
            .merge_range(6, 0, 6, 5, "Utgifter & Sparande per kategori", &section_fmt)
            .map_err(|e| e.to_string())?;

        let headers = ["Kategori", "Budget / mån", "Snitt / mån", "Avvikelse / mån", "Totalt", "Andel"];
        sheet.set_row_height(7, 24).map_err(|e| e.to_string())?;
        for (col, h) in headers.iter().enumerate() {
            sheet.write_string_with_format(7, col as u16, *h, &th_fmt).map_err(|e| e.to_string())?;
        }

        let expense_cats: Vec<_> = summary
            .categories
            .iter()
            .filter(|c| c.kind != "income" && (c.total > 0.0 || c.monthly_budget > 0.0))
            .collect();

        let start_row: u32 = 8;
        for (i, cat) in expense_cats.iter().enumerate() {
            let r = start_row + i as u32;
            sheet.write_string_with_format(r, 0, &cat.name, &cell_text).map_err(|e| e.to_string())?;
            sheet.write_number_with_format(r, 1, cat.monthly_budget, &cell_kr).map_err(|e| e.to_string())?;
            sheet.write_number_with_format(r, 2, cat.monthly_avg, &cell_kr).map_err(|e| e.to_string())?;
            let diff_fmt = if cat.budget_diff >= 0.0 { &cell_kr_pos } else { &cell_kr_neg };
            sheet
                .write_formula_with_format(r, 3, format!("=B{}-C{}", r + 1, r + 1).as_str(), diff_fmt)
                .map_err(|e| e.to_string())?;
            sheet.write_number_with_format(r, 4, cat.total, &cell_kr).map_err(|e| e.to_string())?;
            sheet.write_number_with_format(r, 5, cat.share_pct / 100.0, &cell_pct).map_err(|e| e.to_string())?;
        }

        if !expense_cats.is_empty() {
            let end_row = start_row + expense_cats.len() as u32 - 1;
            let tot_row = end_row + 1;
            sheet.write_string_with_format(tot_row, 0, "Totalt", &total_label_fmt).map_err(|e| e.to_string())?;
            sheet.write_formula_with_format(tot_row, 1, format!("=SUM(B{}:B{})", start_row + 1, end_row + 1).as_str(), &total_kr_fmt).map_err(|e| e.to_string())?;
            sheet.write_formula_with_format(tot_row, 2, format!("=SUM(C{}:C{})", start_row + 1, end_row + 1).as_str(), &total_kr_fmt).map_err(|e| e.to_string())?;
            sheet.write_formula_with_format(tot_row, 3, format!("=B{}-C{}", tot_row + 1, tot_row + 1).as_str(), &total_kr_fmt).map_err(|e| e.to_string())?;
            sheet.write_formula_with_format(tot_row, 4, format!("=SUM(E{}:E{})", start_row + 1, end_row + 1).as_str(), &total_kr_fmt).map_err(|e| e.to_string())?;
            sheet.write_number_with_format(tot_row, 5, 1.0, &cell_pct).map_err(|e| e.to_string())?;

            // Native Chart 1: Column chart (Budget vs Snitt per kategori)
            let mut bar_chart = Chart::new(ChartType::Column);
            bar_chart.title().set_name("Budget vs Utfall per månad (kr)");
            bar_chart
                .add_series()
                .set_name("Budget / mån")
                .set_categories(("Översikt", start_row, 0, end_row, 0))
                .set_values(("Översikt", start_row, 1, end_row, 1));
            bar_chart
                .add_series()
                .set_name("Snitt / mån")
                .set_categories(("Översikt", start_row, 0, end_row, 0))
                .set_values(("Översikt", start_row, 2, end_row, 2));
            bar_chart.set_width(560).set_height(330);
            sheet.insert_chart(3, 7, &bar_chart).map_err(|e| e.to_string())?;

            // Native Chart 2: Doughnut chart (Fördelning av utgifter)
            let mut pie_chart = Chart::new(ChartType::Doughnut);
            pie_chart.title().set_name("Fördelning av totala utgifter");
            pie_chart
                .add_series()
                .set_name("Utgifter")
                .set_categories(("Översikt", start_row, 0, end_row, 0))
                .set_values(("Översikt", start_row, 4, end_row, 4));
            pie_chart.set_width(560).set_height(330);
            sheet.insert_chart(21, 7, &pie_chart).map_err(|e| e.to_string())?;
        }
    }

    // =========================================================================
    // SHEET 2: Månadsvis (Monthly Breakdown + Native Column Chart)
    // =========================================================================
    {
        let sheet = workbook.add_worksheet();
        sheet.set_name("Månadsvis").map_err(|e| e.to_string())?;
        sheet.set_column_width(0, 16).map_err(|e| e.to_string())?;
        sheet.set_column_width(1, 18).map_err(|e| e.to_string())?;
        sheet.set_column_width(2, 18).map_err(|e| e.to_string())?;
        sheet.set_column_width(3, 18).map_err(|e| e.to_string())?;
        sheet.set_column_width(4, 15).map_err(|e| e.to_string())?;

        sheet.set_row_height(0, 26).map_err(|e| e.to_string())?;
        let m_headers = ["Månad", "Inkomster", "Utgifter", "Netto", "Sparkvot"];
        for (c, h) in m_headers.iter().enumerate() {
            sheet.write_string_with_format(0, c as u16, *h, &th_fmt).map_err(|e| e.to_string())?;
        }

        for (i, m) in summary.monthly.iter().enumerate() {
            let r = (i + 1) as u32;
            sheet.write_string_with_format(r, 0, &m.month, &cell_text).map_err(|e| e.to_string())?;
            sheet.write_number_with_format(r, 1, m.income, &cell_kr_pos).map_err(|e| e.to_string())?;
            sheet.write_number_with_format(r, 2, m.expense, &cell_kr_neg).map_err(|e| e.to_string())?;
            sheet
                .write_formula_with_format(r, 3, format!("=B{}-C{}", r + 1, r + 1).as_str(), &cell_kr)
                .map_err(|e| e.to_string())?;
            sheet
                .write_formula_with_format(
                    r,
                    4,
                    format!("=IF(B{}>0, D{}/B{}, 0)", r + 1, r + 1, r + 1).as_str(),
                    &cell_pct,
                )
                .map_err(|e| e.to_string())?;
        }

        if !summary.monthly.is_empty() {
            let end_r = summary.monthly.len() as u32;
            let tot_r = end_r + 1;
            sheet.write_string_with_format(tot_r, 0, "Totalt", &total_label_fmt).map_err(|e| e.to_string())?;
            sheet.write_formula_with_format(tot_r, 1, format!("=SUM(B2:B{})", end_r + 1).as_str(), &total_kr_fmt).map_err(|e| e.to_string())?;
            sheet.write_formula_with_format(tot_r, 2, format!("=SUM(C2:C{})", end_r + 1).as_str(), &total_kr_fmt).map_err(|e| e.to_string())?;
            sheet.write_formula_with_format(tot_r, 3, format!("=B{}-C{}", tot_r + 1, tot_r + 1).as_str(), &total_kr_fmt).map_err(|e| e.to_string())?;
            sheet
                .write_formula_with_format(
                    tot_r,
                    4,
                    format!("=IF(B{}>0, D{}/B{}, 0)", tot_r + 1, tot_r + 1, tot_r + 1).as_str(),
                    &cell_pct,
                )
                .map_err(|e| e.to_string())?;

            let mut m_chart = Chart::new(ChartType::Column);
            m_chart.title().set_name("Inkomster vs Utgifter per månad");
            m_chart
                .add_series()
                .set_name("Inkomster")
                .set_categories(("Månadsvis", 1, 0, end_r, 0))
                .set_values(("Månadsvis", 1, 1, end_r, 1));
            m_chart
                .add_series()
                .set_name("Utgifter")
                .set_categories(("Månadsvis", 1, 0, end_r, 0))
                .set_values(("Månadsvis", 1, 2, end_r, 2));
            m_chart.set_width(580).set_height(340);
            sheet.insert_chart(1, 6, &m_chart).map_err(|e| e.to_string())?;
        }
    }

    // =========================================================================
    // SHEET 3: Återkommande (Recurring Payments)
    // =========================================================================
    {
        let sheet = workbook.add_worksheet();
        sheet.set_name("Återkommande").map_err(|e| e.to_string())?;
        sheet.set_column_width(0, 28).map_err(|e| e.to_string())?;
        sheet.set_column_width(1, 22).map_err(|e| e.to_string())?;
        sheet.set_column_width(2, 14).map_err(|e| e.to_string())?;
        sheet.set_column_width(3, 18).map_err(|e| e.to_string())?;
        sheet.set_column_width(4, 18).map_err(|e| e.to_string())?;
        sheet.set_column_width(5, 16).map_err(|e| e.to_string())?;

        let r_headers = ["Namn", "Kategori", "Frekvens", "Belopp / gång", "Årsbelopp (est.)", "Status"];
        sheet.set_row_height(0, 24).map_err(|e| e.to_string())?;
        for (c, h) in r_headers.iter().enumerate() {
            sheet.write_string_with_format(0, c as u16, *h, &th_fmt).map_err(|e| e.to_string())?;
        }

        let mut row_idx: u32 = 1;
        for rule in &project.recurring_rules {
            let cat_name = cat_names.get(rule.category_id.as_str()).copied().unwrap_or("Övrigt");
            let mult = match rule.frequency.as_str() {
                "Veckovis" => 52.0,
                "Kvartalsvis" => 4.0,
                "Årlig" => 1.0,
                _ => 12.0,
            };
            sheet.write_string_with_format(row_idx, 0, &rule.display_name, &cell_text).map_err(|e| e.to_string())?;
            sheet.write_string_with_format(row_idx, 1, cat_name, &cell_text).map_err(|e| e.to_string())?;
            sheet.write_string_with_format(row_idx, 2, &rule.frequency, &cell_text).map_err(|e| e.to_string())?;
            let amt_fmt = if rule.avg_amount >= 0.0 { &cell_kr_pos } else { &cell_kr_neg };
            sheet.write_number_with_format(row_idx, 3, rule.avg_amount, amt_fmt).map_err(|e| e.to_string())?;
            sheet
                .write_formula_with_format(row_idx, 4, format!("=D{}*{}", row_idx + 1, mult).as_str(), amt_fmt)
                .map_err(|e| e.to_string())?;
            sheet.write_string_with_format(row_idx, 5, "Bekräftad", &cell_text).map_err(|e| e.to_string())?;
            row_idx += 1;
        }
        for sug in &suggestions {
            let mult = match sug.frequency.as_str() {
                "Veckovis" => 52.0,
                "Kvartalsvis" => 4.0,
                "Årlig" => 1.0,
                _ => 12.0,
            };
            sheet.write_string_with_format(row_idx, 0, &sug.suggested_name, &cell_text).map_err(|e| e.to_string())?;
            sheet.write_string_with_format(row_idx, 1, &sug.suggested_category_name, &cell_text).map_err(|e| e.to_string())?;
            sheet.write_string_with_format(row_idx, 2, &sug.frequency, &cell_text).map_err(|e| e.to_string())?;
            let amt_fmt = if sug.avg_amount >= 0.0 { &cell_kr_pos } else { &cell_kr_neg };
            sheet.write_number_with_format(row_idx, 3, sug.avg_amount, amt_fmt).map_err(|e| e.to_string())?;
            sheet
                .write_formula_with_format(row_idx, 4, format!("=D{}*{}", row_idx + 1, mult).as_str(), amt_fmt)
                .map_err(|e| e.to_string())?;
            sheet.write_string_with_format(row_idx, 5, "Förslag", &cell_text).map_err(|e| e.to_string())?;
            row_idx += 1;
        }
    }

    // =========================================================================
    // SHEET 4: Transaktioner (All Transactions)
    // =========================================================================
    {
        let sheet = workbook.add_worksheet();
        sheet.set_name("Transaktioner").map_err(|e| e.to_string())?;
        sheet.set_freeze_panes(1, 0).map_err(|e| e.to_string())?;
        sheet.set_column_width(0, 13).map_err(|e| e.to_string())?;
        sheet.set_column_width(1, 34).map_err(|e| e.to_string())?;
        sheet.set_column_width(2, 22).map_err(|e| e.to_string())?;
        sheet.set_column_width(3, 16).map_err(|e| e.to_string())?;
        sheet.set_column_width(4, 14).map_err(|e| e.to_string())?;
        sheet.set_column_width(5, 24).map_err(|e| e.to_string())?;

        let t_headers = ["Datum", "Beskrivning", "Kategori", "Belopp", "Återkommande", "Anteckning"];
        sheet.set_row_height(0, 24).map_err(|e| e.to_string())?;
        for (c, h) in t_headers.iter().enumerate() {
            sheet.write_string_with_format(0, c as u16, *h, &th_fmt).map_err(|e| e.to_string())?;
        }

        let mut sorted = project.transactions.clone();
        sorted.sort_by(|a, b| b.date.cmp(&a.date));

        for (i, tx) in sorted.iter().enumerate() {
            let r = (i + 1) as u32;
            let cat_name = cat_names.get(tx.category_id.as_str()).copied().unwrap_or("Övrigt");
            sheet.write_string_with_format(r, 0, &tx.date, &cell_text).map_err(|e| e.to_string())?;
            sheet.write_string_with_format(r, 1, &tx.description, &cell_text).map_err(|e| e.to_string())?;
            sheet.write_string_with_format(r, 2, cat_name, &cell_text).map_err(|e| e.to_string())?;
            let amt_fmt = if tx.amount >= 0.0 { &cell_kr_pos } else { &cell_kr_neg };
            sheet.write_number_with_format(r, 3, tx.amount, amt_fmt).map_err(|e| e.to_string())?;
            sheet
                .write_string_with_format(r, 4, if tx.is_recurring { "Ja" } else { "" }, &cell_text)
                .map_err(|e| e.to_string())?;
            sheet.write_string_with_format(r, 5, &tx.note, &cell_text).map_err(|e| e.to_string())?;
        }

        if !sorted.is_empty() {
            sheet
                .autofilter(0, 0, sorted.len() as u32, 5)
                .map_err(|e| e.to_string())?;
        }
    }

    // =========================================================================
    // SHEET 5: Sparmål / Savings Goals (if any exist)
    // =========================================================================
    if !project.savings_goals.is_empty() {
        let sheet = workbook.add_worksheet();
        sheet.set_name("Sparmål").map_err(|e| e.to_string())?;
        sheet.set_column_width(0, 28).map_err(|e| e.to_string())?;
        sheet.set_column_width(1, 16).map_err(|e| e.to_string())?;
        sheet.set_column_width(2, 16).map_err(|e| e.to_string())?;
        sheet.set_column_width(3, 16).map_err(|e| e.to_string())?;
        sheet.set_column_width(4, 16).map_err(|e| e.to_string())?;
        sheet.set_column_width(5, 13).map_err(|e| e.to_string())?;
        sheet.set_column_width(6, 14).map_err(|e| e.to_string())?;

        let g_headers = [
            "Sparmål",
            "Sparat hittills",
            "Målbelopp",
            "Kvar att spara",
            "Månadsspar",
            "Framsteg",
            "Måldatum",
        ];
        sheet.set_row_height(0, 24).map_err(|e| e.to_string())?;
        for (c, h) in g_headers.iter().enumerate() {
            sheet.write_string_with_format(0, c as u16, *h, &th_fmt).map_err(|e| e.to_string())?;
        }

        for (i, g) in project.savings_goals.iter().enumerate() {
            let r = (i + 1) as u32;
            sheet.write_string_with_format(r, 0, &g.name, &cell_text).map_err(|e| e.to_string())?;
            sheet.write_number_with_format(r, 1, g.saved_amount, &cell_kr_pos).map_err(|e| e.to_string())?;
            sheet.write_number_with_format(r, 2, g.target_amount, &cell_kr).map_err(|e| e.to_string())?;
            sheet
                .write_formula_with_format(r, 3, format!("=MAX(0, C{}-B{})", r + 1, r + 1).as_str(), &cell_kr)
                .map_err(|e| e.to_string())?;
            sheet.write_number_with_format(r, 4, g.monthly_contribution, &cell_kr).map_err(|e| e.to_string())?;
            sheet
                .write_formula_with_format(r, 5, format!("=IF(C{}>0, MIN(1, B{}/C{}), 0)", r + 1, r + 1, r + 1).as_str(), &cell_pct)
                .map_err(|e| e.to_string())?;
            sheet.write_string_with_format(r, 6, &g.target_date, &cell_text).map_err(|e| e.to_string())?;
        }
    }

    workbook
        .save_to_buffer()
        .map_err(|e| format!("Kunde inte skapa Excel-filen: {}", e))
}
