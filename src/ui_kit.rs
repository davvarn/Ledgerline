use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Frame, Id, Layout, Margin, Order, RichText,
    Shadow, Stroke, StrokeKind, Ui, Vec2,
};

// ============================================================================
// Shared Design Tokens & Control Dimensions
// ============================================================================
pub const INPUT_HEIGHT: f32 = 38.0;
pub const BUTTON_HEIGHT: f32 = 38.0;
pub const CONTROL_RADIUS: u8 = 9;
pub const CARD_RADIUS: u8 = 14;
pub const MODAL_RADIUS: u8 = 16;
pub const MODAL_PADDING: i8 = 24;
pub const FIELD_GAP: f32 = 14.0;
pub const COL_GAP: f32 = 16.0;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub surface_soft: Color32,
    pub input_bg: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub ink: Color32,
    pub ink_muted: Color32,
    pub placeholder: Color32,
    pub sidebar_bg: Color32,
    pub sidebar_active: Color32,
    pub sidebar_hover: Color32,
    pub sidebar_ink: Color32,
    pub sidebar_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub income: Color32,
    pub expense: Color32,
    pub expense_soft: Color32,
    pub warn: Color32,
    pub warn_bg: Color32,
    pub warn_border: Color32,
    pub shadow_alpha: u8,
}

impl Palette {
    pub fn light() -> Self {
        Self {
            bg: Color32::from_rgb(242, 245, 243),
            surface: Color32::from_rgb(255, 255, 255),
            surface_soft: Color32::from_rgb(236, 240, 238),
            input_bg: Color32::from_rgb(252, 253, 252),
            border: Color32::from_rgb(214, 223, 218),
            border_strong: Color32::from_rgb(186, 199, 192),
            ink: Color32::from_rgb(20, 31, 26),
            ink_muted: Color32::from_rgb(80, 96, 88),
            placeholder: Color32::from_rgb(130, 146, 138),
            sidebar_bg: Color32::from_rgb(18, 53, 43),
            sidebar_active: Color32::from_rgb(31, 88, 71),
            sidebar_hover: Color32::from_rgb(25, 71, 58),
            sidebar_ink: Color32::from_rgb(246, 250, 248),
            sidebar_muted: Color32::from_rgb(168, 198, 187),
            accent: Color32::from_rgb(24, 106, 82),
            accent_soft: Color32::from_rgb(230, 244, 238),
            income: Color32::from_rgb(18, 130, 78),
            expense: Color32::from_rgb(198, 56, 46),
            expense_soft: Color32::from_rgb(253, 236, 234),
            warn: Color32::from_rgb(184, 104, 12),
            warn_bg: Color32::from_rgb(255, 248, 235),
            warn_border: Color32::from_rgb(244, 206, 146),
            shadow_alpha: 14,
        }
    }

    pub fn dark() -> Self {
        Self {
            bg: Color32::from_rgb(16, 22, 20),
            surface: Color32::from_rgb(24, 33, 29),
            surface_soft: Color32::from_rgb(33, 45, 40),
            input_bg: Color32::from_rgb(19, 27, 24),
            border: Color32::from_rgb(48, 65, 58),
            border_strong: Color32::from_rgb(68, 90, 81),
            ink: Color32::from_rgb(236, 243, 239),
            ink_muted: Color32::from_rgb(154, 174, 164),
            placeholder: Color32::from_rgb(112, 132, 122),
            sidebar_bg: Color32::from_rgb(12, 28, 23),
            sidebar_active: Color32::from_rgb(28, 76, 61),
            sidebar_hover: Color32::from_rgb(20, 52, 42),
            sidebar_ink: Color32::from_rgb(242, 248, 245),
            sidebar_muted: Color32::from_rgb(142, 174, 162),
            accent: Color32::from_rgb(46, 168, 126),
            accent_soft: Color32::from_rgb(24, 62, 50),
            income: Color32::from_rgb(56, 196, 128),
            expense: Color32::from_rgb(235, 98, 86),
            expense_soft: Color32::from_rgb(64, 30, 28),
            warn: Color32::from_rgb(235, 162, 56),
            warn_bg: Color32::from_rgb(54, 41, 20),
            warn_border: Color32::from_rgb(122, 86, 30),
            shadow_alpha: 45,
        }
    }
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
        (a.a() as f32 * inv + b.a() as f32 * t).round() as u8,
    )
}

pub fn card_frame(p: Palette) -> Frame {
    Frame::new()
        .fill(p.surface)
        .corner_radius(CornerRadius::same(CARD_RADIUS))
        .stroke(Stroke::new(1.0_f32, p.border))
        .shadow(Shadow {
            offset: [0, 3],
            blur: 12,
            spread: 0,
            color: Color32::from_black_alpha(p.shadow_alpha),
        })
        .inner_margin(Margin::same(20))
}

pub fn field_label(ui: &mut Ui, p: Palette, text: &str) {
    ui.label(RichText::new(text).size(13.0).strong().color(p.ink_muted));
    ui.add_space(4.0);
}

/// Consistent-height, comfortably padded single-line text input with crisp border,
/// smooth animated hover/focus highlight, and readable placeholder contrast.
pub fn styled_text_input(
    ui: &mut Ui,
    p: Palette,
    id_salt: &str,
    value: &mut String,
    hint: &str,
    width: f32,
) -> egui::Response {
    let focus_id = ui.make_persistent_id(id_salt);
    let is_focused = ui.memory(|m| m.has_focus(focus_id));
    let focus_t = ui
        .ctx()
        .animate_bool_with_time(focus_id.with("focus_anim"), is_focused, 0.14);

    let bg = lerp_color(p.input_bg, p.surface, focus_t);
    let border_col = lerp_color(p.border_strong, p.accent, focus_t);
    let border_w = 1.0_f32 + 0.8_f32 * focus_t;

    let frame = Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(CONTROL_RADIUS))
        .stroke(Stroke::new(border_w, border_col))
        .inner_margin(Margin::symmetric(12, 0));

    let mut inner_resp: Option<egui::Response> = None;
    let inner_w = (width - 24.0).max(40.0);

    let frame_resp = frame.show(ui, |ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(inner_w, INPUT_HEIGHT),
            Layout::left_to_right(Align::Center),
            |ui| {
                let edit = egui::TextEdit::singleline(value)
                    .id(focus_id)
                    .frame(false)
                    .desired_width(inner_w)
                    .font(FontId::proportional(14.5))
                    .text_color(p.ink)
                    .hint_text(RichText::new(hint).color(p.placeholder));
                inner_resp = Some(ui.add(edit));
            },
        );
    });

    let hovered = frame_resp.response.hovered();
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(focus_id.with("hover_anim"), hovered && !is_focused, 0.12);

    if hover_t > 0.01 {
        let h_col = lerp_color(p.border_strong, p.accent, hover_t);
        ui.painter().rect_stroke(
            frame_resp.response.rect,
            CornerRadius::same(CONTROL_RADIUS),
            Stroke::new(1.2_f32, h_col),
            StrokeKind::Inside,
        );
    }

    if focus_t > 0.01 {
        let halo_col = Color32::from_rgba_unmultiplied(
            p.accent.r(),
            p.accent.g(),
            p.accent.b(),
            (52.0 * focus_t).round() as u8,
        );
        ui.painter().rect_stroke(
            frame_resp.response.rect.expand(2.0),
            CornerRadius::same(CONTROL_RADIUS + 2),
            Stroke::new(2.0_f32, halo_col),
            StrokeKind::Outside,
        );
    }

    inner_resp.unwrap_or(frame_resp.response)
}

/// Clean single-bordered numeric DragValue with fixed width & height (no double border!).
pub fn styled_budget_input(
    ui: &mut Ui,
    p: Palette,
    value: &mut f64,
    suffix: &str,
    width: f32,
) -> egui::Response {
    ui.scope(|ui| {
        ui.spacing_mut().interact_size = Vec2::new(width, INPUT_HEIGHT);
        ui.spacing_mut().button_padding = Vec2::new(12.0, 8.0);
        let v = ui.visuals_mut();
        v.widgets.inactive.bg_fill = p.input_bg;
        v.widgets.inactive.weak_bg_fill = p.input_bg;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
        v.widgets.inactive.corner_radius = CornerRadius::same(CONTROL_RADIUS);
        v.widgets.hovered.bg_fill = p.surface;
        v.widgets.hovered.weak_bg_fill = p.surface;
        v.widgets.hovered.bg_stroke = Stroke::new(1.3_f32, p.accent);
        v.widgets.hovered.corner_radius = CornerRadius::same(CONTROL_RADIUS);
        v.widgets.active.bg_fill = p.surface;
        v.widgets.active.weak_bg_fill = p.surface;
        v.widgets.active.bg_stroke = Stroke::new(1.8_f32, p.accent);
        v.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.ink);
        v.widgets.active.corner_radius = CornerRadius::same(CONTROL_RADIUS);

        ui.add_sized(
            Vec2::new(width, INPUT_HEIGHT),
            egui::DragValue::new(value)
                .speed(50.0)
                .range(0.0..=500_000.0)
                .suffix(suffix),
        )
    })
    .inner
}

/// Consistent-height dropdown (ComboBox) aligned to `INPUT_HEIGHT` and `width`.
pub fn styled_combo<R>(
    ui: &mut Ui,
    p: Palette,
    id_salt: impl std::hash::Hash,
    selected_text: &str,
    width: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) {
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = INPUT_HEIGHT;
        ui.spacing_mut().button_padding = Vec2::new(12.0, 8.0);
        let v = ui.visuals_mut();
        v.widgets.inactive.bg_fill = p.input_bg;
        v.widgets.inactive.weak_bg_fill = p.input_bg;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
        v.widgets.inactive.corner_radius = CornerRadius::same(CONTROL_RADIUS);
        v.widgets.hovered.bg_fill = p.surface;
        v.widgets.hovered.weak_bg_fill = p.surface;
        v.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, p.accent);
        v.widgets.hovered.corner_radius = CornerRadius::same(CONTROL_RADIUS);
        v.widgets.open.bg_fill = p.surface;
        v.widgets.open.weak_bg_fill = p.surface;
        v.widgets.open.bg_stroke = Stroke::new(1.8_f32, p.accent);
        v.widgets.open.corner_radius = CornerRadius::same(CONTROL_RADIUS);

        egui::ComboBox::from_id_salt(id_salt)
            .selected_text(RichText::new(selected_text).size(14.5).color(p.ink))
            .width(width)
            .height(260.0)
            .show_ui(ui, add_contents);
    });
}

/// Clean 2-option segmented control for Expense / Income matching `INPUT_HEIGHT`.
pub fn segmented_type_toggle(
    ui: &mut Ui,
    p: Palette,
    is_income: &mut bool,
    expense_label: &str,
    income_label: &str,
    width: f32,
) {
    Frame::new()
        .fill(p.surface_soft)
        .corner_radius(CornerRadius::same(CONTROL_RADIUS))
        .stroke(Stroke::new(1.0_f32, p.border))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            ui.set_width((width - 6.0).max(80.0));
            let seg_w = ((width - 10.0) / 2.0).max(40.0);
            let seg_h = INPUT_HEIGHT - 6.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;

                let exp_active = !*is_income;
                let exp_btn = egui::Button::new(
                    RichText::new(expense_label)
                        .size(13.5)
                        .strong()
                        .color(if exp_active { p.expense } else { p.ink_muted }),
                )
                .fill(if exp_active { p.surface } else { Color32::TRANSPARENT })
                .stroke(if exp_active {
                    Stroke::new(1.0_f32, p.expense)
                } else {
                    Stroke::NONE
                })
                .corner_radius(CornerRadius::same(CONTROL_RADIUS - 2))
                .min_size(Vec2::new(seg_w, seg_h));
                if ui.add(exp_btn).clicked() {
                    *is_income = false;
                }

                let inc_active = *is_income;
                let inc_btn = egui::Button::new(
                    RichText::new(income_label)
                        .size(13.5)
                        .strong()
                        .color(if inc_active { p.income } else { p.ink_muted }),
                )
                .fill(if inc_active { p.surface } else { Color32::TRANSPARENT })
                .stroke(if inc_active {
                    Stroke::new(1.0_f32, p.income)
                } else {
                    Stroke::NONE
                })
                .corner_radius(CornerRadius::same(CONTROL_RADIUS - 2))
                .min_size(Vec2::new(seg_w, seg_h));
                if ui.add(inc_btn).clicked() {
                    *is_income = true;
                }
            });
        });
}

pub fn primary_button(ui: &mut Ui, p: Palette, label: &str) -> egui::Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .size(14.0)
            .strong()
            .color(Color32::WHITE),
    )
    .fill(p.accent)
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(CONTROL_RADIUS))
    .min_size(Vec2::new(96.0, BUTTON_HEIGHT));
    ui.add(btn)
}

pub fn secondary_button(ui: &mut Ui, p: Palette, label: &str) -> egui::Response {
    let btn = egui::Button::new(RichText::new(label).size(14.0).color(p.ink))
        .fill(p.surface)
        .stroke(Stroke::new(1.0_f32, p.border_strong))
        .corner_radius(CornerRadius::same(CONTROL_RADIUS))
        .min_size(Vec2::new(92.0, BUTTON_HEIGHT));
    ui.add(btn)
}

pub fn danger_button(ui: &mut Ui, p: Palette, label: &str) -> egui::Response {
    let btn = egui::Button::new(RichText::new(label).size(14.0).strong().color(p.expense))
        .fill(p.expense_soft)
        .stroke(Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(p.expense.r(), p.expense.g(), p.expense.b(), 80),
        ))
        .corner_radius(CornerRadius::same(CONTROL_RADIUS))
        .min_size(Vec2::new(88.0, BUTTON_HEIGHT));
    ui.add(btn)
}

/// Renders a modern centered modal card with an animated dimmed backdrop, custom integrated
/// header (with close X button), generous padding, and clean elevation.
pub fn modal_shell(
    ctx: &egui::Context,
    p: Palette,
    id: &str,
    title: &str,
    width: f32,
    add_body: impl FnOnce(&mut Ui),
) -> bool {
    let mut dismissed = false;

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        dismissed = true;
    }

    // Smooth fade-in backdrop
    let fade = ctx.animate_value_with_time(Id::new(format!("{}_fade", id)), 1.0_f32, 0.16);
    let alpha = (115.0 * fade).round() as u8;

    let screen = ctx.screen_rect();
    egui::Area::new(Id::new(format!("{}_backdrop", id)))
        .fixed_pos(screen.min)
        .order(Order::Middle)
        .interactable(true)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(14, 24, 20, alpha));
            if resp.clicked() {
                dismissed = true;
            }
        });

    let modal_frame = Frame::new()
        .fill(p.surface)
        .corner_radius(CornerRadius::same(MODAL_RADIUS))
        .stroke(Stroke::new(1.0_f32, p.border))
        .shadow(Shadow {
            offset: [0, 12],
            blur: 32,
            spread: 0,
            color: Color32::from_black_alpha((64.0 * fade).round() as u8),
        })
        .inner_margin(Margin::same(MODAL_PADDING));

    egui::Window::new(title)
        .id(Id::new(id))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .order(Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .min_width(width)
        .max_width(width)
        .frame(modal_frame)
        .show(ctx, |ui| {
            ui.set_width(width);
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).size(19.0).strong().color(p.ink));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let close_btn = egui::Button::new(
                        RichText::new("✕").size(15.0).color(p.ink_muted),
                    )
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(6))
                    .min_size(Vec2::splat(30.0));
                    if ui.add(close_btn).clicked() {
                        dismissed = true;
                    }
                });
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(16.0);

            add_body(ui);
        });

    dismissed
}
