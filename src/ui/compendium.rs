use egui::{Align, Layout, RichText, ScrollArea, Stroke, TextEdit, Ui};

use crate::data::meta_guides;
use crate::models::{GameEra, MetaCategory};
use crate::theme::{
    card_frame, pill_badge, tier_badge, ACCENT_GOLD, ACCENT_GOLD_SOFT, BG_ELEVATED, BG_INPUT,
    BORDER_SUBTLE, COLOR_BLUE, COLOR_BLUE_BG, COLOR_CRIMSON, COLOR_CRIMSON_BG, COLOR_EMERALD,
    COLOR_EMERALD_BG, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::Vic3App;

pub fn render_compendium(app: &mut Vic3App, ui: &mut Ui) {
    // Search & Filters Header
    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("META Compendium")
                    .size(18.0)
                    .strong()
                    .color(ACCENT_GOLD),
            );
            ui.add_space(12.0);
            ui.add(
                TextEdit::singleline(&mut app.comp_search)
                    .hint_text("Search strategies (e.g. Laissez-Faire, MAPI, 50/50, Krupp, Qing...)")
                    .desired_width(360.0),
            );
            if ui.button("Clear").clicked() {
                app.comp_search.clear();
                app.comp_category = None;
                app.comp_era = None;
            }
        });

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            let all_cat = app.comp_category.is_none();
            if ui.selectable_label(all_cat, "All Categories").clicked() {
                app.comp_category = None;
            }
            for cat in MetaCategory::ALL {
                let sel = app.comp_category == Some(cat);
                if ui.selectable_label(sel, cat.label()).clicked() {
                    app.comp_category = Some(cat);
                }
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Era:").size(11.5).color(TEXT_MUTED));
            if ui
                .selectable_label(app.comp_era.is_none(), "All Eras")
                .clicked()
            {
                app.comp_era = None;
            }
            for era in GameEra::ALL {
                let sel = app.comp_era == Some(era);
                if ui.selectable_label(sel, era.short_label()).clicked() {
                    app.comp_era = Some(era);
                }
            }
        });
    });

    ui.add_space(8.0);

    let q = app.comp_search.trim().to_lowercase();
    let entries: Vec<_> = meta_guides()
        .iter()
        .filter(|e| app.comp_category.map_or(true, |c| e.category == c))
        .filter(|e| app.comp_era.map_or(true, |er| e.era == er))
        .filter(|e| {
            if q.is_empty() {
                return true;
            }
            e.title.to_lowercase().contains(&q)
                || e.summary.to_lowercase().contains(&q)
                || e.key_numbers.to_lowercase().contains(&q)
                || e.common_mistakes.to_lowercase().contains(&q)
                || e.tags.iter().any(|t| t.to_lowercase().contains(&q))
                || e.bullets.iter().any(|b| b.to_lowercase().contains(&q))
        })
        .collect();

    ui.label(
        RichText::new(format!("Showing {} strategy guide(s)", entries.len()))
            .size(11.5)
            .color(TEXT_MUTED),
    );
    ui.add_space(4.0);

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        if entries.is_empty() {
            card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new("No guides match your filter. Try clearing the search or era filter.")
                        .color(TEXT_SECONDARY),
                );
            });
            return;
        }

        for entry in entries {
            card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(entry.title)
                            .size(15.0)
                            .strong()
                            .color(ACCENT_GOLD),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        tier_badge(ui, entry.tier);
                        pill_badge(ui, entry.era.short_label(), COLOR_BLUE, COLOR_BLUE_BG);
                        pill_badge(
                            ui,
                            entry.category.label(),
                            COLOR_EMERALD,
                            COLOR_EMERALD_BG,
                        );
                    });
                });

                ui.add_space(3.0);
                ui.label(RichText::new(entry.summary).size(12.5).color(TEXT_PRIMARY));
                ui.add_space(6.0);

                for b in entry.bullets {
                    ui.label(RichText::new(format!("• {}", b)).size(12.0).color(TEXT_SECONDARY));
                }

                ui.add_space(8.0);
                ui.columns(2, |cols| {
                    egui::Frame::new()
                        .fill(BG_INPUT)
                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::same(8))
                        .show(&mut cols[0], |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("KEY NUMBERS & BENCHMARKS")
                                    .size(10.5)
                                    .strong()
                                    .color(ACCENT_GOLD),
                            );
                            ui.label(
                                RichText::new(entry.key_numbers)
                                    .size(11.5)
                                    .color(TEXT_PRIMARY),
                            );
                        });

                    egui::Frame::new()
                        .fill(COLOR_CRIMSON_BG)
                        .stroke(Stroke::new(1.0, COLOR_CRIMSON.linear_multiply(0.5)))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::same(8))
                        .show(&mut cols[1], |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("COMMON MISTAKE")
                                    .size(10.5)
                                    .strong()
                                    .color(COLOR_CRIMSON),
                            );
                            ui.label(
                                RichText::new(entry.common_mistakes)
                                    .size(11.5)
                                    .color(TEXT_PRIMARY),
                            );
                        });
                });

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for tag in entry.tags {
                        pill_badge(ui, &format!("#{}", tag), TEXT_MUTED, BG_ELEVATED);
                    }
                });
            });
            ui.add_space(8.0);
        }

        // Keep unused constant imported quietly if needed
        let _ = ACCENT_GOLD_SOFT;
    });
}
