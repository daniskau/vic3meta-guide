use egui::{
    pos2, vec2, Align2, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily,
    FontId, Frame, Margin, Rect, Response, RichText, Sense, Stroke, TextStyle, Ui, Visuals,
};

// Modern Neutral Dark Mode Palette (calm, high-contrast, easy on the eyes)
pub const BG_CANVAS: Color32 = Color32::from_rgb(0x12, 0x15, 0x1B);
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(0x17, 0x1B, 0x22);
pub const BG_CARD: Color32 = Color32::from_rgb(0x1C, 0x21, 0x2B);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(0x24, 0x2B, 0x38);
pub const BG_INPUT: Color32 = Color32::from_rgb(0x10, 0x13, 0x19);

pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(0x2D, 0x36, 0x46);
pub const BORDER_STRONG: Color32 = Color32::from_rgb(0x3E, 0x4A, 0x61);

pub const ACCENT_PRIMARY: Color32 = Color32::from_rgb(0x4C, 0x9A, 0xFF);
pub const ACCENT_PRIMARY_HOVER: Color32 = Color32::from_rgb(0x6E, 0xAE, 0xFF);
pub const ACCENT_PRIMARY_SOFT: Color32 = Color32::from_rgb(0x1A, 0x2B, 0x45);

pub const COLOR_GREEN: Color32 = Color32::from_rgb(0x3F, 0xB9, 0x7A);
pub const COLOR_GREEN_BG: Color32 = Color32::from_rgb(0x15, 0x2B, 0x21);

pub const COLOR_AMBER: Color32 = Color32::from_rgb(0xE5, 0xA9, 0x3C);
pub const COLOR_AMBER_BG: Color32 = Color32::from_rgb(0x2E, 0x24, 0x14);

pub const COLOR_CRIMSON: Color32 = Color32::from_rgb(0xE0, 0x5A, 0x5A);
pub const COLOR_CRIMSON_BG: Color32 = Color32::from_rgb(0x30, 0x19, 0x1B);

pub const COLOR_PURPLE: Color32 = Color32::from_rgb(0xA3, 0x7B, 0xF5);
pub const COLOR_PURPLE_BG: Color32 = Color32::from_rgb(0x24, 0x1C, 0x38);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xEE, 0xF2, 0xF7);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xB3, 0xBE, 0xCD);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x80, 0x8C, 0x9E);
pub const TEXT_ON_ACCENT: Color32 = Color32::from_rgb(0x0B, 0x12, 0x20);

pub const ZOOM_PRESETS: [f32; 4] = [1.0_f32, 1.15_f32, 1.30_f32, 1.45_f32];

pub fn apply_theme(ctx: &Context) {
    // Load native Windows 11 fonts (Segoe UI + Consolas) when available for crisp rendering
    // and full Unicode arrow/symbol coverage, falling back gracefully to egui's bundled fonts.
    let mut fonts = FontDefinitions::default();
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe_ui".to_owned(), FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe_ui".to_owned());
    }
    if let Ok(bytes) = std::fs::read("C:\\Windows\\Fonts\\consola.ttf") {
        fonts
            .font_data
            .insert("consolas".to_owned(), FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "consolas".to_owned());
    }
    ctx.set_fonts(fonts);

    let mut visuals = Visuals::dark();
    visuals.window_fill = BG_CARD;
    visuals.panel_fill = BG_CANVAS;
    visuals.faint_bg_color = BG_SIDEBAR;
    visuals.extreme_bg_color = BG_INPUT;
    visuals.code_bg_color = BG_INPUT;

    let ctrl_radius = CornerRadius::same(6);

    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = ctrl_radius;

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = ctrl_radius;

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x2B, 0x34, 0x45);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT_PRIMARY);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = ctrl_radius;

    visuals.widgets.active.bg_fill = ACCENT_PRIMARY_SOFT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, ACCENT_PRIMARY);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, ACCENT_PRIMARY);
    visuals.widgets.active.corner_radius = ctrl_radius;

    visuals.selection.bg_fill = ACCENT_PRIMARY_SOFT;
    visuals.selection.stroke = Stroke::new(1.2_f32, ACCENT_PRIMARY);

    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_STRONG);
    visuals.window_corner_radius = CornerRadius::same(8);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(12.5_f32, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(14.5_f32, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(14.0_f32, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(20.0_f32, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(13.5_f32, FontFamily::Monospace),
    );

    style.spacing.item_spacing = vec2(10.0_f32, 8.0_f32);
    style.spacing.button_padding = vec2(12.0_f32, 6.0_f32);
    style.spacing.window_margin = Margin::same(14);
    ctx.set_style(style);
}

pub fn num_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

pub fn card_frame() -> Frame {
    Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(16))
}

pub fn accent_card_frame() -> Frame {
    Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.2_f32, ACCENT_PRIMARY.linear_multiply(0.75_f32)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(16))
}

pub fn subtle_box() -> Frame {
    Frame::new()
        .fill(BG_INPUT)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(12))
}

pub fn card_panel<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    card_frame().show(ui, add_contents).inner
}

pub fn accent_panel<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    accent_card_frame().show(ui, add_contents).inner
}

pub fn select_card(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    selected: bool,
    recommended: bool,
    min_height: f32,
    add_contents: impl FnOnce(&mut Ui),
) -> Response {
    let base_fill = if selected {
        ACCENT_PRIMARY_SOFT
    } else {
        BG_INPUT
    };
    let base_border = if selected {
        ACCENT_PRIMARY
    } else if recommended {
        COLOR_GREEN.linear_multiply(0.8_f32)
    } else {
        BORDER_SUBTLE
    };

    let bg_idx = ui.painter().add(egui::Shape::Noop);
    let inner = Frame::new()
        .fill(Color32::TRANSPARENT)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if min_height > 0.0_f32 {
                ui.set_min_height(min_height);
            }
            add_contents(ui);
        });

    let rect = inner.response.rect;
    let resp = ui
        .interact(rect, ui.id().with(id_salt), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);

    let fill = if resp.hovered() && !selected {
        BG_ELEVATED
    } else {
        base_fill
    };
    let border = if resp.hovered() && !selected {
        ACCENT_PRIMARY.linear_multiply(0.85_f32)
    } else {
        base_border
    };
    let stroke_w = if selected { 1.8_f32 } else { 1.0_f32 };

    ui.painter().set(
        bg_idx,
        egui::Shape::Rect(egui::epaint::RectShape::new(
            rect,
            CornerRadius::same(7),
            fill,
            Stroke::new(stroke_w, border),
            egui::StrokeKind::Inside,
        )),
    );

    if selected {
        ui.painter().line_segment(
            [pos2(rect.left() + 2.0_f32, rect.top() + 8.0_f32), pos2(rect.left() + 2.0_f32, rect.bottom() - 8.0_f32)],
            Stroke::new(3.0_f32, ACCENT_PRIMARY),
        );
    }

    resp
}

pub fn primary_button(ui: &mut Ui, label: &str, width: f32, height: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

    let fill = if resp.is_pointer_button_down_on() {
        Color32::from_rgb(0x3B, 0x82, 0xE6)
    } else if resp.hovered() {
        ACCENT_PRIMARY_HOVER
    } else {
        ACCENT_PRIMARY
    };

    ui.painter().rect_filled(rect, CornerRadius::same(7), fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::new(15.0_f32, FontFamily::Proportional),
        TEXT_ON_ACCENT,
    );

    resp
}

pub fn pill_badge(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) {
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, fg.linear_multiply(0.5_f32)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.0_f32).strong().color(fg));
        });
}

pub fn tier_badge(ui: &mut Ui, tier: &str) {
    let (fg, bg) = match tier {
        "S" | "S+" => (COLOR_AMBER, COLOR_AMBER_BG),
        "A" => (COLOR_GREEN, COLOR_GREEN_BG),
        "B" => (ACCENT_PRIMARY, ACCENT_PRIMARY_SOFT),
        _ => (COLOR_PURPLE, COLOR_PURPLE_BG),
    };
    pill_badge(ui, &format!("Tier {}", tier), fg, bg);
}

pub fn metric_tile(ui: &mut Ui, label: &str, value: &str, sub: &str, accent: Color32) {
    Frame::new()
        .fill(BG_ELEVATED)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_min_width(152.0_f32);
            ui.label(RichText::new(label).size(12.0_f32).color(TEXT_MUTED));
            ui.label(
                RichText::new(value)
                    .font(num_font(22.0_f32))
                    .strong()
                    .color(accent),
            );
            if !sub.is_empty() {
                ui.label(RichText::new(sub).size(12.0_f32).color(TEXT_SECONDARY));
            }
        });
}

pub fn progress_bar(
    ui: &mut Ui,
    fraction: f32,
    text: &str,
    width: f32,
    height: f32,
    accent: Color32,
) {
    let frac = fraction.clamp(0.0_f32, 1.0_f32);
    let (rect, _) = ui.allocate_exact_size(vec2(width.max(100.0_f32), height), Sense::hover());
    let p = ui.painter();

    p.rect_filled(rect, CornerRadius::same(6), BG_INPUT);
    p.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink(2.0_f32);
    let fill_w = inner.width() * frac;
    if fill_w > 2.0_f32 {
        let fill_rect = Rect::from_min_size(inner.min, vec2(fill_w, inner.height()));
        p.rect_filled(fill_rect, CornerRadius::same(4), accent);
    }

    if !text.is_empty() {
        let text_col = if frac > 0.5_f32 {
            TEXT_ON_ACCENT
        } else {
            TEXT_PRIMARY
        };
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            FontId::new(12.0_f32, FontFamily::Proportional),
            text_col,
        );
    }
}

pub fn verdict_box(ui: &mut Ui, title: &str, body: &str, fg: Color32, bg: Color32) {
    let inner = Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, fg.linear_multiply(0.45_f32)))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).size(14.5_f32).strong().color(fg));
            ui.add_space(3.0_f32);
            ui.label(RichText::new(body).size(13.5_f32).color(TEXT_PRIMARY));
        });

    let r = inner.response.rect;
    ui.painter().line_segment(
        [
            pos2(r.left() + 2.5_f32, r.top() + 8.0_f32),
            pos2(r.left() + 2.5_f32, r.bottom() - 8.0_f32),
        ],
        Stroke::new(3.5_f32, fg),
    );
}

pub fn section_heading(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(17.5_f32)
            .strong()
            .color(TEXT_PRIMARY),
    );
}

/// Reusable text/UI zoom selector (`Text:  A-  100%  115%  130%  145%  A+`).
/// Always lays out left-to-right even when placed inside a right-to-left parent bar.
pub fn zoom_controls(ui: &mut Ui, zoom: &mut f32) {
    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 4.0_f32;
        ui.label(RichText::new("Text:").size(12.5_f32).color(TEXT_MUTED));
        if ui
            .small_button("A-")
            .on_hover_text("Decrease text & UI size")
            .clicked()
        {
            *zoom = (*zoom - 0.1_f32).clamp(0.9_f32, 1.5_f32);
        }
        for preset in ZOOM_PRESETS {
            let active = (*zoom - preset).abs() < 0.04_f32;
            let label = format!("{:.0}%", preset * 100.0_f32);
            if ui
                .selectable_label(
                    active,
                    RichText::new(label)
                        .size(12.0_f32)
                        .color(if active { ACCENT_PRIMARY } else { TEXT_SECONDARY }),
                )
                .clicked()
            {
                *zoom = preset;
            }
        }
        if ui
            .small_button("A+")
            .on_hover_text("Increase text & UI size")
            .clicked()
        {
            *zoom = (*zoom + 0.1_f32).clamp(0.9_f32, 1.5_f32);
        }
    });
}
