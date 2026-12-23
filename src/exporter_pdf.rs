use crate::models::{compute_summary, BudgetProject};
use crate::recurring::detect_recurring_suggestions;
use chrono::Local;
use printpdf::path::{PaintMode, WindingOrder};
use printpdf::{BuiltinFont, Color, IndirectFontRef, Mm, PdfDocument, PdfLayerReference, Point, Polygon, Rgb};
use std::collections::HashMap;
use std::io::BufWriter;

fn fmt_kr(val: f64) -> String {
    let rounded = val.round() as i64;
    let neg = rounded < 0;
    let digits = rounded.abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    if neg {
        format!("-{} kr", formatted)
    } else {
        format!("{} kr", formatted)
    }
}

fn sanitize_winansi(s: &str) -> String {
    // Built-in Helvetica supports WinAnsi (ASCII + Swedish åäöÅÄÖéÉ etc.)
    s.chars()
        .map(|c| {
            if c.is_ascii()
                || matches!(
                    c,
                    'å' | 'ä' | 'ö' | 'Å' | 'Ä' | 'Ö' | 'é' | 'É' | 'ü' | 'Ü' | '–' | '—' | '·'
                )
            {
                c
            } else {
                ' '
            }
        })
        .collect()
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    let clean = sanitize_winansi(s);
    if clean.chars().count() <= max_chars {
        clean
    } else {
        let mut t: String = clean.chars().take(max_chars.saturating_sub(2)).collect();
        t.push_str("..");
        t
    }
}

fn draw_rect(
    layer: &PdfLayerReference,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    fill: Option<(f32, f32, f32)>,
    stroke: Option<(f32, f32, f32)>,
) {
    let points = vec![
        (Point::new(Mm(x), Mm(y)), false),
        (Point::new(Mm(x + w), Mm(y)), false),
        (Point::new(Mm(x + w), Mm(y + h)), false),
        (Point::new(Mm(x), Mm(y + h)), false),
    ];
    let mode = match (fill, stroke) {
        (Some(_), Some(_)) => PaintMode::FillStroke,
        (Some(_), None) => PaintMode::Fill,
        (None, Some(_)) => PaintMode::Stroke,
        (None, None) => return,
    };
    if let Some((r, g, b)) = fill {
        layer.set_fill_color(Color::Rgb(Rgb::new(r, g, b, None)));
    }
    if let Some((r, g, b)) = stroke {
        layer.set_outline_color(Color::Rgb(Rgb::new(r, g, b, None)));
        layer.set_outline_thickness(0.4);
    }
    let poly = Polygon {
        rings: vec![points],
        mode,
        winding_order: WindingOrder::NonZero,
    };
    layer.add_polygon(poly);
}

fn parse_hex_rgb(hex: &str) -> (f32, f32, f32) {
    let h = hex.trim_start_matches('#');
    if h.len() == 6 {
        let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(27) as f32 / 255.0;
        let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(94) as f32 / 255.0;
        let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(75) as f32 / 255.0;
        (r, g, b)
    } else {
        (0.11, 0.37, 0.29)
    }
}

fn write_text(
    layer: &PdfLayerReference,
    font: &IndirectFontRef,
    size: f32,
    x: f32,
    y: f32,
    rgb: (f32, f32, f32),
    text: &str,
) {
    layer.set_fill_color(Color::Rgb(Rgb::new(rgb.0, rgb.1, rgb.2, None)));
    layer.use_text(sanitize_winansi(text), size, Mm(x), Mm(y), font);
}

pub fn build_pdf_report(project: &BudgetProject) -> Result<Vec<u8>, String> {
    let summary = compute_summary(project);
    let suggestions = detect_recurring_suggestions(project);
    let cat_names: HashMap<&str, &str> = project
        .categories
        .iter()
        .map(|c| (c.id.as_str(), c.name.as_str()))
        .collect();

    let (doc, page1, layer1) = PdfDocument::new(
        &sanitize_winansi(&project.name),
        Mm(210.0),
        Mm(297.0),
        "Sida 1",
    );
    let font = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| e.to_string())?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| e.to_string())?;

    let layer = doc.get_page(page1).get_layer(layer1);

    let forest = (0.106, 0.369, 0.294);
    let ink = (0.094, 0.133, 0.114);
    let muted = (0.322, 0.376, 0.345);
    let light_bg = (0.945, 0.965, 0.953);
    let border = (0.83, 0.86, 0.84);
    let green = (0.086, 0.475, 0.298);
    let red = (0.753, 0.224, 0.169);

    // Header band
    draw_rect(&layer, 0.0, 267.0, 210.0, 30.0, Some(forest), None);
    write_text(&layer, &font_bold, 18.0, 16.0, 282.0, (1.0, 1.0, 1.0), &project.name);
    let sub = if !summary.date_from.is_empty() {
        format!(
            "Budgetrapport  |  Period: {} till {}  |  Utskriven: {}",
            summary.date_from,
            summary.date_to,
            Local::now().format("%Y-%m-%d")
        )
    } else {
        format!("Budgetrapport  |  Utskriven: {}", Local::now().format("%Y-%m-%d"))
    };
    write_text(&layer, &font, 9.5, 16.0, 273.5, (0.87, 0.93, 0.90), &sub);

    // 4 KPI Boxes
    let kpis = [
        ("Totala inkomster", fmt_kr(summary.total_income), green),
        ("Totala utgifter", fmt_kr(summary.total_expense), red),
        ("Nettoresultat", fmt_kr(summary.net_balance), if summary.net_balance >= 0.0 { green } else { red }),
        ("Sparkvot", format!("{:.1} %", summary.savings_rate), forest),
    ];
    let box_w = 42.5;
    let gap = 2.6;
    for (i, (label, val, col)) in kpis.iter().enumerate() {
        let bx = 16.0 + (i as f32) * (box_w + gap);
        draw_rect(&layer, bx, 239.0, box_w, 20.0, Some(light_bg), Some(border));
        write_text(&layer, &font, 8.5, bx + 3.5, 252.5, muted, label);
        write_text(&layer, &font_bold, 12.5, bx + 3.5, 243.5, *col, val);
    }

    // Horizontal Bar Chart: Top Expense Categories
    let mut y = 228.0;
    write_text(&layer, &font_bold, 12.0, 16.0, y, forest, "Utgifter per kategori (snitt/mån & totalt)");
    y -= 2.5;
    draw_rect(&layer, 16.0, y, 178.0, 0.4, Some(forest), None);
    y -= 7.0;

    let exp_cats: Vec<_> = summary
        .categories
        .iter()
        .filter(|c| c.kind != "income" && c.total > 0.0)
        .take(10)
        .collect();
    let max_total = exp_cats
        .iter()
        .map(|c| c.total)
        .fold(1.0_f64, f64::max);

    for cat in &exp_cats {
        let bar_max_w = 72.0_f32;
        let bar_w = ((cat.total / max_total) as f32 * bar_max_w).max(2.0);
        let rgb = parse_hex_rgb(&cat.color);

        write_text(&layer, &font, 9.0, 16.0, y, ink, &truncate_str(&cat.name, 24));
        draw_rect(&layer, 64.0, y - 0.5, bar_max_w, 4.2, Some((0.93, 0.94, 0.93)), None);
        draw_rect(&layer, 64.0, y - 0.5, bar_w, 4.2, Some(rgb), None);

        write_text(
            &layer,
            &font_bold,
            8.5,
            140.0,
            y,
            ink,
            &fmt_kr(cat.total),
        );
        write_text(
            &layer,
            &font,
            8.0,
            168.0,
            y,
            muted,
            &format!("({}/mån)", fmt_kr(cat.monthly_avg)),
        );
        y -= 7.2;
    }

    // Monthly Summary Table
    y -= 5.0;
    if y > 75.0 && !summary.monthly.is_empty() {
        write_text(&layer, &font_bold, 12.0, 16.0, y, forest, "Månadsöversikt");
        y -= 2.5;
        draw_rect(&layer, 16.0, y, 178.0, 0.4, Some(forest), None);
        y -= 6.5;

        draw_rect(&layer, 16.0, y - 1.5, 178.0, 6.5, Some(light_bg), None);
        write_text(&layer, &font_bold, 8.5, 18.0, y, ink, "Månad");
        write_text(&layer, &font_bold, 8.5, 58.0, y, ink, "Inkomster");
        write_text(&layer, &font_bold, 8.5, 98.0, y, ink, "Utgifter");
        write_text(&layer, &font_bold, 8.5, 138.0, y, ink, "Netto");
        write_text(&layer, &font_bold, 8.5, 172.0, y, ink, "Sparkvot");
        y -= 6.5;

        for m in summary.monthly.iter().take(6) {
            if y < 22.0 {
                break;
            }
            write_text(&layer, &font, 8.5, 18.0, y, ink, &m.month);
            write_text(&layer, &font, 8.5, 58.0, y, green, &fmt_kr(m.income));
            write_text(&layer, &font, 8.5, 98.0, y, red, &fmt_kr(m.expense));
            write_text(
                &layer,
                &font_bold,
                8.5,
                138.0,
                y,
                if m.net >= 0.0 { green } else { red },
                &fmt_kr(m.net),
            );
            write_text(&layer, &font, 8.5, 172.0, y, muted, &format!("{:.1} %", m.savings_rate));
            y -= 5.8;
        }
    }

    // Page 2: Recurring Payments & Transaction Ledger
    let (p2, l2) = doc.add_page(Mm(210.0), Mm(297.0), "Sida 2");
    let mut cur_layer = doc.get_page(p2).get_layer(l2);
    let mut y2 = 280.0_f32;

    write_text(&cur_layer, &font_bold, 13.0, 16.0, y2, forest, "Återkommande betalningar");
    y2 -= 2.5;
    draw_rect(&cur_layer, 16.0, y2, 178.0, 0.4, Some(forest), None);
    y2 -= 6.5;

    draw_rect(&cur_layer, 16.0, y2 - 1.5, 178.0, 6.5, Some(light_bg), None);
    write_text(&cur_layer, &font_bold, 8.5, 18.0, y2, ink, "Namn");
    write_text(&cur_layer, &font_bold, 8.5, 82.0, y2, ink, "Kategori");
    write_text(&cur_layer, &font_bold, 8.5, 128.0, y2, ink, "Frekvens");
    write_text(&cur_layer, &font_bold, 8.5, 158.0, y2, ink, "Snittbelopp");
    y2 -= 6.5;

    let mut rec_rows: Vec<(String, String, String, f64)> = Vec::new();
    for r in &project.recurring_rules {
        let cname = cat_names.get(r.category_id.as_str()).copied().unwrap_or("Övrigt");
        rec_rows.push((r.display_name.clone(), cname.to_string(), r.frequency.clone(), r.avg_amount));
    }
    for s in &suggestions {
        rec_rows.push((
            format!("{} (förslag)", s.suggested_name),
            s.suggested_category_name.clone(),
            s.frequency.clone(),
            s.avg_amount,
        ));
    }

    if rec_rows.is_empty() {
        write_text(&cur_layer, &font, 9.0, 18.0, y2, muted, "Inga återkommande betalningar registrerade ännu.");
        y2 -= 8.0;
    } else {
        for (name, cname, freq, amt) in rec_rows.iter().take(12) {
            write_text(&cur_layer, &font, 8.5, 18.0, y2, ink, &truncate_str(name, 34));
            write_text(&cur_layer, &font, 8.5, 82.0, y2, muted, &truncate_str(cname, 22));
            write_text(&cur_layer, &font, 8.5, 128.0, y2, muted, freq);
            write_text(
                &cur_layer,
                &font_bold,
                8.5,
                158.0,
                y2,
                if *amt >= 0.0 { green } else { red },
                &fmt_kr(*amt),
            );
            y2 -= 5.6;
        }
    }

    // Transactions table
    y2 -= 8.0;
    write_text(&cur_layer, &font_bold, 13.0, 16.0, y2, forest, "Transaktioner");
    y2 -= 2.5;
    draw_rect(&cur_layer, 16.0, y2, 178.0, 0.4, Some(forest), None);
    y2 -= 6.5;

    let draw_tx_header = |lyr: &PdfLayerReference, yy: f32| {
        draw_rect(lyr, 16.0, yy - 1.5, 178.0, 6.5, Some(light_bg), None);
        write_text(lyr, &font_bold, 8.5, 18.0, yy, ink, "Datum");
        write_text(lyr, &font_bold, 8.5, 42.0, yy, ink, "Beskrivning");
        write_text(lyr, &font_bold, 8.5, 118.0, yy, ink, "Kategori");
        write_text(lyr, &font_bold, 8.5, 164.0, yy, ink, "Belopp");
    };
    draw_tx_header(&cur_layer, y2);
    y2 -= 6.5;

    let mut sorted = project.transactions.clone();
    sorted.sort_by(|a, b| b.date.cmp(&a.date));

    let mut page_num = 2usize;
    for tx in sorted.iter().take(150) {
        if y2 < 20.0 {
            page_num += 1;
            let (pn, ln) = doc.add_page(Mm(210.0), Mm(297.0), &format!("Sida {}", page_num));
            cur_layer = doc.get_page(pn).get_layer(ln);
            y2 = 280.0;
            draw_tx_header(&cur_layer, y2);
            y2 -= 6.5;
        }
        let cname = cat_names.get(tx.category_id.as_str()).copied().unwrap_or("Övrigt");
        write_text(&cur_layer, &font, 8.2, 18.0, y2, muted, &tx.date);
        write_text(&cur_layer, &font, 8.2, 42.0, y2, ink, &truncate_str(&tx.description, 38));
        write_text(&cur_layer, &font, 8.2, 118.0, y2, muted, &truncate_str(cname, 22));
        write_text(
            &cur_layer,
            &font_bold,
            8.2,
            164.0,
            y2,
            if tx.amount >= 0.0 { green } else { red },
            &fmt_kr(tx.amount),
        );
        y2 -= 5.2;
    }

    let mut buf = BufWriter::new(Vec::new());
    doc.save(&mut buf)
        .map_err(|e| format!("Kunde inte spara PDF: {}", e))?;
    buf.into_inner()
        .map_err(|e| format!("PDF-buffertfel: {}", e))
}
