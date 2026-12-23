use crate::app::{
    color_dot, draw_progress_bar, fmt_kr, kpi_card, KlarBudgetApp, APP_VERSION,
};
use crate::i18n::{
    localize_budget_mode, localize_category_name, localize_demo_account, localize_demo_goal, tr,
    Lang,
};
use crate::models::{round2, MerchantRule, NetWorthAccount};
use crate::storage;
use crate::ui_kit::{
    self, danger_button, field_label, primary_button, secondary_button, styled_budget_input,
    styled_combo, styled_text_input, COL_GAP,
};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, Ui, Vec2,
};
use uuid::Uuid;

impl KlarBudgetApp {
    // =========================================================================
    // TAB: FORECAST & NET WORTH (What-If Simulator + Upcoming Bills + Net Worth)
    // =========================================================================
    pub(crate) fn render_forecast_and_networth(&mut self, ui: &mut Ui) {
        let p = self.palette();
        let lang = self.lang();
        let cur = self.project.currency.clone();

        // 1. WHAT-IF SCENARIO SIMULATOR (Non-destructive!)
        self.card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "whatif_title"))
                            .size(18.0)
                            .strong()
                            .color(p.ink),
                    );
                    ui.label(
                        RichText::new(tr(lang, "whatif_sub"))
                            .size(13.5)
                            .color(p.ink_muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(
                        ui,
                        p,
                        match lang {
                            Lang::Sv => "Återställ",
                            Lang::Es => "Reiniciar",
                            Lang::De => "Zurücksetzen",
                            Lang::Fr => "Réinitialiser",
                            Lang::En => "Reset",
                        },
                    )
                    .clicked()
                    {
                        self.whatif_income_delta = 0.0;
                        self.whatif_expense_delta = 0.0;
                        self.whatif_extra_savings = 0.0;
                    }
                });
            });

            ui.add_space(14.0);

            let base_monthly_net = self.summary.avg_monthly_net;
            let sim_monthly_net =
                base_monthly_net + self.whatif_income_delta - self.whatif_expense_delta;
            let sim_12m = sim_monthly_net * 12.0;
            let sim_5y = sim_monthly_net * 60.0;
            let delta_12m = (sim_monthly_net - base_monthly_net) * 12.0;

            ui.columns(3, |cols| {
                cols[0].vertical(|ui| {
                    field_label(
                        ui,
                        p,
                        match lang {
                            Lang::Sv => "Inkomstförändring / mån",
                            Lang::Es => "Cambio de ingresos / mes",
                            Lang::De => "Einkommensänderung / Mon.",
                            Lang::Fr => "Variation de revenus / mois",
                            Lang::En => "Monthly income change",
                        },
                    );
                    ui.add(
                        egui::Slider::new(&mut self.whatif_income_delta, -15000.0..=15000.0)
                            .step_by(250.0)
                            .suffix(format!(" {}", cur)),
                    );
                });
                cols[1].vertical(|ui| {
                    field_label(
                        ui,
                        p,
                        match lang {
                            Lang::Sv => "Utgiftsförändring / mån (t.ex. hyra)",
                            Lang::Es => "Cambio de gastos / mes (ej. alquiler)",
                            Lang::De => "Ausgabenänderung / Mon. (z. B. Miete)",
                            Lang::Fr => "Variation de dépenses / mois (ex. loyer)",
                            Lang::En => "Monthly expense change (e.g. rent)",
                        },
                    );
                    ui.add(
                        egui::Slider::new(&mut self.whatif_expense_delta, -10000.0..=10000.0)
                            .step_by(250.0)
                            .suffix(format!(" {}", cur)),
                    );
                });
                cols[2].vertical(|ui| {
                    field_label(
                        ui,
                        p,
                        match lang {
                            Lang::Sv => "Extra månadsspar mot mål",
                            Lang::Es => "Ahorro extra mensual",
                            Lang::De => "Extra Sparrate / Mon.",
                            Lang::Fr => "Épargne mensuelle en plus",
                            Lang::En => "Extra monthly goal savings",
                        },
                    );
                    ui.add(
                        egui::Slider::new(&mut self.whatif_extra_savings, 0.0..=10000.0)
                            .step_by(250.0)
                            .suffix(format!(" {}", cur)),
                    );
                });
            });

            ui.add_space(14.0);

            ui.columns(3, |cols| {
                let col_net = if sim_monthly_net >= 0.0 {
                    p.income
                } else {
                    p.expense
                };
                kpi_card(
                    &mut cols[0],
                    p,
                    match lang {
                        Lang::Sv => "Simulerat netto / mån",
                        Lang::Es => "Saldo mensual simulado",
                        Lang::De => "Simuliertes Netto / Mon.",
                        Lang::Fr => "Solde mensuel simulé",
                        Lang::En => "Simulated monthly net",
                    },
                    &self.fmt_money(sim_monthly_net),
                    &format!(
                        "{}: {}",
                        match lang {
                            Lang::Sv => "Nuvarande",
                            Lang::Es => "Actual",
                            Lang::De => "Aktuell",
                            Lang::Fr => "Actuel",
                            Lang::En => "Baseline",
                        },
                        self.fmt_money(base_monthly_net)
                    ),
                    col_net,
                );
                kpi_card(
                    &mut cols[1],
                    p,
                    match lang {
                        Lang::Sv => "12-månadersprognos",
                        Lang::Es => "Proyección a 12 meses",
                        Lang::De => "12-Monats-Prognose",
                        Lang::Fr => "Projection sur 12 mois",
                        Lang::En => "12-Month Projection",
                    },
                    &self.fmt_money(sim_12m),
                    &format!(
                        "{}{}",
                        if delta_12m >= 0.0 { "+" } else { "" },
                        self.fmt_money(delta_12m)
                    ),
                    if sim_12m >= 0.0 { p.income } else { p.warn },
                );
                kpi_card(
                    &mut cols[2],
                    p,
                    match lang {
                        Lang::Sv => "5-årsprognos",
                        Lang::Es => "Proyección a 5 años",
                        Lang::De => "5-Jahres-Prognose",
                        Lang::Fr => "Projection sur 5 ans",
                        Lang::En => "5-Year Projection",
                    },
                    &self.fmt_money(sim_5y),
                    match lang {
                        Lang::Sv => "Utan ränta-på-ränta",
                        Lang::Es => "Sin interés compuesto",
                        Lang::De => "Ohne Zinseszins",
                        Lang::Fr => "Hors intérêts composés",
                        Lang::En => "Before investment returns",
                    },
                    p.accent,
                );
            });

            // Goal acceleration preview when extra savings > 0
            if self.whatif_extra_savings > 0.0 && !self.project.savings_goals.is_empty() {
                ui.add_space(12.0);
                Frame::new()
                    .fill(p.accent_soft)
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        for g in self.project.savings_goals.iter().take(3) {
                            let rem = (g.target_amount - g.saved_amount).max(0.0);
                            if rem <= 0.0 {
                                continue;
                            }
                            let gname = localize_demo_goal(lang, &g.id, &g.name);
                            let base_mo = if g.monthly_contribution > 0.0 {
                                (rem / g.monthly_contribution).ceil() as usize
                            } else {
                                0
                            };
                            let new_mo =
                                (rem / (g.monthly_contribution + self.whatif_extra_savings)).ceil()
                                    as usize;
                            let txt = if base_mo > new_mo && base_mo > 0 {
                                format!(
                                    "• {}: {} -> {} {} ({} {})",
                                    gname,
                                    base_mo,
                                    new_mo,
                                    tr(lang, "per_mo").trim_start_matches("/ "),
                                    base_mo - new_mo,
                                    match lang {
                                        Lang::Sv => "mån snabbare!",
                                        Lang::Es => "meses antes!",
                                        Lang::De => "Mon. schneller!",
                                        Lang::Fr => "mois plus tôt !",
                                        Lang::En => "mo faster!",
                                    }
                                )
                            } else {
                                format!(
                                    "• {}: ~{} {}",
                                    gname,
                                    new_mo,
                                    tr(lang, "per_mo").trim_start_matches("/ ")
                                )
                            };
                            ui.label(RichText::new(txt).strong().color(p.accent));
                        }
                    });
            }
        });

        ui.add_space(16.0);

        // 2. NET WORTH (ASSETS VS LIABILITIES + DEBT PAYOFF TIMELINE)
        let mut changed = false;
        let mut delete_acc: Option<String> = None;

        self.card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(tr(lang, "networth_title"))
                            .size(18.0)
                            .strong()
                            .color(p.ink),
                    );
                    if self.summary.shared_partner_total > 0.0 {
                        ui.label(
                            RichText::new(format!(
                                "{}: {}",
                                match lang {
                                    Lang::Sv => "Delade hushållsutgifter (partners andel)",
                                    Lang::Es => "Gastos compartidos (parte de pareja)",
                                    Lang::De => "Geteilte Haushaltskosten (Partneranteil)",
                                    Lang::Fr => "Dépenses partagées (part du partenaire)",
                                    Lang::En => "Shared household expenses (partner share)",
                                },
                                self.fmt_money(self.summary.shared_partner_total)
                            ))
                            .size(13.0)
                            .color(p.accent),
                        );
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary_button(
                        ui,
                        p,
                        match lang {
                            Lang::Sv => "+ Skuld",
                            Lang::Es => "+ Pasivo",
                            Lang::De => "+ Schuld",
                            Lang::Fr => "+ Dette",
                            Lang::En => "+ Liability",
                        },
                    )
                    .clicked()
                    {
                        self.project.accounts.push(NetWorthAccount {
                            id: format!("acc_{}", &Uuid::new_v4().to_string()[..8]),
                            name: match lang {
                                Lang::Sv => "Nytt lån",
                                Lang::Es => "Nuevo préstamo",
                                Lang::De => "Neuer Kredit",
                                Lang::Fr => "Nouveau prêt",
                                Lang::En => "New Liability",
                            }
                            .into(),
                            kind: "liability".into(),
                            balance: 0.0,
                            interest_rate: 3.0,
                            monthly_payment: 1000.0,
                        });
                        changed = true;
                    }
                    if primary_button(
                        ui,
                        p,
                        match lang {
                            Lang::Sv => "+ Tillgång",
                            Lang::Es => "+ Activo",
                            Lang::De => "+ Vermögen",
                            Lang::Fr => "+ Actif",
                            Lang::En => "+ Asset",
                        },
                    )
                    .clicked()
                    {
                        self.project.accounts.push(NetWorthAccount {
                            id: format!("acc_{}", &Uuid::new_v4().to_string()[..8]),
                            name: match lang {
                                Lang::Sv => "Nytt konto",
                                Lang::Es => "Nueva cuenta",
                                Lang::De => "Neues Konto",
                                Lang::Fr => "Nouveau compte",
                                Lang::En => "New Asset",
                            }
                            .into(),
                            kind: "asset".into(),
                            balance: 0.0,
                            interest_rate: 0.0,
                            monthly_payment: 0.0,
                        });
                        changed = true;
                    }
                });
            });

            ui.add_space(12.0);

            ui.columns(3, |cols| {
                kpi_card(
                    &mut cols[0],
                    p,
                    tr(lang, "assets"),
                    &self.fmt_money(self.summary.total_assets),
                    "",
                    p.income,
                );
                kpi_card(
                    &mut cols[1],
                    p,
                    tr(lang, "liabilities"),
                    &self.fmt_money(self.summary.total_liabilities),
                    "",
                    p.warn,
                );
                kpi_card(
                    &mut cols[2],
                    p,
                    tr(lang, "net_worth"),
                    &self.fmt_money(self.summary.net_worth),
                    "",
                    if self.summary.net_worth >= 0.0 {
                        p.accent
                    } else {
                        p.warn
                    },
                );
            });

            ui.add_space(14.0);

            let total_w = ui.available_width();
            let w_kind = 120.0;
            let w_bal = 145.0;
            let w_pay = 145.0;
            let w_act = 92.0;
            let w_name = (total_w - w_kind - w_bal - w_pay - w_act - 64.0).max(160.0);
            let cur_suffix = format!(" {}", cur);

            for (idx, acc) in self.project.accounts.iter_mut().enumerate() {
                let is_liab = acc.kind == "liability";
                let row_bg = if idx % 2 == 1 {
                    p.surface_soft
                } else {
                    Color32::TRANSPARENT
                };

                // Localize built-in demo accounts smoothly on first display if untouched
                let disp_placeholder = localize_demo_account(lang, &acc.id, &acc.name).to_string();
                if matches!(
                    acc.id.as_str(),
                    "acc_checking" | "acc_savings" | "acc_mortgage" | "acc_student"
                ) && acc.name != disp_placeholder
                {
                    // Check if current stored name is one of the known demo translations
                    let is_known_demo = Lang::ALL
                        .iter()
                        .any(|&l| localize_demo_account(l, &acc.id, &acc.name) == acc.name);
                    if is_known_demo {
                        acc.name = disp_placeholder;
                    }
                }

                Frame::new()
                    .fill(row_bg)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.set_width((total_w - 24.0).max(200.0));
                        ui.horizontal(|ui| {
                            if styled_text_input(
                                ui,
                                p,
                                &format!("nw_name_{}", acc.id),
                                &mut acc.name,
                                tr(lang, "col_name"),
                                w_name,
                            )
                            .changed()
                            {
                                changed = true;
                            }

                            let kind_txt = if is_liab {
                                tr(lang, "liabilities")
                            } else {
                                tr(lang, "assets")
                            };
                            styled_combo(
                                ui,
                                p,
                                format!("nw_kind_{}", acc.id),
                                kind_txt,
                                w_kind,
                                |ui| {
                                    if ui
                                        .selectable_value(
                                            &mut acc.kind,
                                            "asset".into(),
                                            tr(lang, "assets"),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    if ui
                                        .selectable_value(
                                            &mut acc.kind,
                                            "liability".into(),
                                            tr(lang, "liabilities"),
                                        )
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                },
                            );

                            if styled_budget_input(ui, p, &mut acc.balance, &cur_suffix, w_bal)
                                .changed()
                            {
                                changed = true;
                            }

                            ui.allocate_ui_with_layout(
                                Vec2::new(w_pay, ui_kit::INPUT_HEIGHT),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    if is_liab {
                                        if acc.monthly_payment > 0.0 && acc.balance > 0.0 {
                                            let mo = (acc.balance / acc.monthly_payment).ceil()
                                                as usize;
                                            let yrs = mo as f64 / 12.0;
                                            ui.label(
                                                RichText::new(format!(
                                                    "~{:.1} {}",
                                                    yrs,
                                                    tr(lang, "per_yr").trim_start_matches("/ ")
                                                ))
                                                .size(13.0)
                                                .color(p.ink_muted),
                                            );
                                        } else {
                                            ui.label(RichText::new("—").color(p.ink_muted));
                                        }
                                    } else {
                                        color_dot(ui, p.income);
                                        ui.label(
                                            RichText::new(tr(lang, "assets"))
                                                .size(12.5)
                                                .color(p.ink_muted),
                                        );
                                    }
                                },
                            );

                            ui.allocate_ui_with_layout(
                                Vec2::new(w_act, ui_kit::INPUT_HEIGHT),
                                Layout::right_to_left(Align::Center),
                                |ui| {
                                    if danger_button(ui, p, tr(lang, "btn_delete")).clicked() {
                                        delete_acc = Some(acc.id.clone());
                                    }
                                },
                            );
                        });
                    });
            }
        });

        if let Some(id) = delete_acc {
            self.project.accounts.retain(|a| a.id != id);
            self.refresh_and_save();
        } else if changed {
            self.refresh_and_save();
        }
    }

    // =========================================================================
    // MERCHANT RULES SECTION (Rendered inside Recurring & Rules tab)
    // =========================================================================
    pub(crate) fn render_merchant_rules_card(&mut self, ui: &mut Ui) {
        let p = self.palette();
        let lang = self.lang();
        let mut apply_now = false;
        let mut delete_rule: Option<String> = None;
        let mut add_rule = false;

        self.card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(match lang {
                            Lang::Sv => "Smarta kategoriregler (Merchant Rules)",
                            Lang::Es => "Reglas de categorización automática",
                            Lang::De => "Automatische Händler-Regeln",
                            Lang::Fr => "Règles de catégorisation automatique",
                            Lang::En => "Smart Merchant Rules",
                        })
                        .size(17.5)
                        .strong()
                        .color(p.ink),
                    );
                    ui.label(
                        RichText::new(match lang {
                            Lang::Sv => "Matcha text i kontoutdrag (t.ex. \"ICA\" eller \"Spotify\") och sätt namn + kategori automatiskt.",
                            Lang::Es => "Coincide texto del extracto (ej. \"Mercadona\" o \"Spotify\") y asigna categoría automáticamente.",
                            Lang::De => "Ordne Texte aus Kontoauszügen (z. B. \"REWE\" oder \"Spotify\") automatisch einer Kategorie zu.",
                            Lang::Fr => "Associez un mot-clé du relevé (ex. \"Carrefour\" ou \"Spotify\") à une catégorie automatiquement.",
                            Lang::En => "Match statement text (e.g. \"Whole Foods\" or \"Spotify\") to auto-rename and categorize.",
                        })
                        .size(13.0)
                        .color(p.ink_muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !self.project.merchant_rules.is_empty()
                        && secondary_button(
                            ui,
                            p,
                            match lang {
                                Lang::Sv => "Kör regler på alla poster",
                                Lang::Es => "Aplicar a todo",
                                Lang::De => "Auf alle anwenden",
                                Lang::Fr => "Appliquer à tout",
                                Lang::En => "Apply to all",
                            },
                        )
                        .clicked()
                    {
                        apply_now = true;
                    }
                });
            });

            ui.add_space(12.0);

            // Quick add rule row
            let cats = self.project.categories.clone();
            let sel_cat = cats
                .iter()
                .find(|c| c.id == self.new_rule_cat)
                .map(|c| localize_category_name(lang, &c.id, &c.name).to_string())
                .unwrap_or_else(|| tr(lang, "col_category").to_string());

            ui.horizontal_wrapped(|ui| {
                styled_text_input(
                    ui,
                    p,
                    "new_rule_pat",
                    &mut self.new_rule_pattern,
                    match lang {
                        Lang::Sv => "Text att matcha (t.ex. ICA)...",
                        Lang::Es => "Texto a buscar (ej. Spotify)...",
                        Lang::De => "Suchtext (z. B. Spotify)...",
                        Lang::Fr => "Mot-clé (ex. Spotify)...",
                        Lang::En => "Contains text (e.g. Spotify)...",
                    },
                    210.0,
                );
                styled_text_input(
                    ui,
                    p,
                    "new_rule_disp",
                    &mut self.new_rule_display,
                    match lang {
                        Lang::Sv => "Nytt namn (valfritt)",
                        Lang::Es => "Nuevo nombre (opcional)",
                        Lang::De => "Anzeigename (optional)",
                        Lang::Fr => "Nouveau nom (optionnel)",
                        Lang::En => "Rename to (optional)",
                    },
                    190.0,
                );
                styled_combo(ui, p, "new_rule_cat_cb", &sel_cat, 175.0, |ui| {
                    for c in &cats {
                        ui.selectable_value(
                            &mut self.new_rule_cat,
                            c.id.clone(),
                            localize_category_name(lang, &c.id, &c.name),
                        );
                    }
                });
                if primary_button(
                    ui,
                    p,
                    match lang {
                        Lang::Sv => "+ Lägg till regel",
                        Lang::Es => "+ Añadir regla",
                        Lang::De => "+ Regel hinzufügen",
                        Lang::Fr => "+ Ajouter règle",
                        Lang::En => "+ Add rule",
                    },
                )
                .clicked()
                {
                    add_rule = true;
                }
            });

            if !self.project.merchant_rules.is_empty() {
                ui.add_space(10.0);
                let rules = self.project.merchant_rules.clone();
                for r in rules {
                    let (cname, ccol) = self.category_display(&r.category_id);
                    Frame::new()
                        .fill(p.surface_soft)
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(12, 7))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("\"{}\"", r.pattern))
                                        .strong()
                                        .color(p.ink),
                                );
                                if !r.display_name.is_empty() {
                                    ui.label(RichText::new("->").color(p.ink_muted));
                                    ui.label(RichText::new(&r.display_name).color(p.ink));
                                }
                                ui.label(RichText::new("•").color(p.ink_muted));
                                color_dot(ui, ccol);
                                ui.label(RichText::new(&cname).color(p.ink));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if danger_button(ui, p, tr(lang, "btn_delete")).clicked() {
                                        delete_rule = Some(r.id.clone());
                                    }
                                });
                            });
                        });
                    ui.add_space(4.0);
                }
            }
        });

        if add_rule && !self.new_rule_pattern.trim().is_empty() {
            self.project.merchant_rules.push(MerchantRule {
                id: Uuid::new_v4().to_string(),
                pattern: self.new_rule_pattern.trim().to_string(),
                display_name: self.new_rule_display.trim().to_string(),
                category_id: self.new_rule_cat.clone(),
            });
            self.new_rule_pattern.clear();
            self.new_rule_display.clear();
            self.apply_merchant_rules_to_all();
            self.refresh_and_save();
        }
        if apply_now {
            let count = self.apply_merchant_rules_to_all();
            self.refresh_and_save();
            self.set_status(format!("Rules updated {} transactions.", count), false);
        }
        if let Some(rid) = delete_rule {
            self.project.merchant_rules.retain(|r| r.id != rid);
            self.refresh_and_save();
        }
    }

    pub(crate) fn apply_merchant_rules_to_all(&mut self) -> usize {
        let mut count = 0usize;
        for tx in &mut self.project.transactions {
            let hay = format!(
                "{} {}",
                tx.description.to_lowercase(),
                tx.original_description.to_lowercase()
            );
            for rule in &self.project.merchant_rules {
                let pat = rule.pattern.to_lowercase();
                if !pat.is_empty() && hay.contains(&pat) {
                    if !rule.display_name.is_empty() {
                        tx.description = rule.display_name.clone();
                        tx.sample_key = None;
                    }
                    tx.category_id = rule.category_id.clone();
                    count += 1;
                    break;
                }
            }
        }
        count
    }

    // =========================================================================
    // DEDICATED SETTINGS SCREEN (Language, Currency, Budget Mode, Privacy, Export)
    // =========================================================================
    pub(crate) fn render_settings(&mut self, ui: &mut Ui) {
        let p = self.palette();
        let lang = self.lang();
        let mut changed = false;

        // 1. Language, Currency & Budgeting Style
        self.card_frame().show(ui, |ui| {
            ui.label(
                RichText::new(tr(lang, "settings_title"))
                    .size(18.5)
                    .strong()
                    .color(p.ink),
            );
            ui.add_space(16.0);

            let col_w = ((ui.available_width() - COL_GAP * 2.0) / 3.0).max(180.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = COL_GAP;

                // Language selector (EN, ES, DE, FR, SV)
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    field_label(ui, p, tr(lang, "settings_lang"));
                    styled_combo(
                        ui,
                        p,
                        "settings_lang_combo",
                        lang.native_name(),
                        col_w,
                        |ui| {
                            for l in Lang::ALL {
                                let selected = l == lang;
                                if ui.selectable_label(selected, l.native_name()).clicked() {
                                    self.switch_language(l);
                                }
                            }
                        },
                    );
                });

                // Default Currency
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    field_label(ui, p, tr(lang, "settings_currency"));
                    let cur_sel = self.project.currency.clone();
                    styled_combo(ui, p, "settings_cur_combo", &cur_sel, col_w, |ui| {
                        for c in ["kr", "EUR", "USD", "GBP", "CHF", "NOK", "DKK"] {
                            if ui
                                .selectable_value(&mut self.project.currency, c.to_string(), c)
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
                });

                // Budgeting Style
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    field_label(ui, p, tr(lang, "budget_mode_label"));
                    let mode_sel = localize_budget_mode(lang, &self.project.budgeting_mode);
                    styled_combo(ui, p, "settings_mode_combo", mode_sel, col_w, |ui| {
                        for m in ["503020", "zero_based", "safe_to_spend"] {
                            if ui
                                .selectable_value(
                                    &mut self.project.budgeting_mode,
                                    m.to_string(),
                                    localize_budget_mode(lang, m),
                                )
                                .changed()
                            {
                                changed = true;
                            }
                        }
                    });
                });
            });

            ui.add_space(16.0);

            // Secondary Currency / Multi-Currency Purchasing Power
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = COL_GAP;
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    field_label(ui, p, tr(lang, "settings_secondary_currency"));
                    let sec_sel = if self.project.secondary_currency.is_empty() {
                        "—".to_string()
                    } else {
                        self.project.secondary_currency.clone()
                    };
                    styled_combo(ui, p, "settings_sec_cur", &sec_sel, 180.0, |ui| {
                        if ui
                            .selectable_value(
                                &mut self.project.secondary_currency,
                                String::new(),
                                "—",
                            )
                            .changed()
                        {
                            changed = true;
                        }
                        for (c, default_rate) in [
                            ("EUR", 0.088),
                            ("USD", 0.095),
                            ("GBP", 0.075),
                            ("kr", 11.4),
                        ] {
                            if ui
                                .selectable_value(
                                    &mut self.project.secondary_currency,
                                    c.to_string(),
                                    c,
                                )
                                .clicked()
                            {
                                self.project.secondary_fx_rate = default_rate;
                                changed = true;
                            }
                        }
                    });
                });

                if !self.project.secondary_currency.is_empty() {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        field_label(
                            ui,
                            p,
                            &format!(
                                "1 {} -> {}",
                                self.project.currency, self.project.secondary_currency
                            ),
                        );
                        if ui
                            .add_sized(
                                Vec2::new(150.0, ui_kit::INPUT_HEIGHT),
                                egui::DragValue::new(&mut self.project.secondary_fx_rate)
                                    .speed(0.005)
                                    .range(0.001..=1000.0)
                                    .fixed_decimals(3),
                            )
                            .changed()
                        {
                            changed = true;
                        }
                    });
                }
            });
        });

        ui.add_space(16.0);

        // 2. Data Portability & Local Privacy
        self.card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(tr(lang, "settings_data_title"))
                        .size(18.0)
                        .strong()
                        .color(p.ink),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("Ledgerline {}", APP_VERSION))
                            .size(13.0)
                            .strong()
                            .color(p.ink_muted),
                    );
                });
            });
            ui.add_space(8.0);
            Frame::new()
                .fill(p.accent_soft)
                .corner_radius(CornerRadius::same(10))
                .stroke(Stroke::new(1.0_f32, p.accent))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(tr(lang, "settings_privacy_note"))
                            .size(14.0)
                            .strong()
                            .color(p.accent),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(tr(lang, "settings_privacy_long"))
                            .size(13.5)
                            .color(p.ink),
                    );
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        let data_path = storage::data_file_path();
                        ui.label(
                            RichText::new(format!("{}", data_path.display()))
                                .size(12.0)
                                .color(p.ink_muted),
                        );
                        if secondary_button(ui, p, tr(lang, "btn_open_folder")).clicked() {
                            if let Some(dir) = data_path.parent() {
                                #[cfg(target_os = "windows")]
                                let _ = std::process::Command::new("explorer").arg(dir).spawn();
                                #[cfg(target_os = "macos")]
                                let _ = std::process::Command::new("open").arg(dir).spawn();
                                #[cfg(all(unix, not(target_os = "macos")))]
                                let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
                            }
                        }
                    });
                });

            ui.add_space(14.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                if primary_button(ui, p, tr(lang, "btn_export_excel")).clicked() {
                    self.export_excel_dialog();
                }
                if secondary_button(ui, p, tr(lang, "btn_export_pdf")).clicked() {
                    self.export_pdf_dialog();
                }
                if secondary_button(ui, p, tr(lang, "btn_export_csv")).clicked() {
                    self.export_csv_dialog();
                }
                if secondary_button(ui, p, tr(lang, "btn_save_backup")).clicked() {
                    self.export_backup_dialog();
                }
                if secondary_button(ui, p, tr(lang, "btn_restore_backup")).clicked() {
                    self.import_backup_dialog();
                }
            });

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(14.0);

            ui.horizontal_wrapped(|ui| {
                if secondary_button(ui, p, tr(lang, "btn_try_sample").trim()).clicked() {
                    self.load_sample_data();
                }
                if danger_button(ui, p, tr(lang, "btn_clear_all")).clicked() {
                    self.confirm_reset = true;
                }
            });
        });

        if changed {
            self.refresh_and_save();
        }
    }

    // =========================================================================
    // OVERVIEW BUDGETING MODE CARD (50/30/20, Zero-Based, or Safe-to-Spend)
    // =========================================================================
    pub(crate) fn render_budgeting_mode_card(&mut self, ui: &mut Ui) {
        let p = self.palette();
        let lang = self.lang();
        let cur = self.project.currency.clone();

        self.card_frame().show(ui, |ui| {
            // Mode Switcher Header
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(localize_budget_mode(lang, &self.project.budgeting_mode))
                        .size(16.5)
                        .strong()
                        .color(p.ink),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    for mode in ["safe_to_spend", "zero_based", "503020"] {
                        let active = self.project.budgeting_mode == mode;
                        let btn = egui::Button::new(
                            RichText::new(localize_budget_mode(lang, mode))
                                .size(12.5)
                                .strong()
                                .color(if active { Color32::WHITE } else { p.ink_muted }),
                        )
                        .fill(if active { p.accent } else { p.surface_soft })
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(7));
                        if ui.add(btn).clicked() {
                            self.project.budgeting_mode = mode.to_string();
                            let _ = storage::save_project(&self.project);
                        }
                    }
                });
            });

            ui.add_space(10.0);

            match self.project.budgeting_mode.as_str() {
                "zero_based" => {
                    let left = self.summary.left_to_assign_monthly;
                    ui.columns(3, |cols| {
                        kpi_card(
                            &mut cols[0],
                            p,
                            tr(lang, "kpi_income"),
                            &format!("{} {}", fmt_kr(self.summary.avg_monthly_income, &cur), tr(lang, "per_mo")),
                            "",
                            p.income,
                        );
                        kpi_card(
                            &mut cols[1],
                            p,
                            match lang {
                                Lang::Sv => "Tilldelat i kuvert",
                                Lang::Es => "Asignado en sobres",
                                Lang::De => "In Budgets verteilt",
                                Lang::Fr => "Alloué aux enveloppes",
                                Lang::En => "Assigned to envelopes",
                            },
                            &format!("{} {}", fmt_kr(self.summary.total_budgeted_monthly, &cur), tr(lang, "per_mo")),
                            "",
                            p.accent,
                        );
                        kpi_card(
                            &mut cols[2],
                            p,
                            match lang {
                                Lang::Sv => "Kvar att fördela",
                                Lang::Es => "Por asignar",
                                Lang::De => "Noch zu verteilen",
                                Lang::Fr => "Reste à allouer",
                                Lang::En => "Left to assign",
                            },
                            &fmt_kr(left, &cur),
                            if left.abs() < 100.0 {
                                "Zero-based ✓"
                            } else if left > 0.0 {
                                tr(lang, "left")
                            } else {
                                tr(lang, "over")
                            },
                            if left >= 0.0 { p.income } else { p.warn },
                        );
                    });
                }
                "safe_to_spend" => {
                    let safe_mo = self.summary.safe_to_spend_monthly;
                    let safe_wk = round2(safe_mo / 4.33);
                    let safe_day = round2(safe_mo / 30.0);
                    ui.columns(3, |cols| {
                        kpi_card(
                            &mut cols[0],
                            p,
                            tr(lang, "mode_safe_to_spend"),
                            &format!("{} {}", fmt_kr(safe_mo, &cur), tr(lang, "per_mo")),
                            match lang {
                                Lang::Sv => "Efter fasta räkningar & sparmål",
                                Lang::Es => "Tras gastos fijos y ahorro",
                                Lang::De => "Nach Fixkosten & Sparzielen",
                                Lang::Fr => "Après charges fixes & épargne",
                                Lang::En => "After fixed bills & savings goals",
                            },
                            p.income,
                        );
                        kpi_card(
                            &mut cols[1],
                            p,
                            match lang {
                                Lang::Sv => "Per vecka",
                                Lang::Es => "Por semana",
                                Lang::De => "Pro Woche",
                                Lang::Fr => "Par semaine",
                                Lang::En => "Per week",
                            },
                            &fmt_kr(safe_wk, &cur),
                            "",
                            p.accent,
                        );
                        kpi_card(
                            &mut cols[2],
                            p,
                            match lang {
                                Lang::Sv => "Per dag",
                                Lang::Es => "Por día",
                                Lang::De => "Pro Tag",
                                Lang::Fr => "Par jour",
                                Lang::En => "Per day",
                            },
                            &fmt_kr(safe_day, &cur),
                            "",
                            p.accent,
                        );
                    });
                }
                _ => {
                    // 50 / 30 / 20 Rule + 12-Month Forecast
                    let needs_c = Color32::from_rgb(43, 108, 140);
                    let wants_c = Color32::from_rgb(217, 119, 36);
                    let save_c = p.income;

                    let total_pct = (self.summary.needs_pct
                        + self.summary.wants_pct
                        + self.summary.savings_pct)
                        .max(1.0) as f32;
                    let f_needs = ui.ctx().animate_value_with_time(
                        egui::Id::new("bar_503020_needs"),
                        (self.summary.needs_pct as f32 / total_pct).clamp(0.0, 1.0),
                        0.42,
                    );
                    let f_wants = ui.ctx().animate_value_with_time(
                        egui::Id::new("bar_503020_wants"),
                        (self.summary.wants_pct as f32 / total_pct).clamp(0.0, 1.0),
                        0.42,
                    );
                    let f_save = ui.ctx().animate_value_with_time(
                        egui::Id::new("bar_503020_save"),
                        (self.summary.savings_pct as f32 / total_pct).clamp(0.0, 1.0),
                        0.42,
                    );

                    let (bar_rect, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 14.0),
                        egui::Sense::hover(),
                    );
                    let pt = ui.painter();
                    pt.rect_filled(bar_rect, CornerRadius::same(7), p.surface_soft);
                    let w = bar_rect.width();
                    let mut x = bar_rect.left();
                    for (frac, col) in [(f_needs, needs_c), (f_wants, wants_c), (f_save, save_c)] {
                        let sw = w * frac;
                        if sw > 1.0 {
                            let seg = egui::Rect::from_min_size(
                                egui::Pos2::new(x, bar_rect.top()),
                                Vec2::new(sw, 14.0),
                            );
                            pt.rect_filled(seg, CornerRadius::same(4), col);
                            x += sw;
                        }
                    }

                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 18.0;
                        ui.horizontal(|ui| {
                            color_dot(ui, needs_c);
                            ui.label(
                                RichText::new(format!(
                                    "{}: {:.0}% (50%)",
                                    tr(lang, "needs"),
                                    self.summary.needs_pct
                                ))
                                .size(13.0)
                                .color(p.ink),
                            );
                        });
                        ui.horizontal(|ui| {
                            color_dot(ui, wants_c);
                            ui.label(
                                RichText::new(format!(
                                    "{}: {:.0}% (30%)",
                                    tr(lang, "wants"),
                                    self.summary.wants_pct
                                ))
                                .size(13.0)
                                .color(p.ink),
                            );
                        });
                        ui.horizontal(|ui| {
                            color_dot(ui, save_c);
                            ui.label(
                                RichText::new(format!(
                                    "{}: {:.0}% (20%)",
                                    tr(lang, "savings"),
                                    self.summary.savings_pct
                                ))
                                .size(13.0)
                                .color(p.ink),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "12m: {}{}",
                                    if self.summary.projected_annual_net >= 0.0 {
                                        "+"
                                    } else {
                                        ""
                                    },
                                    self.fmt_money(self.summary.projected_annual_net)
                                ))
                                .strong()
                                .color(if self.summary.projected_annual_net >= 0.0 {
                                    p.income
                                } else {
                                    p.warn
                                }),
                            );
                        });
                    });
                }
            }
        });
        let _ = draw_progress_bar;
    }
}
