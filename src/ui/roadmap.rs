use egui::{Align, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke, Ui};

use crate::data::direction_profile;
use crate::engine::generate_roadmap;
use crate::models::{RoadmapPhase, StepPriority};
use crate::theme::{
    cyber_heading, cyber_panel, cyber_progress_bar, cyber_tag, mono_font, tier_tag,
    ACCENT_YELLOW, ACCENT_YELLOW_SOFT, BG_ELEVATED, BG_INPUT, BORDER_CYAN_DIM, BORDER_DIM,
    COLOR_AMBER, COLOR_AMBER_BG, COLOR_CRIMSON, COLOR_CRIMSON_BG, COLOR_CYAN, COLOR_CYAN_BG,
    COLOR_GREEN, COLOR_GREEN_BG, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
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
        // Target Dossier Banner
        cyber_panel(ui, COLOR_CYAN, Some(ACCENT_YELLOW), 14.0_f32, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("// TARGET: {}", display_name.to_uppercase()))
                        .font(mono_font(20.0_f32))
                        .strong()
                        .color(ACCENT_YELLOW),
                );
                tier_tag(ui, country.tier);
                cyber_tag(ui, &country.rank.label().to_uppercase(), COLOR_CYAN, COLOR_CYAN_BG);
                cyber_tag(
                    ui,
                    &app.state.direction.short_label().to_uppercase(),
                    COLOR_GREEN,
                    COLOR_GREEN_BG,
                );
            });
            ui.add_space(4.0_f32);
            ui.label(RichText::new(country.summary).size(12.0_f32).color(TEXT_PRIMARY));

            ui.add_space(10.0_f32);
            ui.columns(3, |cols| {
                cols[0].label(
                    RichText::new("// KEY MAPI / RESOURCE STATES")
                        .font(mono_font(10.5_f32))
                        .strong()
                        .color(ACCENT_YELLOW),
                );
                for st in country.key_states {
                    cols[0].label(RichText::new(format!("> {}", st)).size(11.0_f32).color(TEXT_SECONDARY));
                }

                cols[1].label(
                    RichText::new("// BOTTLENECKS TO BREACH")
                        .font(mono_font(10.5_f32))
                        .strong()
                        .color(COLOR_CRIMSON),
                );
                for b in country.bottlenecks {
                    cols[1].label(RichText::new(format!("> {}", b)).size(11.0_f32).color(TEXT_SECONDARY));
                }

                cols[2].label(
                    RichText::new("// BLOC & FLAGSHIP CORPS")
                        .font(mono_font(10.5_f32))
                        .strong()
                        .color(COLOR_GREEN),
                );
                cols[2].label(
                    RichText::new(format!("Bloc: {}", country.recommended_bloc))
                        .size(11.0_f32)
                        .color(TEXT_PRIMARY),
                );
                for c in country.recommended_companies {
                    cols[2].label(RichText::new(format!("> {}", c)).size(11.0_f32).color(TEXT_SECONDARY));
                }
            });

            if !country.signature_mechanics.is_empty() {
                ui.add_space(8.0_f32);
                Frame::new()
                    .fill(BG_INPUT)
                    .stroke(Stroke::new(1.0_f32, BORDER_CYAN_DIM))
                    .corner_radius(CornerRadius::same(1))
                    .inner_margin(Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new("// SIGNATURE MECHANICS & EXPLOITS")
                                .font(mono_font(10.0_f32))
                                .strong()
                                .color(COLOR_CYAN),
                        );
                        for sm in country.signature_mechanics {
                            ui.label(RichText::new(format!("▸ {}", sm)).size(11.0_f32).color(TEXT_SECONDARY));
                        }
                    });
            }
        });

        ui.add_space(10.0_f32);

        // Progress + Filters Bar
        cyber_panel(ui, BORDER_DIM, Some(COLOR_CYAN), 10.0_f32, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "// PROGRESS: {}/{}",
                        done_steps, total_steps
                    ))
                    .font(mono_font(12.0_f32))
                    .strong()
                    .color(TEXT_PRIMARY),
                );
                ui.add_space(8.0_f32);
                cyber_progress_bar(
                    ui,
                    pct,
                    &format!("{:.0}% COMPLETE", pct * 100.0_f32),
                    240.0_f32,
                    20.0_f32,
                    ACCENT_YELLOW,
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.checkbox(
                        &mut app.roadmap_hide_done,
                        RichText::new("HIDE DONE").font(mono_font(10.5_f32)),
                    );
                    if ui
                        .small_button(RichText::new("RESET").font(mono_font(10.5_f32)))
                        .clicked()
                    {
                        for s in &steps {
                            app.state.completed_steps.remove(&s.id);
                        }
                    }
                });
            });

            ui.add_space(8.0_f32);
            ui.horizontal_wrapped(|ui| {
                let all_sel = app.roadmap_phase_filter.is_none();
                if ui
                    .selectable_label(all_sel, RichText::new("ALL PHASES").font(mono_font(10.5_f32)))
                    .clicked()
                {
                    app.roadmap_phase_filter = None;
                }
                for phase in RoadmapPhase::ALL {
                    let sel = app.roadmap_phase_filter == Some(phase);
                    if ui
                        .selectable_label(
                            sel,
                            RichText::new(phase.short_label().to_uppercase()).font(mono_font(10.5_f32)),
                        )
                        .clicked()
                    {
                        app.roadmap_phase_filter = Some(phase);
                    }
                }
            });
        });

        ui.add_space(10.0_f32);

        // Target Law / Tech Blueprint
        cyber_panel(ui, BORDER_DIM, Some(COLOR_GREEN), 10.0_f32, |ui| {
            ui.columns(2, |cols| {
                cols[0].label(
                    RichText::new("// TARGET LAWS")
                        .font(mono_font(10.5_f32))
                        .strong()
                        .color(ACCENT_YELLOW),
                );
                for l in dir_prof.target_laws {
                    cols[0].label(RichText::new(format!("> {}", l)).size(11.0_f32).color(TEXT_SECONDARY));
                }

                cols[1].label(
                    RichText::new("// PRIORITY TECH QUEUE")
                        .font(mono_font(10.5_f32))
                        .strong()
                        .color(COLOR_CYAN),
                );
                for t in dir_prof.priority_techs {
                    cols[1].label(RichText::new(format!("> {}", t)).size(11.0_f32).color(TEXT_SECONDARY));
                }
            });
        });

        ui.add_space(10.0_f32);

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

            cyber_panel(ui, BORDER_CYAN_DIM, Some(ACCENT_YELLOW), 10.0_f32, |ui| {
                cyber_heading(ui, phase.label());
                ui.add_space(6.0_f32);

                for step in phase_steps {
                    let mut checked = app.state.completed_steps.contains(&step.id);
                    Frame::new()
                        .fill(if checked { BG_INPUT } else { BG_ELEVATED })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if checked { BORDER_DIM } else { BORDER_CYAN_DIM },
                        ))
                        .corner_radius(CornerRadius::same(1))
                        .inner_margin(Margin::symmetric(10, 7))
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
                                                (ACCENT_YELLOW, ACCENT_YELLOW_SOFT)
                                            }
                                        };
                                        cyber_tag(ui, step.priority.label(), fg, bg);
                                        cyber_tag(
                                            ui,
                                            &step.category.to_uppercase(),
                                            COLOR_CYAN,
                                            COLOR_CYAN_BG,
                                        );
                                        ui.label(
                                            RichText::new(&step.title)
                                                .strong()
                                                .size(12.5_f32)
                                                .color(if checked {
                                                    TEXT_MUTED
                                                } else {
                                                    TEXT_PRIMARY
                                                }),
                                        );
                                    });
                                    ui.label(
                                        RichText::new(&step.detail)
                                            .size(11.5_f32)
                                            .color(if checked {
                                                TEXT_MUTED
                                            } else {
                                                TEXT_SECONDARY
                                            }),
                                    );
                                });
                            });
                        });
                    ui.add_space(5.0_f32);
                }
            });
            ui.add_space(8.0_f32);
        }
    });
}
