use egui::{Align, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke, Ui};

use crate::data::{tech_by_id, tech_entries};
use crate::engine::recommend_next_techs;
use crate::models::TechTree;
use crate::theme::{
    accent_panel, card_panel, pill_badge, progress_bar, section_heading, subtle_box,
    ACCENT_PRIMARY, ACCENT_PRIMARY_SOFT, BG_ELEVATED, BG_INPUT, BORDER_SUBTLE, COLOR_AMBER,
    COLOR_AMBER_BG, COLOR_CRIMSON, COLOR_CRIMSON_BG, COLOR_GREEN, COLOR_GREEN_BG, COLOR_PURPLE,
    COLOR_PURPLE_BG, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::Vic3App;

fn tree_colors(tree: TechTree) -> (egui::Color32, egui::Color32) {
    match tree {
        TechTree::Production => (COLOR_AMBER, COLOR_AMBER_BG),
        TechTree::Society => (ACCENT_PRIMARY, ACCENT_PRIMARY_SOFT),
        TechTree::Military => (COLOR_CRIMSON, COLOR_CRIMSON_BG),
    }
}

pub fn render_tech_rush(app: &mut Vic3App, ui: &mut Ui) {
    let rank = app.active_country_profile().rank;
    let direction = app.state.direction;
    let era = app.state.era;
    let advice = recommend_next_techs(&app.state.researched_techs, direction, rank, era);

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        // TOP PICK: Next Best Tech Card
        accent_panel(ui, |ui| {
            ui.horizontal(|ui| {
                section_heading(ui, "Next Best Tech to Research");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    pill_badge(
                        ui,
                        &format!("For {} · {}", direction.short_label(), era.short_label()),
                        ACCENT_PRIMARY,
                        ACCENT_PRIMARY_SOFT,
                    );
                });
            });
            ui.add_space(6.0_f32);

            if let Some(top) = &advice.top_pick {
                let (fg, bg) = tree_colors(top.tech.tree);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(top.tech.name)
                            .size(22.0_f32)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    pill_badge(ui, top.tech.tree.label(), fg, bg);
                    pill_badge(
                        ui,
                        &format!("Era {}", top.tech.era.short_label()),
                        COLOR_PURPLE,
                        COLOR_PURPLE_BG,
                    );
                    pill_badge(
                        ui,
                        &format!("Tier {}", top.tech.tier_num),
                        COLOR_GREEN,
                        COLOR_GREEN_BG,
                    );
                });
                ui.add_space(4.0_f32);
                ui.label(RichText::new(top.tech.summary).size(14.5_f32).color(TEXT_PRIMARY));
                ui.add_space(4.0_f32);
                ui.label(RichText::new(&top.reason).size(13.5_f32).color(ACCENT_PRIMARY));
                ui.label(
                    RichText::new(format!("Patch 1.15.3 Note: {}", top.tech.why_meta_115))
                        .size(13.5_f32)
                        .color(TEXT_SECONDARY),
                );
                ui.add_space(10.0_f32);
                if ui
                    .button(
                        RichText::new(format!("Mark \"{}\" as Researched", top.tech.name))
                            .strong()
                            .color(COLOR_GREEN),
                    )
                    .clicked()
                {
                    app.state
                        .researched_techs
                        .insert(top.tech.id.to_string());
                }
            } else {
                ui.label(
                    RichText::new("All 28 tracked META technologies are researched!")
                        .size(16.0_f32)
                        .strong()
                        .color(COLOR_GREEN),
                );
            }

            if !advice.runner_ups.is_empty() {
                ui.add_space(12.0_f32);
                ui.label(
                    RichText::new("Up Next:")
                        .size(13.0_f32)
                        .strong()
                        .color(TEXT_MUTED),
                );
                ui.columns(advice.runner_ups.len().max(1), |cols| {
                    for (i, rec) in advice.runner_ups.iter().enumerate() {
                        let (fg, bg) = tree_colors(rec.tech.tree);
                        subtle_box().show(&mut cols[i], |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(format!("#{} {}", i + 2, rec.tech.name))
                                        .strong()
                                        .size(14.0_f32)
                                        .color(TEXT_PRIMARY),
                                );
                                pill_badge(ui, rec.tech.tree.label(), fg, bg);
                            });
                            ui.label(
                                RichText::new(&rec.reason)
                                    .size(12.5_f32)
                                    .color(TEXT_SECONDARY),
                            );
                        });
                    }
                });
            }
        });

        ui.add_space(12.0_f32);

        // Progress & Filters Bar
        let pct = advice.researched_count as f32 / advice.total_count.max(1) as f32;
        card_panel(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Tech Progress: {} / {} META Techs",
                        advice.researched_count, advice.total_count
                    ))
                    .strong()
                    .color(TEXT_PRIMARY),
                );
                progress_bar(
                    ui,
                    pct,
                    &format!("{:.0}%", pct * 100.0_f32),
                    240.0_f32,
                    22.0_f32,
                    COLOR_GREEN,
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.checkbox(&mut app.tech_hide_done, "Hide Researched");
                    if ui.small_button("Reset All").clicked() {
                        app.state.researched_techs.clear();
                    }
                    if ui
                        .small_button("Load 1836 Starting Techs")
                        .on_hover_text("Reset checklist to this nation's accurate 1836 starting techs")
                        .clicked()
                    {
                        app.apply_country_starting_techs();
                    }
                });
            });

            ui.add_space(8.0_f32);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(app.tech_tree_filter.is_none(), "All Trees")
                    .clicked()
                {
                    app.tech_tree_filter = None;
                }
                for tree in TechTree::ALL {
                    let sel = app.tech_tree_filter == Some(tree);
                    if ui.selectable_label(sel, tree.label()).clicked() {
                        app.tech_tree_filter = Some(tree);
                    }
                }
            });
        });

        ui.add_space(12.0_f32);

        // Checkable Tech Cards grouped by Tree
        for tree in TechTree::ALL {
            if let Some(filter) = app.tech_tree_filter {
                if filter != tree {
                    continue;
                }
            }
            let items: Vec<_> = tech_entries()
                .iter()
                .filter(|t| t.tree == tree)
                .filter(|t| !app.tech_hide_done || !app.state.researched_techs.contains(t.id))
                .collect();
            if items.is_empty() {
                continue;
            }

            let (fg, bg) = tree_colors(tree);
            card_panel(ui, |ui| {
                ui.horizontal(|ui| {
                    section_heading(ui, &format!("{} Tree", tree.label()));
                    pill_badge(ui, &format!("{} techs", items.len()), fg, bg);
                });
                ui.add_space(6.0_f32);

                for tech in items {
                    let mut done = app.state.researched_techs.contains(tech.id);
                    let missing: Vec<&str> = tech
                        .prereqs
                        .iter()
                        .copied()
                        .filter(|p| !app.state.researched_techs.contains(*p))
                        .map(|id| tech_by_id(id).map(|e| e.name).unwrap_or(id))
                        .collect();
                    let ready = missing.is_empty();
                    let fits_dir = tech.directions.contains(&direction);

                    Frame::new()
                        .fill(if done { BG_INPUT } else { BG_ELEVATED })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if done {
                                BORDER_SUBTLE
                            } else if ready && fits_dir {
                                ACCENT_PRIMARY.linear_multiply(0.55_f32)
                            } else {
                                BORDER_SUBTLE
                            },
                        ))
                        .corner_radius(CornerRadius::same(7))
                        .inner_margin(Margin::symmetric(12, 10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut done, "").changed() {
                                    if done {
                                        app.state
                                            .researched_techs
                                            .insert(tech.id.to_string());
                                    } else {
                                        app.state.researched_techs.remove(tech.id);
                                    }
                                }
                                ui.vertical(|ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(tech.name)
                                                .size(15.0_f32)
                                                .strong()
                                                .color(if done { TEXT_MUTED } else { TEXT_PRIMARY }),
                                        );
                                        pill_badge(
                                            ui,
                                            &format!("Era {}", tech.era.short_label()),
                                            COLOR_PURPLE,
                                            COLOR_PURPLE_BG,
                                        );
                                        if fits_dir && !done {
                                            pill_badge(ui, "Recommended", COLOR_GREEN, COLOR_GREEN_BG);
                                        }
                                        if !done && !ready {
                                            pill_badge(
                                                ui,
                                                &format!("Needs: {}", missing.join(", ")),
                                                COLOR_AMBER,
                                                COLOR_AMBER_BG,
                                            );
                                        }
                                    });
                                    ui.label(
                                        RichText::new(tech.summary)
                                            .size(13.5_f32)
                                            .color(if done { TEXT_MUTED } else { TEXT_SECONDARY }),
                                    );
                                    ui.label(
                                        RichText::new(tech.why_meta_115)
                                            .size(13.0_f32)
                                            .color(if done { TEXT_MUTED } else { ACCENT_PRIMARY }),
                                    );
                                });
                            });
                        });
                    ui.add_space(6.0_f32);
                }
            });
            ui.add_space(10.0_f32);
        }
    });
}
