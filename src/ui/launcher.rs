use egui::{
    Align, Color32, FontId, Frame, Layout, Margin, RichText, ScrollArea, Stroke, TextEdit, Ui,
    Vec2,
};

use crate::data::{
    archetypes, country_by_id, direction_profile, search_countries, CountriesFilterGroup,
};
use crate::models::{CountryProfile, PlayDirection};
use crate::theme::{
    card_frame, gold_card_frame, pill_badge, tier_badge, ACCENT_GOLD, ACCENT_GOLD_SOFT,
    BG_ELEVATED, BG_INPUT, BORDER_SUBTLE, COLOR_BLUE, COLOR_BLUE_BG, COLOR_EMERALD,
    COLOR_EMERALD_BG, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::Vic3App;

pub fn render_launcher(app: &mut Vic3App, ctx: &egui::Context) {
    egui::CentralPanel::default().show(ctx, |ui| {
        ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            let max_w = 1160.0_f32.min(ui.available_width() - 24.0);
            ui.vertical_centered(|ui| {
                ui.set_max_width(max_w);
                ui.add_space(16.0);

                // Header Banner
                gold_card_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("VICTORIA 3  •  META COMPANION")
                                    .font(FontId::proportional(24.0))
                                    .strong()
                                    .color(ACCENT_GOLD),
                            );
                            ui.label(
                                RichText::new(
                                    "Pick your country and strategic direction to unlock your tailored campaign roadmap, full 1.9+ META compendium, and live decision calculators.",
                                )
                                .size(13.0)
                                .color(TEXT_SECONDARY),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            pill_badge(ui, "v1.9+ META", ACCENT_GOLD, ACCENT_GOLD_SOFT);
                            pill_badge(ui, "OFFLINE • FAST", COLOR_EMERALD, COLOR_EMERALD_BG);
                        });
                    });
                });

                // Recent campaigns quick resume
                if !app.state.recent_campaigns.is_empty() {
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Recent:").size(12.0).color(TEXT_MUTED));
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

                ui.add_space(14.0);

                // Two-column Launcher Body
                ui.columns(2, |cols| {
                    // LEFT: Country Selector
                    render_country_picker(app, &mut cols[0]);

                    // RIGHT: Play Direction Picker + Launch CTA
                    render_direction_picker(app, &mut cols[1]);
                });

                ui.add_space(20.0);
            });
        });
    });
}

fn render_country_picker(app: &mut Vic3App, ui: &mut Ui) {
    card_frame().show(ui, |ui| {
        ui.set_min_height(520.0);
        ui.label(
            RichText::new("1. Choose Your Country")
                .font(FontId::proportional(16.5))
                .strong()
                .color(ACCENT_GOLD),
        );
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            let te = TextEdit::singleline(&mut app.launcher_search)
                .hint_text("Type any country (e.g. Prussia, Japan, UK, Greece...)")
                .desired_width(ui.available_width() - 62.0);
            ui.add(te);
            if ui.button("Clear").clicked() {
                app.launcher_search.clear();
            }
        });

        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for grp in CountriesFilterGroup::ALL {
                let selected = app.launcher_group == grp;
                let btn = egui::Button::new(
                    RichText::new(grp.label())
                        .size(11.5)
                        .color(if selected { ACCENT_GOLD } else { TEXT_SECONDARY }),
                )
                .fill(if selected { ACCENT_GOLD_SOFT } else { BG_ELEVATED })
                .stroke(Stroke::new(
                    1.0,
                    if selected { ACCENT_GOLD } else { BORDER_SUBTLE },
                ));
                if ui.add(btn).clicked() {
                    app.launcher_group = grp;
                }
            }
        });

        ui.add_space(8.0);
        let matches = search_countries(&app.launcher_search, app.launcher_group);
        let trimmed = app.launcher_search.trim().to_string();

        // Offer custom country if typed name doesn't match an exact preset
        if !trimmed.is_empty()
            && !matches
                .iter()
                .any(|c| c.name.eq_ignore_ascii_case(&trimmed))
        {
            Frame::new()
                .fill(COLOR_BLUE_BG)
                .stroke(Stroke::new(1.0, COLOR_BLUE))
                .corner_radius(egui::CornerRadius::same(6))
                .inner_margin(Margin::same(10))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(format!("Play as custom country: \"{}\"", trimmed))
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    ui.label(
                        RichText::new("Pick the closest starting archetype for tailored advice:")
                            .size(11.5)
                            .color(TEXT_SECONDARY),
                    );
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for arch in archetypes() {
                            let is_sel = app.use_custom_country
                                && app.state.custom_archetype_id == arch.id;
                            if ui
                                .selectable_label(is_sel, arch.name)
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
            ui.add_space(6.0);
        }

        ScrollArea::vertical()
            .id_salt("country_scroll")
            .max_height(390.0)
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                for country in matches {
                    let selected = !app.use_custom_country
                        && app.state.active_country_id == country.id;
                    render_country_card(ui, country, selected, || {
                        app.use_custom_country = false;
                        app.state.custom_country_name.clear();
                        app.select_country_id(country.id);
                    });
                    ui.add_space(5.0);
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
    let resp = Frame::new()
        .fill(if selected { ACCENT_GOLD_SOFT } else { BG_INPUT })
        .stroke(Stroke::new(
            if selected { 1.5 } else { 1.0 },
            if selected { ACCENT_GOLD } else { BORDER_SUBTLE },
        ))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(country.name)
                        .strong()
                        .size(13.5)
                        .color(if selected { ACCENT_GOLD } else { TEXT_PRIMARY }),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    tier_badge(ui, country.tier);
                    ui.label(
                        RichText::new(country.rank.label())
                            .size(11.0)
                            .color(TEXT_MUTED),
                    );
                });
            });
            ui.label(
                RichText::new(country.summary)
                    .size(11.5)
                    .color(TEXT_SECONDARY),
            );
        })
        .response;

    if ui
        .interact(resp.rect, ui.id().with(country.id), egui::Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        on_click();
    }
}

fn render_direction_picker(app: &mut Vic3App, ui: &mut Ui) {
    let active_country = app.active_country_profile();
    let active_name = app.active_country_display_name();

    card_frame().show(ui, |ui| {
        ui.set_min_height(520.0);
        ui.label(
            RichText::new("2. Choose Your Strategic Direction")
                .font(FontId::proportional(16.5))
                .strong()
                .color(ACCENT_GOLD),
        );
        ui.label(
            RichText::new(format!("Selected nation: {}", active_name))
                .size(12.0)
                .color(TEXT_SECONDARY),
        );
        ui.add_space(8.0);

        ui.columns(2, |dcols| {
            for (i, dir) in PlayDirection::ALL.iter().enumerate() {
                let col = &mut dcols[i % 2];
                let prof = direction_profile(*dir);
                let selected = app.state.direction == *dir;
                let recommended = active_country.best_directions.contains(dir);

                let frame_resp = Frame::new()
                    .fill(if selected { ACCENT_GOLD_SOFT } else { BG_INPUT })
                    .stroke(Stroke::new(
                        if selected { 1.5 } else { 1.0 },
                        if selected {
                            ACCENT_GOLD
                        } else if recommended {
                            Color32::from_rgb(0x36, 0x62, 0x4A)
                        } else {
                            BORDER_SUBTLE
                        },
                    ))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(Margin::same(9))
                    .show(col, |ui| {
                        ui.set_width(ui.available_width());
                        ui.set_min_height(78.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(dir.short_label())
                                    .strong()
                                    .size(13.0)
                                    .color(if selected { ACCENT_GOLD } else { TEXT_PRIMARY }),
                            );
                            if recommended {
                                pill_badge(ui, "FIT", COLOR_EMERALD, COLOR_EMERALD_BG);
                            }
                        });
                        ui.add_space(2.0);
                        ui.label(RichText::new(prof.tagline).size(11.0).color(TEXT_SECONDARY));
                    })
                    .response;

                if col
                    .interact(
                        frame_resp.rect,
                        col.id().with(("dir", i)),
                        egui::Sense::click(),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    app.state.direction = *dir;
                }
                col.add_space(6.0);
            }
        });

        ui.add_space(10.0);
        // Selected Direction Preview
        let chosen = direction_profile(app.state.direction);
        Frame::new()
            .fill(BG_ELEVATED)
            .stroke(Stroke::new(1.0, BORDER_SUBTLE))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.label(
                    RichText::new(app.state.direction.label())
                        .strong()
                        .size(13.0)
                        .color(ACCENT_GOLD),
                );
                ui.label(
                    RichText::new(format!("Preferred Power Bloc: {}", chosen.preferred_bloc))
                        .size(11.5)
                        .color(TEXT_PRIMARY),
                );
                ui.label(
                    RichText::new(chosen.philosophy)
                        .size(11.5)
                        .color(TEXT_SECONDARY),
                );
            });

        ui.add_space(14.0);
        let cta = egui::Button::new(
            RichText::new(format!(
                "LAUNCH COMPANION: {}  →  {}",
                active_name.to_uppercase(),
                app.state.direction.short_label().to_uppercase()
            ))
            .font(FontId::proportional(14.0))
            .strong()
            .color(Color32::from_rgb(0x14, 0x12, 0x0C)),
        )
        .fill(ACCENT_GOLD)
        .min_size(Vec2::new(ui.available_width(), 44.0))
        .corner_radius(egui::CornerRadius::same(7));

        if ui.add(cta).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            app.enter_dashboard();
        }
    });
}
