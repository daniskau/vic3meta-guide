use egui::{Color32, Context, CornerRadius, FontId, Frame, Margin, RichText, Stroke, Ui, Visuals};

// Victorian Grand Strategy Dark Palette
pub const BG_CANVAS: Color32 = Color32::from_rgb(0x12, 0x15, 0x1C);
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(0x16, 0x1A, 0x24);
pub const BG_CARD: Color32 = Color32::from_rgb(0x1A, 0x1F, 0x2B);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(0x22, 0x29, 0x38);
pub const BG_INPUT: Color32 = Color32::from_rgb(0x10, 0x13, 0x1A);

pub const ACCENT_GOLD: Color32 = Color32::from_rgb(0xD4, 0xAF, 0x37);
pub const ACCENT_GOLD_SOFT: Color32 = Color32::from_rgb(0x36, 0x2F, 0x1C);
pub const BORDER_BRASS: Color32 = Color32::from_rgb(0x4A, 0x42, 0x2B);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x2B, 0x33, 0x45);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xEA, 0xE4, 0xD3);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xB4, 0xBC, 0xCA);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x88, 0x92, 0xA4);

pub const COLOR_EMERALD: Color32 = Color32::from_rgb(0x4C, 0xAF, 0x78);
pub const COLOR_EMERALD_BG: Color32 = Color32::from_rgb(0x18, 0x2D, 0x22);
pub const COLOR_AMBER: Color32 = Color32::from_rgb(0xE5, 0xA9, 0x3C);
pub const COLOR_AMBER_BG: Color32 = Color32::from_rgb(0x33, 0x27, 0x14);
pub const COLOR_CRIMSON: Color32 = Color32::from_rgb(0xD1, 0x54, 0x54);
pub const COLOR_CRIMSON_BG: Color32 = Color32::from_rgb(0x33, 0x1A, 0x1C);
pub const COLOR_BLUE: Color32 = Color32::from_rgb(0x5B, 0x9B, 0xD5);
pub const COLOR_BLUE_BG: Color32 = Color32::from_rgb(0x18, 0x26, 0x38);

pub fn apply_theme(ctx: &Context) {
    let mut visuals = Visuals::dark();
    visuals.window_fill = BG_CARD;
    visuals.panel_fill = BG_CANVAS;
    visuals.faint_bg_color = BG_SIDEBAR;
    visuals.extreme_bg_color = BG_INPUT;
    visuals.code_bg_color = BG_INPUT;

    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x2B, 0x33, 0x46);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT_GOLD);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = ACCENT_GOLD_SOFT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5, ACCENT_GOLD);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, ACCENT_GOLD);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    visuals.selection.bg_fill = ACCENT_GOLD_SOFT;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT_GOLD);

    visuals.window_stroke = Stroke::new(1.0, BORDER_BRASS);
    visuals.window_corner_radius = CornerRadius::same(8);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    style.spacing.window_margin = Margin::same(12);
    ctx.set_style(style);
}

pub fn card_frame() -> Frame {
    Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(14))
}

pub fn gold_card_frame() -> Frame {
    Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0, BORDER_BRASS))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(14))
}

pub fn subtle_box() -> Frame {
    Frame::new()
        .fill(BG_INPUT)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(10))
}

pub fn pill_badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) {
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, fg.linear_multiply(0.55)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(11.0).strong().color(fg));
        });
}

pub fn tier_badge(ui: &mut Ui, tier: &str) {
    let (fg, bg) = match tier {
        "S" | "S+" => (ACCENT_GOLD, ACCENT_GOLD_SOFT),
        "A" => (COLOR_EMERALD, COLOR_EMERALD_BG),
        "B" => (COLOR_BLUE, COLOR_BLUE_BG),
        _ => (COLOR_AMBER, COLOR_AMBER_BG),
    };
    pill_badge(ui, &format!("TIER {}", tier), fg, bg);
}

pub fn metric_tile(ui: &mut Ui, label: &str, value: &str, sub: &str, accent: Color32) {
    Frame::new()
        .fill(BG_ELEVATED)
        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_min_width(140.0);
            ui.label(RichText::new(label).size(11.0).color(TEXT_MUTED));
            ui.label(
                RichText::new(value)
                    .font(FontId::proportional(20.0))
                    .strong()
                    .color(accent),
            );
            if !sub.is_empty() {
                ui.label(RichText::new(sub).size(11.0).color(TEXT_SECONDARY));
            }
        });
}

pub fn verdict_box(ui: &mut Ui, title: &str, body: &str, fg: Color32, bg: Color32) {
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, fg.linear_multiply(0.65)))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.label(RichText::new(title).strong().size(13.5).color(fg));
            ui.add_space(2.0);
            ui.label(RichText::new(body).size(12.5).color(TEXT_PRIMARY));
        });
}

pub fn section_heading(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(FontId::proportional(15.5))
            .strong()
            .color(ACCENT_GOLD),
    );
}
