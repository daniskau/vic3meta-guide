use egui::{
    epaint::PathStroke, pos2, vec2, Align2, Color32, Context, CornerRadius, FontFamily, FontId,
    Frame, Margin, Painter, Rect, Response, RichText, Sense, Shape, Stroke, Ui, Visuals,
};

// Cyberpunk 2077 / Night City Netrunner HUD Palette
pub const BG_CANVAS: Color32 = Color32::from_rgb(0x08, 0x09, 0x0E);
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(0x0D, 0x0F, 0x18);
pub const BG_CARD: Color32 = Color32::from_rgb(0x11, 0x14, 0x20);
pub const BG_ELEVATED: Color32 = Color32::from_rgb(0x1A, 0x1F, 0x30);
pub const BG_INPUT: Color32 = Color32::from_rgb(0x07, 0x08, 0x0D);

pub const ACCENT_YELLOW: Color32 = Color32::from_rgb(0xFC, 0xEE, 0x0A);
pub const ACCENT_YELLOW_SOFT: Color32 = Color32::from_rgb(0x2A, 0x27, 0x0B);

pub const COLOR_CYAN: Color32 = Color32::from_rgb(0x00, 0xF0, 0xFF);
pub const COLOR_CYAN_BG: Color32 = Color32::from_rgb(0x09, 0x24, 0x2B);

pub const COLOR_CRIMSON: Color32 = Color32::from_rgb(0xFF, 0x2A, 0x6D);
pub const COLOR_CRIMSON_BG: Color32 = Color32::from_rgb(0x2E, 0x0D, 0x1B);

pub const COLOR_GREEN: Color32 = Color32::from_rgb(0x00, 0xFF, 0x9F);
pub const COLOR_GREEN_BG: Color32 = Color32::from_rgb(0x0A, 0x29, 0x1F);

pub const COLOR_AMBER: Color32 = Color32::from_rgb(0xFF, 0xB8, 0x00);
pub const COLOR_AMBER_BG: Color32 = Color32::from_rgb(0x2B, 0x20, 0x09);

pub const BORDER_DIM: Color32 = Color32::from_rgb(0x22, 0x2D, 0x42);
pub const BORDER_CYAN_DIM: Color32 = Color32::from_rgb(0x13, 0x52, 0x61);
pub const GRID_LINE: Color32 = Color32::from_rgba_premultiplied(0x00, 0xF0, 0xFF, 0x0E);
pub const SCANLINE: Color32 = Color32::from_rgba_premultiplied(0x00, 0x00, 0x00, 0x26);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xF0, 0xF4, 0xFF);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(0x9C, 0xB0, 0xCC);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x5E, 0x70, 0x8F);
pub const TEXT_DARK: Color32 = Color32::from_rgb(0x09, 0x0A, 0x0E);

pub fn apply_theme(ctx: &Context) {
    let mut visuals = Visuals::dark();
    visuals.window_fill = BG_CARD;
    visuals.panel_fill = BG_CANVAS;
    visuals.faint_bg_color = BG_SIDEBAR;
    visuals.extreme_bg_color = BG_INPUT;
    visuals.code_bg_color = BG_INPUT;

    let sharp = CornerRadius::same(2);

    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_DIM);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = sharp;

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_CYAN_DIM);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = sharp;

    visuals.widgets.hovered.bg_fill = COLOR_CYAN_BG;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, COLOR_CYAN);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, COLOR_CYAN);
    visuals.widgets.hovered.corner_radius = sharp;

    visuals.widgets.active.bg_fill = ACCENT_YELLOW_SOFT;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, ACCENT_YELLOW);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, ACCENT_YELLOW);
    visuals.widgets.active.corner_radius = sharp;

    visuals.selection.bg_fill = ACCENT_YELLOW_SOFT;
    visuals.selection.stroke = Stroke::new(1.2_f32, ACCENT_YELLOW);

    visuals.window_stroke = Stroke::new(1.2_f32, COLOR_CYAN);
    visuals.window_corner_radius = sharp;

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = vec2(8.0_f32, 6.0_f32);
    style.spacing.button_padding = vec2(10.0_f32, 5.0_f32);
    style.spacing.window_margin = Margin::same(12);
    ctx.set_style(style);
}

pub fn mono_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

/// Paints a subtle Night City tactical grid + faint CRT scanlines across a rect.
pub fn paint_cyber_backdrop(ui: &Ui) {
    let rect = ui.max_rect();
    let painter = ui.painter();

    painter.rect_filled(rect, 0.0_f32, BG_CANVAS);

    let step = 36.0_f32;
    let mut x = rect.left();
    while x <= rect.right() {
        painter.line_segment(
            [pos2(x, rect.top()), pos2(x, rect.bottom())],
            Stroke::new(1.0_f32, GRID_LINE),
        );
        x += step;
    }

    let mut y = rect.top();
    while y <= rect.bottom() {
        painter.line_segment(
            [pos2(rect.left(), y), pos2(rect.right(), y)],
            Stroke::new(1.0_f32, GRID_LINE),
        );
        y += step;
    }

    // Subtle scanlines every 4px
    let mut sy = rect.top();
    while sy <= rect.bottom() {
        painter.line_segment(
            [pos2(rect.left(), sy), pos2(rect.right(), sy)],
            Stroke::new(1.0_f32, SCANLINE),
        );
        sy += 4.0_f32;
    }
}

/// Builds a 45-degree chamfered polygon (sliced top-right & bottom-left corners).
fn chamfer_points(rect: Rect, cut: f32) -> Vec<egui::Pos2> {
    let c = cut.min(rect.width() * 0.25_f32).min(rect.height() * 0.25_f32);
    vec![
        pos2(rect.left(), rect.top()),
        pos2(rect.right() - c, rect.top()),
        pos2(rect.right(), rect.top() + c),
        pos2(rect.right(), rect.bottom()),
        pos2(rect.left() + c, rect.bottom()),
        pos2(rect.left(), rect.bottom() - c),
    ]
}

fn paint_chamfer_frame(
    painter: &Painter,
    rect: Rect,
    fill: Color32,
    border: Color32,
    border_w: f32,
    accent_top: Option<Color32>,
    cut: f32,
) {
    let pts = chamfer_points(rect, cut);
    painter.add(Shape::convex_polygon(
        pts.clone(),
        fill,
        Stroke::NONE,
    ));
    let mut closed = pts.clone();
    closed.push(pts[0]);
    painter.add(Shape::line(closed, PathStroke::new(border_w, border)));

    if let Some(accent) = accent_top {
        let bar_end = (rect.right() - cut - 12.0_f32).max(rect.left() + 18.0_f32);
        painter.line_segment(
            [pos2(rect.left(), rect.top() + 1.0_f32), pos2(bar_end, rect.top() + 1.0_f32)],
            Stroke::new(2.5_f32, accent),
        );
    }

    // Corner targeting ticks (top-left & bottom-right)
    let tick = 8.0_f32;
    let tick_col = accent_top.unwrap_or(border);
    painter.line_segment(
        [pos2(rect.left(), rect.top()), pos2(rect.left() + tick, rect.top())],
        Stroke::new(2.0_f32, tick_col),
    );
    painter.line_segment(
        [pos2(rect.left(), rect.top()), pos2(rect.left(), rect.top() + tick)],
        Stroke::new(2.0_f32, tick_col),
    );
    painter.line_segment(
        [pos2(rect.right(), rect.bottom()), pos2(rect.right() - tick, rect.bottom())],
        Stroke::new(2.0_f32, tick_col),
    );
    painter.line_segment(
        [pos2(rect.right(), rect.bottom()), pos2(rect.right(), rect.bottom() - tick)],
        Stroke::new(2.0_f32, tick_col),
    );
}

/// Custom-painted chamfered Cyberpunk panel container.
pub fn cyber_panel<R>(
    ui: &mut Ui,
    border: Color32,
    accent_top: Option<Color32>,
    cut: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let bg_idx = ui.painter().add(Shape::Noop);
    let inner = Frame::new()
        .fill(Color32::TRANSPARENT)
        .inner_margin(Margin::same(13))
        .show(ui, add_contents);

    paint_chamfer_frame(
        ui.painter(),
        inner.response.rect,
        BG_CARD,
        border,
        1.2_f32,
        accent_top,
        cut,
    );
    // Move newly painted shapes behind the panel's contents by replacing the noop placeholder
    let pts = chamfer_points(inner.response.rect, cut);
    let mut bg_shapes = vec![Shape::convex_polygon(pts.clone(), BG_CARD, Stroke::NONE)];
    let mut closed = pts;
    closed.push(closed[0]);
    bg_shapes.push(Shape::line(closed, PathStroke::new(1.2_f32, border)));
    if let Some(accent) = accent_top {
        let r = inner.response.rect;
        let bar_end = (r.right() - cut - 12.0_f32).max(r.left() + 18.0_f32);
        bg_shapes.push(Shape::line_segment(
            [pos2(r.left(), r.top() + 1.0_f32), pos2(bar_end, r.top() + 1.0_f32)],
            Stroke::new(2.5_f32, accent),
        ));
    }
    ui.painter().set(bg_idx, Shape::Vec(bg_shapes));

    // Re-draw crisp corner ticks on top of edges
    let r = inner.response.rect;
    let tick = 7.0_f32;
    let tc = accent_top.unwrap_or(border);
    ui.painter().line_segment([pos2(r.left(), r.top()), pos2(r.left() + tick, r.top())], Stroke::new(2.0_f32, tc));
    ui.painter().line_segment([pos2(r.left(), r.top()), pos2(r.left(), r.top() + tick)], Stroke::new(2.0_f32, tc));
    ui.painter().line_segment([pos2(r.right(), r.bottom()), pos2(r.right() - tick, r.bottom())], Stroke::new(2.0_f32, tc));
    ui.painter().line_segment([pos2(r.right(), r.bottom()), pos2(r.right(), r.bottom() - tick)], Stroke::new(2.0_f32, tc));

    inner.inner
}

/// Interactive chamfered card used in selectors (countries / directions).
pub fn cyber_select_card(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    selected: bool,
    recommended: bool,
    min_height: f32,
    cut: f32,
    add_contents: impl FnOnce(&mut Ui),
) -> Response {
    let fill = if selected {
        ACCENT_YELLOW_SOFT
    } else {
        BG_INPUT
    };
    let border = if selected {
        ACCENT_YELLOW
    } else if recommended {
        COLOR_GREEN
    } else {
        BORDER_DIM
    };

    let bg_idx = ui.painter().add(Shape::Noop);
    let inner = Frame::new()
        .fill(Color32::TRANSPARENT)
        .inner_margin(Margin::symmetric(10, 8))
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

    let effective_border = if resp.hovered() && !selected {
        COLOR_CYAN
    } else {
        border
    };
    let effective_fill = if resp.hovered() && !selected {
        COLOR_CYAN_BG
    } else {
        fill
    };
    let stroke_w = if selected || resp.hovered() { 1.6_f32 } else { 1.0_f32 };

    let pts = chamfer_points(rect, cut);
    let mut closed = pts.clone();
    closed.push(pts[0]);
    let mut shapes = vec![
        Shape::convex_polygon(pts, effective_fill, Stroke::NONE),
        Shape::line(closed, PathStroke::new(stroke_w, effective_border)),
    ];
    if selected {
        shapes.push(Shape::line_segment(
            [pos2(rect.left() + 1.5_f32, rect.top() + 1.0_f32), pos2(rect.left() + 1.5_f32, rect.bottom() - cut)],
            Stroke::new(3.0_f32, ACCENT_YELLOW),
        ));
    }
    ui.painter().set(bg_idx, Shape::Vec(shapes));
    resp
}

/// Primary Cyber Yellow chamfered CTA button.
pub fn cyber_cta_button(ui: &mut Ui, label: &str, width: f32, height: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

    let fill = if resp.is_pointer_button_down_on() {
        Color32::from_rgb(0xFF, 0xFF, 0x55)
    } else if resp.hovered() {
        Color32::from_rgb(0xFF, 0xF5, 0x38)
    } else {
        ACCENT_YELLOW
    };
    let border = if resp.hovered() {
        COLOR_CYAN
    } else {
        COLOR_CRIMSON
    };

    let pts = chamfer_points(rect, 12.0_f32);
    let mut closed = pts.clone();
    closed.push(pts[0]);

    // Subtle offset drop plate in Crimson/Cyan for Night City punch
    let shadow_rect = rect.translate(vec2(3.0_f32, 3.0_f32));
    let spts = chamfer_points(shadow_rect, 12.0_f32);
    ui.painter().add(Shape::convex_polygon(
        spts,
        if resp.hovered() { COLOR_CYAN } else { COLOR_CRIMSON },
        Stroke::NONE,
    ));

    ui.painter()
        .add(Shape::convex_polygon(pts, fill, Stroke::NONE));
    ui.painter()
        .add(Shape::line(closed, PathStroke::new(1.5_f32, border)));

    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        mono_font(13.5_f32),
        TEXT_DARK,
    );

    resp
}

/// Sharp square-edged monospace bracket tag.
pub fn cyber_tag(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) {
    Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, fg.linear_multiply(0.75_f32)))
        .corner_radius(CornerRadius::same(1))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(
                RichText::new(format!("[{}]", text))
                    .font(mono_font(10.5_f32))
                    .strong()
                    .color(fg),
            );
        });
}

pub fn tier_tag(ui: &mut Ui, tier: &str) {
    let (fg, bg) = match tier {
        "S" | "S+" => (ACCENT_YELLOW, ACCENT_YELLOW_SOFT),
        "A" => (COLOR_GREEN, COLOR_GREEN_BG),
        "B" => (COLOR_CYAN, COLOR_CYAN_BG),
        _ => (COLOR_AMBER, COLOR_AMBER_BG),
    };
    cyber_tag(ui, &format!("TIER {}", tier), fg, bg);
}

/// Chamfered telemetry readout tile.
pub fn cyber_metric_tile(ui: &mut Ui, label: &str, value: &str, sub: &str, accent: Color32) {
    let bg_idx = ui.painter().add(Shape::Noop);
    let inner = Frame::new()
        .fill(Color32::TRANSPARENT)
        .inner_margin(Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_min_width(142.0_f32);
            ui.label(
                RichText::new(format!("// {}", label))
                    .font(mono_font(10.0_f32))
                    .color(TEXT_MUTED),
            );
            ui.label(
                RichText::new(value)
                    .font(mono_font(20.0_f32))
                    .strong()
                    .color(accent),
            );
            if !sub.is_empty() {
                ui.label(RichText::new(sub).size(11.0_f32).color(TEXT_SECONDARY));
            }
        });

    let r = inner.response.rect;
    let pts = chamfer_points(r, 8.0_f32);
    let mut closed = pts.clone();
    closed.push(pts[0]);
    let shapes = vec![
        Shape::convex_polygon(pts, BG_ELEVATED, Stroke::NONE),
        Shape::line(closed, PathStroke::new(1.0_f32, accent.linear_multiply(0.55_f32))),
        Shape::line_segment(
            [pos2(r.left(), r.top() + 1.5_f32), pos2(r.right() - 10.0_f32, r.top() + 1.5_f32)],
            Stroke::new(2.5_f32, accent),
        ),
    ];
    ui.painter().set(bg_idx, Shape::Vec(shapes));
}

/// Segmented neon progress bar painted directly via Painter.
pub fn cyber_progress_bar(ui: &mut Ui, fraction: f32, text: &str, width: f32, height: f32, accent: Color32) {
    let frac = fraction.clamp(0.0_f32, 1.0_f32);
    let (rect, _) = ui.allocate_exact_size(vec2(width.max(80.0_f32), height), Sense::hover());
    let p = ui.painter();

    p.rect_filled(rect, 1.0_f32, BG_INPUT);
    p.rect_stroke(
        rect,
        1.0_f32,
        Stroke::new(1.0_f32, BORDER_CYAN_DIM),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink(2.0_f32);
    let fill_w = inner.width() * frac;
    if fill_w > 1.0_f32 {
        let fill_rect = Rect::from_min_size(inner.min, vec2(fill_w, inner.height()));
        p.rect_filled(fill_rect, 0.0_f32, accent.linear_multiply(0.85_f32));
    }

    // Vertical segment notches
    let segments = 20;
    let step = inner.width() / segments as f32;
    for i in 1..segments {
        let sx = inner.left() + step * i as f32;
        p.line_segment(
            [pos2(sx, inner.top()), pos2(sx, inner.bottom())],
            Stroke::new(1.5_f32, BG_CANVAS),
        );
    }

    if !text.is_empty() {
        let text_col = if frac > 0.45_f32 { TEXT_DARK } else { TEXT_PRIMARY };
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            text,
            mono_font(10.5_f32),
            text_col,
        );
    }
}

/// High-contrast chamber with thick left neon bar.
pub fn cyber_verdict_box(ui: &mut Ui, title: &str, body: &str, fg: Color32, bg: Color32) {
    let inner = Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, fg.linear_multiply(0.6_f32)))
        .corner_radius(CornerRadius::same(1))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(format!("// {}", title))
                    .font(mono_font(12.5_f32))
                    .strong()
                    .color(fg),
            );
            ui.add_space(2.0_f32);
            ui.label(RichText::new(body).size(12.0_f32).color(TEXT_PRIMARY));
        });

    let r = inner.response.rect;
    ui.painter().line_segment(
        [pos2(r.left() + 2.0_f32, r.top()), pos2(r.left() + 2.0_f32, r.bottom())],
        Stroke::new(4.0_f32, fg),
    );
}

pub fn cyber_subtle_box() -> Frame {
    Frame::new()
        .fill(BG_INPUT)
        .stroke(Stroke::new(1.0_f32, BORDER_DIM))
        .corner_radius(CornerRadius::same(1))
        .inner_margin(Margin::same(10))
}

pub fn cyber_heading(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(format!("// {}", text.to_uppercase()))
            .font(mono_font(14.5_f32))
            .strong()
            .color(ACCENT_YELLOW),
    );
}

/// Dual-tone Night City yellow/crimson accent strip.
pub fn cyber_stripe_divider(ui: &mut Ui, height: f32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, height), Sense::hover());
    let split = rect.left() + rect.width() * 0.72_f32;
    let p = ui.painter();
    p.rect_filled(Rect::from_min_max(rect.min, pos2(split, rect.bottom())), 0.0_f32, ACCENT_YELLOW);
    p.rect_filled(Rect::from_min_max(pos2(split + 4.0_f32, rect.top()), rect.max), 0.0_f32, COLOR_CRIMSON);
}
