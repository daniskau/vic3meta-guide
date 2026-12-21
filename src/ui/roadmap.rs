use egui::{Align, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke, Ui};

use crate::data::direction_profile;
use crate::engine::generate_roadmap;
use crate::models::{RoadmapPhase, StepPriority};
use crate::theme::{
    accent_panel, card_panel, pill_badge, progress_bar, section_heading, tier_badge,
    ACCENT_PRIMARY, ACCENT_PRIMARY_SOFT, BG_ELEVATED, BG_INPUT, BORDER_SUBTLE, COLOR_AMBER,
    COLOR_AMBER_BG, COLOR_CRIMSON, COLOR_CRIMSON_BG, COLOR_GREEN, COLOR_GREEN_BG, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY,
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
        // Country Overview Card
        accent_panel(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(display_name)
                        .size(22.0_f32)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                tier_badge(ui, country.tier);
                pill_badge(
                    ui,
                    country.rank.label(),
                    ACCENT_PRIMARY,
                    ACCENT_PRIMARY_SOFT,
                );
                pill_badge(
                    ui,
                    app.state.direction.label(),
                    COLOR_GREEN,
                    COLOR_GREEN_BG,
                );
            });
            ui.add_space(4.0_f32);
            ui.label(RichText::new(country.summary).size(14.0_f32).color(TEXT_PRIMARY));

            ui.add_space(12.0_f32);
            ui.columns(3, |cols| {
                cols[0].label(
                    RichText::new("Key MAPI / Resource States")
                        .size(13.0_f32)
                        .strong()
                        .color(ACCENT_PRIMARY),
                );
                for st in country.key_states {
                    cols[0].label(
                        RichText::new(format!("• {}", st))
                            .size(13.0_f32)
                            .color(TEXT_SECONDARY),
                    );
                }

                cols[1].label(
                    RichText::new("Bottlenecks to Fix")
                        .size(13.0_f32)
                        .strong()
                        .color(COLOR_CRIMSON),
                );
                for b in country.bottlenecks {
                    cols[1].label(
                        RichText::new(format!("• {}", b))
                            .size(13.0_f32)
                            .color(TEXT_SECONDARY),
                    );
                }

                cols[2].label(
                    RichText::new("Bloc & Flagship Companies")
                        .size(13.0_f32)
                        .strong()
                        .color(COLOR_GREEN),
                );
                cols[2].label(
                    RichText::new(format!("Bloc: {}", country.recommended_bloc))
                        .size(13.0_f32)
                        .color(TEXT_PRIMARY),
                );
                for c in country.recommended_companies {
                    cols[2].label(
                        RichText::new(format!("• {}", c))
                            .size(13.0_f32)
                            .color(TEXT_SECONDARY),
                    );
                }
            });

            if !country.signature_mechanics.is_empty() {
                ui.add_space(10.0_f32);
                Frame::new()
                    .fill(BG_INPUT)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new("Signature Mechanics & Tips")
                                .size(13.0_f32)
                                .strong()
                                .color(ACCENT_PRIMARY),
                        );
                        for sm in country.signature_mechanics {
                            ui.label(
                                RichText::new(format!("• {}", sm))
                                    .size(13.0_f32)
                                    .color(TEXT_SECONDARY),
                            );
                        }
                    });
            }
        });

        ui.add_space(12.0_f32);

        // Progress + Filters Bar
        card_panel(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("Campaign Progress: {}/{}", done_steps, total_steps))
                        .size(14.0_f32)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                progress_bar(
                    ui,
                    pct,
                    &format!("{:.0}% complete", pct * 100.0_f32),
                    240.0_f32,
                    22.0_f32,
                    ACCENT_PRIMARY,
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

            ui.add_space(8.0_f32);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(app.roadmap_phase_filter.is_none(), "All Phases")
                    .clicked()
                {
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

        ui.add_space(12.0_f32);

        // Target Law / Tech Summary
        card_panel(ui, |ui| {
            ui.columns(2, |cols| {
                cols[0].label(
                    RichText::new("Target Laws")
                        .size(13.5_f32)
                        .strong()
                        .color(COLOR_AMBER),
                );
                for l in dir_prof.target_laws {
                    cols[0].label(
                        RichText::new(format!("• {}", l))
                            .size(13.0_f32)
                            .color(TEXT_SECONDARY),
                    );
                }

                cols[1].label(
                    RichText::new("Priority Tech Path")
                        .size(13.5_f32)
                        .strong()
                        .color(ACCENT_PRIMARY),
                );
                for t in dir_prof.priority_techs {
                    cols[1].label(
                        RichText::new(format!("• {}", t))
                            .size(13.0_f32)
                            .color(TEXT_SECONDARY),
                    );
                }
            });
        });

        ui.add_space(12.0_f32);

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

            card_panel(ui, |ui| {
                section_heading(ui, phase.label());
                ui.add_space(6.0_f32);

                for step in phase_steps {
                    let mut checked = app.state.completed_steps.contains(&step.id);
                    Frame::new()
                        .fill(if checked { BG_INPUT } else { BG_ELEVATED })
                        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(7))
                        .inner_margin(Margin::symmetric(12, 10))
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
                                                (ACCENT_PRIMARY, ACCENT_PRIMARY_SOFT)
                                            }
                                        };
                                        pill_badge(ui, step.priority.label(), fg, bg);
                                        pill_badge(
                                            ui,
                                            step.category,
                                            COLOR_GREEN,
                                            COLOR_GREEN_BG,
                                        );
                                        ui.label(
                                            RichText::new(&step.title)
                                                .strong()
                                                .size(14.5_f32)
                                                .color(if checked {
                                                    TEXT_MUTED
                                                } else {
                                                    TEXT_PRIMARY
                                                }),
                                        );
                                    });
                                    ui.label(
                                        RichText::new(&step.detail)
                                            .size(13.5_f32)
                                            .color(if checked {
                                                TEXT_MUTED
                                            } else {
                                                TEXT_SECONDARY
                                            }),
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
