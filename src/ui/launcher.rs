use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit,
    Ui,
};

use crate::data::{
    archetypes, country_by_id, direction_profile, search_countries, CountriesFilterGroup,
};
use crate::models::{CountryProfile, PlayDirection};
use crate::theme::{
    cyber_cta_button, cyber_panel, cyber_select_card, cyber_stripe_divider, cyber_tag,
    mono_font, paint_cyber_backdrop, tier_tag, ACCENT_YELLOW, ACCENT_YELLOW_SOFT, BG_ELEVATED,
    BG_INPUT, BORDER_CYAN_DIM, BORDER_DIM, COLOR_CRIMSON, COLOR_CRIMSON_BG, COLOR_CYAN,
    COLOR_CYAN_BG, COLOR_GREEN, COLOR_GREEN_BG, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::Vic3App;

pub fn render_launcher(app: &mut Vic3App, ctx: &egui::Context) {
    egui::CentralPanel::default()
        .frame(Frame::new().fill(Color32::TRANSPARENT).inner_margin(Margin::same(12)))
        .show(ctx, |ui| {
            paint_cyber_backdrop(ui);
            ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
                let max_w = 1180.0_f32.min(ui.available_width() - 16.0_f32);
                ui.vertical_centered(|ui| {
                    ui.set_max_width(max_w);
                    ui.add_space(10.0_f32);

                    // Night City Briefing Header
                    cyber_panel(ui, COLOR_CYAN, Some(ACCENT_YELLOW), 14.0_f32, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("VIC3 // NETRUNNER PROTOCOL")
                                        .font(mono_font(23.0_f32))
                                        .strong()
                                        .color(ACCENT_YELLOW),
                                );
                                ui.label(
                                    RichText::new(
                                        "Select target nation & strategic directive to compile your live Patch 1.15.3 roadmap, archive, and tactical calculators.",
                                    )
                                    .size(12.5_f32)
                                    .color(TEXT_SECONDARY),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                cyber_tag(ui, "PATCH 1.15.3", ACCENT_YELLOW, ACCENT_YELLOW_SOFT);
                                cyber_tag(ui, "IVAN-CHAI", COLOR_CRIMSON, COLOR_CRIMSON_BG);
                                cyber_tag(ui, "OFFLINE HUD", COLOR_GREEN, COLOR_GREEN_BG);
                            });
                        });
                        ui.add_space(6.0_f32);
                        cyber_stripe_divider(ui, 3.0_f32);
                    });

                    // Recent Sessions Strip
                    if !app.state.recent_campaigns.is_empty() {
                        ui.add_space(8.0_f32);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new("// RECENT LINKS:")
                                    .font(mono_font(10.5_f32))
                                    .color(COLOR_CYAN),
                            );
                            let recents = app.state.recent_campaigns.clone();
                            for (cid, dir) in recents.into_iter().take(5) {
                                let label = if let Some(c) = country_by_id(&cid) {
                                    format!("{} >> {}", c.name.to_uppercase(), dir.short_label().to_uppercase())
                                } else {
                                    format!("{} >> {}", cid.to_uppercase(), dir.short_label().to_uppercase())
                                };
                                if ui
                                    .small_button(RichText::new(label).font(mono_font(10.5_f32)))
                                    .clicked()
                                {
                                    app.select_country_id(&cid);
                                    app.state.direction = dir;
                                    app.enter_dashboard();
                                }
                            }
                        });
                    }

                    ui.add_space(12.0_f32);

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
    cyber_panel(ui, BORDER_CYAN_DIM, Some(COLOR_CYAN), 12.0_f32, |ui| {
        ui.set_min_height(520.0_f32);
        ui.label(
            RichText::new("01 // SELECT TARGET NATION")
                .font(mono_font(14.5_f32))
                .strong()
                .color(COLOR_CYAN),
        );
        ui.add_space(6.0_f32);

        ui.horizontal(|ui| {
            let te = TextEdit::singleline(&mut app.launcher_search)
                .font(mono_font(12.0_f32))
                .hint_text("> scan nation (Prussia, Japan, UK, Greece...)")
                .desired_width(ui.available_width() - 62.0_f32);
            ui.add(te);
            if ui
                .button(RichText::new("CLR").font(mono_font(11.0_f32)))
                .clicked()
            {
                app.launcher_search.clear();
            }
        });

        ui.add_space(6.0_f32);
        ui.horizontal_wrapped(|ui| {
            for grp in CountriesFilterGroup::ALL {
                let selected = app.launcher_group == grp;
                let btn = egui::Button::new(
                    RichText::new(grp.label().to_uppercase())
                        .font(mono_font(10.0_f32))
                        .color(if selected {
                            ACCENT_YELLOW
                        } else {
                            TEXT_SECONDARY
                        }),
                )
                .fill(if selected {
                    ACCENT_YELLOW_SOFT
                } else {
                    BG_ELEVATED
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected { ACCENT_YELLOW } else { BORDER_DIM },
                ))
                .corner_radius(CornerRadius::same(1));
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
                .fill(COLOR_CYAN_BG)
                .stroke(Stroke::new(1.2_f32, COLOR_CYAN))
                .corner_radius(CornerRadius::same(1))
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!(">> CUSTOM TARGET: \"{}\"", trimmed.to_uppercase()))
                            .font(mono_font(11.5_f32))
                            .strong()
                            .color(COLOR_CYAN),
                    );
                    ui.label(
                        RichText::new("Assign closest starting archetype:")
                            .size(11.0_f32)
                            .color(TEXT_SECONDARY),
                    );
                    ui.add_space(4.0_f32);
                    ui.horizontal_wrapped(|ui| {
                        for arch in archetypes() {
                            let is_sel = app.use_custom_country
                                && app.state.custom_archetype_id == arch.id;
                            if ui
                                .selectable_label(
                                    is_sel,
                                    RichText::new(arch.name).font(mono_font(10.5_f32)),
                                )
                                .clicked()
                            {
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
            .max_height(395.0_f32)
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
                    ui.add_space(5.0_f32);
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
    let resp = cyber_select_card(ui, country.id, selected, false, 0.0_f32, 8.0_f32, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(country.name.to_uppercase())
                    .font(mono_font(12.5_f32))
                    .strong()
                    .color(if selected {
                        ACCENT_YELLOW
                    } else {
                        TEXT_PRIMARY
                    }),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                tier_tag(ui, country.tier);
                ui.label(
                    RichText::new(country.rank.label())
                        .font(mono_font(10.0_f32))
                        .color(TEXT_MUTED),
                );
            });
        });
        ui.label(
            RichText::new(country.summary)
                .size(11.0_f32)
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

    cyber_panel(ui, BORDER_CYAN_DIM, Some(ACCENT_YELLOW), 12.0_f32, |ui| {
        ui.set_min_height(520.0_f32);
        ui.label(
            RichText::new("02 // SELECT STRATEGIC DIRECTIVE")
                .font(mono_font(14.5_f32))
                .strong()
                .color(ACCENT_YELLOW),
        );
        ui.label(
            RichText::new(format!(">> LINKED TARGET: {}", active_name.to_uppercase()))
                .font(mono_font(11.0_f32))
                .color(COLOR_CYAN),
        );
        ui.add_space(8.0_f32);

        ui.columns(2, |dcols| {
            for (i, dir) in PlayDirection::ALL.iter().enumerate() {
                let col = &mut dcols[i % 2];
                let prof = direction_profile(*dir);
                let selected = app.state.direction == *dir;
                let recommended = active_country.best_directions.contains(dir);

                let resp = cyber_select_card(
                    col,
                    ("dir", i),
                    selected,
                    recommended,
                    76.0_f32,
                    8.0_f32,
                    |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(dir.short_label().to_uppercase())
                                    .font(mono_font(11.5_f32))
                                    .strong()
                                    .color(if selected {
                                        ACCENT_YELLOW
                                    } else {
                                        TEXT_PRIMARY
                                    }),
                            );
                            if recommended {
                                cyber_tag(ui, "FIT", COLOR_GREEN, COLOR_GREEN_BG);
                            }
                        });
                        ui.add_space(2.0_f32);
                        ui.label(RichText::new(prof.tagline).size(11.0_f32).color(TEXT_SECONDARY));
                    },
                );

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
            .stroke(Stroke::new(1.0_f32, BORDER_CYAN_DIM))
            .corner_radius(CornerRadius::same(1))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(format!("// {}", app.state.direction.label().to_uppercase()))
                        .font(mono_font(12.0_f32))
                        .strong()
                        .color(ACCENT_YELLOW),
                );
                ui.label(
                    RichText::new(format!("Power Bloc: {}", chosen.preferred_bloc))
                        .font(mono_font(10.5_f32))
                        .color(COLOR_CYAN),
                );
                ui.add_space(2.0_f32);
                ui.label(
                    RichText::new(chosen.philosophy)
                        .size(11.0_f32)
                        .color(TEXT_SECONDARY),
                );
            });

        ui.add_space(14.0_f32);
        let cta_text = format!(
            "INITIATE LINK: {}  >>  {}",
            active_name.to_uppercase(),
            app.state.direction.short_label().to_uppercase()
        );
        if cyber_cta_button(ui, &cta_text, ui.available_width(), 44.0_f32).clicked() {
            app.enter_dashboard();
        }
    });
}
