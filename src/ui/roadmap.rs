use egui::{Align, Layout, ProgressBar, RichText, ScrollArea, Stroke, Ui};

use crate::data::direction_profile;
use crate::engine::generate_roadmap;
use crate::models::{RoadmapPhase, StepPriority};
use crate::theme::{
    card_frame, gold_card_frame, pill_badge, tier_badge, ACCENT_GOLD, ACCENT_GOLD_SOFT,
    BG_ELEVATED, BG_INPUT, BORDER_SUBTLE, COLOR_AMBER, COLOR_AMBER_BG, COLOR_BLUE, COLOR_BLUE_BG,
    COLOR_CRIMSON, COLOR_CRIMSON_BG, COLOR_EMERALD, COLOR_EMERALD_BG, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY,
};
use crate::ui::Vic3App;

pub fn render_roadmap(app: &mut Vic3App, ui: &mut Ui) {
    let country = app.active_country_profile();
    let display_name = app.active_country_display_name();
    let dir_prof = direction_profile(app.state.direction);
    let steps = generate_roadmap(country, app.state.direction);

    let total_steps = steps.len().max(1);
    let done_steps = steps
        .iter()
        .filter(|s| app.state.completed_steps.contains(&s.id))
        .count();
    let pct = done_steps as f32 / total_steps as f32;

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        // Country + Direction Overview Card
        gold_card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(display_name)
                                .size(21.0)
                                .strong()
                                .color(ACCENT_GOLD),
                        );
                        tier_badge(ui, country.tier);
                        pill_badge(ui, country.rank.label(), COLOR_BLUE, COLOR_BLUE_BG);
                        pill_badge(
                            ui,
                            app.state.direction.label(),
                            COLOR_EMERALD,
                            COLOR_EMERALD_BG,
                        );
                    });
                    ui.add_space(3.0);
                    ui.label(RichText::new(country.summary).size(12.5).color(TEXT_PRIMARY));
                });
            });

            ui.add_space(10.0);
            ui.columns(3, |cols| {
                cols[0].label(RichText::new("KEY MAPI / RESOURCE STATES").size(11.0).strong().color(ACCENT_GOLD));
                for st in country.key_states {
                    cols[0].label(RichText::new(format!("• {}", st)).size(11.5).color(TEXT_SECONDARY));
                }

                cols[1].label(RichText::new("BOTTLENECKS TO FIX").size(11.0).strong().color(COLOR_AMBER));
                for b in country.bottlenecks {
                    cols[1].label(RichText::new(format!("• {}", b)).size(11.5).color(TEXT_SECONDARY));
                }

                cols[2].label(RichText::new("BLOC & FLAGSHIP COMPANIES").size(11.0).strong().color(COLOR_EMERALD));
                cols[2].label(
                    RichText::new(format!("Bloc: {}", country.recommended_bloc))
                        .size(11.5)
                        .color(TEXT_PRIMARY),
                );
                for c in country.recommended_companies {
                    cols[2].label(RichText::new(format!("• {}", c)).size(11.5).color(TEXT_SECONDARY));
                }
            });

            if !country.signature_mechanics.is_empty() {
                ui.add_space(8.0);
                egui::Frame::new()
                    .fill(BG_INPUT)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("SIGNATURE MECHANICS & TRICKS")
                                .size(10.5)
                                .strong()
                                .color(ACCENT_GOLD),
                        );
                        for sm in country.signature_mechanics {
                            ui.label(RichText::new(format!("▸ {}", sm)).size(11.5).color(TEXT_SECONDARY));
                        }
                    });
            }
        });

        ui.add_space(10.0);

        // Progress + Filters bar
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Campaign Progress: {}/{} ({:.0}%)", done_steps, total_steps, pct * 100.0))
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.add_space(10.0);
                ui.add(
                    ProgressBar::new(pct)
                        .desired_width(220.0)
                        .fill(ACCENT_GOLD),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.checkbox(&mut app.roadmap_hide_done, "Hide Completed");
                    if ui.small_button("Reset Checks").clicked() {
                        for s in &steps {
                            app.state.completed_steps.remove(&s.id);
                        }
                    }
                });
            });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let all_sel = app.roadmap_phase_filter.is_none();
                if ui.selectable_label(all_sel, "All Phases").clicked() {
                    app.roadmap_phase_filter = None;
                }
                for phase in RoadmapPhase::ALL {
                    let sel = app.roadmap_phase_filter == Some(phase);
                    if ui.selectable_label(sel, phase.short_label()).clicked() {
                        app.roadmap_phase_filter = Some(phase);
                    }
                }
            });
        });

        ui.add_space(10.0);

        // Target Direction Blueprint Strip
        card_frame().show(ui, |ui| {
            ui.columns(2, |cols| {
                cols[0].label(RichText::new("TARGET LAWS FOR THIS DIRECTION").size(11.0).strong().color(ACCENT_GOLD));
                for l in dir_prof.target_laws {
                    cols[0].label(RichText::new(format!("• {}", l)).size(11.5).color(TEXT_SECONDARY));
                }

                cols[1].label(RichText::new("PRIORITY TECH PATH").size(11.0).strong().color(COLOR_BLUE));
                for t in dir_prof.priority_techs {
                    cols[1].label(RichText::new(format!("• {}", t)).size(11.5).color(TEXT_SECONDARY));
                }
            });
        });

        ui.add_space(10.0);

        // Phase Checklists
        for phase in RoadmapPhase::ALL {
            if let Some(filter) = app.roadmap_phase_filter {
                if filter != phase {
                    continue;
                }
            }

            let phase_steps: Vec<_> = steps
                .iter()
                .filter(|s| s.phase == phase)
                .filter(|s| !app.roadmap_hide_done || !app.state.completed_steps.contains(&s.id))
                .collect();

            if phase_steps.is_empty() {
                continue;
            }

            card_frame().show(ui, |ui| {
                ui.label(
                    RichText::new(phase.label())
                        .size(15.0)
                        .strong()
                        .color(ACCENT_GOLD),
                );
                ui.add_space(6.0);

                for step in phase_steps {
                    let mut checked = app.state.completed_steps.contains(&step.id);
                    egui::Frame::new()
                        .fill(if checked { BG_INPUT } else { BG_ELEVATED })
                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                if ui.checkbox(&mut checked, "").changed() {
                                    if checked {
                                        app.state.completed_steps.insert(step.id.clone());
                                    } else {
                                        app.state.completed_steps.remove(&step.id);
                                    }
                                }
                                ui.vertical(|ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        let (fg, bg) = match step.priority {
                                            StepPriority::Critical => {
                                                (COLOR_CRIMSON, COLOR_CRIMSON_BG)
                                            }
                                            StepPriority::High => (COLOR_AMBER, COLOR_AMBER_BG),
                                            StepPriority::Recommended => {
                                                (ACCENT_GOLD, ACCENT_GOLD_SOFT)
                                            }
                                        };
                                        pill_badge(ui, step.priority.label(), fg, bg);
                                        pill_badge(ui, step.category, COLOR_BLUE, COLOR_BLUE_BG);
                                        ui.label(
                                            RichText::new(&step.title)
                                                .strong()
                                                .size(13.0)
                                                .color(if checked {
                                                    TEXT_MUTED
                                                } else {
                                                    TEXT_PRIMARY
                                                }),
                                        );
                                    });
                                    ui.label(
                                        RichText::new(&step.detail)
                                            .size(12.0)
                                            .color(if checked {
                                                TEXT_MUTED
                                            } else {
                                                TEXT_SECONDARY
                                            }),
                                    );
                                });
                            });
                        });
                    ui.add_space(5.0);
                }
            });
            ui.add_space(8.0);
        }
    });
}
