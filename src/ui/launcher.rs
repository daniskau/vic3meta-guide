use egui::{Align, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit, Ui};

use crate::data::{
    archetypes, country_by_id, direction_profile, search_countries, CountriesFilterGroup,
};
use crate::models::{CountryProfile, PlayDirection};
use crate::theme::{
    accent_panel, card_panel, pill_badge, primary_button, select_card, tier_badge, zoom_controls,
    ACCENT_PRIMARY, ACCENT_PRIMARY_SOFT, BG_CANVAS, BG_ELEVATED, BG_INPUT, BORDER_SUBTLE,
    COLOR_GREEN, COLOR_GREEN_BG, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::Vic3App;

pub fn render_launcher(app: &mut Vic3App, ctx: &egui::Context) {
    egui::CentralPanel::default()
        .frame(Frame::new().fill(BG_CANVAS).inner_margin(Margin::same(16)))
        .show(ctx, |ui| {
            ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                let max_w = 1220.0_f32.min(ui.available_width() - 16.0_f32);
                ui.vertical_centered(|ui| {
                    ui.set_max_width(max_w);
                    ui.add_space(6.0_f32);

                    // Clean Header Card
                    accent_panel(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new("Victoria 3 META Companion")
                                        .size(23.0_f32)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
                                pill_badge(
                                    ui,
                                    "Patch 1.15.3",
                                    ACCENT_PRIMARY,
                                    ACCENT_PRIMARY_SOFT,
                                );
                                pill_badge(ui, "Offline", COLOR_GREEN, COLOR_GREEN_BG);
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                zoom_controls(ui, &mut app.state.ui_zoom);
                            });
                        });
                        ui.add_space(4.0_f32);
                        ui.label(
                            RichText::new(
                                "Choose your country and playstyle to get a tailored roadmap, interactive Tech Rush Advisor, full META guides, and live decision calculators.",
                            )
                            .size(13.5_f32)
                            .color(TEXT_SECONDARY),
                        );
                    });

                    // Saved Campaigns Manager (separate progress, techs, laws & notes per run)
                    if !app.state.saved_campaigns.is_empty() {
                        ui.add_space(10.0_f32);
                        card_panel(ui, |ui| {
                            ui.label(
                                RichText::new("Saved Campaigns")
                                    .size(15.0_f32)
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            ui.add_space(4.0_f32);
                            let mut saved_list: Vec<_> =
                                app.state.saved_campaigns.values().cloned().collect();
                            saved_list.sort_by(|a, b| a.display_name.cmp(&b.display_name));

                            let mut resume_key: Option<String> = None;
                            let mut delete_key: Option<String> = None;

                            ui.horizontal_wrapped(|ui| {
                                for s in saved_list {
                                    Frame::new()
                                        .fill(BG_ELEVATED)
                                        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                                        .corner_radius(CornerRadius::same(6))
                                        .inner_margin(Margin::symmetric(10, 6))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.vertical(|ui| {
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{} - {}",
                                                            s.display_name,
                                                            s.direction.short_label()
                                                        ))
                                                        .size(13.0_f32)
                                                        .strong()
                                                        .color(TEXT_PRIMARY),
                                                    );
                                                    ui.label(
                                                        RichText::new(format!(
                                                            "{} · {}/28 techs · {} steps",
                                                            s.era.short_label(),
                                                            s.researched_techs.len(),
                                                            s.completed_steps.len()
                                                        ))
                                                        .size(11.5_f32)
                                                        .color(TEXT_MUTED),
                                                    );
                                                });
                                                if ui.small_button("Resume").clicked() {
                                                    resume_key = Some(s.key.clone());
                                                }
                                                if ui.small_button("Delete").clicked() {
                                                    delete_key = Some(s.key.clone());
                                                }
                                            });
                                        });
                                }
                            });

                            if let Some(k) = resume_key {
                                app.start_or_resume_campaign(Some(k), false);
                            }
                            if let Some(k) = delete_key {
                                app.delete_saved_campaign(&k);
                            }
                        });
                    } else if !app.state.recent_campaigns.is_empty() {
                        ui.add_space(8.0_f32);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Recent:").size(13.0_f32).color(TEXT_MUTED));
                            let recents = app.state.recent_campaigns.clone();
                            for (cid, dir) in recents.into_iter().take(5) {
                                let label = if let Some(c) = country_by_id(&cid) {
                                    format!("{} — {}", c.name, dir.short_label())
                                } else {
                                    format!("{} — {}", cid, dir.short_label())
                                };
                                if ui.small_button(label).clicked() {
                                    app.select_country_id(&cid);
                                    app.state.direction = dir;
                                    app.enter_dashboard();
                                }
                            }
                        });
                    }

                    ui.add_space(14.0_f32);

                    ui.columns(2, |cols| {
                        render_country_picker(app, &mut cols[0]);
                        render_direction_picker(app, &mut cols[1]);
                    });

                    ui.add_space(16.0_f32);
                });
            });
        });
}

fn render_country_picker(app: &mut Vic3App, ui: &mut Ui) {
    card_panel(ui, |ui| {
        ui.set_min_height(490.0_f32);
        ui.label(
            RichText::new("1. Choose Your Country")
                .size(17.5_f32)
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.add_space(6.0_f32);

        ui.horizontal(|ui| {
            let te = TextEdit::singleline(&mut app.launcher_search)
                .hint_text("Search any country (Prussia, Japan, UK, Greece...)")
                .desired_width(ui.available_width() - 72.0_f32);
            ui.add(te);
            if ui.button("Clear").clicked() {
                app.launcher_search.clear();
            }
        });

        ui.add_space(6.0_f32);
        ui.horizontal_wrapped(|ui| {
            for grp in CountriesFilterGroup::ALL {
                let selected = app.launcher_group == grp;
                let btn = egui::Button::new(
                    RichText::new(grp.label()).size(12.5_f32).color(if selected {
                        ACCENT_PRIMARY
                    } else {
                        TEXT_SECONDARY
                    }),
                )
                .fill(if selected {
                    ACCENT_PRIMARY_SOFT
                } else {
                    BG_ELEVATED
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected {
                        ACCENT_PRIMARY
                    } else {
                        BORDER_SUBTLE
                    },
                ))
                .corner_radius(CornerRadius::same(6));
                if ui.add(btn).clicked() {
                    app.launcher_group = grp;
                }
            }
        });

        ui.add_space(8.0_f32);
        let matches = search_countries(&app.launcher_search, app.launcher_group);
        let trimmed = app.launcher_search.trim().to_string();

        if !trimmed.is_empty()
            && !matches
                .iter()
                .any(|c| c.name.eq_ignore_ascii_case(&trimmed))
        {
            Frame::new()
                .fill(ACCENT_PRIMARY_SOFT)
                .stroke(Stroke::new(1.0_f32, ACCENT_PRIMARY))
                .corner_radius(CornerRadius::same(6))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!("Play as custom country: \"{}\"", trimmed))
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    ui.label(
                        RichText::new("Pick the closest starting archetype:")
                            .size(12.5_f32)
                            .color(TEXT_SECONDARY),
                    );
                    ui.add_space(4.0_f32);
                    ui.horizontal_wrapped(|ui| {
                        for arch in archetypes() {
                            let is_sel = app.use_custom_country
                                && app.state.custom_archetype_id == arch.id;
                            if ui.selectable_label(is_sel, arch.name).clicked() {
                                app.use_custom_country = true;
                                app.state.custom_country_name = trimmed.clone();
                                app.state.custom_archetype_id = arch.id.to_string();
                                app.state.active_country_id = arch.id.to_string();
                                app.state.current_laws = arch.starting_laws;
                                if let Some(best) = arch.best_directions.first() {
                                    app.state.direction = *best;
                                }
                            }
                        }
                    });
                });
            ui.add_space(6.0_f32);
        }

        ScrollArea::vertical()
            .id_salt("country_scroll")
            .max_height(460.0_f32)
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                for country in matches {
                    let selected =
                        !app.use_custom_country && app.state.active_country_id == country.id;
                    render_country_card(ui, country, selected, || {
                        app.use_custom_country = false;
                        app.state.custom_country_name.clear();
                        app.select_country_id(country.id);
                    });
                    ui.add_space(6.0_f32);
                }
            });
    });
}

fn render_country_card(
    ui: &mut Ui,
    country: &CountryProfile,
    selected: bool,
    on_click: impl FnOnce(),
) {
    let resp = select_card(ui, country.id, selected, false, 0.0_f32, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(country.name)
                    .size(15.0_f32)
                    .strong()
                    .color(if selected {
                        ACCENT_PRIMARY
                    } else {
                        TEXT_PRIMARY
                    }),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                tier_badge(ui, country.tier);
                ui.label(
                    RichText::new(country.rank.label())
                        .size(12.0_f32)
                        .color(TEXT_MUTED),
                );
            });
        });
        ui.label(
            RichText::new(country.summary)
                .size(13.0_f32)
                .color(TEXT_SECONDARY),
        );
    });

    if resp.clicked() {
        on_click();
    }
}

fn render_direction_picker(app: &mut Vic3App, ui: &mut Ui) {
    let active_country = app.active_country_profile();
    let active_name = app.active_country_display_name();

    card_panel(ui, |ui| {
        ui.set_min_height(490.0_f32);
        ui.label(
            RichText::new("2. Choose Your Playstyle")
                .size(17.5_f32)
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.label(
            RichText::new(format!("Selected country: {}", active_name))
                .size(13.0_f32)
                .color(ACCENT_PRIMARY),
        );
        ui.add_space(6.0_f32);

        ui.columns(2, |dcols| {
            for (i, dir) in PlayDirection::ALL.iter().enumerate() {
                let col = &mut dcols[i % 2];
                let prof = direction_profile(*dir);
                let selected = app.state.direction == *dir;
                let recommended = active_country.best_directions.contains(dir);

                let resp = select_card(col, ("dir", i), selected, recommended, 70.0_f32, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(dir.short_label())
                                .size(14.0_f32)
                                .strong()
                                .color(if selected {
                                    ACCENT_PRIMARY
                                } else {
                                    TEXT_PRIMARY
                                }),
                        );
                        if recommended {
                            pill_badge(ui, "Best Fit", COLOR_GREEN, COLOR_GREEN_BG);
                        }
                    });
                    ui.add_space(2.0_f32);
                    ui.label(
                        RichText::new(prof.tagline)
                            .size(12.5_f32)
                            .color(TEXT_SECONDARY),
                    );
                });

                if resp.clicked() {
                    app.state.direction = *dir;
                }
                col.add_space(6.0_f32);
            }
        });

        ui.add_space(10.0_f32);
        let chosen = direction_profile(app.state.direction);
        Frame::new()
            .fill(BG_INPUT)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(7))
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(app.state.direction.label())
                        .size(14.5_f32)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.label(
                    RichText::new(format!("Preferred Power Bloc: {}", chosen.preferred_bloc))
                        .size(12.5_f32)
                        .color(ACCENT_PRIMARY),
                );
                ui.add_space(2.0_f32);
                ui.label(
                    RichText::new(chosen.philosophy)
                        .size(13.0_f32)
                        .color(TEXT_SECONDARY),
                );
            });

        ui.add_space(8.0_f32);
        let sel_key = app.current_selection_key();
        let has_saved = app.state.saved_campaigns.contains_key(&sel_key);
        let cta_text = if has_saved {
            format!(
                "Resume Saved Run: {}  -  {}",
                active_name,
                app.state.direction.short_label()
            )
        } else {
            format!(
                "Start New Run: {}  -  {}",
                active_name,
                app.state.direction.short_label()
            )
        };
        if primary_button(ui, &cta_text, ui.available_width(), 44.0_f32).clicked() {
            app.start_or_resume_campaign(None, false);
        }
        if has_saved {
            ui.add_space(4.0_f32);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("This country + playstyle already has a saved campaign.")
                        .size(12.0_f32)
                        .color(TEXT_MUTED),
                );
                if ui.small_button("Start Fresh Run").clicked() {
                    app.start_or_resume_campaign(None, true);
                }
            });
        }
    });
}
