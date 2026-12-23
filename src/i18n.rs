#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Es,
    De,
    Fr,
    Sv,
}

impl Lang {
    pub const ALL: [Lang; 5] = [Lang::En, Lang::Es, Lang::De, Lang::Fr, Lang::Sv];

    pub fn from_code(code: &str) -> Self {
        match code.to_lowercase().as_str() {
            "en" => Lang::En,
            "es" => Lang::Es,
            "de" => Lang::De,
            "fr" => Lang::Fr,
            "sv" => Lang::Sv,
            _ => Lang::Sv,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::Sv => "sv",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Es => "Español",
            Lang::De => "Deutsch",
            Lang::Fr => "Français",
            Lang::Sv => "Svenska",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::Es => "ES",
            Lang::De => "DE",
            Lang::Fr => "FR",
            Lang::Sv => "SV",
        }
    }
}

/// Core 5-language translation dictionary lookup by semantic key.
/// Adding a new language only requires adding a match arm here!
pub fn tr(lang: Lang, key: &str) -> &'static str {
    match (key, lang) {
        // Brand & Navigation
        ("app_subtitle", Lang::En) => "Personal Budget Planner",
        ("app_subtitle", Lang::Es) => "Planificador de presupuesto",
        ("app_subtitle", Lang::De) => "Persönlicher Budgetplaner",
        ("app_subtitle", Lang::Fr) => "Planificateur de budget",
        ("app_subtitle", Lang::Sv) => "Personlig budgetplan",

        ("menu_heading", Lang::En) => "MENU",
        ("menu_heading", Lang::Es) => "MENÚ",
        ("menu_heading", Lang::De) => "MENÜ",
        ("menu_heading", Lang::Fr) => "MENU",
        ("menu_heading", Lang::Sv) => "MENY",

        ("nav_overview", Lang::En) => "Overview",
        ("nav_overview", Lang::Es) => "Resumen",
        ("nav_overview", Lang::De) => "Übersicht",
        ("nav_overview", Lang::Fr) => "Aperçu",
        ("nav_overview", Lang::Sv) => "Översikt",

        ("nav_recurring", Lang::En) => "Recurring & Rules",
        ("nav_recurring", Lang::Es) => "Recurrentes y Reglas",
        ("nav_recurring", Lang::De) => "Abos & Regeln",
        ("nav_recurring", Lang::Fr) => "Récurrents & Règles",
        ("nav_recurring", Lang::Sv) => "Återkommande & Regler",

        ("nav_transactions", Lang::En) => "Transactions",
        ("nav_transactions", Lang::Es) => "Transacciones",
        ("nav_transactions", Lang::De) => "Transaktionen",
        ("nav_transactions", Lang::Fr) => "Transactions",
        ("nav_transactions", Lang::Sv) => "Transaktioner",

        ("nav_goals", Lang::En) => "Savings & Sinking Funds",
        ("nav_goals", Lang::Es) => "Metas y Fondos",
        ("nav_goals", Lang::De) => "Sparziele & Rücklagen",
        ("nav_goals", Lang::Fr) => "Objectifs & Réserves",
        ("nav_goals", Lang::Sv) => "Sparmål & Buffertar",

        ("nav_forecast", Lang::En) => "Forecast & Net Worth",
        ("nav_forecast", Lang::Es) => "Proyección y Patrimonio",
        ("nav_forecast", Lang::De) => "Prognose & Vermögen",
        ("nav_forecast", Lang::Fr) => "Prévisions & Patrimoine",
        ("nav_forecast", Lang::Sv) => "Prognos & Förmögenhet",

        ("nav_categories", Lang::En) => "Categories & Budgets",
        ("nav_categories", Lang::Es) => "Categorías y Presupuesto",
        ("nav_categories", Lang::De) => "Kategorien & Budget",
        ("nav_categories", Lang::Fr) => "Catégories & Budgets",
        ("nav_categories", Lang::Sv) => "Kategorier & Budget",

        ("nav_settings", Lang::En) => "Settings",
        ("nav_settings", Lang::Es) => "Ajustes",
        ("nav_settings", Lang::De) => "Einstellungen",
        ("nav_settings", Lang::Fr) => "Paramètres",
        ("nav_settings", Lang::Sv) => "Inställningar",

        // Sidebar actions
        ("btn_import_file", Lang::En) => "  +  Import file  ",
        ("btn_import_file", Lang::Es) => "  +  Importar archivo  ",
        ("btn_import_file", Lang::De) => "  +  Datei importieren  ",
        ("btn_import_file", Lang::Fr) => "  +  Importer un fichier  ",
        ("btn_import_file", Lang::Sv) => "  +  Ladda in fil  ",

        ("export_heading", Lang::En) => "EXPORT",
        ("export_heading", Lang::Es) => "EXPORTAR",
        ("export_heading", Lang::De) => "EXPORTIEREN",
        ("export_heading", Lang::Fr) => "EXPORTER",
        ("export_heading", Lang::Sv) => "EXPORTERA",

        ("btn_export_excel", Lang::En) => "Export Excel (charts)",
        ("btn_export_excel", Lang::Es) => "Exportar Excel (gráficos)",
        ("btn_export_excel", Lang::De) => "Excel exportieren (Diagramme)",
        ("btn_export_excel", Lang::Fr) => "Exporter Excel (graphiques)",
        ("btn_export_excel", Lang::Sv) => "Exportera Excel (diagram)",

        ("btn_export_pdf", Lang::En) => "Export PDF report",
        ("btn_export_pdf", Lang::Es) => "Exportar informe PDF",
        ("btn_export_pdf", Lang::De) => "PDF-Bericht exportieren",
        ("btn_export_pdf", Lang::Fr) => "Exporter rapport PDF",
        ("btn_export_pdf", Lang::Sv) => "Exportera PDF-rapport",

        ("btn_kofi", Lang::En) => "☕ Support on Ko-fi",
        ("btn_kofi", Lang::Es) => "☕ Apoyar en Ko-fi",
        ("btn_kofi", Lang::De) => "☕ Auf Ko-fi unterstützen",
        ("btn_kofi", Lang::Fr) => "☕ Soutenir sur Ko-fi",
        ("btn_kofi", Lang::Sv) => "☕ Stöd på Ko-fi",

        ("btn_light", Lang::En) => "Light",
        ("btn_light", Lang::Es) => "Claro",
        ("btn_light", Lang::De) => "Hell",
        ("btn_light", Lang::Fr) => "Clair",
        ("btn_light", Lang::Sv) => "Ljust",

        ("btn_dark", Lang::En) => "Dark",
        ("btn_dark", Lang::Es) => "Oscuro",
        ("btn_dark", Lang::De) => "Dunkel",
        ("btn_dark", Lang::Fr) => "Sombre",
        ("btn_dark", Lang::Sv) => "Mörkt",

        // Header & Common Buttons
        ("default_plan_name", Lang::En) => "My Budget Plan",
        ("default_plan_name", Lang::Es) => "Mi Plan de Presupuesto",
        ("default_plan_name", Lang::De) => "Mein Budgetplan",
        ("default_plan_name", Lang::Fr) => "Mon Plan de Budget",
        ("default_plan_name", Lang::Sv) => "Min Budgetplan",

        ("sample_plan_name", Lang::En) => "Household Budget 2026",
        ("sample_plan_name", Lang::Es) => "Presupuesto Familiar 2026",
        ("sample_plan_name", Lang::De) => "Haushaltsbudget 2026",
        ("sample_plan_name", Lang::Fr) => "Budget du Foyer 2026",
        ("sample_plan_name", Lang::Sv) => "Hushållsbudget 2026",

        ("btn_rename", Lang::En) => "Rename",
        ("btn_rename", Lang::Es) => "Renombrar",
        ("btn_rename", Lang::De) => "Umbenennen",
        ("btn_rename", Lang::Fr) => "Renommer",
        ("btn_rename", Lang::Sv) => "Byt namn",

        ("btn_done", Lang::En) => "Done",
        ("btn_done", Lang::Es) => "Listo",
        ("btn_done", Lang::De) => "Fertig",
        ("btn_done", Lang::Fr) => "Terminé",
        ("btn_done", Lang::Sv) => "Klar",

        ("btn_new_entry", Lang::En) => "+ New entry",
        ("btn_new_entry", Lang::Es) => "+ Nuevo registro",
        ("btn_new_entry", Lang::De) => "+ Neuer Eintrag",
        ("btn_new_entry", Lang::Fr) => "+ Nouvelle entrée",
        ("btn_new_entry", Lang::Sv) => "+ Ny post",

        ("btn_save", Lang::En) => "Save",
        ("btn_save", Lang::Es) => "Guardar",
        ("btn_save", Lang::De) => "Speichern",
        ("btn_save", Lang::Fr) => "Enregistrer",
        ("btn_save", Lang::Sv) => "Spara",

        ("btn_cancel", Lang::En) => "Cancel",
        ("btn_cancel", Lang::Es) => "Cancelar",
        ("btn_cancel", Lang::De) => "Abbrechen",
        ("btn_cancel", Lang::Fr) => "Annuler",
        ("btn_cancel", Lang::Sv) => "Avbryt",

        ("btn_delete", Lang::En) => "Delete",
        ("btn_delete", Lang::Es) => "Eliminar",
        ("btn_delete", Lang::De) => "Löschen",
        ("btn_delete", Lang::Fr) => "Supprimer",
        ("btn_delete", Lang::Sv) => "Ta bort",

        ("btn_edit", Lang::En) => "Edit",
        ("btn_edit", Lang::Es) => "Editar",
        ("btn_edit", Lang::De) => "Bearbeiten",
        ("btn_edit", Lang::Fr) => "Modifier",
        ("btn_edit", Lang::Sv) => "Redigera",

        ("btn_close", Lang::En) => "Close",
        ("btn_close", Lang::Es) => "Cerrar",
        ("btn_close", Lang::De) => "Schließen",
        ("btn_close", Lang::Fr) => "Fermer",
        ("btn_close", Lang::Sv) => "Stäng",

        ("btn_approve", Lang::En) => "Approve",
        ("btn_approve", Lang::Es) => "Aprobar",
        ("btn_approve", Lang::De) => "Bestätigen",
        ("btn_approve", Lang::Fr) => "Approuver",
        ("btn_approve", Lang::Sv) => "Godkänn",

        ("btn_dismiss", Lang::En) => "Dismiss",
        ("btn_dismiss", Lang::Es) => "Descartar",
        ("btn_dismiss", Lang::De) => "Verwerfen",
        ("btn_dismiss", Lang::Fr) => "Ignorer",
        ("btn_dismiss", Lang::Sv) => "Avfärda",

        // Empty state
        ("empty_title", Lang::En) => "Build your budget in seconds",
        ("empty_title", Lang::Es) => "Crea tu presupuesto en segundos",
        ("empty_title", Lang::De) => "Erstelle dein Budget in Sekunden",
        ("empty_title", Lang::Fr) => "Créez votre budget en quelques secondes",
        ("empty_title", Lang::Sv) => "Bygg din budget på några sekunder",

        ("empty_desc", Lang::En) => "Drag and drop your bank statement into this window, or choose a file below.\nLedgerline categorizes your spending and automatically detects rent, salary, loans, and subscriptions.",
        ("empty_desc", Lang::Es) => "Arrastra y suelta tu extracto bancario en esta ventana o elige un archivo.\nLedgerline clasifica tus gastos y detecta automáticamente alquiler, salario, préstamos y suscripciones.",
        ("empty_desc", Lang::De) => "Ziehe deinen Kontoauszug in dieses Fenster oder wähle unten eine Datei aus.\nLedgerline sortiert Ausgaben und erkennt Miete, Gehalt, Kredite und Abos automatisch.",
        ("empty_desc", Lang::Fr) => "Glissez-déposez votre relevé bancaire ici ou choisissez un fichier ci-dessous.\nLedgerline classe vos dépenses et détecte loyer, salaire, prêts et abonnements.",
        ("empty_desc", Lang::Sv) => "Dra och släpp ditt kontoutdrag direkt i det här fönstret, eller välj en fil nedan.\nLedgerline sorterar dina utgifter och hittar automatiskt hyra, lön, lån och abonnemang.",

        ("btn_choose_file", Lang::En) => "  Choose file (CSV, Excel, PDF)  ",
        ("btn_choose_file", Lang::Es) => "  Elegir archivo (CSV, Excel, PDF)  ",
        ("btn_choose_file", Lang::De) => "  Datei wählen (CSV, Excel, PDF)  ",
        ("btn_choose_file", Lang::Fr) => "  Choisir un fichier (CSV, Excel, PDF)  ",
        ("btn_choose_file", Lang::Sv) => "  Välj fil (CSV, Excel, PDF)  ",

        ("btn_try_sample", Lang::En) => "  Load demo data  ",
        ("btn_try_sample", Lang::Es) => "  Cargar datos de ejemplo  ",
        ("btn_try_sample", Lang::De) => "  Beispieldaten laden  ",
        ("btn_try_sample", Lang::Fr) => "  Charger des données démo  ",
        ("btn_try_sample", Lang::Sv) => "  Testa med exempeldata  ",

        ("btn_add_manual", Lang::En) => "Add manually",
        ("btn_add_manual", Lang::Es) => "Añadir manual",
        ("btn_add_manual", Lang::De) => "Manuell hinzufügen",
        ("btn_add_manual", Lang::Fr) => "Ajouter manuellement",
        ("btn_add_manual", Lang::Sv) => "Lägg till själv",

        ("drop_overlay", Lang::En) => "Drop your CSV, Excel, or PDF file here",
        ("drop_overlay", Lang::Es) => "Suelta tu archivo CSV, Excel o PDF aquí",
        ("drop_overlay", Lang::De) => "CSV-, Excel- oder PDF-Datei hier ablegen",
        ("drop_overlay", Lang::Fr) => "Déposez votre fichier CSV, Excel ou PDF ici",
        ("drop_overlay", Lang::Sv) => "Släpp din CSV-, Excel- eller PDF-fil här",

        // KPIs & Overview
        ("kpi_income", Lang::En) => "Total Income",
        ("kpi_income", Lang::Es) => "Ingresos totales",
        ("kpi_income", Lang::De) => "Gesamteinnahmen",
        ("kpi_income", Lang::Fr) => "Revenus totaux",
        ("kpi_income", Lang::Sv) => "Totala inkomster",

        ("kpi_expense", Lang::En) => "Total Expenses",
        ("kpi_expense", Lang::Es) => "Gastos totales",
        ("kpi_expense", Lang::De) => "Gesamtausgaben",
        ("kpi_expense", Lang::Fr) => "Dépenses totales",
        ("kpi_expense", Lang::Sv) => "Totala utgifter",

        ("kpi_net", Lang::En) => "Net Balance",
        ("kpi_net", Lang::Es) => "Saldo neto",
        ("kpi_net", Lang::De) => "Nettoergebnis",
        ("kpi_net", Lang::Fr) => "Solde net",
        ("kpi_net", Lang::Sv) => "Nettoresultat",

        ("kpi_savings_rate", Lang::En) => "Savings Rate",
        ("kpi_savings_rate", Lang::Es) => "Tasa de ahorro",
        ("kpi_savings_rate", Lang::De) => "Sparquote",
        ("kpi_savings_rate", Lang::Fr) => "Taux d'épargne",
        ("kpi_savings_rate", Lang::Sv) => "Sparkvot",

        ("all_months", Lang::En) => "All months",
        ("all_months", Lang::Es) => "Todos los meses",
        ("all_months", Lang::De) => "Alle Monate",
        ("all_months", Lang::Fr) => "Tous les mois",
        ("all_months", Lang::Sv) => "Alla månader",

        ("all_categories", Lang::En) => "All categories",
        ("all_categories", Lang::Es) => "Todas las categorías",
        ("all_categories", Lang::De) => "Alle Kategorien",
        ("all_categories", Lang::Fr) => "Toutes les catégories",
        ("all_categories", Lang::Sv) => "Alla kategorier",

        ("view_period", Lang::En) => "View period:",
        ("view_period", Lang::Es) => "Periodo:",
        ("view_period", Lang::De) => "Zeitraum:",
        ("view_period", Lang::Fr) => "Période :",
        ("view_period", Lang::Sv) => "Visa period:",

        ("budget_mode_label", Lang::En) => "Budget style:",
        ("budget_mode_label", Lang::Es) => "Modo de presupuesto:",
        ("budget_mode_label", Lang::De) => "Budget-Methode:",
        ("budget_mode_label", Lang::Fr) => "Méthode de budget :",
        ("budget_mode_label", Lang::Sv) => "Budgetmetod:",

        ("mode_503020", Lang::En) => "50 / 30 / 20 Rule",
        ("mode_503020", Lang::Es) => "Regla 50 / 30 / 20",
        ("mode_503020", Lang::De) => "50 / 30 / 20-Regel",
        ("mode_503020", Lang::Fr) => "Règle 50 / 30 / 20",
        ("mode_503020", Lang::Sv) => "50 / 30 / 20-regeln",

        ("mode_zero_based", Lang::En) => "Zero-Based / Envelopes",
        ("mode_zero_based", Lang::Es) => "Base Cero / Sobres",
        ("mode_zero_based", Lang::De) => "Null-Basis / Umschläge",
        ("mode_zero_based", Lang::Fr) => "Budget Base Zéro / Enveloppes",
        ("mode_zero_based", Lang::Sv) => "Nollbaserad / Kuvert",

        ("mode_safe_to_spend", Lang::En) => "Safe-to-Spend",
        ("mode_safe_to_spend", Lang::Es) => "Seguro para gastar",
        ("mode_safe_to_spend", Lang::De) => "Frei verfügbar",
        ("mode_safe_to_spend", Lang::Fr) => "Reste à dépenser",
        ("mode_safe_to_spend", Lang::Sv) => "Fritt att spendera",

        ("needs", Lang::En) => "Needs",
        ("needs", Lang::Es) => "Necesidades",
        ("needs", Lang::De) => "Grundbedarf",
        ("needs", Lang::Fr) => "Besoins",
        ("needs", Lang::Sv) => "Behov",

        ("wants", Lang::En) => "Wants",
        ("wants", Lang::Es) => "Deseos",
        ("wants", Lang::De) => "Wünsche",
        ("wants", Lang::Fr) => "Envies",
        ("wants", Lang::Sv) => "Önskemål",

        ("savings", Lang::En) => "Savings",
        ("savings", Lang::Es) => "Ahorro",
        ("savings", Lang::De) => "Sparen",
        ("savings", Lang::Fr) => "Épargne",
        ("savings", Lang::Sv) => "Sparande",

        ("chart_monthly_title", Lang::En) => "Monthly Income vs Expenses",
        ("chart_monthly_title", Lang::Es) => "Ingresos vs Gastos por mes",
        ("chart_monthly_title", Lang::De) => "Monatliche Einnahmen vs. Ausgaben",
        ("chart_monthly_title", Lang::Fr) => "Revenus et dépenses par mois",
        ("chart_monthly_title", Lang::Sv) => "Inkomster & utgifter per månad",

        ("chart_monthly_sub", Lang::En) => "Green = income, rose = expenses",
        ("chart_monthly_sub", Lang::Es) => "Verde = ingresos, rojo = gastos",
        ("chart_monthly_sub", Lang::De) => "Grün = Einnahmen, Rot = Ausgaben",
        ("chart_monthly_sub", Lang::Fr) => "Vert = revenus, rouge = dépenses",
        ("chart_monthly_sub", Lang::Sv) => "Grönt = inkomster, rött = utgifter",

        ("chart_donut_title", Lang::En) => "Expense Breakdown",
        ("chart_donut_title", Lang::Es) => "Distribución de gastos",
        ("chart_donut_title", Lang::De) => "Ausgabenverteilung",
        ("chart_donut_title", Lang::Fr) => "Répartition des dépenses",
        ("chart_donut_title", Lang::Sv) => "Fördelning av utgifter",

        ("chart_donut_sub", Lang::En) => "Top spending categories",
        ("chart_donut_sub", Lang::Es) => "Principales categorías de gasto",
        ("chart_donut_sub", Lang::De) => "Größte Ausgabenkategorien",
        ("chart_donut_sub", Lang::Fr) => "Principales catégories de dépenses",
        ("chart_donut_sub", Lang::Sv) => "Största utgiftskategorierna",

        ("budget_vs_actual", Lang::En) => "Budget vs Actual (monthly average)",
        ("budget_vs_actual", Lang::Es) => "Presupuesto vs Real (promedio mensual)",
        ("budget_vs_actual", Lang::De) => "Budget vs. Ist (Monatsdurchschnitt)",
        ("budget_vs_actual", Lang::Fr) => "Budget vs Réel (moyenne mensuelle)",
        ("budget_vs_actual", Lang::Sv) => "Budget kontra utfall (snitt per månad)",

        ("btn_adjust_budgets", Lang::En) => "Adjust budgets",
        ("btn_adjust_budgets", Lang::Es) => "Ajustar presupuestos",
        ("btn_adjust_budgets", Lang::De) => "Budgets anpassen",
        ("btn_adjust_budgets", Lang::Fr) => "Ajuster les budgets",
        ("btn_adjust_budgets", Lang::Sv) => "Justera budgetmål",

        ("per_mo", Lang::En) => "/ mo",
        ("per_mo", Lang::Es) => "/ mes",
        ("per_mo", Lang::De) => "/ Mon.",
        ("per_mo", Lang::Fr) => "/ mois",
        ("per_mo", Lang::Sv) => "/ mån",

        ("per_yr", Lang::En) => "/ yr",
        ("per_yr", Lang::Es) => "/ año",
        ("per_yr", Lang::De) => "/ Jahr",
        ("per_yr", Lang::Fr) => "/ an",
        ("per_yr", Lang::Sv) => "/ år",

        ("avg", Lang::En) => "Avg",
        ("avg", Lang::Es) => "Prom.",
        ("avg", Lang::De) => "Ø",
        ("avg", Lang::Fr) => "Moy.",
        ("avg", Lang::Sv) => "Snitt",

        ("left", Lang::En) => "left",
        ("left", Lang::Es) => "restante",
        ("left", Lang::De) => "übrig",
        ("left", Lang::Fr) => "restant",
        ("left", Lang::Sv) => "kvar",

        ("over", Lang::En) => "above plan",
        ("over", Lang::Es) => "sobre el plan",
        ("over", Lang::De) => "über Plan",
        ("over", Lang::Fr) => "au-dessus",
        ("over", Lang::Sv) => "över mål",

        // Transactions & Modals
        ("col_date", Lang::En) => "Date",
        ("col_date", Lang::Es) => "Fecha",
        ("col_date", Lang::De) => "Datum",
        ("col_date", Lang::Fr) => "Date",
        ("col_date", Lang::Sv) => "Datum",

        ("col_desc", Lang::En) => "Description",
        ("col_desc", Lang::Es) => "Descripción",
        ("col_desc", Lang::De) => "Beschreibung",
        ("col_desc", Lang::Fr) => "Description",
        ("col_desc", Lang::Sv) => "Beskrivning",

        ("col_category", Lang::En) => "Category",
        ("col_category", Lang::Es) => "Categoría",
        ("col_category", Lang::De) => "Kategorie",
        ("col_category", Lang::Fr) => "Catégorie",
        ("col_category", Lang::Sv) => "Kategori",

        ("col_amount", Lang::En) => "Amount",
        ("col_amount", Lang::Es) => "Importe",
        ("col_amount", Lang::De) => "Betrag",
        ("col_amount", Lang::Fr) => "Montant",
        ("col_amount", Lang::Sv) => "Belopp",

        ("col_action", Lang::En) => "Action",
        ("col_action", Lang::Es) => "Acción",
        ("col_action", Lang::De) => "Aktion",
        ("col_action", Lang::Fr) => "Action",
        ("col_action", Lang::Sv) => "Åtgärd",

        ("col_color", Lang::En) => "Color",
        ("col_color", Lang::Es) => "Color",
        ("col_color", Lang::De) => "Farbe",
        ("col_color", Lang::Fr) => "Couleur",
        ("col_color", Lang::Sv) => "Färg",

        ("col_name", Lang::En) => "Name",
        ("col_name", Lang::Es) => "Nombre",
        ("col_name", Lang::De) => "Name",
        ("col_name", Lang::Fr) => "Nom",
        ("col_name", Lang::Sv) => "Namn",

        ("col_type", Lang::En) => "Type",
        ("col_type", Lang::Es) => "Tipo",
        ("col_type", Lang::De) => "Typ",
        ("col_type", Lang::Fr) => "Type",
        ("col_type", Lang::Sv) => "Typ",

        ("col_freq", Lang::En) => "Frequency",
        ("col_freq", Lang::Es) => "Frecuencia",
        ("col_freq", Lang::De) => "Intervall",
        ("col_freq", Lang::Fr) => "Fréquence",
        ("col_freq", Lang::Sv) => "Frekvens",

        ("col_annual", Lang::En) => "Annual total",
        ("col_annual", Lang::Es) => "Total anual",
        ("col_annual", Lang::De) => "Jährlich",
        ("col_annual", Lang::Fr) => "Total annuel",
        ("col_annual", Lang::Sv) => "Årsbelopp",

        ("col_budget_mo", Lang::En) => "Budget / month",
        ("col_budget_mo", Lang::Es) => "Presupuesto / mes",
        ("col_budget_mo", Lang::De) => "Budget / Monat",
        ("col_budget_mo", Lang::Fr) => "Budget / mois",
        ("col_budget_mo", Lang::Sv) => "Budget / månad",

        ("tag_recurring", Lang::En) => "Recurring",
        ("tag_recurring", Lang::Es) => "Recurrente",
        ("tag_recurring", Lang::De) => "Wiederkehrend",
        ("tag_recurring", Lang::Fr) => "Récurrent",
        ("tag_recurring", Lang::Sv) => "Återkommande",

        ("tag_split", Lang::En) => "Split",
        ("tag_split", Lang::Es) => "Dividido",
        ("tag_split", Lang::De) => "Geteilt",
        ("tag_split", Lang::Fr) => "Partagé",
        ("tag_split", Lang::Sv) => "Delad",

        ("tag_shared", Lang::En) => "Shared",
        ("tag_shared", Lang::Es) => "Hogar",
        ("tag_shared", Lang::De) => "Gemeinsam",
        ("tag_shared", Lang::Fr) => "Commun",
        ("tag_shared", Lang::Sv) => "Gemensam",

        ("expense_opt", Lang::En) => "Expense (-)",
        ("expense_opt", Lang::Es) => "Gasto (-)",
        ("expense_opt", Lang::De) => "Ausgabe (-)",
        ("expense_opt", Lang::Fr) => "Dépense (-)",
        ("expense_opt", Lang::Sv) => "Utgift (-)",

        ("income_opt", Lang::En) => "Income (+)",
        ("income_opt", Lang::Es) => "Ingreso (+)",
        ("income_opt", Lang::De) => "Einnahme (+)",
        ("income_opt", Lang::Fr) => "Revenu (+)",
        ("income_opt", Lang::Sv) => "Inkomst (+)",

        // Forecast & Net Worth
        ("whatif_title", Lang::En) => "What-If Scenario Simulator",
        ("whatif_title", Lang::Es) => "Simulador de escenarios «¿Qué pasaría si?»",
        ("whatif_title", Lang::De) => "Was-wäre-wenn-Simulator",
        ("whatif_title", Lang::Fr) => "Simulateur de scénarios « Et si ? »",
        ("whatif_title", Lang::Sv) => "Tänk-om-simulator (What-If)",

        ("whatif_sub", Lang::En) => "Test changes safely without modifying your live budget data.",
        ("whatif_sub", Lang::Es) => "Prueba cambios sin modificar los datos reales de tu presupuesto.",
        ("whatif_sub", Lang::De) => "Teste Änderungen sicher, ohne deine echten Budgetdaten zu verändern.",
        ("whatif_sub", Lang::Fr) => "Testez des scénarios sans modifier vos données réelles.",
        ("whatif_sub", Lang::Sv) => "Testa förändringar fritt utan att ändra din riktiga budgetdata.",

        ("networth_title", Lang::En) => "Net Worth (Assets vs. Liabilities)",
        ("networth_title", Lang::Es) => "Patrimonio neto (Activos vs. Pasivos)",
        ("networth_title", Lang::De) => "Nettovermögen (Vermögen vs. Schulden)",
        ("networth_title", Lang::Fr) => "Patrimoine net (Actifs vs. Dettes)",
        ("networth_title", Lang::Sv) => "Nettoförmögenhet (Tillgångar & Skulder)",

        ("assets", Lang::En) => "Assets",
        ("assets", Lang::Es) => "Activos",
        ("assets", Lang::De) => "Vermögen",
        ("assets", Lang::Fr) => "Actifs",
        ("assets", Lang::Sv) => "Tillgångar",

        ("liabilities", Lang::En) => "Liabilities",
        ("liabilities", Lang::Es) => "Pasivos",
        ("liabilities", Lang::De) => "Schulden",
        ("liabilities", Lang::Fr) => "Dettes",
        ("liabilities", Lang::Sv) => "Skulder",

        ("net_worth", Lang::En) => "Net Worth",
        ("net_worth", Lang::Es) => "Patrimonio neto",
        ("net_worth", Lang::De) => "Nettovermögen",
        ("net_worth", Lang::Fr) => "Patrimoine net",
        ("net_worth", Lang::Sv) => "Nettoförmögenhet",

        // Settings
        ("settings_title", Lang::En) => "Settings & Preferences",
        ("settings_title", Lang::Es) => "Ajustes y Preferencias",
        ("settings_title", Lang::De) => "Einstellungen & Präferenzen",
        ("settings_title", Lang::Fr) => "Paramètres et Préférences",
        ("settings_title", Lang::Sv) => "Inställningar",

        ("settings_lang", Lang::En) => "Language",
        ("settings_lang", Lang::Es) => "Idioma",
        ("settings_lang", Lang::De) => "Sprache",
        ("settings_lang", Lang::Fr) => "Langue",
        ("settings_lang", Lang::Sv) => "Språk",

        ("settings_currency", Lang::En) => "Default currency",
        ("settings_currency", Lang::Es) => "Moneda predeterminada",
        ("settings_currency", Lang::De) => "Standardwährung",
        ("settings_currency", Lang::Fr) => "Devise par défaut",
        ("settings_currency", Lang::Sv) => "Standardvaluta",

        ("settings_secondary_currency", Lang::En) => "Secondary display currency (optional)",
        ("settings_secondary_currency", Lang::Es) => "Moneda secundaria (opcional)",
        ("settings_secondary_currency", Lang::De) => "Zweite Anzeigewährung (optional)",
        ("settings_secondary_currency", Lang::Fr) => "Devise secondaire (optionnel)",
        ("settings_secondary_currency", Lang::Sv) => "Sekundär visningsvaluta (valfritt)",

        ("settings_data_title", Lang::En) => "Data Portability & Privacy",
        ("settings_data_title", Lang::Es) => "Portabilidad de datos y Privacidad",
        ("settings_data_title", Lang::De) => "Datenportabilität & Datenschutz",
        ("settings_data_title", Lang::Fr) => "Portabilité des données et Confidentialité",
        ("settings_data_title", Lang::Sv) => "Dataexport, Säkerhetskopia & Integritet",

        ("settings_privacy_note", Lang::En) => "100% local & offline. Your financial data never leaves this computer.",
        ("settings_privacy_note", Lang::Es) => "100% local y sin conexión. Tus datos financieros nunca salen de este equipo.",
        ("settings_privacy_note", Lang::De) => "100 % lokal & offline. Deine Finanzdaten verlassen niemals diesen Computer.",
        ("settings_privacy_note", Lang::Fr) => "100 % local et hors ligne. Vos données financières ne quittent jamais cet ordinateur.",
        ("settings_privacy_note", Lang::Sv) => "100 % lokalt och offline. Din ekonomidata lämnar aldrig den här datorn.",

        ("btn_export_csv", Lang::En) => "Export CSV",
        ("btn_export_csv", Lang::Es) => "Exportar CSV",
        ("btn_export_csv", Lang::De) => "CSV exportieren",
        ("btn_export_csv", Lang::Fr) => "Exporter CSV",
        ("btn_export_csv", Lang::Sv) => "Exportera CSV",

        ("btn_save_backup", Lang::En) => "Save JSON backup",
        ("btn_save_backup", Lang::Es) => "Guardar copia JSON",
        ("btn_save_backup", Lang::De) => "JSON-Backup speichern",
        ("btn_save_backup", Lang::Fr) => "Sauvegarder JSON",
        ("btn_save_backup", Lang::Sv) => "Spara JSON-kopia",

        ("btn_restore_backup", Lang::En) => "Restore JSON backup",
        ("btn_restore_backup", Lang::Es) => "Restaurar copia JSON",
        ("btn_restore_backup", Lang::De) => "JSON-Backup laden",
        ("btn_restore_backup", Lang::Fr) => "Restaurer JSON",
        ("btn_restore_backup", Lang::Sv) => "Återställ JSON-kopia",

        ("btn_clear_all", Lang::En) => "Clear all transactions",
        ("btn_clear_all", Lang::Es) => "Borrar transacciones",
        ("btn_clear_all", Lang::De) => "Alle Transaktionen löschen",
        ("btn_clear_all", Lang::Fr) => "Effacer les transactions",
        ("btn_clear_all", Lang::Sv) => "Rensa alla transaktioner",

        ("btn_refresh", Lang::En) => "Refresh list",
        ("btn_refresh", Lang::Es) => "Actualizar lista",
        ("btn_refresh", Lang::De) => "Liste aktualisieren",
        ("btn_refresh", Lang::Fr) => "Actualiser la liste",
        ("btn_refresh", Lang::Sv) => "Uppdatera lista",

        ("btn_restore_dismissed", Lang::En) => "Show dismissed",
        ("btn_restore_dismissed", Lang::Es) => "Mostrar descartados",
        ("btn_restore_dismissed", Lang::De) => "Verworfene zeigen",
        ("btn_restore_dismissed", Lang::Fr) => "Afficher ignorés",
        ("btn_restore_dismissed", Lang::Sv) => "Visa avfärdade",

        ("local_badge", Lang::En) => "Saved 100% locally on this PC",
        ("local_badge", Lang::Es) => "Guardado 100% local en este PC",
        ("local_badge", Lang::De) => "100% lokal auf diesem PC gespeichert",
        ("local_badge", Lang::Fr) => "Enregistré 100% localement ici",
        ("local_badge", Lang::Sv) => "Sparas 100% lokalt på datorn",

        ("settings_privacy_long", Lang::En) => "Everything you enter or import is saved automatically and 100% locally on this computer. No cloud servers, no accounts, and no data ever leaves your device.",
        ("settings_privacy_long", Lang::Es) => "Todo lo que ingreses o importes se guarda automáticamente y 100% de forma local en este equipo. Sin nube, sin cuentas y sin enviar datos fuera de tu dispositivo.",
        ("settings_privacy_long", Lang::De) => "Alles, was du eingibst oder importierst, wird automatisch und 100% lokal auf diesem Computer gespeichert. Keine Cloud, kein Konto und keine Datenübertragung.",
        ("settings_privacy_long", Lang::Fr) => "Tout ce que vous saisissez ou importez est enregistré automatiquement et 100% localement sur cet ordinateur. Aucun cloud, aucun compte, aucune donnée envoyée.",
        ("settings_privacy_long", Lang::Sv) => "Allt du lägger in eller importerar sparas automatiskt och 100% lokalt på den här datorn. Ingen molntjänst, inget konto och ingen data lämnar någonsin din dator.",

        ("btn_open_folder", Lang::En) => "Open data folder",
        ("btn_open_folder", Lang::Es) => "Abrir carpeta",
        ("btn_open_folder", Lang::De) => "Ordner öffnen",
        ("btn_open_folder", Lang::Fr) => "Ouvrir le dossier",
        ("btn_open_folder", Lang::Sv) => "Öppna mapp",

        _ => "",
    }
}

/// Translates built-in default category names across all 5 languages while preserving custom renames.
pub fn localize_category_name<'a>(lang: Lang, cat_id: &str, stored_name: &'a str) -> &'a str {
    let is_default = matches!(
        (cat_id, stored_name),
        ("cat_lon", "Lön")
            | ("cat_ovrig_inkomst", "Övrig inkomst")
            | ("cat_hyra", "Hyra & Boende")
            | ("cat_lan", "Lån & Amortering")
            | ("cat_mat", "Mat & Dagligvaror")
            | ("cat_el", "El & Drift")
            | ("cat_mobil", "Mobil & Bredband")
            | ("cat_transport", "Transport & Bil")
            | ("cat_abonnemang", "Abonnemang")
            | ("cat_restaurang", "Restaurang & Café")
            | ("cat_forsakring", "Försäkring")
            | ("cat_halsa", "Träning & Hälsa")
            | ("cat_shopping", "Shopping & Hem")
            | ("cat_sparande", "Sparande")
            | ("cat_ovrigt", "Övrigt")
    );
    if !is_default || lang == Lang::Sv {
        return stored_name;
    }

    match (cat_id, lang) {
        ("cat_lon", Lang::En) => "Salary",
        ("cat_lon", Lang::Es) => "Salario",
        ("cat_lon", Lang::De) => "Gehalt",
        ("cat_lon", Lang::Fr) => "Salaire",

        ("cat_ovrig_inkomst", Lang::En) => "Other Income",
        ("cat_ovrig_inkomst", Lang::Es) => "Otros ingresos",
        ("cat_ovrig_inkomst", Lang::De) => "Sonstige Einnahmen",
        ("cat_ovrig_inkomst", Lang::Fr) => "Autres revenus",

        ("cat_hyra", Lang::En) => "Rent & Housing",
        ("cat_hyra", Lang::Es) => "Alquiler y Vivienda",
        ("cat_hyra", Lang::De) => "Miete & Wohnen",
        ("cat_hyra", Lang::Fr) => "Loyer & Logement",

        ("cat_lan", Lang::En) => "Loans & Mortgage",
        ("cat_lan", Lang::Es) => "Préstamos e Hipoteca",
        ("cat_lan", Lang::De) => "Kredite & Hypothek",
        ("cat_lan", Lang::Fr) => "Prêts & Hypothèque",

        ("cat_mat", Lang::En) => "Groceries",
        ("cat_mat", Lang::Es) => "Supermercado",
        ("cat_mat", Lang::De) => "Lebensmittel",
        ("cat_mat", Lang::Fr) => "Courses",

        ("cat_el", Lang::En) => "Electricity & Utilities",
        ("cat_el", Lang::Es) => "Luz y Suministros",
        ("cat_el", Lang::De) => "Strom & Nebenkosten",
        ("cat_el", Lang::Fr) => "Électricité & Charges",

        ("cat_mobil", Lang::En) => "Phone & Internet",
        ("cat_mobil", Lang::Es) => "Móvil e Internet",
        ("cat_mobil", Lang::De) => "Mobilfunk & Internet",
        ("cat_mobil", Lang::Fr) => "Téléphone & Internet",

        ("cat_transport", Lang::En) => "Transport & Car",
        ("cat_transport", Lang::Es) => "Transporte y Coche",
        ("cat_transport", Lang::De) => "Transport & Auto",
        ("cat_transport", Lang::Fr) => "Transport & Voiture",

        ("cat_abonnemang", Lang::En) => "Subscriptions",
        ("cat_abonnemang", Lang::Es) => "Suscripciones",
        ("cat_abonnemang", Lang::De) => "Abonnements",
        ("cat_abonnemang", Lang::Fr) => "Abonnements",

        ("cat_restaurang", Lang::En) => "Dining & Café",
        ("cat_restaurang", Lang::Es) => "Restaurantes y Café",
        ("cat_restaurang", Lang::De) => "Restaurant & Café",
        ("cat_restaurang", Lang::Fr) => "Restaurants & Café",

        ("cat_forsakring", Lang::En) => "Insurance",
        ("cat_forsakring", Lang::Es) => "Seguros",
        ("cat_forsakring", Lang::De) => "Versicherungen",
        ("cat_forsakring", Lang::Fr) => "Assurances",

        ("cat_halsa", Lang::En) => "Health & Fitness",
        ("cat_halsa", Lang::Es) => "Salud y Deporte",
        ("cat_halsa", Lang::De) => "Gesundheit & Fitness",
        ("cat_halsa", Lang::Fr) => "Santé & Sport",

        ("cat_shopping", Lang::En) => "Shopping & Home",
        ("cat_shopping", Lang::Es) => "Compras y Hogar",
        ("cat_shopping", Lang::De) => "Shopping & Haushalt",
        ("cat_shopping", Lang::Fr) => "Achats & Maison",

        ("cat_sparande", Lang::En) => "Savings",
        ("cat_sparande", Lang::Es) => "Ahorro",
        ("cat_sparande", Lang::De) => "Sparen",
        ("cat_sparande", Lang::Fr) => "Épargne",

        ("cat_ovrigt", Lang::En) => "Other",
        ("cat_ovrigt", Lang::Es) => "Otros",
        ("cat_ovrigt", Lang::De) => "Sonstiges",
        ("cat_ovrigt", Lang::Fr) => "Autres",

        _ => stored_name,
    }
}

/// Translates demo/seed transaction descriptions dynamically when the user hasn't renamed them.
pub fn localize_demo_tx<'a>(lang: Lang, sample_key: Option<&str>, stored: &'a str) -> &'a str {
    let Some(k) = sample_key else {
        return stored;
    };
    match (k, lang) {
        ("demo_salary", Lang::Sv) => "Lön — Nordic Tech AB",
        ("demo_salary", Lang::En) => "Salary — Nordic Tech",
        ("demo_salary", Lang::Es) => "Salario — Nordic Tech",
        ("demo_salary", Lang::De) => "Gehalt — Nordic Tech",
        ("demo_salary", Lang::Fr) => "Salaire — Nordic Tech",

        ("demo_rent", Lang::Sv) => "Hyra — HSB Bostadsrätt",
        ("demo_rent", Lang::En) => "Rent — Apartment Association",
        ("demo_rent", Lang::Es) => "Alquiler — Vivienda",
        ("demo_rent", Lang::De) => "Miete — Wohnungsbau",
        ("demo_rent", Lang::Fr) => "Loyer — Résidence",

        ("demo_mortgage", Lang::Sv) => "Bolån — SBAB",
        ("demo_mortgage", Lang::En) => "Mortgage — Home Loan",
        ("demo_mortgage", Lang::Es) => "Hipoteca — Préstamo",
        ("demo_mortgage", Lang::De) => "Hypothek — Hauskredit",
        ("demo_mortgage", Lang::Fr) => "Prêt immobilier",

        ("demo_electric", Lang::Sv) => "El — Vattenfall",
        ("demo_electric", Lang::En) => "Electricity — Utility Co.",
        ("demo_electric", Lang::Es) => "Electricidad — Suministro",
        ("demo_electric", Lang::De) => "Strom — Energieversorger",
        ("demo_electric", Lang::Fr) => "Électricité — Fournisseur",

        ("demo_internet", Lang::Sv) => "Bredband & Mobil — Telia",
        ("demo_internet", Lang::En) => "Internet & Mobile Plan",
        ("demo_internet", Lang::Es) => "Internet y Móvil",
        ("demo_internet", Lang::De) => "Internet & Mobilfunk",
        ("demo_internet", Lang::Fr) => "Internet & Forfait mobile",

        ("demo_spotify", Lang::Sv) => "Spotify Abonnemang",
        ("demo_spotify", Lang::En) => "Spotify Subscription",
        ("demo_spotify", Lang::Es) => "Suscripción Spotify",
        ("demo_spotify", Lang::De) => "Spotify Abo",
        ("demo_spotify", Lang::Fr) => "Abonnement Spotify",

        ("demo_netflix", Lang::Sv) => "Netflix Streaming",
        ("demo_netflix", Lang::En) => "Netflix Streaming",
        ("demo_netflix", Lang::Es) => "Netflix Streaming",
        ("demo_netflix", Lang::De) => "Netflix Streaming",
        ("demo_netflix", Lang::Fr) => "Netflix Streaming",

        ("demo_insurance", Lang::Sv) => "Hemförsäkring — Trygg-Hansa",
        ("demo_insurance", Lang::En) => "Home Insurance",
        ("demo_insurance", Lang::Es) => "Seguro del hogar",
        ("demo_insurance", Lang::De) => "Hausratversicherung",
        ("demo_insurance", Lang::Fr) => "Assurance habitation",

        ("demo_gym", Lang::Sv) => "Gymmedlemskap — SATS",
        ("demo_gym", Lang::En) => "Gym Membership",
        ("demo_gym", Lang::Es) => "Gimnasio mensual",
        ("demo_gym", Lang::De) => "Fitnessstudio",
        ("demo_gym", Lang::Fr) => "Salle de sport",

        ("demo_transit", Lang::Sv) => "Kollektivtrafik månadskort",
        ("demo_transit", Lang::En) => "Monthly Transit Pass",
        ("demo_transit", Lang::Es) => "Abono transporte mensual",
        ("demo_transit", Lang::De) => "Monatsticket ÖPNV",
        ("demo_transit", Lang::Fr) => "Pass transport mensuel",

        ("demo_savings", Lang::Sv) => "Månadssparande — Indexfond",
        ("demo_savings", Lang::En) => "Monthly Index Fund Savings",
        ("demo_savings", Lang::Es) => "Ahorro mensual en fondos",
        ("demo_savings", Lang::De) => "Monatlicher ETF-Sparplan",
        ("demo_savings", Lang::Fr) => "Épargne mensuelle ETF",

        ("demo_groceries_1", Lang::Sv) => "ICA Maxi Stormarknad",
        ("demo_groceries_1", Lang::En) => "Fresh Market Groceries",
        ("demo_groceries_1", Lang::Es) => "Supermercado Central",
        ("demo_groceries_1", Lang::De) => "Supermarkt Einkauf",
        ("demo_groceries_1", Lang::Fr) => "Supermarché Courses",

        ("demo_groceries_2", Lang::Sv) => "Willys Hemma",
        ("demo_groceries_2", Lang::En) => "Neighborhood Grocer",
        ("demo_groceries_2", Lang::Es) => "Mercado del Barrio",
        ("demo_groceries_2", Lang::De) => "Biomarkt",
        ("demo_groceries_2", Lang::Fr) => "Épicerie locale",

        ("demo_cafe", Lang::Sv) => "Café & Fika",
        ("demo_cafe", Lang::En) => "Coffee & Bakery",
        ("demo_cafe", Lang::Es) => "Cafetería y Panadería",
        ("demo_cafe", Lang::De) => "Café & Bäckerei",
        ("demo_cafe", Lang::Fr) => "Café & Boulangerie",

        ("demo_dining", Lang::Sv) => "Restaurangmiddag",
        ("demo_dining", Lang::En) => "Dinner Out",
        ("demo_dining", Lang::Es) => "Cena en restaurante",
        ("demo_dining", Lang::De) => "Abendessen im Restaurant",
        ("demo_dining", Lang::Fr) => "Dîner au restaurant",

        ("demo_home", Lang::Sv) => "IKEA & Heminredning",
        ("demo_home", Lang::En) => "IKEA & Home Goods",
        ("demo_home", Lang::Es) => "IKEA y Hogar",
        ("demo_home", Lang::De) => "IKEA & Haushalt",
        ("demo_home", Lang::Fr) => "IKEA & Maison",

        ("demo_refund", Lang::Sv) => "Skatteåterbäring",
        ("demo_refund", Lang::En) => "Tax Refund",
        ("demo_refund", Lang::Es) => "Devolución de impuestos",
        ("demo_refund", Lang::De) => "Steuererstattung",
        ("demo_refund", Lang::Fr) => "Remboursement d'impôt",

        _ => stored,
    }
}

pub fn localize_demo_goal<'a>(lang: Lang, goal_id: &str, stored: &'a str) -> &'a str {
    match (goal_id, lang) {
        ("goal_buffert", Lang::Sv) => "Buffert",
        ("goal_buffert", Lang::En) => "Emergency Fund",
        ("goal_buffert", Lang::Es) => "Fondo de emergencia",
        ("goal_buffert", Lang::De) => "Notgroschen",
        ("goal_buffert", Lang::Fr) => "Fonds d'urgence",

        ("goal_semester", Lang::Sv) => "Semesterresa",
        ("goal_semester", Lang::En) => "Vacation Fund",
        ("goal_semester", Lang::Es) => "Viaje de vacaciones",
        ("goal_semester", Lang::De) => "Urlaubskasse",
        ("goal_semester", Lang::Fr) => "Budget vacances",

        ("goal_car", Lang::Sv) => "Bilservice & Däck (Sinking Fund)",
        ("goal_car", Lang::En) => "Car Maintenance (Sinking Fund)",
        ("goal_car", Lang::Es) => "Mantenimiento del coche",
        ("goal_car", Lang::De) => "Auto-Rücklage (Sinking Fund)",
        ("goal_car", Lang::Fr) => "Entretien voiture (Réserve)",

        _ => stored,
    }
}

pub fn localize_demo_account<'a>(lang: Lang, id: &str, stored: &'a str) -> &'a str {
    match (id, lang) {
        ("acc_checking", Lang::Sv) => "Lönekonto",
        ("acc_checking", Lang::En) => "Checking Account",
        ("acc_checking", Lang::Es) => "Cuenta corriente",
        ("acc_checking", Lang::De) => "Girokonto",
        ("acc_checking", Lang::Fr) => "Compte courant",

        ("acc_savings", Lang::Sv) => "Sparkonto & Indexfonder",
        ("acc_savings", Lang::En) => "Savings & Index Funds",
        ("acc_savings", Lang::Es) => "Ahorros y Fondos",
        ("acc_savings", Lang::De) => "Sparkonto & ETFs",
        ("acc_savings", Lang::Fr) => "Épargne & Fonds",

        ("acc_mortgage", Lang::Sv) => "Bolån",
        ("acc_mortgage", Lang::En) => "Home Mortgage",
        ("acc_mortgage", Lang::Es) => "Hipoteca",
        ("acc_mortgage", Lang::De) => "Immobilienkredit",
        ("acc_mortgage", Lang::Fr) => "Prêt immobilier",

        ("acc_student", Lang::Sv) => "Studielån (CSN)",
        ("acc_student", Lang::En) => "Student Loan",
        ("acc_student", Lang::Es) => "Préstamo estudiantil",
        ("acc_student", Lang::De) => "Studienkredit",
        ("acc_student", Lang::Fr) => "Prêt étudiant",

        _ => stored,
    }
}

pub fn localize_frequency(lang: Lang, freq: &str) -> &'static str {
    let norm = match freq {
        "Veckovis" | "Weekly" | "Semanal" | "Wöchentlich" | "Hebdomadaire" => "w",
        "Kvartalsvis" | "Quarterly" | "Trimestral" | "Quartalsweise" | "Trimestriel" => "q",
        "Årlig" | "Yearly" | "Anual" | "Jährlich" | "Annuel" => "y",
        _ => "m",
    };
    match (norm, lang) {
        ("w", Lang::En) => "Weekly",
        ("w", Lang::Es) => "Semanal",
        ("w", Lang::De) => "Wöchentlich",
        ("w", Lang::Fr) => "Hebdomadaire",
        ("w", Lang::Sv) => "Veckovis",

        ("q", Lang::En) => "Quarterly",
        ("q", Lang::Es) => "Trimestral",
        ("q", Lang::De) => "Quartalsweise",
        ("q", Lang::Fr) => "Trimestriel",
        ("q", Lang::Sv) => "Kvartalsvis",

        ("y", Lang::En) => "Yearly",
        ("y", Lang::Es) => "Anual",
        ("y", Lang::De) => "Jährlich",
        ("y", Lang::Fr) => "Annuel",
        ("y", Lang::Sv) => "Årlig",

        (_, Lang::En) => "Monthly",
        (_, Lang::Es) => "Mensual",
        (_, Lang::De) => "Monatlich",
        (_, Lang::Fr) => "Mensuel",
        (_, Lang::Sv) => "Månadsvis",
    }
}

pub fn localize_kind(lang: Lang, kind: &str) -> &'static str {
    match (kind, lang) {
        ("income", Lang::En) => "Income",
        ("income", Lang::Es) => "Ingreso",
        ("income", Lang::De) => "Einnahme",
        ("income", Lang::Fr) => "Revenu",
        ("income", Lang::Sv) => "Inkomst",

        ("savings", Lang::En) => "Savings",
        ("savings", Lang::Es) => "Ahorro",
        ("savings", Lang::De) => "Sparen",
        ("savings", Lang::Fr) => "Épargne",
        ("savings", Lang::Sv) => "Sparande",

        (_, Lang::En) => "Expense",
        (_, Lang::Es) => "Gasto",
        (_, Lang::De) => "Ausgabe",
        (_, Lang::Fr) => "Dépense",
        (_, Lang::Sv) => "Utgift",
    }
}

pub fn localize_budget_mode(lang: Lang, mode: &str) -> &'static str {
    match mode {
        "zero_based" => tr(lang, "mode_zero_based"),
        "safe_to_spend" => tr(lang, "mode_safe_to_spend"),
        _ => tr(lang, "mode_503020"),
    }
}
