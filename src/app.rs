use crate::exporter_excel::build_excel_report;
use crate::exporter_pdf::build_pdf_report;
use crate::i18n::{
    localize_category_name, localize_demo_goal, localize_demo_tx, localize_frequency,
    localize_kind, tr, Lang,
};
use crate::importer::import_file_bytes;
use crate::models::{
    compute_summary_for_month, export_transactions_csv, generate_sample_transactions, round2,
    BudgetProject, Category, RecurringRule, RecurringSuggestion, SavingsGoal, SplitPart,
    SummaryReport, Transaction,
};
use crate::recurring::{detect_recurring_suggestions, normalize_match_key};
use crate::storage;
use crate::ui_kit::{
    self, card_frame, danger_button, field_label, lerp_color, modal_shell, primary_button,
    secondary_button, segmented_type_toggle, styled_budget_input, styled_combo, styled_text_input,
    Palette, COL_GAP, FIELD_GAP,
};
use chrono::Local;
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame,
    Layout, Margin, OpenUrl, Pos2, Rect, RichText, Shadow, Shape, Stroke, StrokeKind, Vec2,
};
use egui_plot::{Bar, BarChart, Legend, Plot};
use std::collections::{BTreeSet, HashMap};
use std::f32::consts::TAU;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use uuid::Uuid;

const KOFI_URL: &str = "https://ko-fi.com/davvarn";
pub(crate) const APP_VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

#[derive(PartialEq, Eq, Clone, Copy)]
pub(crate) enum Tab {
    Overview,
    Recurring,
    Transactions,
    Goals,
    Forecast,
    Categories,
    Settings,
}

#[derive(Clone)]
struct SuggestionDraft {
    name: String,
    category_id: String,
    frequency: String,
}

#[derive(Clone)]
struct TxModalState {
    editing_id: Option<String>,
    date: String,
    description: String,
    amount_str: String,
    is_income: bool,
    category_id: String,
    note: String,
    is_recurring: bool,
    apply_to_similar: bool,
    use_split: bool,
    split_cat2: String,
    split_amt2_str: String,
    user_share_pct: f64,
}

struct NewCatModalState {
    name: String,
    kind: String,
    budget_str: String,
    color: [u8; 3],
}

#[derive(Clone)]
struct GoalModalState {
    editing_id: Option<String>,
    name: String,
    target_str: String,
    saved_str: String,
    monthly_str: String,
    target_date: String,
    color: [u8; 3],
}

pub struct KlarBudgetApp {
    pub(crate) project: BudgetProject,
    pub(crate) summary: SummaryReport,
    suggestions: Vec<RecurringSuggestion>,
    suggestion_drafts: HashMap<String, SuggestionDraft>,

    pub(crate) active_tab: Tab,
    large_text: bool,
    dark_mode: bool,
    editing_project_name: bool,

    // Overview month filter ("" = all months)
    overview_month: String,

    // Transaction filters & bulk selection
    search_query: String,
    filter_month: String,
    filter_category: String,
    filter_company: String,
    selected_tx_ids: std::collections::HashSet<String>,
    bulk_category_id: String,

    // What-If simulator state (non-destructive)
    pub(crate) whatif_income_delta: f64,
    pub(crate) whatif_expense_delta: f64,
    pub(crate) whatif_extra_savings: f64,

    // Merchant rule quick-add drafts
    pub(crate) new_rule_pattern: String,
    pub(crate) new_rule_display: String,
    pub(crate) new_rule_cat: String,

    // Modals
    tx_modal: Option<TxModalState>,
    new_cat_modal: Option<NewCatModalState>,
    goal_modal: Option<GoalModalState>,
    pub(crate) confirm_reset: bool,

    status_msg: Option<(String, bool, f64)>,

    // Optional automated screenshot capture mode (--capture-screenshots <dir>)
    capture_dir: Option<PathBuf>,
    capture_step: usize,
    capture_wait_frames: u32,
    capture_requested: bool,
}

pub fn configure_nordic_style(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    if let Ok(bytes) = fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe_ui".to_owned(), Arc::new(FontData::from_owned(bytes)));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe_ui".to_owned());
    }
    if let Ok(bytes) = fs::read(r"C:\Windows\Fonts\seguisym.ttf") {
        fonts.font_data.insert(
            "segoe_sym".to_owned(),
            Arc::new(FontData::from_owned(bytes)),
        );
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .push("segoe_sym".to_owned());
    }
    ctx.set_fonts(fonts);
    apply_theme(ctx, Palette::light(), false);
}

fn apply_theme(ctx: &egui::Context, p: Palette, dark: bool) {
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.surface;
    visuals.extreme_bg_color = p.surface;
    visuals.faint_bg_color = p.surface_soft;
    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.bg_fill = p.surface;
    visuals.widgets.inactive.weak_bg_fill = p.surface;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.hovered.bg_fill = p.accent_soft;
    visuals.widgets.hovered.weak_bg_fill = p.accent_soft;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, p.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.override_text_color = None;
    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.5_f32, p.accent);
    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.window_shadow = Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(p.shadow_alpha.saturating_mul(2)),
    };
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(9);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(9);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(9);
    visuals.widgets.active.corner_radius = CornerRadius::same(9);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(10.0, 10.0);
    style.spacing.button_padding = Vec2::new(14.0, 9.0);
    style.spacing.interact_size.y = 36.0;
    ctx.set_style(style);
}

impl KlarBudgetApp {
    pub fn new() -> Self {
        let mut project = storage::load_project();
        // Normalize any recurring rules & transactions whose category is expense/savings
        // but were previously imported with unsigned positive amounts (e.g. autogiro PDFs)
        let mut normalized = false;
        let cat_kinds: HashMap<String, String> = project
            .categories
            .iter()
            .map(|c| (c.id.clone(), c.kind.clone()))
            .collect();
        for rule in &mut project.recurring_rules {
            if let Some(kind) = cat_kinds.get(&rule.category_id) {
                if kind != "income" && rule.avg_amount > 0.0 {
                    rule.avg_amount = -rule.avg_amount.abs();
                    normalized = true;
                }
            }
        }
        for tx in &mut project.transactions {
            if let Some(kind) = cat_kinds.get(&tx.category_id) {
                if kind != "income" && tx.amount > 0.0 {
                    tx.amount = -tx.amount.abs();
                    normalized = true;
                }
            }
        }
        if normalized {
            let _ = storage::save_project(&project);
        }

        let summary = compute_summary_for_month(&project, None);
        let suggestions = detect_recurring_suggestions(&project);
        let mut app = Self {
            project,
            summary,
            suggestions,
            suggestion_drafts: HashMap::new(),
            active_tab: Tab::Overview,
            large_text: false,
            dark_mode: false,
            editing_project_name: false,
            overview_month: String::new(),
            search_query: String::new(),
            filter_month: String::new(),
            filter_category: String::new(),
            filter_company: String::new(),
            selected_tx_ids: std::collections::HashSet::new(),
            bulk_category_id: "cat_shopping".to_string(),
            whatif_income_delta: 0.0,
            whatif_expense_delta: 0.0,
            whatif_extra_savings: 0.0,
            new_rule_pattern: String::new(),
            new_rule_display: String::new(),
            new_rule_cat: "cat_mat".to_string(),
            tx_modal: None,
            new_cat_modal: None,
            goal_modal: None,
            confirm_reset: false,
            status_msg: None,
            capture_dir: None,
            capture_step: 0,
            capture_wait_frames: 0,
            capture_requested: false,
        };
        app.sync_suggestion_drafts();
        app
    }

    pub fn enable_screenshot_capture(&mut self, dir: PathBuf) {
        self.capture_dir = Some(dir);
        self.capture_step = 0;
        self.capture_wait_frames = 45; // allow animations to finish smoothly
        self.capture_requested = false;
        self.active_tab = Tab::Overview;
    }

    pub(crate) fn lang(&self) -> Lang {
        Lang::from_code(&self.project.language)
    }

    pub(crate) fn palette(&self) -> Palette {
        if self.dark_mode {
            Palette::dark()
        } else {
            Palette::light()
        }
    }

    pub(crate) fn card_frame(&self) -> Frame {
        card_frame(self.palette())
    }

    pub(crate) fn switch_language(&mut self, new_lang: Lang) {
        let old_lang = self.lang();
        if old_lang == new_lang {
            return;
        }
        // Update default/sample plan name automatically if the user hasn't customized it
        let is_default_name = Lang::ALL
            .iter()
            .any(|&l| tr(l, "default_plan_name") == self.project.name);
        let is_sample_name = Lang::ALL
            .iter()
            .any(|&l| tr(l, "sample_plan_name") == self.project.name);
        if is_default_name {
            self.project.name = tr(new_lang, "default_plan_name").to_string();
        } else if is_sample_name {
            self.project.name = tr(new_lang, "sample_plan_name").to_string();
        }
        self.project.language = new_lang.code().to_string();
        let _ = storage::save_project(&self.project);
    }

    pub(crate) fn fmt_money(&self, val: f64) -> String {
        let primary = fmt_kr(val, &self.project.currency);
        if !self.project.secondary_currency.is_empty() && self.project.secondary_fx_rate > 0.0 {
            let conv = val * self.project.secondary_fx_rate;
            format!(
                "{} (~{})",
                primary,
                fmt_kr(conv, &self.project.secondary_currency)
            )
        } else {
            primary
        }
    }

    fn recompute_summary(&mut self) {
        let mf = if self.overview_month.is_empty() {
            None
        } else {
            Some(self.overview_month.as_str())
        };
        self.summary = compute_summary_for_month(&self.project, mf);
    }

    pub(crate) fn refresh_and_save(&mut self) {
        self.project.transactions.sort_by(|a, b| b.date.cmp(&a.date));
        self.recompute_summary();
        self.suggestions = detect_recurring_suggestions(&self.project);
        self.sync_suggestion_drafts();
        if let Err(e) = storage::save_project(&self.project) {
            self.set_status(format!("Error saving: {}", e), true);
        }
    }

    fn sync_suggestion_drafts(&mut self) {
        for s in &self.suggestions {
            self.suggestion_drafts
                .entry(s.match_key.clone())
                .or_insert_with(|| SuggestionDraft {
                    name: s.suggested_name.clone(),
                    category_id: s.suggested_category_id.clone(),
                    frequency: s.frequency.clone(),
                });
        }
    }

    pub(crate) fn set_status(&mut self, msg: impl Into<String>, is_error: bool) {
        self.status_msg = Some((msg.into(), is_error, 0.0));
    }

    pub(crate) fn category_display(&self, id: &str) -> (String, Color32) {
        let lang = self.lang();
        self.project
            .categories
            .iter()
            .find(|c| c.id == id)
            .map(|c| {
                (
                    localize_category_name(lang, &c.id, &c.name).to_string(),
                    parse_hex_color(&c.color),
                )
            })
            .unwrap_or_else(|| {
                (
                    localize_category_name(lang, "cat_ovrigt", "Övrigt").to_string(),
                    Color32::from_rgb(120, 144, 156),
                )
            })
    }

    fn import_paths(&mut self, paths: Vec<PathBuf>) {
        let mut total_imported = 0usize;
        let mut total_skipped = 0usize;
        let mut last_err: Option<String> = None;

        for path in paths {
            let filename = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
                .to_string();
            let bytes = match fs::read(&path) {
                Ok(b) => b,
                Err(e) => {
                    last_err = Some(format!("'{}': {}", filename, e));
                    continue;
                }
            };

            match import_file_bytes(&filename, &bytes, &self.project.categories) {
                Ok(parsed) => {
                    for mut tx in parsed {
                        let is_dup = self.project.transactions.iter().any(|existing| {
                            existing.date == tx.date
                                && existing.original_description == tx.original_description
                                && (existing.amount - tx.amount).abs() < 0.01
                        });
                        if is_dup {
                            total_skipped += 1;
                            continue;
                        }

                        let norm = normalize_match_key(&tx.original_description);
                        let sign = if tx.amount >= 0.0 { "+" } else { "-" };
                        let key = format!("{}|{}", sign, norm);
                        let amt_key = format!("amt|{}", tx.amount.round() as i64);

                        if let Some(rule) = self
                            .project
                            .recurring_rules
                            .iter()
                            .find(|r| r.match_key == key || r.match_key == amt_key)
                        {
                            tx.description = rule.display_name.clone();
                            tx.category_id = rule.category_id.clone();
                            tx.is_recurring = true;
                        }

                        self.project.transactions.push(tx);
                        total_imported += 1;
                    }
                }
                Err(e) => {
                    last_err = Some(e);
                }
            }
        }

        self.apply_merchant_rules_to_all();
        self.refresh_and_save();

        if total_imported > 0 {
            let msg = format!(
                "+{} ({})",
                total_imported,
                if total_skipped > 0 {
                    format!("{} dup", total_skipped)
                } else {
                    "OK".to_string()
                }
            );
            self.set_status(msg, false);
        } else if let Some(err) = last_err {
            self.set_status(err, true);
        } else if total_skipped > 0 {
            self.set_status(format!("{} duplicates skipped.", total_skipped), false);
        }
    }

    pub(crate) fn pick_and_import_files(&mut self) {
        let lang = self.lang();
        if let Some(files) = rfd::FileDialog::new()
            .set_title(tr(lang, "btn_choose_file").trim())
            .add_filter(
                "CSV, Excel, ODS, PDF",
                &["csv", "tsv", "txt", "xlsx", "xls", "xlsm", "xlsb", "ods", "pdf"],
            )
            .add_filter("CSV / Text", &["csv", "tsv", "txt"])
            .add_filter("Excel & ODS", &["xlsx", "xls", "xlsm", "xlsb", "ods"])
            .add_filter("PDF", &["pdf"])
            .pick_files()
        {
            self.import_paths(files);
        }
    }

    pub(crate) fn export_csv_dialog(&mut self) {
        let lang = self.lang();
        let default_name = format!("{}.csv", safe_file_stem(&self.project.name));
        if let Some(path) = rfd::FileDialog::new()
            .set_title(tr(lang, "btn_export_csv"))
            .set_file_name(&default_name)
            .add_filter("CSV (.csv)", &["csv"])
            .save_file()
        {
            let csv = export_transactions_csv(&self.project);
            match fs::write(&path, csv) {
                Ok(_) => self.set_status(format!("CSV: {}", path.display()), false),
                Err(e) => self.set_status(format!("CSV error: {}", e), true),
            }
        }
    }

    pub(crate) fn export_excel_dialog(&mut self) {
        let lang = self.lang();
        let default_name = format!("{}.xlsx", safe_file_stem(&self.project.name));
        if let Some(path) = rfd::FileDialog::new()
            .set_title(tr(lang, "btn_export_excel"))
            .set_file_name(&default_name)
            .add_filter("Excel (.xlsx)", &["xlsx"])
            .save_file()
        {
            match build_excel_report(&self.project) {
                Ok(bytes) => match fs::write(&path, bytes) {
                    Ok(_) => self.set_status(format!("Excel: {}", path.display()), false),
                    Err(e) => self.set_status(format!("Excel error: {}", e), true),
                },
                Err(e) => self.set_status(e, true),
            }
        }
    }

    pub(crate) fn export_pdf_dialog(&mut self) {
        let lang = self.lang();
        let default_name = format!("{}.pdf", safe_file_stem(&self.project.name));
        if let Some(path) = rfd::FileDialog::new()
            .set_title(tr(lang, "btn_export_pdf"))
            .set_file_name(&default_name)
            .add_filter("PDF (.pdf)", &["pdf"])
            .save_file()
        {
            match build_pdf_report(&self.project) {
                Ok(bytes) => match fs::write(&path, bytes) {
                    Ok(_) => self.set_status(format!("PDF: {}", path.display()), false),
                    Err(e) => self.set_status(format!("PDF error: {}", e), true),
                },
                Err(e) => self.set_status(e, true),
            }
        }
    }

    pub(crate) fn export_backup_dialog(&mut self) {
        let lang = self.lang();
        let default_name = format!("{}.ledgerline.json", safe_file_stem(&self.project.name));
        if let Some(path) = rfd::FileDialog::new()
            .set_title(tr(lang, "btn_save_backup"))
            .set_file_name(&default_name)
            .add_filter("Ledgerline Backup", &["json"])
            .save_file()
        {
            match serde_json::to_string_pretty(&self.project) {
                Ok(json) => match fs::write(&path, json) {
                    Ok(_) => self.set_status(format!("JSON: {}", path.display()), false),
                    Err(e) => self.set_status(e.to_string(), true),
                },
                Err(e) => self.set_status(e.to_string(), true),
            }
        }
    }

    pub(crate) fn import_backup_dialog(&mut self) {
        let lang = self.lang();
        if let Some(path) = rfd::FileDialog::new()
            .set_title(tr(lang, "btn_restore_backup"))
            .add_filter("Ledgerline Backup", &["json"])
            .pick_file()
        {
            match fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|txt| serde_json::from_str::<BudgetProject>(&txt).map_err(|e| e.to_string()))
            {
                Ok(loaded) => {
                    self.project = loaded;
                    self.overview_month.clear();
                    self.suggestion_drafts.clear();
                    self.refresh_and_save();
                    self.set_status("Backup restored!", false);
                }
                Err(e) => self.set_status(format!("Invalid backup: {}", e), true),
            }
        }
    }

    pub(crate) fn load_sample_data(&mut self) {
        let lang = self.lang();
        self.project.transactions = generate_sample_transactions(&self.project.categories);
        self.project.recurring_rules.clear();
        self.project.dismissed_recurring_keys.clear();
        let is_default_name = Lang::ALL
            .iter()
            .any(|&l| tr(l, "default_plan_name") == self.project.name);
        if is_default_name {
            self.project.name = tr(lang, "sample_plan_name").to_string();
        }
        self.overview_month.clear();
        self.suggestion_drafts.clear();
        self.refresh_and_save();
        self.active_tab = Tab::Overview;
        self.set_status(tr(lang, "btn_try_sample").trim(), false);
    }

    fn open_new_tx_modal(&mut self) {
        self.tx_modal = Some(TxModalState {
            editing_id: None,
            date: Local::now().format("%Y-%m-%d").to_string(),
            description: String::new(),
            amount_str: String::new(),
            is_income: false,
            category_id: "cat_ovrigt".to_string(),
            note: String::new(),
            is_recurring: false,
            apply_to_similar: false,
            use_split: false,
            split_cat2: "cat_shopping".to_string(),
            split_amt2_str: String::new(),
            user_share_pct: 100.0,
        });
    }

    fn open_edit_tx_modal(&mut self, tx: &Transaction) {
        let lang = self.lang();
        let display_desc = localize_demo_tx(lang, tx.sample_key.as_deref(), &tx.description).to_string();
        let (use_split, split_cat2, split_amt2_str) = if tx.splits.len() >= 2 {
            (
                true,
                tx.splits[1].category_id.clone(),
                format!("{:.2}", tx.splits[1].amount),
            )
        } else {
            (false, "cat_shopping".to_string(), String::new())
        };
        self.tx_modal = Some(TxModalState {
            editing_id: Some(tx.id.clone()),
            date: tx.date.clone(),
            description: display_desc,
            amount_str: format!("{:.2}", tx.amount.abs()),
            is_income: tx.amount >= 0.0,
            category_id: tx.category_id.clone(),
            note: tx.note.clone(),
            is_recurring: tx.is_recurring,
            apply_to_similar: false,
            use_split,
            split_cat2,
            split_amt2_str,
            user_share_pct: tx.user_share_pct,
        });
    }

    fn open_new_goal_modal(&mut self) {
        self.goal_modal = Some(GoalModalState {
            editing_id: None,
            name: String::new(),
            target_str: "25000".to_string(),
            saved_str: "0".to_string(),
            monthly_str: "1500".to_string(),
            target_date: "2027-12-01".to_string(),
            color: [24, 106, 82],
        });
    }

    fn open_edit_goal_modal(&mut self, g: &SavingsGoal) {
        let c = parse_hex_color(&g.color);
        self.goal_modal = Some(GoalModalState {
            editing_id: Some(g.id.clone()),
            name: g.name.clone(),
            target_str: format!("{:.0}", g.target_amount),
            saved_str: format!("{:.0}", g.saved_amount),
            monthly_str: format!("{:.0}", g.monthly_contribution),
            target_date: g.target_date.clone(),
            color: [c.r(), c.g(), c.b()],
        });
    }
}

impl eframe::App for KlarBudgetApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let p = self.palette();
        let lang = self.lang();
        ctx.set_pixels_per_point(if self.large_text { 1.18 } else { 1.0 });

        // Handle automated window-only GPU screenshot capture when --capture-screenshots is used
        if let Some(out_dir) = self.capture_dir.clone() {
            let captured_img = ctx.input(|i| {
                i.raw.events.iter().find_map(|ev| {
                    if let egui::Event::Screenshot { image, .. } = ev {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            });

            if let Some(img) = captured_img {
                let filename = match self.capture_step {
                    0 => "overview.png",
                    1 => "forecast.png",
                    2 => "settings.png",
                    _ => "extra.png",
                };
                let _ = fs::create_dir_all(&out_dir);
                let out_path = out_dir.join(filename);
                let rgba: Vec<u8> = img
                    .pixels
                    .iter()
                    .flat_map(|c| [c.r(), c.g(), c.b(), c.a()])
                    .collect();
                if let Some(buf) =
                    image::RgbaImage::from_raw(img.size[0] as u32, img.size[1] as u32, rgba)
                {
                    let _ = buf.save(&out_path);
                }
                self.capture_step += 1;
                self.capture_requested = false;
                self.capture_wait_frames = 40;
                match self.capture_step {
                    1 => self.active_tab = Tab::Forecast,
                    2 => self.active_tab = Tab::Settings,
                    _ => {
                        self.capture_dir = None;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            } else if !self.capture_requested {
                if self.capture_wait_frames > 0 {
                    self.capture_wait_frames -= 1;
                    ctx.request_repaint();
                } else {
                    self.capture_requested = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                        egui::UserData::default(),
                    ));
                }
            } else {
                ctx.request_repaint();
            }
        }

        // OS Drag-and-drop
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            self.import_paths(dropped);
        }

        // =====================================================================
        // LEFT SIDEBAR
        // =====================================================================
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(248.0)
            .frame(
                Frame::new()
                    .fill(p.sidebar_bg)
                    .inner_margin(Margin::symmetric(18, 20)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    draw_logo_mark(ui, p.accent);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Ledgerline")
                                    .size(19.0)
                                    .strong()
                                    .color(p.sidebar_ink),
                            );
                            Frame::new()
                                .fill(p.sidebar_hover)
                                .corner_radius(CornerRadius::same(5))
                                .inner_margin(Margin::symmetric(5, 1))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(APP_VERSION)
                                            .size(10.5)
                                            .strong()
                                            .color(p.sidebar_muted),
                                    );
                                });
                        });
                        ui.label(
                            RichText::new(tr(lang, "app_subtitle"))
                                .size(12.0)
                                .color(p.sidebar_muted),
                        );
                    });
                });

                ui.add_space(16.0);

                let import_btn = egui::Button::new(
                    RichText::new(tr(lang, "btn_import_file"))
                        .size(14.5)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(p.accent)
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(10))
                .min_size(Vec2::new(ui.available_width(), 40.0));
                if ui.add(import_btn).clicked() {
                    self.pick_and_import_files();
                }

                ui.add_space(16.0);

                ui.label(
                    RichText::new(tr(lang, "menu_heading"))
                        .size(11.0)
                        .strong()
                        .color(p.sidebar_muted),
                );
                ui.add_space(4.0);

                self.sidebar_nav_item(
                    ui,
                    p,
                    Tab::Overview,
                    tr(lang, "nav_overview"),
                    NavIcon::Home,
                    None,
                );
                let rec_badge = if self.suggestions.is_empty() {
                    None
                } else {
                    Some(self.suggestions.len())
                };
                self.sidebar_nav_item(
                    ui,
                    p,
                    Tab::Recurring,
                    tr(lang, "nav_recurring"),
                    NavIcon::Repeat,
                    rec_badge,
                );
                self.sidebar_nav_item(
                    ui,
                    p,
                    Tab::Transactions,
                    tr(lang, "nav_transactions"),
                    NavIcon::List,
                    None,
                );
                self.sidebar_nav_item(
                    ui,
                    p,
                    Tab::Goals,
                    tr(lang, "nav_goals"),
                    NavIcon::Target,
                    None,
                );
                self.sidebar_nav_item(
                    ui,
                    p,
                    Tab::Forecast,
                    tr(lang, "nav_forecast"),
                    NavIcon::Chart,
                    None,
                );
                self.sidebar_nav_item(
                    ui,
                    p,
                    Tab::Categories,
                    tr(lang, "nav_categories"),
                    NavIcon::Tags,
                    None,
                );

                // Bottom Sidebar Controls (Settings + Export + Utility + Ko-fi + Local badge)
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.spacing_mut().item_spacing.y = 7.0;

                    // Calm local-storage reassurance badge
                    ui.label(
                        RichText::new(tr(lang, "local_badge"))
                            .size(11.0)
                            .color(p.sidebar_muted),
                    );

                    let kofi_bg = Color32::from_rgb(255, 94, 91);
                    let kofi_btn = egui::Button::new(
                        RichText::new(tr(lang, "btn_kofi"))
                            .size(13.0)
                            .strong()
                            .color(Color32::WHITE),
                    )
                    .fill(kofi_bg)
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(9))
                    .min_size(Vec2::new(ui.available_width(), 34.0));
                    if ui.add(kofi_btn).on_hover_text(KOFI_URL).clicked() {
                        ctx.open_url(OpenUrl::new_tab(KOFI_URL));
                    }

                    // 3 compact utility toggles: Language cycle (EN/ES/DE/FR/SV), Text Size, Theme
                    ui.horizontal(|ui| {
                        let third = (ui.available_width() - 12.0) / 3.0;
                        ui.spacing_mut().item_spacing.x = 6.0;

                        let lang_btn = egui::Button::new(
                            RichText::new(lang.short_label())
                                .size(12.5)
                                .strong()
                                .color(p.sidebar_ink),
                        )
                        .fill(p.sidebar_hover)
                        .stroke(Stroke::NONE)
                        .min_size(Vec2::new(third, 31.0));
                        if ui
                            .add(lang_btn)
                            .on_hover_text("EN / ES / DE / FR / SV")
                            .clicked()
                        {
                            let idx = Lang::ALL.iter().position(|&l| l == lang).unwrap_or(0);
                            let next = Lang::ALL[(idx + 1) % Lang::ALL.len()];
                            self.switch_language(next);
                        }

                        let txt_btn = egui::Button::new(
                            RichText::new(if self.large_text { "Aa-" } else { "Aa+" })
                                .size(12.5)
                                .color(p.sidebar_ink),
                        )
                        .fill(if self.large_text {
                            p.sidebar_active
                        } else {
                            p.sidebar_hover
                        })
                        .stroke(Stroke::NONE)
                        .min_size(Vec2::new(third, 31.0));
                        if ui.add(txt_btn).clicked() {
                            self.large_text = !self.large_text;
                        }

                        let mode_btn = egui::Button::new(
                            RichText::new(if self.dark_mode {
                                tr(lang, "btn_light")
                            } else {
                                tr(lang, "btn_dark")
                            })
                            .size(12.5)
                            .color(p.sidebar_ink),
                        )
                        .fill(p.sidebar_hover)
                        .stroke(Stroke::NONE)
                        .min_size(Vec2::new(third, 31.0));
                        if ui.add(mode_btn).clicked() {
                            self.dark_mode = !self.dark_mode;
                            apply_theme(ctx, self.palette(), self.dark_mode);
                        }
                    });

                    let pdf_btn = egui::Button::new(
                        RichText::new(tr(lang, "btn_export_pdf"))
                            .size(13.0)
                            .color(p.sidebar_ink),
                    )
                    .fill(p.sidebar_hover)
                    .stroke(Stroke::NONE)
                    .min_size(Vec2::new(ui.available_width(), 33.0));
                    if ui.add(pdf_btn).clicked() {
                        self.export_pdf_dialog();
                    }

                    let xlsx_btn = egui::Button::new(
                        RichText::new(tr(lang, "btn_export_excel"))
                            .size(13.0)
                            .strong()
                            .color(p.sidebar_ink),
                    )
                    .fill(p.sidebar_active)
                    .stroke(Stroke::NONE)
                    .min_size(Vec2::new(ui.available_width(), 33.0));
                    if ui.add(xlsx_btn).clicked() {
                        self.export_excel_dialog();
                    }

                    ui.label(
                        RichText::new(tr(lang, "export_heading"))
                            .size(10.5)
                            .strong()
                            .color(p.sidebar_muted),
                    );

                    ui.add_space(4.0);
                    // Settings placed cleanly at the bottom of the navigation menu with cogwheel icon
                    self.sidebar_nav_item(
                        ui,
                        p,
                        Tab::Settings,
                        tr(lang, "nav_settings"),
                        NavIcon::Gear,
                        None,
                    );
                });
            });

        // Bottom toast status bar with smooth auto-dismiss countdown
        let now = ctx.input(|i| i.time);
        if let Some((msg, is_err, started)) = self.status_msg.clone() {
            let start_time = if started <= 0.0 {
                self.status_msg = Some((msg.clone(), is_err, now));
                now
            } else {
                started
            };
            let duration = if is_err { 6.0 } else { 4.2 };
            let elapsed = (now - start_time).max(0.0);
            if elapsed >= duration {
                self.status_msg = None;
            } else {
                let remaining_frac = (1.0 - elapsed / duration).clamp(0.0, 1.0) as f32;
                ctx.request_repaint();
                egui::TopBottomPanel::bottom("status_bar")
                    .frame(
                        Frame::new()
                            .fill(if is_err { p.expense_soft } else { p.accent_soft })
                            .inner_margin(Margin::symmetric(22, 10))
                            .stroke(Stroke::new(
                                1.0_f32,
                                if is_err { p.expense } else { p.accent },
                            )),
                    )
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&msg)
                                    .strong()
                                    .color(if is_err { p.expense } else { p.accent }),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button(tr(lang, "btn_close")).clicked() {
                                    self.status_msg = None;
                                }
                            });
                        });
                        ui.add_space(4.0);
                        let (r, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 3.0),
                            egui::Sense::hover(),
                        );
                        let mut fill_r = r;
                        fill_r.set_right(r.left() + r.width() * remaining_frac);
                        ui.painter().rect_filled(
                            fill_r,
                            CornerRadius::same(2),
                            if is_err { p.expense } else { p.accent },
                        );
                    });
            }
        }

        // =====================================================================
        // MAIN WORKSPACE
        // =====================================================================
        egui::CentralPanel::default()
            .frame(Frame::new().fill(p.bg).inner_margin(Margin::symmetric(28, 22)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.horizontal(|ui| {
                            if self.editing_project_name {
                                let resp = styled_text_input(
                                    ui,
                                    p,
                                    "project_name_edit",
                                    &mut self.project.name,
                                    tr(lang, "default_plan_name"),
                                    300.0,
                                );
                                resp.request_focus();
                                if resp.lost_focus()
                                    || ui.input(|i| i.key_pressed(egui::Key::Enter))
                                {
                                    if self.project.name.trim().is_empty() {
                                        self.project.name =
                                            tr(lang, "default_plan_name").to_string();
                                    }
                                    self.editing_project_name = false;
                                    let _ = storage::save_project(&self.project);
                                }
                                if secondary_button(ui, p, tr(lang, "btn_done")).clicked() {
                                    self.editing_project_name = false;
                                    let _ = storage::save_project(&self.project);
                                }
                            } else {
                                let title_resp = ui.add(
                                    egui::Label::new(
                                        RichText::new(&self.project.name)
                                            .size(25.0)
                                            .strong()
                                            .color(p.ink),
                                    )
                                    .sense(egui::Sense::click()),
                                );
                                if title_resp.clicked() {
                                    self.editing_project_name = true;
                                }
                                let rename_btn = egui::Button::new(
                                    RichText::new(tr(lang, "btn_rename"))
                                        .size(12.0)
                                        .color(p.ink_muted),
                                )
                                .fill(p.surface_soft)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6));
                                if ui.add(rename_btn).clicked() {
                                    self.editing_project_name = true;
                                }
                            }
                        });

                        let sub_txt = if !self.summary.date_from.is_empty() {
                            format!(
                                "{} – {}  •  {} {}",
                                self.summary.date_from,
                                self.summary.date_to,
                                self.project.transactions.len(),
                                tr(lang, "nav_transactions").to_lowercase()
                            )
                        } else {
                            tr(lang, "app_subtitle").to_string()
                        };
                        ui.label(RichText::new(sub_txt).size(13.5).color(p.ink_muted));
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_button(ui, p, tr(lang, "btn_new_entry")).clicked() {
                            self.open_new_tx_modal();
                        }
                    });
                });

                ui.add_space(16.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.active_tab {
                        Tab::Overview => self.render_overview(ui),
                        Tab::Recurring => self.render_recurring(ui),
                        Tab::Transactions => self.render_transactions(ui),
                        Tab::Goals => self.render_goals(ui),
                        Tab::Forecast => self.render_forecast_and_networth(ui),
                        Tab::Categories => self.render_categories(ui),
                        Tab::Settings => self.render_settings(ui),
                    });
            });

        // Modals
        self.render_tx_modal(ctx);
        self.render_new_cat_modal(ctx);
        self.render_goal_modal(ctx);
        self.render_reset_confirm(ctx);

        // Drag-and-drop overlay
        let hovering_files = ctx.input(|i| !i.raw.hovered_files.is_empty());
        if hovering_files {
            let screen = ctx.screen_rect();
            let painter = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("drop_overlay"),
            ));
            painter.rect_filled(screen, 0.0, Color32::from_rgba_unmultiplied(18, 53, 43, 210));
            painter.text(
                screen.center(),
                egui::Align2::CENTER_CENTER,
                tr(lang, "drop_overlay"),
                FontId::proportional(28.0),
                Color32::WHITE,
            );
        }
    }
}

#[derive(Clone, Copy)]
enum NavIcon {
    Home,
    Repeat,
    List,
    Target,
    Chart,
    Tags,
    Gear,
}

impl KlarBudgetApp {
    fn sidebar_nav_item(
        &mut self,
        ui: &mut egui::Ui,
        p: Palette,
        tab: Tab,
        label: &str,
        icon: NavIcon,
        badge: Option<usize>,
    ) {
        let active = self.active_tab == tab;
        let desired = Vec2::new(ui.available_width(), 40.0);
        let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());

        let anim_id = ui.make_persistent_id(format!("nav_item_{}", label));
        let hover_t = ui
            .ctx()
            .animate_bool_with_time(anim_id.with("h"), resp.hovered() && !active, 0.14);
        let active_t = ui
            .ctx()
            .animate_bool_with_time(anim_id.with("a"), active, 0.18);

        let base_bg = lerp_color(Color32::TRANSPARENT, p.sidebar_hover, hover_t);
        let bg = lerp_color(base_bg, p.sidebar_active, active_t);

        let painter = ui.painter();
        if bg.a() > 0 {
            painter.rect_filled(rect, CornerRadius::same(10), bg);
        }
        if active_t > 0.02 {
            let bar_h = (rect.height() - 16.0) * active_t;
            let bar = Rect::from_center_size(
                Pos2::new(rect.left() + 5.75, rect.center().y),
                Vec2::new(3.5, bar_h),
            );
            painter.rect_filled(bar, CornerRadius::same(2), Color32::from_rgb(108, 224, 178));
        }

        let fg = lerp_color(p.sidebar_muted, p.sidebar_ink, active_t.max(hover_t * 0.6));
        let nudge = hover_t * 2.5;
        let icon_center = Pos2::new(rect.left() + 24.0 + nudge, rect.center().y);
        draw_nav_icon(painter, icon_center, icon, fg);

        painter.text(
            Pos2::new(rect.left() + 42.0 + nudge, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            FontId::proportional(14.5),
            lerp_color(Color32::from_rgb(212, 228, 221), p.sidebar_ink, active_t),
        );

        if let Some(n) = badge {
            let pill = Rect::from_center_size(
                Pos2::new(rect.right() - 20.0, rect.center().y),
                Vec2::new(26.0, 20.0),
            );
            painter.rect_filled(pill, CornerRadius::same(10), p.warn);
            painter.text(
                pill.center(),
                egui::Align2::CENTER_CENTER,
                n.to_string(),
                FontId::proportional(11.5),
                Color32::WHITE,
            );
        }

        if resp.clicked() {
            self.active_tab = tab;
        }
    }

    fn render_overview(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let lang = self.lang();

        // Empty state
        if self.project.transactions.is_empty() {
            self.card_frame()
                .inner_margin(Margin::same(32))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        let (icon_rect, _) =
                            ui.allocate_exact_size(Vec2::new(68.0, 68.0), egui::Sense::hover());
                        let pt = ui.painter();
                        pt.circle_filled(icon_rect.center(), 34.0, p.accent_soft);
                        let c = icon_rect.center();
                        pt.rect_stroke(
                            Rect::from_center_size(c, Vec2::new(24.0, 30.0)),
                            CornerRadius::same(4),
                            Stroke::new(2.2_f32, p.accent),
                            StrokeKind::Inside,
                        );
                        pt.line_segment(
                            [Pos2::new(c.x, c.y + 7.0), Pos2::new(c.x, c.y - 6.0)],
                            Stroke::new(2.2_f32, p.accent),
                        );
                        pt.line_segment(
                            [Pos2::new(c.x - 5.0, c.y - 1.0), Pos2::new(c.x, c.y - 6.5)],
                            Stroke::new(2.2_f32, p.accent),
                        );
                        pt.line_segment(
                            [Pos2::new(c.x + 5.0, c.y - 1.0), Pos2::new(c.x, c.y - 6.5)],
                            Stroke::new(2.2_f32, p.accent),
                        );

                        ui.add_space(14.0);
                        ui.label(
                            RichText::new(tr(lang, "empty_title"))
                                .size(24.0)
                                .strong()
                                .color(p.ink),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(tr(lang, "empty_desc"))
                                .size(14.5)
                                .color(p.ink_muted),
                        );
                        ui.add_space(22.0);

                        ui.horizontal(|ui| {
                            let total_btn_w = 530.0;
                            ui.add_space((ui.available_width() - total_btn_w).max(0.0) / 2.0);

                            let pick = egui::Button::new(
                                RichText::new(tr(lang, "btn_choose_file"))
                                    .size(14.5)
                                    .color(Color32::WHITE)
                                    .strong(),
                            )
                            .fill(p.accent)
                            .stroke(Stroke::NONE)
                            .min_size(Vec2::new(210.0, 42.0));
                            if ui.add(pick).clicked() {
                                self.pick_and_import_files();
                            }

                            let sample = egui::Button::new(
                                RichText::new(tr(lang, "btn_try_sample"))
                                    .size(14.5)
                                    .color(p.accent)
                                    .strong(),
                            )
                            .fill(p.accent_soft)
                            .stroke(Stroke::new(1.0_f32, p.accent))
                            .min_size(Vec2::new(185.0, 42.0));
                            if ui.add(sample).clicked() {
                                self.load_sample_data();
                            }

                            let manual = egui::Button::new(
                                RichText::new(tr(lang, "btn_add_manual"))
                                    .size(14.0)
                                    .color(p.ink),
                            )
                            .fill(p.surface_soft)
                            .stroke(Stroke::NONE)
                            .min_size(Vec2::new(115.0, 42.0));
                            if ui.add(manual).clicked() {
                                self.open_new_tx_modal();
                            }
                        });

                        ui.add_space(18.0);
                        ui.horizontal(|ui| {
                            let chips_w = 410.0;
                            ui.add_space((ui.available_width() - chips_w).max(0.0) / 2.0);
                            for fmt in [
                                "CSV / TSV",
                                "Excel (.xlsx / .xls)",
                                "OpenDocument (.ods)",
                                "PDF",
                            ] {
                                Frame::new()
                                    .fill(p.surface_soft)
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(Margin::symmetric(10, 4))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(fmt).size(12.0).color(p.ink_muted),
                                        );
                                    });
                            }
                        });
                    });
                });

            ui.add_space(18.0);

            ui.columns(3, |cols| {
                feature_card(
                    &mut cols[0],
                    p,
                    tr(lang, "nav_transactions"),
                    tr(lang, "settings_privacy_note"),
                    p.accent,
                );
                feature_card(
                    &mut cols[1],
                    p,
                    tr(lang, "nav_recurring"),
                    tr(lang, "whatif_sub"),
                    p.warn,
                );
                feature_card(
                    &mut cols[2],
                    p,
                    tr(lang, "nav_forecast"),
                    tr(lang, "networth_title"),
                    p.income,
                );
            });
            return;
        }

        // Month selector strip for Overview
        let all_months: BTreeSet<String> = self
            .project
            .transactions
            .iter()
            .filter_map(|t| t.date.get(..7).map(|s| s.to_string()))
            .collect();
        if all_months.len() > 1 {
            let prev_m = self.overview_month.clone();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr(lang, "view_period"))
                        .size(13.5)
                        .strong()
                        .color(p.ink_muted),
                );
                let sel_txt = if self.overview_month.is_empty() {
                    tr(lang, "all_months").to_string()
                } else {
                    self.overview_month.clone()
                };
                styled_combo(ui, p, "overview_month_sel", &sel_txt, 165.0, |ui| {
                    ui.selectable_value(
                        &mut self.overview_month,
                        String::new(),
                        tr(lang, "all_months"),
                    );
                    for m in all_months.iter().rev() {
                        ui.selectable_value(&mut self.overview_month, m.clone(), m);
                    }
                });
            });
            if self.overview_month != prev_m {
                self.recompute_summary();
            }
            ui.add_space(12.0);
        }

        // Recurring suggestions banner
        if !self.suggestions.is_empty() {
            let examples: String = self
                .suggestions
                .iter()
                .take(3)
                .map(|s| {
                    let cname = localize_category_name(
                        lang,
                        &s.suggested_category_id,
                        &s.suggested_category_name,
                    );
                    format!("{} ({})", s.suggested_name, cname)
                })
                .collect::<Vec<_>>()
                .join(", ");

            Frame::new()
                .fill(p.warn_bg)
                .corner_radius(CornerRadius::same(12))
                .stroke(Stroke::new(1.5_f32, p.warn_border))
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} ({})",
                                    tr(lang, "nav_recurring"),
                                    self.suggestions.len()
                                ))
                                .size(16.0)
                                .strong()
                                .color(p.warn),
                            );
                            ui.label(RichText::new(&examples).size(13.5).color(p.ink));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let btn = egui::Button::new(
                                RichText::new(tr(lang, "btn_approve"))
                                    .color(Color32::WHITE)
                                    .strong(),
                            )
                            .fill(p.warn)
                            .stroke(Stroke::NONE)
                            .min_size(Vec2::new(120.0, 36.0));
                            if ui.add(btn).clicked() {
                                self.active_tab = Tab::Recurring;
                            }
                        });
                    });
                });
            ui.add_space(16.0);
        }

        // 4 KPI Cards
        let per_mo = tr(lang, "per_mo");
        let avg_lbl = tr(lang, "avg");
        let inc_val = self.fmt_money(self.summary.total_income);
        let inc_sub = format!("{} {} {}", avg_lbl, fmt_kr(self.summary.avg_monthly_income, &self.project.currency), per_mo);
        let exp_val = self.fmt_money(self.summary.total_expense);
        let exp_sub = format!("{} {} {}", avg_lbl, fmt_kr(self.summary.avg_monthly_expense, &self.project.currency), per_mo);
        let net_prefix = if self.summary.net_balance >= 0.0 { "+" } else { "" };
        let net_val = format!("{}{}", net_prefix, self.fmt_money(self.summary.net_balance));
        let net_sub = format!("{} {} {}", avg_lbl, fmt_kr(self.summary.avg_monthly_net, &self.project.currency), per_mo);
        let sr_sub = format!("{}: {} {}", tr(lang, "tag_recurring"), fmt_kr(self.summary.recurring_monthly_expense, &self.project.currency), per_mo);

        ui.columns(4, |cols| {
            kpi_card(&mut cols[0], p, tr(lang, "kpi_income"), &inc_val, &inc_sub, p.income);
            kpi_card(&mut cols[1], p, tr(lang, "kpi_expense"), &exp_val, &exp_sub, p.expense);
            let net_col = if self.summary.net_balance >= 0.0 { p.income } else { p.warn };
            kpi_card(&mut cols[2], p, tr(lang, "kpi_net"), &net_val, &net_sub, net_col);
            kpi_card(
                &mut cols[3],
                p,
                tr(lang, "kpi_savings_rate"),
                &format!("{:.1} %", self.summary.savings_rate),
                &sr_sub,
                p.accent,
            );
        });

        ui.add_space(16.0);

        // Flexible Budgeting Mode Card (50/30/20 | Zero-Based Envelopes | Safe-to-Spend)
        self.render_budgeting_mode_card(ui);

        ui.add_space(16.0);

        // Charts Row
        ui.columns(2, |cols| {
            self.card_frame().show(&mut cols[0], |ui| {
                ui.label(
                    RichText::new(tr(lang, "chart_monthly_title"))
                        .size(16.5)
                        .strong()
                        .color(p.ink),
                );
                ui.label(
                    RichText::new(tr(lang, "chart_monthly_sub"))
                        .size(12.5)
                        .color(p.ink_muted),
                );
                ui.add_space(8.0);

                let monthly = self.summary.monthly.clone();
                if monthly.is_empty() {
                    ui.label("—");
                } else {
                    let inc_bars: Vec<Bar> = monthly
                        .iter()
                        .enumerate()
                        .map(|(i, m)| Bar::new(i as f64 - 0.18, m.income).width(0.34).name(&m.month))
                        .collect();
                    let exp_bars: Vec<Bar> = monthly
                        .iter()
                        .enumerate()
                        .map(|(i, m)| Bar::new(i as f64 + 0.18, m.expense).width(0.34).name(&m.month))
                        .collect();

                    let inc_chart = BarChart::new(inc_bars)
                        .name(tr(lang, "kpi_income"))
                        .color(p.income);
                    let exp_chart = BarChart::new(exp_bars)
                        .name(tr(lang, "kpi_expense"))
                        .color(p.expense);
                    let months_labels: Vec<String> =
                        monthly.iter().map(|m| m.month.clone()).collect();

                    let x_max = (monthly.len() as f64 - 0.3).max(1.2);
                    Plot::new("monthly_plot")
                        .height(235.0)
                        .legend(Legend::default())
                        .allow_drag(false)
                        .allow_zoom(false)
                        .allow_scroll(false)
                        .include_x(-0.8)
                        .include_x(x_max)
                        .include_y(0.0)
                        .x_axis_formatter(move |mark, _| {
                            let idx = mark.value.round() as isize;
                            if idx >= 0
                                && (idx as usize) < months_labels.len()
                                && (mark.value - idx as f64).abs() < 0.05
                            {
                                months_labels[idx as usize].clone()
                            } else {
                                String::new()
                            }
                        })
                        .show(ui, |plot_ui| {
                            plot_ui.bar_chart(inc_chart);
                            plot_ui.bar_chart(exp_chart);
                        });
                }
            });

            self.card_frame().show(&mut cols[1], |ui| {
                ui.label(
                    RichText::new(tr(lang, "chart_donut_title"))
                        .size(16.5)
                        .strong()
                        .color(p.ink),
                );
                ui.label(
                    RichText::new(tr(lang, "chart_donut_sub"))
                        .size(12.5)
                        .color(p.ink_muted),
                );
                ui.add_space(10.0);

                let exp_cats: Vec<_> = self
                    .summary
                    .categories
                    .iter()
                    .filter(|c| c.kind != "income" && c.total > 0.0)
                    .take(7)
                    .cloned()
                    .collect();

                if exp_cats.is_empty() {
                    ui.label("—");
                } else {
                    let slices: Vec<(Color32, f64)> = exp_cats
                        .iter()
                        .map(|c| (parse_hex_color(&c.color), c.total))
                        .collect();
                    let center_val = fmt_kr(self.summary.avg_monthly_expense, &self.project.currency);

                    ui.horizontal(|ui| {
                        draw_donut_chart(
                            ui,
                            p,
                            &slices,
                            &format!("{} {}", avg_lbl, per_mo),
                            &center_val,
                        );
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 7.0;
                            for cat in &exp_cats {
                                let cname = localize_category_name(lang, &cat.category_id, &cat.name);
                                ui.horizontal(|ui| {
                                    color_dot(ui, parse_hex_color(&cat.color));
                                    ui.label(RichText::new(cname).strong().size(13.5).color(p.ink));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{:.0}% ({})",
                                                cat.share_pct,
                                                fmt_kr(cat.monthly_avg, &self.project.currency)
                                            ))
                                            .size(12.5)
                                            .color(p.ink_muted),
                                        );
                                    });
                                });
                            }
                        });
                    });
                }
            });
        });

        ui.add_space(16.0);

        // Budget vs Actual Progress Panel (Calm UX: amber instead of harsh red for over-plan)
        self.card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr(lang, "budget_vs_actual"))
                        .size(16.5)
                        .strong()
                        .color(p.ink),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(ui, p, tr(lang, "btn_adjust_budgets")).clicked() {
                        self.active_tab = Tab::Categories;
                    }
                });
            });
            ui.add_space(10.0);

            let items: Vec<_> = self
                .summary
                .categories
                .iter()
                .filter(|c| c.kind != "income" && (c.total > 0.0 || c.monthly_budget > 0.0))
                .cloned()
                .collect();

            for c in items {
                let cname = localize_category_name(lang, &c.category_id, &c.name);
                let has_budget = c.monthly_budget > 0.0;
                let ratio = if has_budget {
                    (c.monthly_avg / c.monthly_budget).min(1.0) as f32
                } else {
                    1.0
                };
                let over = has_budget && c.monthly_avg > c.monthly_budget;
                let bar_col = if !has_budget {
                    parse_hex_color(&c.color)
                } else if over {
                    p.warn
                } else if ratio > 0.85 {
                    Color32::from_rgb(206, 146, 40)
                } else {
                    p.income
                };

                ui.horizontal(|ui| {
                    color_dot(ui, parse_hex_color(&c.color));
                    ui.label(RichText::new(cname).strong().color(p.ink));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if has_budget {
                            let status_txt = if over {
                                format!(
                                    "({} {})",
                                    fmt_kr(c.monthly_avg - c.monthly_budget, &self.project.currency),
                                    tr(lang, "over")
                                )
                            } else {
                                format!(
                                    "({} {})",
                                    fmt_kr(c.monthly_budget - c.monthly_avg, &self.project.currency),
                                    tr(lang, "left")
                                )
                            };
                            ui.label(
                                RichText::new(status_txt)
                                    .strong()
                                    .color(if over { p.warn } else { p.income }),
                            );
                            ui.label(format!(
                                "{} / {} {}",
                                fmt_kr(c.monthly_avg, &self.project.currency),
                                fmt_kr(c.monthly_budget, &self.project.currency),
                                per_mo
                            ));
                        } else {
                            ui.label(
                                RichText::new(format!(
                                    "{} {}",
                                    fmt_kr(c.monthly_avg, &self.project.currency),
                                    per_mo
                                ))
                                .color(p.ink_muted),
                            );
                        }
                    });
                });
                draw_progress_bar(ui, p, ratio, bar_col);
                ui.add_space(6.0);
            }
        });
    }

    fn render_recurring(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let lang = self.lang();
        let mut accept_action: Option<(RecurringSuggestion, SuggestionDraft)> = None;
        let mut dismiss_key: Option<String> = None;
        let mut delete_rule_id: Option<String> = None;

        let mut refresh_now = false;
        let mut restore_dismissed = false;

        self.card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(tr(lang, "nav_recurring"))
                        .size(17.5)
                        .strong()
                        .color(p.ink),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, p, tr(lang, "btn_refresh")).clicked() {
                        refresh_now = true;
                    }
                    if !self.project.dismissed_recurring_keys.is_empty()
                        && secondary_button(ui, p, tr(lang, "btn_restore_dismissed")).clicked()
                    {
                        restore_dismissed = true;
                    }
                });
            });
            ui.add_space(10.0);

            if self.suggestions.is_empty() {
                ui.label(RichText::new("—").color(p.ink_muted));
            } else {
                let categories = self.project.categories.clone();
                let suggestions = self.suggestions.clone();
                let currency = self.project.currency.clone();

                for sug in suggestions {
                    let draft = self
                        .suggestion_drafts
                        .entry(sug.match_key.clone())
                        .or_insert_with(|| SuggestionDraft {
                            name: sug.suggested_name.clone(),
                            category_id: sug.suggested_category_id.clone(),
                            frequency: sug.frequency.clone(),
                        });

                    Frame::new()
                        .fill(p.warn_bg)
                        .corner_radius(CornerRadius::same(10))
                        .stroke(Stroke::new(1.0_f32, p.warn_border))
                        .inner_margin(Margin::same(14))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let reason_txt = format!(
                                    "{} • {}x (~{})",
                                    localize_frequency(lang, &sug.frequency),
                                    sug.occurrences,
                                    fmt_kr(sug.avg_amount.abs(), &currency)
                                );
                                ui.label(
                                    RichText::new(reason_txt)
                                        .strong()
                                        .color(p.warn)
                                        .size(13.5),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let is_inc = sug.avg_amount >= 0.0;
                                    ui.label(
                                        RichText::new(format!(
                                            "{}{}",
                                            if is_inc { "+" } else { "" },
                                            fmt_kr(sug.avg_amount, &currency)
                                        ))
                                        .size(16.0)
                                        .strong()
                                        .color(if is_inc { p.income } else { p.expense }),
                                    );
                                });
                            });

                            ui.add_space(10.0);

                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                styled_text_input(
                                    ui,
                                    p,
                                    &format!("sug_name_{}", sug.match_key),
                                    &mut draft.name,
                                    tr(lang, "col_name"),
                                    200.0,
                                );

                                let sel_cat_name = categories
                                    .iter()
                                    .find(|c| c.id == draft.category_id)
                                    .map(|c| {
                                        localize_category_name(lang, &c.id, &c.name).to_string()
                                    })
                                    .unwrap_or_else(|| tr(lang, "col_category").to_string());
                                styled_combo(
                                    ui,
                                    p,
                                    format!("sug_cat_{}", sug.match_key),
                                    &sel_cat_name,
                                    170.0,
                                    |ui| {
                                        for c in &categories {
                                            let cname =
                                                localize_category_name(lang, &c.id, &c.name);
                                            ui.selectable_value(
                                                &mut draft.category_id,
                                                c.id.clone(),
                                                cname,
                                            );
                                        }
                                    },
                                );

                                let freq_sel = localize_frequency(lang, &draft.frequency);
                                styled_combo(
                                    ui,
                                    p,
                                    format!("sug_freq_{}", sug.match_key),
                                    freq_sel,
                                    122.0,
                                    |ui| {
                                        for f in ["Månadsvis", "Kvartalsvis", "Veckovis", "Årlig"] {
                                            ui.selectable_value(
                                                &mut draft.frequency,
                                                f.to_string(),
                                                localize_frequency(lang, f),
                                            );
                                        }
                                    },
                                );

                                if primary_button(ui, p, tr(lang, "btn_approve")).clicked() {
                                    accept_action = Some((sug.clone(), draft.clone()));
                                }
                                if secondary_button(ui, p, tr(lang, "btn_dismiss")).clicked() {
                                    dismiss_key = Some(sug.match_key.clone());
                                }
                            });
                        });
                    ui.add_space(10.0);
                }
            }
        });

        ui.add_space(18.0);

        self.card_frame().show(ui, |ui| {
            ui.label(
                RichText::new(tr(lang, "tag_recurring"))
                    .size(17.5)
                    .strong()
                    .color(p.ink),
            );
            ui.label(
                RichText::new(format!(
                    "{}: {} {}   •   {}: {} {}",
                    tr(lang, "kpi_income"),
                    fmt_kr(self.summary.recurring_monthly_income, &self.project.currency),
                    tr(lang, "per_mo"),
                    tr(lang, "kpi_expense"),
                    fmt_kr(self.summary.recurring_monthly_expense, &self.project.currency),
                    tr(lang, "per_mo"),
                ))
                .size(13.5)
                .color(p.ink_muted),
            );
            ui.add_space(12.0);

            if self.project.recurring_rules.is_empty() {
                ui.label(RichText::new("—").color(p.ink_muted));
            } else {
                let rules = self.project.recurring_rules.clone();
                let total_w = ui.available_width();
                let w_cat = 175.0;
                let w_freq = 100.0;
                let w_amt = 120.0;
                let w_yr = 130.0;
                let w_act = 92.0;
                let w_name = (total_w - w_cat - w_freq - w_amt - w_yr - w_act - 80.0).max(160.0);

                Frame::new()
                    .fill(p.surface_soft)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.set_width((total_w - 28.0).max(200.0));
                        ui.horizontal(|ui| {
                            ui.allocate_ui_with_layout(Vec2::new(w_name, 18.0), Layout::left_to_right(Align::Center), |ui| {
                                ui.set_min_width(w_name);
                                ui.label(RichText::new(tr(lang, "col_name")).strong().color(p.ink_muted));
                            });
                            ui.allocate_ui_with_layout(Vec2::new(w_cat, 18.0), Layout::left_to_right(Align::Center), |ui| {
                                ui.set_min_width(w_cat);
                                ui.label(RichText::new(tr(lang, "col_category")).strong().color(p.ink_muted));
                            });
                            ui.allocate_ui_with_layout(Vec2::new(w_freq, 18.0), Layout::left_to_right(Align::Center), |ui| {
                                ui.set_min_width(w_freq);
                                ui.label(RichText::new(tr(lang, "col_freq")).strong().color(p.ink_muted));
                            });
                            ui.allocate_ui_with_layout(Vec2::new(w_amt, 18.0), Layout::right_to_left(Align::Center), |ui| {
                                ui.set_min_width(w_amt);
                                ui.label(RichText::new(tr(lang, "col_amount")).strong().color(p.ink_muted));
                            });
                            ui.allocate_ui_with_layout(Vec2::new(w_yr, 18.0), Layout::right_to_left(Align::Center), |ui| {
                                ui.set_min_width(w_yr);
                                ui.label(RichText::new(tr(lang, "col_annual")).strong().color(p.ink_muted));
                            });
                            ui.allocate_ui_with_layout(Vec2::new(w_act, 18.0), Layout::right_to_left(Align::Center), |ui| {
                                ui.set_min_width(w_act);
                                ui.label(RichText::new(tr(lang, "col_action")).strong().color(p.ink_muted));
                            });
                        });
                    });

                ui.add_space(4.0);

                for (idx, r) in rules.into_iter().enumerate() {
                    let (cat_name, cat_col) = self.category_display(&r.category_id);
                    let mult = match r.frequency.as_str() {
                        "Veckovis" => 52.0,
                        "Kvartalsvis" => 4.0,
                        "Årlig" => 1.0,
                        _ => 12.0,
                    };
                    let yearly = r.avg_amount * mult;
                    let is_inc = r.avg_amount >= 0.0;
                    let row_bg = if idx % 2 == 1 {
                        p.surface_soft
                    } else {
                        Color32::TRANSPARENT
                    };

                    Frame::new()
                        .fill(row_bg)
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            ui.set_width((total_w - 28.0).max(200.0));
                            ui.horizontal(|ui| {
                                ui.allocate_ui_with_layout(Vec2::new(w_name, 38.0), Layout::left_to_right(Align::Center), |ui| {
                                    ui.set_min_width(w_name);
                                    ui.label(RichText::new(&r.display_name).strong().color(p.ink));
                                });
                                ui.allocate_ui_with_layout(Vec2::new(w_cat, 38.0), Layout::left_to_right(Align::Center), |ui| {
                                    ui.set_min_width(w_cat);
                                    color_dot(ui, cat_col);
                                    ui.label(RichText::new(&cat_name).color(p.ink));
                                });
                                ui.allocate_ui_with_layout(Vec2::new(w_freq, 38.0), Layout::left_to_right(Align::Center), |ui| {
                                    ui.set_min_width(w_freq);
                                    ui.label(RichText::new(localize_frequency(lang, &r.frequency)).color(p.ink_muted));
                                });
                                ui.allocate_ui_with_layout(Vec2::new(w_amt, 38.0), Layout::right_to_left(Align::Center), |ui| {
                                    ui.set_min_width(w_amt);
                                    ui.label(
                                        RichText::new(format!(
                                            "{}{}",
                                            if is_inc { "+" } else { "" },
                                            fmt_kr(r.avg_amount, &self.project.currency)
                                        ))
                                        .strong()
                                        .color(if is_inc { p.income } else { p.expense }),
                                    );
                                });
                                ui.allocate_ui_with_layout(Vec2::new(w_yr, 38.0), Layout::right_to_left(Align::Center), |ui| {
                                    ui.set_min_width(w_yr);
                                    ui.label(
                                        RichText::new(format!(
                                            "{} {}",
                                            fmt_kr(yearly, &self.project.currency),
                                            tr(lang, "per_yr")
                                        ))
                                        .color(p.ink_muted),
                                    );
                                });
                                ui.allocate_ui_with_layout(Vec2::new(w_act, 38.0), Layout::right_to_left(Align::Center), |ui| {
                                    ui.set_min_width(w_act);
                                    if danger_button(ui, p, tr(lang, "btn_delete")).clicked() {
                                        delete_rule_id = Some(r.id.clone());
                                    }
                                });
                            });
                        });
                }
            }
        });

        ui.add_space(18.0);
        self.render_merchant_rules_card(ui);

        if let Some((sug, draft)) = accept_action {
            let clean_name = if draft.name.trim().is_empty() {
                sug.suggested_name.clone()
            } else {
                draft.name.trim().to_string()
            };
            // Ensure sign matches the chosen category kind (expense/savings -> negative, income -> positive)
            let is_income_cat = self
                .project
                .categories
                .iter()
                .find(|c| c.id == draft.category_id)
                .map(|c| c.kind == "income")
                .unwrap_or(false);
            let signed_avg = if is_income_cat {
                sug.avg_amount.abs()
            } else {
                -sug.avg_amount.abs()
            };

            let mut matched = 0usize;
            for tx in &mut self.project.transactions {
                if sug.transaction_ids.contains(&tx.id) {
                    tx.description = clean_name.clone();
                    tx.sample_key = None;
                    tx.category_id = draft.category_id.clone();
                    tx.amount = if is_income_cat {
                        tx.amount.abs()
                    } else {
                        -tx.amount.abs()
                    };
                    tx.is_recurring = true;
                    matched += 1;
                }
            }
            self.project
                .recurring_rules
                .retain(|r| r.match_key != sug.match_key);
            self.project.recurring_rules.push(RecurringRule {
                id: Uuid::new_v4().to_string(),
                match_key: sug.match_key.clone(),
                display_name: clean_name.clone(),
                category_id: draft.category_id,
                avg_amount: round2(signed_avg),
                frequency: draft.frequency,
                occurrences: matched.max(1),
            });
            self.project
                .dismissed_recurring_keys
                .retain(|k| k != &sug.match_key);
            self.refresh_and_save();
            self.set_status(format!("✓ {}", clean_name), false);
        }

        if let Some(key) = dismiss_key {
            if !self.project.dismissed_recurring_keys.contains(&key) {
                self.project.dismissed_recurring_keys.push(key);
            }
            self.refresh_and_save();
        }

        if let Some(rid) = delete_rule_id {
            self.project.recurring_rules.retain(|r| r.id != rid);
            self.refresh_and_save();
        }

        if restore_dismissed {
            self.project.dismissed_recurring_keys.clear();
            self.suggestion_drafts.clear();
            self.refresh_and_save();
            self.set_status("✓ Restored dismissed suggestions.", false);
        }

        if refresh_now {
            // Re-sync confirmed recurring rules against latest transaction amounts & names
            for rule in &mut self.project.recurring_rules {
                let matching: Vec<&Transaction> = self
                    .project
                    .transactions
                    .iter()
                    .filter(|tx| {
                        let norm = normalize_match_key(&tx.original_description);
                        let sign = if tx.amount >= 0.0 { "+" } else { "-" };
                        let key = format!("{}|{}", sign, norm);
                        key == rule.match_key || tx.description == rule.display_name
                    })
                    .collect();
                if !matching.is_empty() {
                    let sum: f64 = matching.iter().map(|t| t.amount).sum();
                    rule.avg_amount = round2(sum / matching.len() as f64);
                    rule.occurrences = matching.len();
                }
            }
            // Clear stale drafts and re-detect suggestions from latest transactions
            self.suggestion_drafts.clear();
            self.refresh_and_save();
            self.set_status(format!("✓ {} ({})", tr(lang, "btn_refresh"), self.suggestions.len()), false);
        }
    }

    fn render_transactions(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let lang = self.lang();
        let mut edit_target: Option<Transaction> = None;

        self.card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(tr(lang, "nav_transactions"))
                        .size(17.5)
                        .strong()
                        .color(p.ink),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if danger_button(ui, p, tr(lang, "btn_clear_all")).clicked() {
                        self.confirm_reset = true;
                    }
                    if secondary_button(ui, p, tr(lang, "btn_try_sample").trim()).clicked() {
                        self.load_sample_data();
                    }
                    if primary_button(ui, p, tr(lang, "btn_new_entry")).clicked() {
                        self.open_new_tx_modal();
                    }
                });
            });

            ui.add_space(12.0);

            let months: BTreeSet<String> = self
                .project
                .transactions
                .iter()
                .filter_map(|t| t.date.get(..7).map(|s| s.to_string()))
                .collect();

            // Build top companies/merchants list for 1-click company filtering
            let mut company_counts: HashMap<String, usize> = HashMap::new();
            for tx in &self.project.transactions {
                let disp = localize_demo_tx(lang, tx.sample_key.as_deref(), &tx.description);
                let clean = disp.trim().to_string();
                if !clean.is_empty() {
                    *company_counts.entry(clean).or_insert(0) += 1;
                }
            }
            let mut companies: Vec<(String, usize)> = company_counts.into_iter().collect();
            companies.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

            ui.horizontal_wrapped(|ui| {
                styled_text_input(
                    ui,
                    p,
                    "tx_search_input",
                    &mut self.search_query,
                    tr(lang, "col_desc"),
                    235.0,
                );

                // Specific Company / Merchant Filter
                let comp_label = if self.filter_company.is_empty() {
                    match lang {
                        Lang::Sv => "Alla företag",
                        Lang::Es => "Todas las empresas",
                        Lang::De => "Alle Händler",
                        Lang::Fr => "Toutes entreprises",
                        Lang::En => "All companies",
                    }
                    .to_string()
                } else {
                    self.filter_company.clone()
                };
                styled_combo(ui, p, "filter_company", &comp_label, 185.0, |ui| {
                    ui.selectable_value(
                        &mut self.filter_company,
                        String::new(),
                        match lang {
                            Lang::Sv => "Alla företag",
                            Lang::Es => "Todas las empresas",
                            Lang::De => "Alle Händler",
                            Lang::Fr => "Toutes entreprises",
                            Lang::En => "All companies",
                        },
                    );
                    for (comp, cnt) in companies.iter().take(40) {
                        ui.selectable_value(
                            &mut self.filter_company,
                            comp.clone(),
                            format!("{} ({})", comp, cnt),
                        );
                    }
                });

                let month_sel = if self.filter_month.is_empty() {
                    tr(lang, "all_months").to_string()
                } else {
                    self.filter_month.clone()
                };
                styled_combo(ui, p, "filter_month", &month_sel, 140.0, |ui| {
                    ui.selectable_value(
                        &mut self.filter_month,
                        String::new(),
                        tr(lang, "all_months"),
                    );
                    for m in months.iter().rev() {
                        ui.selectable_value(&mut self.filter_month, m.clone(), m);
                    }
                });

                let cur_cat_label = if self.filter_category.is_empty() {
                    tr(lang, "all_categories").to_string()
                } else {
                    self.category_display(&self.filter_category).0
                };
                let cats = self.project.categories.clone();
                styled_combo(ui, p, "filter_cat", &cur_cat_label, 165.0, |ui| {
                    ui.selectable_value(
                        &mut self.filter_category,
                        String::new(),
                        tr(lang, "all_categories"),
                    );
                    for c in &cats {
                        let cname = localize_category_name(lang, &c.id, &c.name);
                        ui.selectable_value(&mut self.filter_category, c.id.clone(), cname);
                    }
                });
            });

            ui.add_space(10.0);

            let q = self.search_query.trim().to_lowercase();
            let comp_filter_lc = self.filter_company.to_lowercase();
            let filtered: Vec<Transaction> = self
                .project
                .transactions
                .iter()
                .filter(|tx| {
                    if !self.filter_month.is_empty() && !tx.date.starts_with(&self.filter_month) {
                        return false;
                    }
                    if !self.filter_category.is_empty() && tx.category_id != self.filter_category {
                        return false;
                    }
                    let disp = localize_demo_tx(lang, tx.sample_key.as_deref(), &tx.description);
                    if !comp_filter_lc.is_empty() && disp.to_lowercase() != comp_filter_lc {
                        return false;
                    }
                    if !q.is_empty() {
                        let cat_name = self.category_display(&tx.category_id).0.to_lowercase();
                        let hay = format!(
                            "{} {} {} {}",
                            disp.to_lowercase(),
                            tx.note.to_lowercase(),
                            cat_name,
                            tx.date
                        );
                        if !hay.contains(&q) {
                            return false;
                        }
                    }
                    true
                })
                .cloned()
                .collect();

            // Select All / Bulk Action Bar
            let filtered_ids: Vec<String> = filtered.iter().map(|t| t.id.clone()).collect();
            let all_filtered_selected = !filtered_ids.is_empty()
                && filtered_ids.iter().all(|id| self.selected_tx_ids.contains(id));

            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{} / {}",
                        filtered.len(),
                        self.project.transactions.len()
                    ))
                    .size(13.0)
                    .color(p.ink_muted),
                );
                if !filtered_ids.is_empty() {
                    let sel_all_lbl = if all_filtered_selected {
                        match lang {
                            Lang::Sv => "Avmarkera alla",
                            Lang::Es => "Deseleccionar todo",
                            Lang::De => "Auswahl aufheben",
                            Lang::Fr => "Tout désélectionner",
                            Lang::En => "Deselect all",
                        }
                    } else {
                        match lang {
                            Lang::Sv => "Markera alla filtrerade",
                            Lang::Es => "Seleccionar filtrados",
                            Lang::De => "Alle gefilterten wählen",
                            Lang::Fr => "Tout sélectionner",
                            Lang::En => "Select all filtered",
                        }
                    };
                    if secondary_button(ui, p, sel_all_lbl).clicked() {
                        if all_filtered_selected {
                            for id in &filtered_ids {
                                self.selected_tx_ids.remove(id);
                            }
                        } else {
                            for id in &filtered_ids {
                                self.selected_tx_ids.insert(id.clone());
                            }
                        }
                    }
                }
            });

            // Bulk Action Toolbar when >= 1 transaction is selected
            if !self.selected_tx_ids.is_empty() {
                ui.add_space(8.0);
                let mut bulk_apply_cat = false;
                let mut bulk_mark_non_rec = false;
                let mut bulk_delete = false;
                let cats = self.project.categories.clone();
                let bulk_cat_name = self.category_display(&self.bulk_category_id).0;

                Frame::new()
                    .fill(p.accent_soft)
                    .corner_radius(CornerRadius::same(10))
                    .stroke(Stroke::new(1.0_f32, p.accent))
                    .inner_margin(Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!("{} selected", self.selected_tx_ids.len()))
                                    .strong()
                                    .color(p.accent),
                            );
                            styled_combo(ui, p, "bulk_cat_cb", &bulk_cat_name, 175.0, |ui| {
                                for c in &cats {
                                    ui.selectable_value(
                                        &mut self.bulk_category_id,
                                        c.id.clone(),
                                        localize_category_name(lang, &c.id, &c.name),
                                    );
                                }
                            });
                            if primary_button(
                                ui,
                                p,
                                match lang {
                                    Lang::Sv => "Sätt kategori",
                                    Lang::Es => "Aplicar categoría",
                                    Lang::De => "Kategorie setzen",
                                    Lang::Fr => "Appliquer catégorie",
                                    Lang::En => "Set category",
                                },
                            )
                            .clicked()
                            {
                                bulk_apply_cat = true;
                            }
                            if secondary_button(
                                ui,
                                p,
                                match lang {
                                    Lang::Sv => "Ej återkommande",
                                    Lang::Es => "No recurrente",
                                    Lang::De => "Nicht wiederkehrend",
                                    Lang::Fr => "Non récurrent",
                                    Lang::En => "Not recurring",
                                },
                            )
                            .clicked()
                            {
                                bulk_mark_non_rec = true;
                            }
                            if danger_button(ui, p, tr(lang, "btn_delete")).clicked() {
                                bulk_delete = true;
                            }
                        });
                    });

                if bulk_apply_cat {
                    let is_inc_cat = self
                        .project
                        .categories
                        .iter()
                        .find(|c| c.id == self.bulk_category_id)
                        .map(|c| c.kind == "income")
                        .unwrap_or(false);
                    let mut n = 0usize;
                    for tx in &mut self.project.transactions {
                        if self.selected_tx_ids.contains(&tx.id) {
                            tx.category_id = self.bulk_category_id.clone();
                            tx.amount = if is_inc_cat {
                                tx.amount.abs()
                            } else {
                                -tx.amount.abs()
                            };
                            n += 1;
                        }
                    }
                    self.selected_tx_ids.clear();
                    self.refresh_and_save();
                    self.set_status(format!("Updated {} transactions.", n), false);
                } else if bulk_mark_non_rec {
                    let mut keys_to_dismiss: Vec<String> = Vec::new();
                    for tx in &mut self.project.transactions {
                        if self.selected_tx_ids.contains(&tx.id) {
                            tx.is_recurring = false;
                            let norm = normalize_match_key(&tx.original_description);
                            let sign = if tx.amount >= 0.0 { "+" } else { "-" };
                            keys_to_dismiss.push(format!("{}|{}", sign, norm));
                        }
                    }
                    for k in keys_to_dismiss {
                        self.project.recurring_rules.retain(|r| r.match_key != k);
                        if !self.project.dismissed_recurring_keys.contains(&k) {
                            self.project.dismissed_recurring_keys.push(k);
                        }
                    }
                    self.selected_tx_ids.clear();
                    self.refresh_and_save();
                    self.set_status("Marked as non-recurring.", false);
                } else if bulk_delete {
                    let n = self.selected_tx_ids.len();
                    self.project
                        .transactions
                        .retain(|t| !self.selected_tx_ids.contains(&t.id));
                    self.selected_tx_ids.clear();
                    self.refresh_and_save();
                    self.set_status(format!("Deleted {} transactions.", n), false);
                }
            }
            ui.add_space(6.0);

            if filtered.is_empty() {
                ui.label(RichText::new("—").color(p.ink_muted));
            } else {
                let total_w = ui.available_width();
                let w_chk = 26.0;
                let w_date = 104.0;
                let w_cat = 175.0;
                let w_amt = 130.0;
                let w_act = 94.0;
                let w_desc = (total_w - w_chk - w_date - w_cat - w_amt - w_act - 76.0).max(160.0);

                Frame::new()
                    .fill(p.surface_soft)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.set_width((total_w - 28.0).max(200.0));
                        ui.horizontal(|ui| {
                            ui.allocate_ui_with_layout(Vec2::new(w_chk, 18.0), Layout::left_to_right(Align::Center), |ui| {
                                ui.label("");
                            });
                            ui.allocate_ui_with_layout(Vec2::new(w_date, 18.0), Layout::left_to_right(Align::Center), |ui| {
                                ui.set_min_width(w_date);
                                ui.label(RichText::new(tr(lang, "col_date")).strong().color(p.ink_muted));
                            });
                            ui.allocate_ui_with_layout(Vec2::new(w_desc, 18.0), Layout::left_to_right(Align::Center), |ui| {
                                ui.set_min_width(w_desc);
                                ui.label(RichText::new(tr(lang, "col_desc")).strong().color(p.ink_muted));
                            });
                            ui.allocate_ui_with_layout(Vec2::new(w_cat, 18.0), Layout::left_to_right(Align::Center), |ui| {
                                ui.set_min_width(w_cat);
                                ui.label(RichText::new(tr(lang, "col_category")).strong().color(p.ink_muted));
                            });
                            ui.allocate_ui_with_layout(Vec2::new(w_amt, 18.0), Layout::right_to_left(Align::Center), |ui| {
                                ui.set_min_width(w_amt);
                                ui.label(RichText::new(tr(lang, "col_amount")).strong().color(p.ink_muted));
                            });
                            ui.allocate_ui_with_layout(Vec2::new(w_act, 18.0), Layout::right_to_left(Align::Center), |ui| {
                                ui.set_min_width(w_act);
                                ui.label(RichText::new(tr(lang, "col_action")).strong().color(p.ink_muted));
                            });
                        });
                    });

                ui.add_space(4.0);

                for (idx, tx) in filtered.iter().take(400).enumerate() {
                    let (cat_name, cat_col) = self.category_display(&tx.category_id);
                    let disp_desc =
                        localize_demo_tx(lang, tx.sample_key.as_deref(), &tx.description);
                    let is_inc = tx.amount >= 0.0;
                    let mut is_sel = self.selected_tx_ids.contains(&tx.id);
                    let row_bg = if is_sel {
                        p.accent_soft
                    } else if idx % 2 == 1 {
                        p.surface_soft
                    } else {
                        Color32::TRANSPARENT
                    };

                    Frame::new()
                        .fill(row_bg)
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            ui.set_width((total_w - 28.0).max(200.0));
                            ui.horizontal(|ui| {
                                ui.allocate_ui_with_layout(Vec2::new(w_chk, 38.0), Layout::left_to_right(Align::Center), |ui| {
                                    if ui.checkbox(&mut is_sel, "").changed() {
                                        if is_sel {
                                            self.selected_tx_ids.insert(tx.id.clone());
                                        } else {
                                            self.selected_tx_ids.remove(&tx.id);
                                        }
                                    }
                                });
                                ui.allocate_ui_with_layout(Vec2::new(w_date, 38.0), Layout::left_to_right(Align::Center), |ui| {
                                    ui.set_min_width(w_date);
                                    ui.label(RichText::new(&tx.date).color(p.ink_muted));
                                });
                                ui.allocate_ui_with_layout(Vec2::new(w_desc, 38.0), Layout::left_to_right(Align::Center), |ui| {
                                    ui.set_min_width(w_desc);
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.horizontal(|ui| {
                                            ui.label(RichText::new(disp_desc).strong().color(p.ink));
                                            if tx.is_recurring {
                                                Frame::new()
                                                    .fill(p.accent_soft)
                                                    .corner_radius(CornerRadius::same(6))
                                                    .inner_margin(Margin::symmetric(7, 2))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new(tr(lang, "tag_recurring"))
                                                                .size(11.0)
                                                                .strong()
                                                                .color(p.accent),
                                                        );
                                                    });
                                            }
                                            if tx.splits.len() >= 2 {
                                                Frame::new()
                                                    .fill(p.warn_bg)
                                                    .corner_radius(CornerRadius::same(6))
                                                    .inner_margin(Margin::symmetric(7, 2))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new(tr(lang, "tag_split"))
                                                                .size(11.0)
                                                                .strong()
                                                                .color(p.warn),
                                                        );
                                                    });
                                            }
                                            if tx.user_share_pct < 99.9 {
                                                Frame::new()
                                                    .fill(p.surface_soft)
                                                    .corner_radius(CornerRadius::same(6))
                                                    .inner_margin(Margin::symmetric(7, 2))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} {:.0}%",
                                                                tr(lang, "tag_shared"),
                                                                tx.user_share_pct
                                                            ))
                                                            .size(11.0)
                                                            .color(p.ink_muted),
                                                        );
                                                    });
                                            }
                                        });
                                        if !tx.note.is_empty() {
                                            ui.label(
                                                RichText::new(&tx.note).size(12.0).color(p.ink_muted),
                                            );
                                        }
                                    });
                                });
                                ui.allocate_ui_with_layout(Vec2::new(w_cat, 38.0), Layout::left_to_right(Align::Center), |ui| {
                                    ui.set_min_width(w_cat);
                                    color_dot(ui, cat_col);
                                    ui.label(RichText::new(&cat_name).color(p.ink));
                                });
                                ui.allocate_ui_with_layout(Vec2::new(w_amt, 38.0), Layout::right_to_left(Align::Center), |ui| {
                                    ui.set_min_width(w_amt);
                                    ui.label(
                                        RichText::new(format!(
                                            "{}{}",
                                            if is_inc { "+" } else { "" },
                                            fmt_kr_exact(tx.amount, &self.project.currency)
                                        ))
                                        .strong()
                                        .color(if is_inc { p.income } else { p.expense }),
                                    );
                                });
                                ui.allocate_ui_with_layout(Vec2::new(w_act, 38.0), Layout::right_to_left(Align::Center), |ui| {
                                    ui.set_min_width(w_act);
                                    if secondary_button(ui, p, tr(lang, "btn_edit")).clicked() {
                                        edit_target = Some(tx.clone());
                                    }
                                });
                            });
                        });
                }
            }
        });

        if let Some(tx) = edit_target {
            self.open_edit_tx_modal(&tx);
        }
    }

    // =========================================================================
    // NEW TAB: SPARMÅL / SAVINGS GOALS
    // =========================================================================
    fn render_goals(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let lang = self.lang();
        let mut edit_goal: Option<SavingsGoal> = None;
        let mut deposit_action: Option<(String, f64)> = None;
        let mut delete_id: Option<String> = None;

        let total_saved: f64 = self.project.savings_goals.iter().map(|g| g.saved_amount).sum();
        let total_target: f64 = self.project.savings_goals.iter().map(|g| g.target_amount).sum();

        self.card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "nav_goals"))
                            .size(18.0)
                            .strong()
                            .color(p.ink),
                    );
                    let pct_all = if total_target > 0.0 {
                        (total_saved / total_target * 100.0).min(100.0)
                    } else {
                        0.0
                    };
                    ui.label(
                        RichText::new(format!(
                            "{} / {} ({:.0}%)",
                            fmt_kr(total_saved, &self.project.currency),
                            fmt_kr(total_target, &self.project.currency),
                            pct_all
                        ))
                        .size(13.5)
                        .color(p.ink_muted),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, p, tr(lang, "btn_new_entry")).clicked() {
                        self.open_new_goal_modal();
                    }
                });
            });
        });

        ui.add_space(16.0);

        if self.project.savings_goals.is_empty() {
            self.card_frame().show(ui, |ui| {
                ui.label(RichText::new("—").color(p.ink_muted));
            });
        } else {
            let goals = self.project.savings_goals.clone();
            let cur = self.project.currency.clone();

            for g in goals {
                let col = parse_hex_color(&g.color);
                let gname = localize_demo_goal(lang, &g.id, &g.name);
                let pct = if g.target_amount > 0.0 {
                    (g.saved_amount / g.target_amount).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                let remaining = (g.target_amount - g.saved_amount).max(0.0);
                let eta_txt = if remaining <= 0.01 {
                    "✓ 100%".to_string()
                } else if g.monthly_contribution > 0.0 {
                    let months = (remaining / g.monthly_contribution).ceil() as usize;
                    format!(
                        "~{} {} ({} {})",
                        months,
                        tr(lang, "per_mo").trim_start_matches("/ "),
                        fmt_kr(g.monthly_contribution, &cur),
                        tr(lang, "per_mo")
                    )
                } else {
                    "—".to_string()
                };

                self.card_frame().show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        color_dot(ui, col);
                        ui.label(RichText::new(gname).size(16.5).strong().color(p.ink));
                        if !g.target_date.is_empty() {
                            ui.label(
                                RichText::new(format!("  •  {}", g.target_date))
                                    .size(12.5)
                                    .color(p.ink_muted),
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{:.0} %", pct * 100.0))
                                    .size(16.5)
                                    .strong()
                                    .color(col),
                            );
                        });
                    });

                    ui.add_space(8.0);
                    draw_progress_bar(ui, p, pct as f32, col);
                    ui.add_space(10.0);

                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} / {}  ({} {})",
                                fmt_kr(g.saved_amount, &cur),
                                fmt_kr(g.target_amount, &cur),
                                fmt_kr(remaining, &cur),
                                tr(lang, "left")
                            ))
                            .strong()
                            .color(p.ink),
                        );
                        ui.label(RichText::new(format!("  •  {}", eta_txt)).color(p.ink_muted));

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if danger_button(ui, p, tr(lang, "btn_delete")).clicked() {
                                delete_id = Some(g.id.clone());
                            }
                            if secondary_button(ui, p, tr(lang, "btn_edit")).clicked() {
                                edit_goal = Some(g.clone());
                            }
                            if primary_button(ui, p, &format!("+ {}", fmt_kr(500.0, &cur)))
                                .clicked()
                            {
                                deposit_action = Some((g.id.clone(), 500.0));
                            }
                        });
                    });
                });
                ui.add_space(12.0);
            }
        }

        if let Some((gid, delta)) = deposit_action {
            if let Some(g) = self.project.savings_goals.iter_mut().find(|x| x.id == gid) {
                g.saved_amount = round2(g.saved_amount + delta);
                let name = g.name.clone();
                self.refresh_and_save();
                self.set_status(
                    format!("+{} -> {}", fmt_kr(delta, &self.project.currency), name),
                    false,
                );
            }
        }
        if let Some(gid) = delete_id {
            self.project.savings_goals.retain(|g| g.id != gid);
            self.refresh_and_save();
        }
        if let Some(g) = edit_goal {
            self.open_edit_goal_modal(&g);
        }
    }

    fn render_categories(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let lang = self.lang();
        let mut changed = false;
        let mut delete_id: Option<String> = None;

        self.card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "nav_categories"))
                            .size(17.5)
                            .strong()
                            .color(p.ink),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if primary_button(ui, p, tr(lang, "btn_new_entry")).clicked() {
                        self.new_cat_modal = Some(NewCatModalState {
                            name: String::new(),
                            kind: "expense".to_string(),
                            budget_str: "1000".to_string(),
                            color: [24, 106, 82],
                        });
                    }
                });
            });

            ui.add_space(14.0);

            let can_delete = self.project.categories.len() > 1;
            let total_w = ui.available_width();
            let w_color = 52.0;
            let kind_w = 150.0;
            let budget_w = 150.0;
            let w_act = 96.0;
            let name_w = (total_w - w_color - kind_w - budget_w - w_act - 72.0).max(200.0);
            let cur_suffix = format!(" {}", self.project.currency);

            Frame::new()
                .fill(p.surface_soft)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.set_width((total_w - 28.0).max(200.0));
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(Vec2::new(w_color, 18.0), Layout::left_to_right(Align::Center), |ui| {
                            ui.label(RichText::new(tr(lang, "col_color")).strong().color(p.ink_muted));
                        });
                        ui.allocate_ui_with_layout(Vec2::new(name_w, 18.0), Layout::left_to_right(Align::Center), |ui| {
                            ui.label(RichText::new(tr(lang, "col_name")).strong().color(p.ink_muted));
                        });
                        ui.allocate_ui_with_layout(Vec2::new(kind_w, 18.0), Layout::left_to_right(Align::Center), |ui| {
                            ui.label(RichText::new(tr(lang, "col_type")).strong().color(p.ink_muted));
                        });
                        ui.allocate_ui_with_layout(Vec2::new(budget_w, 18.0), Layout::left_to_right(Align::Center), |ui| {
                            ui.label(RichText::new(tr(lang, "col_budget_mo")).strong().color(p.ink_muted));
                        });
                        ui.allocate_ui_with_layout(Vec2::new(w_act, 18.0), Layout::right_to_left(Align::Center), |ui| {
                            ui.label("");
                        });
                    });
                });

            ui.add_space(4.0);

            for (idx, cat) in self.project.categories.iter_mut().enumerate() {
                let row_bg = if idx % 2 == 1 {
                    p.surface_soft
                } else {
                    Color32::TRANSPARENT
                };
                // Keep built-in category names localized when untouched
                let mut disp_name = localize_category_name(lang, &cat.id, &cat.name).to_string();
                let was_localized = disp_name != cat.name;

                Frame::new()
                    .fill(row_bg)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(14, 6))
                    .show(ui, |ui| {
                        ui.set_width((total_w - 28.0).max(200.0));
                        ui.horizontal(|ui| {
                            ui.allocate_ui_with_layout(Vec2::new(w_color, ui_kit::INPUT_HEIGHT), Layout::left_to_right(Align::Center), |ui| {
                                let c32 = parse_hex_color(&cat.color);
                                let mut rgb = [c32.r(), c32.g(), c32.b()];
                                if ui.color_edit_button_srgb(&mut rgb).changed() {
                                    cat.color = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
                                    changed = true;
                                }
                            });

                            if styled_text_input(
                                ui,
                                p,
                                &format!("cat_name_{}", cat.id),
                                &mut disp_name,
                                tr(lang, "col_name"),
                                name_w,
                            )
                            .changed()
                            {
                                cat.name = disp_name.clone();
                                changed = true;
                            } else if !was_localized {
                                cat.name = disp_name;
                            }

                            let kind_label = localize_kind(lang, &cat.kind);
                            styled_combo(
                                ui,
                                p,
                                format!("cat_kind_{}", cat.id),
                                kind_label,
                                kind_w,
                                |ui| {
                                    if ui
                                        .selectable_value(
                                            &mut cat.kind,
                                            "expense".into(),
                                            localize_kind(lang, "expense"),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    if ui
                                        .selectable_value(
                                            &mut cat.kind,
                                            "income".into(),
                                            localize_kind(lang, "income"),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    if ui
                                        .selectable_value(
                                            &mut cat.kind,
                                            "savings".into(),
                                            localize_kind(lang, "savings"),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                },
                            );

                            if styled_budget_input(
                                ui,
                                p,
                                &mut cat.monthly_budget,
                                &cur_suffix,
                                budget_w,
                            )
                            .changed()
                            {
                                changed = true;
                            }

                            ui.allocate_ui_with_layout(Vec2::new(w_act, ui_kit::INPUT_HEIGHT), Layout::right_to_left(Align::Center), |ui| {
                                if can_delete && danger_button(ui, p, tr(lang, "btn_delete")).clicked() {
                                    delete_id = Some(cat.id.clone());
                                }
                            });
                        });
                    });
            }
        });

        if let Some(id) = delete_id {
            self.project.categories.retain(|c| c.id != id);
            let fallback = self
                .project
                .categories
                .iter()
                .find(|c| c.id == "cat_ovrigt")
                .or_else(|| self.project.categories.first())
                .map(|c| c.id.clone())
                .unwrap_or_default();
            for tx in &mut self.project.transactions {
                if tx.category_id == id {
                    tx.category_id = fallback.clone();
                }
            }
            for rule in &mut self.project.recurring_rules {
                if rule.category_id == id {
                    rule.category_id = fallback.clone();
                }
            }
            self.refresh_and_save();
        } else if changed {
            self.refresh_and_save();
        }
    }

    fn render_tx_modal(&mut self, ctx: &egui::Context) {
        let Some(mut modal) = self.tx_modal.clone() else {
            return;
        };
        let p = self.palette();
        let lang = self.lang();
        let mut close = false;
        let mut save = false;
        let mut delete = false;

        let title = if modal.editing_id.is_some() {
            tr(lang, "btn_edit")
        } else {
            tr(lang, "btn_new_entry")
        };

        let modal_w = 500.0;
        let full_w = modal_w;
        let half_w = (full_w - COL_GAP) / 2.0;
        let categories = self.project.categories.clone();
        let cat_name = self.category_display(&modal.category_id).0;
        let cat2_name = self.category_display(&modal.split_cat2).0;
        let amount_label = format!("{} ({})", tr(lang, "col_amount"), self.project.currency);

        let dismissed = modal_shell(ctx, p, "tx_modal", title, modal_w, |ui| {
            field_label(ui, p, tr(lang, "col_desc"));
            styled_text_input(
                ui,
                p,
                "modal_tx_desc",
                &mut modal.description,
                tr(lang, "col_desc"),
                full_w,
            );
            ui.add_space(FIELD_GAP);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = COL_GAP;
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    field_label(ui, p, tr(lang, "col_date"));
                    styled_text_input(
                        ui,
                        p,
                        "modal_tx_date",
                        &mut modal.date,
                        "2026-12-23",
                        half_w,
                    );
                });
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    field_label(ui, p, &amount_label);
                    styled_text_input(
                        ui,
                        p,
                        "modal_tx_amount",
                        &mut modal.amount_str,
                        "450",
                        half_w,
                    );
                });
            });
            ui.add_space(FIELD_GAP);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = COL_GAP;
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    field_label(ui, p, tr(lang, "col_type"));
                    segmented_type_toggle(
                        ui,
                        p,
                        &mut modal.is_income,
                        tr(lang, "expense_opt"),
                        tr(lang, "income_opt"),
                        half_w,
                    );
                });
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    field_label(ui, p, tr(lang, "col_category"));
                    styled_combo(ui, p, "modal_tx_cat", &cat_name, half_w, |ui| {
                        for c in &categories {
                            let cname = localize_category_name(lang, &c.id, &c.name);
                            ui.selectable_value(&mut modal.category_id, c.id.clone(), cname);
                        }
                    });
                });
            });
            ui.add_space(FIELD_GAP);

            // Split transaction across 2 categories + Shared household %
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(
                    &mut modal.use_split,
                    RichText::new(tr(lang, "tag_split")).size(13.5),
                );
                ui.add_space(14.0);
                let mut is_shared_50 = modal.user_share_pct < 99.0;
                if ui
                    .checkbox(
                        &mut is_shared_50,
                        RichText::new(format!("{} (50/50)", tr(lang, "tag_shared"))).size(13.5),
                    )
                    .changed()
                {
                    modal.user_share_pct = if is_shared_50 { 50.0 } else { 100.0 };
                }
            });

            if modal.use_split {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = COL_GAP;
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        field_label(ui, p, &format!("{} #2", tr(lang, "col_category")));
                        styled_combo(ui, p, "modal_tx_cat2", &cat2_name, half_w, |ui| {
                            for c in &categories {
                                let cname = localize_category_name(lang, &c.id, &c.name);
                                ui.selectable_value(&mut modal.split_cat2, c.id.clone(), cname);
                            }
                        });
                    });
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        field_label(ui, p, &format!("{} #2", tr(lang, "col_amount")));
                        styled_text_input(
                            ui,
                            p,
                            "modal_tx_amt2",
                            &mut modal.split_amt2_str,
                            "150",
                            half_w,
                        );
                    });
                });
            }
            ui.add_space(FIELD_GAP);

            styled_text_input(
                ui,
                p,
                "modal_tx_note",
                &mut modal.note,
                "Note...",
                full_w,
            );
            ui.add_space(10.0);

            ui.checkbox(
                &mut modal.is_recurring,
                RichText::new(tr(lang, "tag_recurring")).size(14.0),
            );
            if modal.editing_id.is_some() {
                ui.add_space(4.0);
                ui.checkbox(
                    &mut modal.apply_to_similar,
                    RichText::new("Apply to all similar transactions").size(13.5),
                );
            }

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(14.0);

            ui.horizontal(|ui| {
                if modal.editing_id.is_some()
                    && danger_button(ui, p, tr(lang, "btn_delete")).clicked()
                {
                    delete = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if primary_button(ui, p, tr(lang, "btn_save")).clicked() {
                        save = true;
                    }
                    if secondary_button(ui, p, tr(lang, "btn_cancel")).clicked() {
                        close = true;
                    }
                });
            });
        });

        if dismissed {
            close = true;
        }

        if delete {
            if let Some(id) = modal.editing_id {
                self.project.transactions.retain(|t| t.id != id);
                self.refresh_and_save();
            }
            self.tx_modal = None;
        } else if save {
            let parsed_amt = modal
                .amount_str
                .trim()
                .replace(' ', "")
                .replace(',', ".")
                .parse::<f64>();
            match parsed_amt {
                Ok(v) if v.is_finite() && v > 0.0 && !modal.description.trim().is_empty() => {
                    let signed = if modal.is_income { v } else { -v };
                    let desc = modal.description.trim().to_string();
                    let splits = if modal.use_split {
                        let a2 = modal
                            .split_amt2_str
                            .trim()
                            .replace(' ', "")
                            .replace(',', ".")
                            .parse::<f64>()
                            .unwrap_or(0.0)
                            .clamp(0.0, v);
                        if a2 > 0.01 && a2 < v {
                            vec![
                                SplitPart {
                                    category_id: modal.category_id.clone(),
                                    amount: round2(v - a2),
                                },
                                SplitPart {
                                    category_id: modal.split_cat2.clone(),
                                    amount: round2(a2),
                                },
                            ]
                        } else {
                            Vec::new()
                        }
                    } else {
                        Vec::new()
                    };

                    if let Some(edit_id) = modal.editing_id.clone() {
                        let target_norm = self
                            .project
                            .transactions
                            .iter()
                            .find(|t| t.id == edit_id)
                            .map(|t| normalize_match_key(&t.original_description))
                            .unwrap_or_default();

                        for tx in &mut self.project.transactions {
                            if tx.id == edit_id {
                                tx.date = modal.date.trim().to_string();
                                tx.description = desc.clone();
                                tx.sample_key = None;
                                tx.amount = round2(signed);
                                tx.category_id = modal.category_id.clone();
                                tx.note = modal.note.trim().to_string();
                                tx.is_recurring = modal.is_recurring;
                                tx.splits = splits.clone();
                                tx.user_share_pct = modal.user_share_pct;
                            } else if modal.apply_to_similar
                                && !target_norm.is_empty()
                                && normalize_match_key(&tx.original_description) == target_norm
                            {
                                tx.description = desc.clone();
                                tx.sample_key = None;
                                tx.category_id = modal.category_id.clone();
                            }
                        }
                    } else {
                        self.project.transactions.push(Transaction {
                            id: Uuid::new_v4().to_string(),
                            date: modal.date.trim().to_string(),
                            description: desc.clone(),
                            original_description: desc,
                            amount: round2(signed),
                            category_id: modal.category_id.clone(),
                            note: modal.note.trim().to_string(),
                            is_recurring: modal.is_recurring,
                            source_file: "Manual".to_string(),
                            splits,
                            user_share_pct: modal.user_share_pct,
                            sample_key: None,
                        });
                    }
                    self.refresh_and_save();
                    self.tx_modal = None;
                }
                _ => {
                    self.set_status("Invalid name or amount.", true);
                    self.tx_modal = Some(modal);
                }
            }
        } else if close {
            self.tx_modal = None;
        } else {
            self.tx_modal = Some(modal);
        }
    }

    fn render_new_cat_modal(&mut self, ctx: &egui::Context) {
        let Some(mut modal) = self.new_cat_modal.take() else {
            return;
        };
        let p = self.palette();
        let lang = self.lang();
        let mut close = false;
        let mut create = false;

        let modal_w = 440.0;
        let half_w = (modal_w - COL_GAP) / 2.0;

        let dismissed = modal_shell(
            ctx,
            p,
            "new_cat_modal",
            tr(lang, "nav_categories"),
            modal_w,
            |ui| {
                field_label(ui, p, tr(lang, "col_name"));
                styled_text_input(
                    ui,
                    p,
                    "new_cat_name",
                    &mut modal.name,
                    tr(lang, "col_name"),
                    modal_w,
                );
                ui.add_space(FIELD_GAP);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = COL_GAP;
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        field_label(ui, p, tr(lang, "col_type"));
                        let kind_txt = localize_kind(lang, &modal.kind);
                        styled_combo(ui, p, "new_cat_kind", kind_txt, half_w, |ui| {
                            ui.selectable_value(
                                &mut modal.kind,
                                "expense".into(),
                                localize_kind(lang, "expense"),
                            );
                            ui.selectable_value(
                                &mut modal.kind,
                                "income".into(),
                                localize_kind(lang, "income"),
                            );
                            ui.selectable_value(
                                &mut modal.kind,
                                "savings".into(),
                                localize_kind(lang, "savings"),
                            );
                        });
                    });
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        field_label(ui, p, tr(lang, "col_budget_mo"));
                        styled_text_input(
                            ui,
                            p,
                            "new_cat_budget",
                            &mut modal.budget_str,
                            "1000",
                            half_w,
                        );
                    });
                });
                ui.add_space(FIELD_GAP);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "col_color"))
                            .size(13.5)
                            .strong()
                            .color(p.ink_muted),
                    );
                    ui.add_space(6.0);
                    ui.color_edit_button_srgb(&mut modal.color);
                });

                ui.add_space(18.0);
                ui.separator();
                ui.add_space(16.0);

                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        if primary_button(ui, p, tr(lang, "btn_save")).clicked() {
                            create = true;
                        }
                        if secondary_button(ui, p, tr(lang, "btn_cancel")).clicked() {
                            close = true;
                        }
                    });
                });
            },
        );

        if dismissed {
            close = true;
        }

        if create {
            let name = modal.name.trim().to_string();
            if name.is_empty() {
                self.new_cat_modal = Some(modal);
            } else {
                let budget = modal
                    .budget_str
                    .trim()
                    .replace(' ', "")
                    .replace(',', ".")
                    .parse::<f64>()
                    .unwrap_or(0.0)
                    .max(0.0);
                let hex = format!(
                    "#{:02X}{:02X}{:02X}",
                    modal.color[0], modal.color[1], modal.color[2]
                );
                self.project.categories.push(Category {
                    id: format!("cat_{}", &Uuid::new_v4().to_string()[..8]),
                    name,
                    color: hex,
                    kind: modal.kind,
                    monthly_budget: round2(budget),
                });
                self.refresh_and_save();
            }
        } else if !close {
            self.new_cat_modal = Some(modal);
        }
    }

    fn render_goal_modal(&mut self, ctx: &egui::Context) {
        let Some(mut modal) = self.goal_modal.take() else {
            return;
        };
        let p = self.palette();
        let lang = self.lang();
        let mut close = false;
        let mut save = false;

        let title = tr(lang, "nav_goals");
        let modal_w = 460.0;
        let half_w = (modal_w - COL_GAP) / 2.0;

        let dismissed = modal_shell(ctx, p, "goal_modal", title, modal_w, |ui| {
            field_label(ui, p, tr(lang, "col_name"));
            styled_text_input(ui, p, "goal_name", &mut modal.name, tr(lang, "col_name"), modal_w);
            ui.add_space(FIELD_GAP);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = COL_GAP;
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    field_label(ui, p, &format!("{} ({})", tr(lang, "col_amount"), self.project.currency));
                    styled_text_input(ui, p, "goal_target", &mut modal.target_str, "50000", half_w);
                });
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    field_label(ui, p, &format!("{} ({})", tr(lang, "savings"), self.project.currency));
                    styled_text_input(ui, p, "goal_saved", &mut modal.saved_str, "0", half_w);
                });
            });
            ui.add_space(FIELD_GAP);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = COL_GAP;
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    field_label(ui, p, &format!("{} {}", tr(lang, "savings"), tr(lang, "per_mo")));
                    styled_text_input(ui, p, "goal_monthly", &mut modal.monthly_str, "1500", half_w);
                });
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    field_label(ui, p, tr(lang, "col_date"));
                    styled_text_input(ui, p, "goal_date", &mut modal.target_date, "2027-12-01", half_w);
                });
            });
            ui.add_space(FIELD_GAP);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tr(lang, "col_color"))
                        .size(13.5)
                        .strong()
                        .color(p.ink_muted),
                );
                ui.add_space(6.0);
                ui.color_edit_button_srgb(&mut modal.color);
            });

            ui.add_space(18.0);
            ui.separator();
            ui.add_space(16.0);

            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    if primary_button(ui, p, tr(lang, "btn_save")).clicked() {
                        save = true;
                    }
                    if secondary_button(ui, p, tr(lang, "btn_cancel")).clicked() {
                        close = true;
                    }
                });
            });
        });

        if dismissed {
            close = true;
        }

        if save {
            let name = modal.name.trim().to_string();
            let target = modal
                .target_str
                .trim()
                .replace(' ', "")
                .replace(',', ".")
                .parse::<f64>()
                .unwrap_or(0.0);
            let saved = modal
                .saved_str
                .trim()
                .replace(' ', "")
                .replace(',', ".")
                .parse::<f64>()
                .unwrap_or(0.0)
                .max(0.0);
            let monthly = modal
                .monthly_str
                .trim()
                .replace(' ', "")
                .replace(',', ".")
                .parse::<f64>()
                .unwrap_or(0.0)
                .max(0.0);

            if name.is_empty() || target <= 0.0 {
                self.goal_modal = Some(modal);
            } else {
                let hex = format!(
                    "#{:02X}{:02X}{:02X}",
                    modal.color[0], modal.color[1], modal.color[2]
                );
                if let Some(eid) = modal.editing_id {
                    if let Some(g) = self.project.savings_goals.iter_mut().find(|x| x.id == eid) {
                        g.name = name;
                        g.target_amount = round2(target);
                        g.saved_amount = round2(saved);
                        g.monthly_contribution = round2(monthly);
                        g.target_date = modal.target_date.trim().to_string();
                        g.color = hex;
                    }
                } else {
                    self.project.savings_goals.push(SavingsGoal {
                        id: format!("goal_{}", &Uuid::new_v4().to_string()[..8]),
                        name,
                        target_amount: round2(target),
                        saved_amount: round2(saved),
                        monthly_contribution: round2(monthly),
                        target_date: modal.target_date.trim().to_string(),
                        color: hex,
                    });
                }
                self.refresh_and_save();
            }
        } else if !close {
            self.goal_modal = Some(modal);
        }
    }

    fn render_reset_confirm(&mut self, ctx: &egui::Context) {
        if !self.confirm_reset {
            return;
        }
        let p = self.palette();
        let lang = self.lang();
        let mut confirmed = false;
        let mut canceled = false;

        let dismissed = modal_shell(
            ctx,
            p,
            "reset_confirm_modal",
            tr(lang, "btn_clear_all"),
            420.0,
            |ui| {
                ui.label(
                    RichText::new(tr(lang, "settings_privacy_note"))
                        .size(14.0)
                        .color(p.ink),
                );
                ui.add_space(18.0);
                ui.separator();
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let yes = egui::Button::new(
                            RichText::new(tr(lang, "btn_delete"))
                                .size(14.0)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(p.expense)
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(ui_kit::CONTROL_RADIUS))
                        .min_size(Vec2::new(104.0, ui_kit::BUTTON_HEIGHT));
                        if ui.add(yes).clicked() {
                            confirmed = true;
                        }
                        if secondary_button(ui, p, tr(lang, "btn_cancel")).clicked() {
                            canceled = true;
                        }
                    });
                });
            },
        );

        if confirmed {
            self.project.transactions.clear();
            self.project.recurring_rules.clear();
            self.project.dismissed_recurring_keys.clear();
            self.overview_month.clear();
            self.suggestion_drafts.clear();
            self.refresh_and_save();
            self.confirm_reset = false;
            self.active_tab = Tab::Overview;
        } else if canceled || dismissed {
            self.confirm_reset = false;
        }
    }
}

// ============================================================================
// Vector Drawing & Formatting Helpers
// ============================================================================
fn draw_logo_mark(ui: &mut egui::Ui, accent: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(40.0, 40.0), egui::Sense::hover());
    let pt = ui.painter();
    pt.rect_filled(rect, CornerRadius::same(11), accent);
    // Subtle inner highlight border
    pt.rect_stroke(
        rect,
        CornerRadius::same(11),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 42)),
        StrokeKind::Inside,
    );
    // Crisp "L" ledger baseline + ascending balance line + mint accent node
    let l_x = rect.left() + 11.0;
    let top_y = rect.top() + 10.0;
    let bot_y = rect.bottom() - 10.0;
    let right_x = rect.right() - 10.0;

    let white_st = Stroke::new(2.6_f32, Color32::from_rgb(246, 250, 248));
    // Vertical spine of L
    pt.line_segment([Pos2::new(l_x, top_y), Pos2::new(l_x, bot_y)], white_st);
    // Horizontal baseline of L
    pt.line_segment([Pos2::new(l_x, bot_y), Pos2::new(right_x, bot_y)], white_st);
    // Ascending ledger trend line
    let mint = Color32::from_rgb(108, 224, 178);
    let p_a = Pos2::new(l_x + 4.5, bot_y - 5.5);
    let p_b = Pos2::new(l_x + 10.5, bot_y - 11.0);
    let p_c = Pos2::new(l_x + 14.5, bot_y - 8.0);
    let p_d = Pos2::new(right_x - 0.5, top_y + 2.0);
    pt.add(Shape::line(vec![p_a, p_b, p_c, p_d], Stroke::new(2.4_f32, mint)));
    pt.circle_filled(p_d, 2.8, mint);
}

fn draw_nav_icon(painter: &egui::Painter, c: Pos2, icon: NavIcon, color: Color32) {
    let st = Stroke::new(1.7_f32, color);
    match icon {
        NavIcon::Home => {
            let s = 5.5;
            for (dx, dy) in [(-4.0, -4.0), (4.0, -4.0), (-4.0, 4.0), (4.0, 4.0)] {
                painter.rect_stroke(
                    Rect::from_center_size(Pos2::new(c.x + dx, c.y + dy), Vec2::splat(s)),
                    CornerRadius::same(1),
                    st,
                    StrokeKind::Inside,
                );
            }
        }
        NavIcon::Repeat => {
            painter.circle_stroke(c, 6.5, st);
            painter.circle_filled(Pos2::new(c.x + 6.5, c.y), 2.2, color);
        }
        NavIcon::List => {
            for dy in [-4.5, 0.0, 4.5] {
                painter.line_segment(
                    [Pos2::new(c.x - 6.5, c.y + dy), Pos2::new(c.x + 6.5, c.y + dy)],
                    st,
                );
            }
        }
        NavIcon::Target => {
            painter.circle_stroke(c, 6.8, st);
            painter.circle_stroke(c, 3.2, st);
            painter.circle_filled(c, 1.3, color);
        }
        NavIcon::Chart => {
            painter.line_segment(
                [Pos2::new(c.x - 6.0, c.y + 5.0), Pos2::new(c.x - 1.5, c.y - 1.0)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - 1.5, c.y - 1.0), Pos2::new(c.x + 2.0, c.y + 2.0)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x + 2.0, c.y + 2.0), Pos2::new(c.x + 6.5, c.y - 5.0)],
                st,
            );
        }
        NavIcon::Tags => {
            painter.rect_stroke(
                Rect::from_center_size(c, Vec2::new(13.0, 10.0)),
                CornerRadius::same(3),
                st,
                StrokeKind::Inside,
            );
            painter.circle_filled(Pos2::new(c.x - 3.0, c.y), 1.6, color);
        }
        NavIcon::Gear => {
            // Crisp 8-tooth cogwheel icon
            let outer_r = 7.3_f32;
            let ring_r = 4.9_f32;
            let inner_r = 2.1_f32;
            for i in 0..8 {
                let a = (i as f32) * (TAU / 8.0);
                let p0 = Pos2::new(c.x + ring_r * a.cos(), c.y + ring_r * a.sin());
                let p1 = Pos2::new(c.x + outer_r * a.cos(), c.y + outer_r * a.sin());
                painter.line_segment([p0, p1], Stroke::new(2.0_f32, color));
            }
            painter.circle_stroke(c, ring_r, Stroke::new(1.8_f32, color));
            painter.circle_stroke(c, inner_r, Stroke::new(1.4_f32, color));
        }
    }
}

fn feature_card(ui: &mut egui::Ui, p: Palette, title: &str, body: &str, accent: Color32) {
    let id = ui.make_persistent_id(format!("feat_{}", title));
    let hovered = ui
        .ctx()
        .memory(|m| m.data.get_temp::<bool>(id).unwrap_or(false));
    let ht = ui.ctx().animate_bool_with_time(id.with("h"), hovered, 0.16);
    let border_col = lerp_color(p.border, accent, ht * 0.65);

    let resp = card_frame(p)
        .stroke(Stroke::new(1.0_f32 + 0.5 * ht, border_col))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.set_min_height(112.0);
            let bar_w = 34.0 + 14.0 * ht;
            let (bar, _) = ui.allocate_exact_size(Vec2::new(bar_w, 4.0), egui::Sense::hover());
            ui.painter().rect_filled(bar, CornerRadius::same(2), accent);
            ui.add_space(6.0);
            ui.label(RichText::new(title).size(15.5).strong().color(p.ink));
            ui.add_space(4.0);
            ui.label(RichText::new(body).size(13.0).color(p.ink_muted));
        })
        .response;
    ui.ctx()
        .memory_mut(|m| m.data.insert_temp(id, resp.hovered()));
}

pub(crate) fn kpi_card(
    ui: &mut egui::Ui,
    p: Palette,
    label: &str,
    value: &str,
    sub: &str,
    val_color: Color32,
) {
    let id = ui.make_persistent_id(format!("kpi_{}", label));
    let hovered = ui
        .ctx()
        .memory(|m| m.data.get_temp::<bool>(id).unwrap_or(false));
    let ht = ui.ctx().animate_bool_with_time(id.with("h"), hovered, 0.16);
    let border_col = lerp_color(p.border, val_color, ht * 0.55);

    let resp = card_frame(p)
        .stroke(Stroke::new(1.0_f32 + 0.4 * ht, border_col))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                color_dot(ui, val_color);
                ui.label(RichText::new(label).size(13.0).color(p.ink_muted));
            });
            ui.add_space(6.0);
            ui.label(RichText::new(value).size(22.0).strong().color(val_color));
            ui.add_space(2.0);
            ui.label(RichText::new(sub).size(12.5).color(p.ink_muted));
        })
        .response;
    ui.ctx()
        .memory_mut(|m| m.data.insert_temp(id, resp.hovered()));
}

fn draw_donut_chart(
    ui: &mut egui::Ui,
    p: Palette,
    slices: &[(Color32, f64)],
    center_label: &str,
    center_value: &str,
) {
    let size = 186.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    let painter = ui.painter();
    let center = rect.center();
    let r_outer = 84.0_f32;
    let r_inner = 54.0_f32;
    let r_mid = (r_outer + r_inner) * 0.5;
    let thickness = r_outer - r_inner;

    let total: f64 = slices.iter().map(|(_, v)| *v).sum::<f64>().max(1.0);
    let sweep_reveal = ui
        .ctx()
        .animate_value_with_time(egui::Id::new("donut_reveal"), 1.0_f32, 0.48);
    let mut start_angle = -TAU / 4.0;

    for (color, val) in slices {
        let frac = (*val / total) as f32;
        if frac <= 0.002 {
            continue;
        }
        let sweep = frac * TAU * sweep_reveal;
        let steps = ((sweep * 28.0).ceil() as usize).max(4);
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let a = start_angle + sweep * (i as f32 / steps as f32);
            pts.push(Pos2::new(
                center.x + r_mid * a.cos(),
                center.y + r_mid * a.sin(),
            ));
        }
        painter.add(Shape::line(pts, Stroke::new(thickness, *color)));
        start_angle += sweep;
    }

    painter.text(
        Pos2::new(center.x, center.y - 10.0),
        egui::Align2::CENTER_CENTER,
        center_label,
        FontId::proportional(11.5),
        p.ink_muted,
    );
    painter.text(
        Pos2::new(center.x, center.y + 9.0),
        egui::Align2::CENTER_CENTER,
        center_value,
        FontId::proportional(14.5),
        p.ink,
    );
}

pub(crate) fn color_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(11.0, 11.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.8, color);
}

pub(crate) fn draw_progress_bar(ui: &mut egui::Ui, p: Palette, fraction: f32, fill: Color32) {
    let desired = Vec2::new(ui.available_width(), 9.0);
    let (rect, _) = ui.allocate_exact_size(desired, egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(5), p.surface_soft);
    let anim_id = ui.make_persistent_id(format!(
        "pbar_{}_{}",
        rect.left().round() as i32,
        rect.top().round() as i32
    ));
    let clamped = ui
        .ctx()
        .animate_value_with_time(anim_id, fraction.clamp(0.0, 1.0), 0.36);
    if clamped > 0.005 {
        let mut fill_rect = rect;
        fill_rect.set_right(rect.left() + rect.width() * clamped);
        ui.painter()
            .rect_filled(fill_rect, CornerRadius::same(5), fill);
    }
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(5),
        Stroke::new(0.5_f32, p.border),
        StrokeKind::Inside,
    );
}

pub(crate) fn parse_hex_color(hex: &str) -> Color32 {
    let h = hex.trim_start_matches('#');
    if h.len() == 6 {
        let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(24);
        let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(106);
        let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(82);
        Color32::from_rgb(r, g, b)
    } else {
        Color32::from_rgb(24, 106, 82)
    }
}

pub(crate) fn fmt_kr(val: f64, currency: &str) -> String {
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
        format!("-{} {}", formatted, currency)
    } else {
        format!("{} {}", formatted, currency)
    }
}

fn fmt_kr_exact(val: f64, currency: &str) -> String {
    if (val - val.round()).abs() < 0.005 {
        return fmt_kr(val, currency);
    }
    let neg = val < 0.0;
    let abs = val.abs();
    let whole = abs.floor() as i64;
    let frac = ((abs - whole as f64) * 100.0).round() as i64;
    let digits = whole.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    let formatted: String = out.chars().rev().collect();
    if neg {
        format!("-{},{:02} {}", formatted, frac, currency)
    } else {
        format!("{},{:02} {}", formatted, frac, currency)
    }
}

fn safe_file_stem(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else if c == ' ' {
                '_'
            } else {
                match c {
                    'å' | 'ä' => 'a',
                    'ö' => 'o',
                    'Å' | 'Ä' => 'A',
                    'Ö' => 'O',
                    _ => '_',
                }
            }
        })
        .collect();
    let trimmed = clean.trim_matches('_');
    if trimmed.is_empty() {
        "Ledgerline".to_string()
    } else {
        trimmed.to_string()
    }
}
