use egui::{Align, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit, Ui};

use crate::data::meta_guides;
use crate::models::{GameEra, MetaCategory};
use crate::theme::{
    card_panel, pill_badge, section_heading, tier_badge, ACCENT_PRIMARY, ACCENT_PRIMARY_SOFT,
    BG_ELEVATED, BG_INPUT, BORDER_SUBTLE, COLOR_AMBER, COLOR_AMBER_BG, COLOR_CRIMSON,
    COLOR_CRIMSON_BG, COLOR_GREEN, COLOR_GREEN_BG, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::Vic3App;

pub fn render_compendium(app: &mut Vic3App, ui: &mut Ui) {
    card_panel(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            section_heading(ui, "META Strategy Guides (Patch 1.15.3)");
            ui.add_space(8.0_f32);
            ui.add(
                TextEdit::singleline(&mut app.comp_search)
                    .hint_text("Search guides (Copper, Factory Councils, War Support, 50/50...)")
                    .desired_width(380.0_f32),
            );
            if ui.button("Clear").clicked() {
                app.comp_search.clear();
                app.comp_category = None;
                app.comp_era = None;
                app.comp_super_companies_only = false;
            }
            let sc_active = app.comp_super_companies_only;
            let sc_btn = egui::Button::new(
                RichText::new("SUPER Companies Guide (4)")
                    .size(12.5_f32)
                    .strong()
                    .color(if sc_active { COLOR_AMBER } else { TEXT_PRIMARY }),
            )
            .fill(if sc_active {
                COLOR_AMBER_BG
            } else {
                BG_ELEVATED
            })
            .stroke(Stroke::new(
                1.0_f32,
                if sc_active { COLOR_AMBER } else { BORDER_SUBTLE },
            ));
            if ui.add(sc_btn).clicked() {
                app.comp_super_companies_only = !app.comp_super_companies_only;
                if app.comp_super_companies_only {
                    app.comp_category = Some(MetaCategory::CompaniesWorldMarket);
                    app.comp_era = None;
                }
            }
        });

        ui.add_space(6.0_f32);
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(app.comp_category.is_none(), "All Categories")
                .clicked()
            {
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
            ui.label(RichText::new("Era:").size(12.5_f32).color(TEXT_MUTED));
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

    ui.add_space(6.0_f32);

    let q = app.comp_search.trim().to_lowercase();
    let entries: Vec<_> = meta_guides()
        .iter()
        .filter(|e| !app.comp_super_companies_only || e.tags.contains(&"super-company"))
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
        RichText::new(format!("Showing {} guide(s)", entries.len()))
            .size(12.5_f32)
            .color(TEXT_MUTED),
    );
    ui.add_space(4.0_f32);

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        if entries.is_empty() {
            card_panel(ui, |ui| {
                ui.label(
                    RichText::new("No guides match your filter. Try clearing the search.")
                        .size(14.0_f32)
                        .color(TEXT_SECONDARY),
                );
            });
            return;
        }

        for entry in entries {
            card_panel(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(entry.title)
                            .size(16.5_f32)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        tier_badge(ui, entry.tier);
                        pill_badge(
                            ui,
                            entry.era.short_label(),
                            ACCENT_PRIMARY,
                            ACCENT_PRIMARY_SOFT,
                        );
                        pill_badge(ui, entry.category.label(), COLOR_GREEN, COLOR_GREEN_BG);
                    });
                });

                ui.add_space(4.0_f32);
                ui.label(RichText::new(entry.summary).size(14.0_f32).color(TEXT_PRIMARY));
                ui.add_space(6.0_f32);

                for b in entry.bullets {
                    ui.label(
                        RichText::new(format!("• {}", b))
                            .size(13.5_f32)
                            .color(TEXT_SECONDARY),
                    );
                }

                ui.add_space(10.0_f32);
                ui.columns(2, |cols| {
                    Frame::new()
                        .fill(BG_INPUT)
                        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::same(10))
                        .show(&mut cols[0], |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("Key Numbers & Benchmarks")
                                    .size(12.5_f32)
                                    .strong()
                                    .color(ACCENT_PRIMARY),
                            );
                            ui.label(
                                RichText::new(entry.key_numbers)
                                    .size(13.0_f32)
                                    .color(TEXT_PRIMARY),
                            );
                        });

                    Frame::new()
                        .fill(COLOR_CRIMSON_BG)
                        .stroke(Stroke::new(1.0_f32, COLOR_CRIMSON.linear_multiply(0.5_f32)))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(Margin::same(10))
                        .show(&mut cols[1], |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("Common Mistake")
                                    .size(12.5_f32)
                                    .strong()
                                    .color(COLOR_CRIMSON),
                            );
                            ui.label(
                                RichText::new(entry.common_mistakes)
                                    .size(13.0_f32)
                                    .color(TEXT_PRIMARY),
                            );
                        });
                });

                ui.add_space(6.0_f32);
                ui.horizontal_wrapped(|ui| {
                    for tag in entry.tags {
                        pill_badge(ui, &format!("#{}", tag), TEXT_MUTED, BG_ELEVATED);
                    }
                });
            });
            ui.add_space(10.0_f32);
        }
    });
}
