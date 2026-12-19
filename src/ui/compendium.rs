use egui::{Align, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit, Ui};

use crate::data::meta_guides;
use crate::models::{GameEra, MetaCategory};
use crate::theme::{
    cyber_heading, cyber_panel, cyber_tag, mono_font, tier_tag, ACCENT_YELLOW, BG_ELEVATED,
    BG_INPUT, BORDER_CYAN_DIM, BORDER_DIM, COLOR_CRIMSON, COLOR_CRIMSON_BG, COLOR_CYAN,
    COLOR_CYAN_BG, COLOR_GREEN, COLOR_GREEN_BG, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::Vic3App;

pub fn render_compendium(app: &mut Vic3App, ui: &mut Ui) {
    cyber_panel(ui, BORDER_CYAN_DIM, Some(ACCENT_YELLOW), 12.0_f32, |ui| {
        ui.horizontal_wrapped(|ui| {
            cyber_heading(ui, "DATABASE // 1.15.3 META ARCHIVE");
            ui.add_space(12.0_f32);
            ui.add(
                TextEdit::singleline(&mut app.comp_search)
                    .font(mono_font(12.0_f32))
                    .hint_text("> query (Copper, Factory Councils, War Support, 50/50...)")
                    .desired_width(390.0_f32),
            );
            if ui
                .button(RichText::new("RESET").font(mono_font(10.5_f32)))
                .clicked()
            {
                app.comp_search.clear();
                app.comp_category = None;
                app.comp_era = None;
            }
        });

        ui.add_space(6.0_f32);
        ui.horizontal_wrapped(|ui| {
            let all_cat = app.comp_category.is_none();
            if ui
                .selectable_label(all_cat, RichText::new("ALL").font(mono_font(10.5_f32)))
                .clicked()
            {
                app.comp_category = None;
            }
            for cat in MetaCategory::ALL {
                let sel = app.comp_category == Some(cat);
                if ui
                    .selectable_label(
                        sel,
                        RichText::new(cat.label().to_uppercase()).font(mono_font(10.5_f32)),
                    )
                    .clicked()
                {
                    app.comp_category = Some(cat);
                }
            }
        });

        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("ERA:")
                    .font(mono_font(10.5_f32))
                    .color(TEXT_MUTED),
            );
            if ui
                .selectable_label(
                    app.comp_era.is_none(),
                    RichText::new("ALL").font(mono_font(10.5_f32)),
                )
                .clicked()
            {
                app.comp_era = None;
            }
            for era in GameEra::ALL {
                let sel = app.comp_era == Some(era);
                if ui
                    .selectable_label(
                        sel,
                        RichText::new(era.short_label()).font(mono_font(10.5_f32)),
                    )
                    .clicked()
                {
                    app.comp_era = Some(era);
                }
            }
        });
    });

    ui.add_space(6.0_f32);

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
        RichText::new(format!("// {} RECORD(S) MATCHED", entries.len()))
            .font(mono_font(10.5_f32))
            .color(COLOR_CYAN),
    );
    ui.add_space(4.0_f32);

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        if entries.is_empty() {
            cyber_panel(ui, BORDER_DIM, Some(COLOR_CRIMSON), 10.0_f32, |ui| {
                ui.label(
                    RichText::new("NO MATCHING RECORDS. Clear query or filters.")
                        .font(mono_font(12.0_f32))
                        .color(COLOR_CRIMSON),
                );
            });
            return;
        }

        for entry in entries {
            cyber_panel(ui, BORDER_DIM, Some(COLOR_CYAN), 10.0_f32, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(entry.title.to_uppercase())
                            .font(mono_font(13.5_f32))
                            .strong()
                            .color(ACCENT_YELLOW),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        tier_tag(ui, entry.tier);
                        cyber_tag(ui, entry.era.short_label(), COLOR_CYAN, COLOR_CYAN_BG);
                        cyber_tag(
                            ui,
                            &entry.category.label().to_uppercase(),
                            COLOR_GREEN,
                            COLOR_GREEN_BG,
                        );
                    });
                });

                ui.add_space(3.0_f32);
                ui.label(RichText::new(entry.summary).size(12.0_f32).color(TEXT_PRIMARY));
                ui.add_space(5.0_f32);

                for b in entry.bullets {
                    ui.label(RichText::new(format!("> {}", b)).size(11.5_f32).color(TEXT_SECONDARY));
                }

                ui.add_space(8.0_f32);
                ui.columns(2, |cols| {
                    Frame::new()
                        .fill(BG_INPUT)
                        .stroke(Stroke::new(1.0_f32, BORDER_CYAN_DIM))
                        .corner_radius(CornerRadius::same(1))
                        .inner_margin(Margin::same(8))
                        .show(&mut cols[0], |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("// KEY METRICS & BREAKPOINTS")
                                    .font(mono_font(10.0_f32))
                                    .strong()
                                    .color(COLOR_CYAN),
                            );
                            ui.label(
                                RichText::new(entry.key_numbers)
                                    .size(11.0_f32)
                                    .color(TEXT_PRIMARY),
                            );
                        });

                    Frame::new()
                        .fill(COLOR_CRIMSON_BG)
                        .stroke(Stroke::new(1.0_f32, COLOR_CRIMSON.linear_multiply(0.6_f32)))
                        .corner_radius(CornerRadius::same(1))
                        .inner_margin(Margin::same(8))
                        .show(&mut cols[1], |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(
                                RichText::new("// SYSTEM FAILURE / MISTAKE")
                                    .font(mono_font(10.0_f32))
                                    .strong()
                                    .color(COLOR_CRIMSON),
                            );
                            ui.label(
                                RichText::new(entry.common_mistakes)
                                    .size(11.0_f32)
                                    .color(TEXT_PRIMARY),
                            );
                        });
                });

                ui.add_space(4.0_f32);
                ui.horizontal_wrapped(|ui| {
                    for tag in entry.tags {
                        cyber_tag(ui, &format!("#{}", tag.to_uppercase()), TEXT_MUTED, BG_ELEVATED);
                    }
                });
            });
            ui.add_space(8.0_f32);
        }
    });
}
