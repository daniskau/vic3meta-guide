use egui::{Color32, ComboBox, RichText, ScrollArea, Slider, TextEdit, Ui};

use crate::engine::{
    advise_build_order, calc_construction_loop, calc_infamy_plan, calc_multi_army_summary,
    calc_navy_plan, calc_tax_comparison, evaluate_state_hub, recommend_next_law, ArmyDoctrine,
    ArmyFormation, ArmyTechTier, ConstructionPM, MarketGood, MobilizationOptions, NavyDoctrine,
    PricePressure, VerdictLevel,
};
use crate::models::{
    CitizenshipLaw, EconomicLaw, EducationLaw, LandReformLaw, PolicingLaw, TaxationLaw, TradeLaw,
};
use crate::theme::{
    card_panel, metric_tile, num_font, pill_badge, progress_bar, section_heading, subtle_box,
    verdict_box, ACCENT_PRIMARY, ACCENT_PRIMARY_SOFT, COLOR_AMBER, COLOR_AMBER_BG, COLOR_CRIMSON,
    COLOR_CRIMSON_BG, COLOR_GREEN, COLOR_GREEN_BG, COLOR_PURPLE, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::Vic3App;

fn fmt_pounds(val: f64) -> String {
    let abs = val.abs();
    let sign = if val < 0.0 { "-" } else { "" };
    if abs >= 1_000_000.0 {
        format!("{}£{:.2}M", sign, abs / 1_000_000.0)
    } else if abs >= 1_000.0 {
        format!("{}£{:.1}k", sign, abs / 1_000.0)
    } else {
        format!("{}£{:.0}", sign, abs)
    }
}

fn verdict_colors(level: VerdictLevel) -> (Color32, Color32) {
    match level {
        VerdictLevel::Good => (COLOR_GREEN, COLOR_GREEN_BG),
        VerdictLevel::Warning => (COLOR_AMBER, COLOR_AMBER_BG),
        VerdictLevel::Danger => (COLOR_CRIMSON, COLOR_CRIMSON_BG),
    }
}

// ==================== 1. CONSTRUCTION LOOP CALCULATOR ====================

pub fn render_construction_tool(app: &mut Vic3App, ui: &mut Ui) {
    let rank = app.active_country_profile().rank;
    let rep = calc_construction_loop(
        app.cons_pm,
        app.cons_sectors,
        app.cons_weekly_surplus,
        rank,
        app.cons_price_mods,
    );

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        card_panel(ui, |ui| {
            section_heading(ui, "Construction Loop & Deficit Calculator");
            ui.label(
                RichText::new("Depress input goods (-15% to -30%) before upgrading Construction PMs, and stagger upgrades state-by-state in Patch 1.15.")
                    .size(13.5_f32)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(10.0_f32);

            ui.columns(2, |cols| {
                cols[0].horizontal(|ui| {
                    ui.label("Production Method:");
                    ComboBox::from_id_salt("cons_pm")
                        .selected_text(app.cons_pm.label())
                        .show_ui(ui, |ui| {
                            for pm in ConstructionPM::ALL {
                                ui.selectable_value(&mut app.cons_pm, pm, pm.label());
                            }
                        });
                });

                cols[0].add(Slider::new(&mut app.cons_sectors, 1..=200).text("Sectors"));
                cols[0].add(
                    Slider::new(&mut app.cons_weekly_surplus, -250_000.0..=500_000.0)
                        .text("Weekly Balance (£)")
                        .step_by(500.0),
                );
                cols[0].label(
                    RichText::new(format!(
                        "Active rank: {} ({})",
                        rank.label(),
                        if rank.is_recognized() {
                            "low-interest debt OK"
                        } else {
                            "stay cash-positive!"
                        }
                    ))
                    .size(13.0_f32)
                    .color(if rank.is_recognized() {
                        ACCENT_PRIMARY
                    } else {
                        COLOR_CRIMSON
                    }),
                );

                cols[1].label(
                    RichText::new("Local Hub Price Modifiers (%)")
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                match app.cons_pm {
                    ConstructionPM::Wooden => {
                        cols[1].add(Slider::new(&mut app.cons_price_mods.wood_pct, -75.0..=75.0).text("Wood %"));
                        cols[1].add(Slider::new(&mut app.cons_price_mods.fabric_pct, -75.0..=75.0).text("Fabric %"));
                    }
                    ConstructionPM::IronFrame => {
                        cols[1].add(Slider::new(&mut app.cons_price_mods.iron_pct, -75.0..=75.0).text("Iron %"));
                        cols[1].add(Slider::new(&mut app.cons_price_mods.wood_pct, -75.0..=75.0).text("Wood %"));
                        cols[1].add(Slider::new(&mut app.cons_price_mods.fabric_pct, -75.0..=75.0).text("Fabric %"));
                        cols[1].add(Slider::new(&mut app.cons_price_mods.tools_pct, -75.0..=75.0).text("Tools %"));
                    }
                    ConstructionPM::SteelFrame => {
                        cols[1].add(Slider::new(&mut app.cons_price_mods.steel_pct, -75.0..=75.0).text("Steel %"));
                        cols[1].add(Slider::new(&mut app.cons_price_mods.glass_pct, -75.0..=75.0).text("Glass %"));
                        cols[1].add(Slider::new(&mut app.cons_price_mods.explosives_pct, -75.0..=75.0).text("Explosives %"));
                        cols[1].add(Slider::new(&mut app.cons_price_mods.tools_pct, -75.0..=75.0).text("Tools %"));
                    }
                    ConstructionPM::ArcWelded => {
                        cols[1].add(Slider::new(&mut app.cons_price_mods.steel_pct, -75.0..=75.0).text("Steel %"));
                        cols[1].add(Slider::new(&mut app.cons_price_mods.glass_pct, -75.0..=75.0).text("Glass %"));
                        cols[1].add(Slider::new(&mut app.cons_price_mods.explosives_pct, -75.0..=75.0).text("Explosives %"));
                        cols[1].add(Slider::new(&mut app.cons_price_mods.tools_pct, -75.0..=75.0).text("Tools %"));
                        cols[1].add(Slider::new(&mut app.cons_price_mods.electricity_pct, -75.0..=75.0).text("Electricity %"));
                    }
                }
                if cols[1].small_button("Reset Prices").clicked() {
                    app.cons_price_mods = Default::default();
                }
            });
        });

        ui.add_space(12.0_f32);
        ui.horizontal_wrapped(|ui| {
            metric_tile(
                ui,
                "Total Construction",
                &format!("{:.0} CP", rep.total_cp),
                &format!("{} sectors", app.cons_sectors),
                COLOR_AMBER,
            );
            metric_tile(
                ui,
                "Weekly Cost",
                &fmt_pounds(rep.total_weekly_cost),
                &format!("Goods {} + Wages {}", fmt_pounds(rep.weekly_goods_cost), fmt_pounds(rep.weekly_wages)),
                ACCENT_PRIMARY,
            );
            metric_tile(
                ui,
                "Cost per CP",
                &fmt_pounds(rep.cost_per_cp),
                "Lower = faster snowball",
                COLOR_GREEN,
            );
            metric_tile(
                ui,
                "Treasury Target",
                &format!("{} sectors", rep.max_sustainable_sectors),
                "100% state-funded",
                COLOR_PURPLE,
            );
        });

        ui.add_space(12.0_f32);
        let (fg, bg) = verdict_colors(rep.verdict_level);
        verdict_box(ui, rep.verdict_title, &rep.verdict_body, fg, bg);

        ui.add_space(12.0_f32);
        ui.columns(2, |cols| {
            card_panel(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("Weekly Goods Demand")
                        .size(15.0_f32)
                        .strong()
                        .color(ACCENT_PRIMARY),
                );
                ui.add_space(4.0_f32);
                for d in &rep.demands {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(d.name).strong().color(TEXT_PRIMARY));
                        ui.label(RichText::new(format!("{:.0} units", d.units)).color(TEXT_SECONDARY));
                        ui.label(
                            RichText::new(format!("({}/wk)", fmt_pounds(d.adjusted_cost)))
                                .font(num_font(13.0_f32))
                                .color(COLOR_AMBER),
                        );
                    });
                }
            });

            card_panel(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("Supporting Hub Buildings")
                        .size(15.0_f32)
                        .strong()
                        .color(COLOR_GREEN),
                );
                ui.add_space(4.0_f32);
                for b in &rep.support_buildings {
                    ui.horizontal(|ui| {
                        pill_badge(ui, &format!("Lvl {}", b.levels), COLOR_GREEN, COLOR_GREEN_BG);
                        ui.label(RichText::new(b.name).color(TEXT_PRIMARY));
                    });
                }
                ui.add_space(6.0_f32);
                ui.label(
                    RichText::new("Patch 1.15.3 Tip: Use Bulk Building Actions to privatize government-built mines and factories quickly under Laissez-Faire.")
                        .size(12.5_f32)
                        .color(TEXT_MUTED),
                );
            });
        });
    });
}

// ==================== 2. LAW & TAX ADVISOR ====================

pub fn render_law_tax_tool(app: &mut Vic3App, ui: &mut Ui) {
    let rank = app.active_country_profile().rank;
    let direction = app.state.direction;

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        card_panel(ui, |ui| {
            section_heading(ui, "Law Reform Advisor (Patch 1.15)");
            ui.label(
                RichText::new("Set your current laws to see the top 3 highest-impact next reforms (includes the 1.15 Factory Councils prerequisite for Council Republic).")
                    .size(13.5_f32)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(8.0_f32);

            let avail = ui.available_width();
            let num_cols = if avail >= 920.0_f32 {
                4
            } else if avail >= 660.0_f32 {
                3
            } else if avail >= 420.0_f32 {
                2
            } else {
                1
            };

            ui.columns(num_cols, |cols| {
                let mut col_idx = 0usize;
                let mut next_col = || -> usize {
                    let i = col_idx % num_cols;
                    col_idx += 1;
                    i
                };

                {
                    let ui = &mut cols[next_col()];
                    let w = ui.available_width().max(80.0_f32);
                    ComboBox::from_id_salt("law_econ")
                        .width(w)
                        .truncate()
                        .selected_text(format!("Econ: {}", app.state.current_laws.economic.label()))
                        .show_ui(ui, |ui| {
                            for l in EconomicLaw::ALL {
                                ui.selectable_value(&mut app.state.current_laws.economic, l, l.label());
                            }
                        });
                }
                {
                    let ui = &mut cols[next_col()];
                    let w = ui.available_width().max(80.0_f32);
                    ComboBox::from_id_salt("law_trade")
                        .width(w)
                        .truncate()
                        .selected_text(format!("Trade: {}", app.state.current_laws.trade.label()))
                        .show_ui(ui, |ui| {
                            for l in TradeLaw::ALL {
                                ui.selectable_value(&mut app.state.current_laws.trade, l, l.label());
                            }
                        });
                }
                {
                    let ui = &mut cols[next_col()];
                    let w = ui.available_width().max(80.0_f32);
                    ComboBox::from_id_salt("law_tax")
                        .width(w)
                        .truncate()
                        .selected_text(format!("Tax: {}", app.state.current_laws.taxation.label()))
                        .show_ui(ui, |ui| {
                            for l in TaxationLaw::ALL {
                                ui.selectable_value(&mut app.state.current_laws.taxation, l, l.label());
                            }
                        });
                }
                {
                    let ui = &mut cols[next_col()];
                    let w = ui.available_width().max(80.0_f32);
                    ComboBox::from_id_salt("law_land")
                        .width(w)
                        .truncate()
                        .selected_text(format!("Land: {}", app.state.current_laws.land_reform.label()))
                        .show_ui(ui, |ui| {
                            for l in LandReformLaw::ALL {
                                ui.selectable_value(&mut app.state.current_laws.land_reform, l, l.label());
                            }
                        });
                }
                {
                    let ui = &mut cols[next_col()];
                    let w = ui.available_width().max(80.0_f32);
                    ComboBox::from_id_salt("law_edu")
                        .width(w)
                        .truncate()
                        .selected_text(format!("Schools: {}", app.state.current_laws.education.label()))
                        .show_ui(ui, |ui| {
                            for l in EducationLaw::ALL {
                                ui.selectable_value(&mut app.state.current_laws.education, l, l.label());
                            }
                        });
                }
                {
                    let ui = &mut cols[next_col()];
                    let w = ui.available_width().max(80.0_f32);
                    ComboBox::from_id_salt("law_pol")
                        .width(w)
                        .truncate()
                        .selected_text(format!("Police: {}", app.state.current_laws.policing.label()))
                        .show_ui(ui, |ui| {
                            for l in PolicingLaw::ALL {
                                ui.selectable_value(&mut app.state.current_laws.policing, l, l.label());
                            }
                        });
                }
                {
                    let ui = &mut cols[next_col()];
                    let w = ui.available_width().max(80.0_f32);
                    ComboBox::from_id_salt("law_cit")
                        .width(w)
                        .truncate()
                        .selected_text(format!("Citizenship: {}", app.state.current_laws.citizenship.label()))
                        .show_ui(ui, |ui| {
                            for l in CitizenshipLaw::ALL {
                                ui.selectable_value(&mut app.state.current_laws.citizenship, l, l.label());
                            }
                        });
                }
                {
                    let ui = &mut cols[next_col()];
                    if ui
                        .add(egui::Button::new("Load 1836 Starting Laws").wrap())
                        .clicked()
                    {
                        app.state.current_laws = app.active_country_profile().starting_laws;
                    }
                }
            });

            ui.add_space(10.0_f32);
            let recs = recommend_next_law(&app.state.current_laws, direction, rank);
            if recs.is_empty() {
                verdict_box(
                    ui,
                    "Top-Tier Law Set Achieved",
                    "Your current laws already match the Patch 1.15.3 META for your active playstyle.",
                    COLOR_GREEN,
                    COLOR_GREEN_BG,
                );
            } else {
                for (i, r) in recs.iter().enumerate() {
                    subtle_box().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            pill_badge(ui, &format!("#{}", i + 1), ACCENT_PRIMARY, ACCENT_PRIMARY_SOFT);
                            pill_badge(ui, r.impact, COLOR_GREEN, COLOR_GREEN_BG);
                            ui.label(
                                RichText::new(format!("{}: {}", r.category, r.target_law))
                                    .strong()
                                    .size(14.5_f32)
                                    .color(TEXT_PRIMARY),
                            );
                        });
                        ui.label(RichText::new(r.rationale).size(13.5_f32).color(TEXT_SECONDARY));
                        ui.label(
                            RichText::new(format!(
                                "Supporters: {}  |  Opposers: {}",
                                r.supporters, r.opposers
                            ))
                            .size(12.5_f32)
                            .color(TEXT_MUTED),
                        );
                    });
                    ui.add_space(6.0_f32);
                }
            }
        });

        ui.add_space(12.0_f32);

        card_panel(ui, |ui| {
            section_heading(ui, "Taxation Yield Comparator");
            ui.add_space(6.0_f32);
            let narrow_sliders = ui.available_width() < 440.0_f32;
            let render_slider = |ui: &mut Ui, val: &mut f64, range: std::ops::RangeInclusive<f64>, label: &str| {
                if narrow_sliders {
                    ui.label(RichText::new(label).size(13.0_f32).color(TEXT_SECONDARY));
                    ui.add(Slider::new(val, range));
                } else {
                    ui.add(Slider::new(val, range).text(label));
                }
            };
            render_slider(ui, &mut app.tax_peasant_pct, 0.0..=95.0, "Subsistence Peasants %");
            render_slider(ui, &mut app.tax_worker_pct, 0.0..=95.0, "Workers / Machinists / Clerks %");
            render_slider(ui, &mut app.tax_upper_pct, 0.0..=80.0, "Capitalists / Aristocrats %");

            let report = calc_tax_comparison(
                app.tax_peasant_pct,
                app.tax_worker_pct,
                app.tax_upper_pct,
                app.state.current_laws.taxation,
            );
            ui.add_space(10.0_f32);
            verdict_box(
                ui,
                &format!("Best Tax Law: {}", report.best_law.label()),
                &report.recommendation,
                COLOR_GREEN,
                COLOR_GREEN_BG,
            );
            ui.add_space(10.0_f32);

            let max_score = report
                .entries
                .iter()
                .map(|e| e.index_score)
                .fold(1.0_f64, f64::max);
            for e in &report.entries {
                let frac = (e.index_score / max_score) as f32;
                let is_best = e.law == report.best_law;
                let is_cur = e.law == app.state.current_laws.taxation;
                let mut name = e.law.label().to_string();
                if is_cur {
                    name.push_str(" (Current)");
                }
                ui.label(
                    RichText::new(format!("{} — {}", name, e.note))
                        .size(13.0_f32)
                        .color(if is_best { COLOR_AMBER } else { TEXT_PRIMARY }),
                );
                progress_bar(
                    ui,
                    frac,
                    &format!("Index {:.0}", e.index_score),
                    (ui.available_width() - 8.0_f32).max(80.0_f32),
                    20.0_f32,
                    if is_best { COLOR_AMBER } else { ACCENT_PRIMARY },
                );
                ui.add_space(5.0_f32);
            }

            ui.add_space(8.0_f32);
            ui.label(
                RichText::new("Best Authority Consumption Taxes:")
                    .size(13.5_f32)
                    .strong()
                    .color(ACCENT_PRIMARY),
            );
            for tgt in report.consumption_targets {
                ui.label(
                    RichText::new(format!("• {}", tgt))
                        .size(13.0_f32)
                        .color(TEXT_SECONDARY),
                );
            }
        });
    });
}

// ==================== 3. MULTI-FORMATION ARMY & NAVY PLANNER ====================

pub fn render_military_tool(app: &mut Vic3App, ui: &mut Ui) {
    let summary = calc_multi_army_summary(&app.formations);
    let navy = calc_navy_plan(app.navy_ships, app.navy_doctrine);

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        card_panel(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                section_heading(ui, "Multi-Formation Army Planner");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("+ Raid Corps").clicked() {
                        app.formations.push(ArmyFormation {
                            name: format!("Raid Corps {}", app.formations.len() + 1),
                            battalions: 20,
                            doctrine: ArmyDoctrine::CavBlitz5050,
                            tier: ArmyTechTier::Skirmish,
                            mob: MobilizationOptions {
                                chocolate: false,
                                liquor: false,
                                first_aid: false,
                                radios: false,
                                forced_march: true,
                            },
                        });
                    }
                    if ui.small_button("+ Defense Wall").clicked() {
                        app.formations.push(ArmyFormation {
                            name: format!("Defense Wall {}", app.formations.len() + 1),
                            battalions: 40,
                            doctrine: ArmyDoctrine::DefenseInfantry100,
                            tier: ArmyTechTier::Skirmish,
                            mob: MobilizationOptions {
                                chocolate: false,
                                liquor: false,
                                first_aid: true,
                                radios: false,
                                forced_march: false,
                            },
                        });
                    }
                    if ui.small_button("+ Offense Stack").clicked() {
                        app.formations.push(ArmyFormation {
                            name: format!("Breakthrough {}", app.formations.len() + 1),
                            battalions: 60,
                            doctrine: ArmyDoctrine::Standard5050,
                            tier: ArmyTechTier::Skirmish,
                            mob: MobilizationOptions::default(),
                        });
                    }
                });
            });
            ui.label(
                RichText::new("Plan your whole empire's force mix (breakthrough stacks, defense walls, early line, colonial raid corps) with combined wartime supply totals.")
                    .size(13.5_f32)
                    .color(TEXT_SECONDARY),
            );
        });

        ui.add_space(10.0_f32);
        ui.horizontal_wrapped(|ui| {
            metric_tile(
                ui,
                "Total Battalions",
                &format!("{}", summary.total_battalions),
                &format!("{} formations", summary.formations.len()),
                TEXT_PRIMARY,
            );
            metric_tile(
                ui,
                "Total Infantry",
                &format!("{}", summary.total_infantry),
                "Line & org anchor",
                ACCENT_PRIMARY,
            );
            metric_tile(
                ui,
                "Total Artillery",
                &format!("{}", summary.total_artillery),
                "Kill-rate DPS",
                COLOR_CRIMSON,
            );
            metric_tile(
                ui,
                "Total Cavalry",
                &format!("{}", summary.total_cavalry),
                "Fast occupation",
                COLOR_AMBER,
            );
            metric_tile(
                ui,
                "Generals Needed",
                &format!(
                    "{} Atk / {} Def",
                    summary.total_attack_generals, summary.total_defense_generals
                ),
                "Assign by trait",
                COLOR_GREEN,
            );
        });

        ui.add_space(10.0_f32);

        // Editable Formation Cards
        let mut remove_idx: Option<usize> = None;
        let can_remove = app.formations.len() > 1;
        for (i, formation) in app.formations.iter_mut().enumerate() {
            let rep = &summary.formations[i];
            card_panel(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut formation.name)
                            .desired_width(210.0_f32),
                    );
                    pill_badge(
                        ui,
                        &format!("Inf {}", rep.plan.infantry),
                        ACCENT_PRIMARY,
                        ACCENT_PRIMARY_SOFT,
                    );
                    pill_badge(
                        ui,
                        &format!("Art {}", rep.plan.artillery),
                        COLOR_CRIMSON,
                        COLOR_CRIMSON_BG,
                    );
                    if rep.plan.cavalry > 0 {
                        pill_badge(
                            ui,
                            &format!("Cav {}", rep.plan.cavalry),
                            COLOR_AMBER,
                            COLOR_AMBER_BG,
                        );
                    }
                    pill_badge(
                        ui,
                        &format!("{:.1} / {:.1} Off/Def", rep.plan.avg_offense, rep.plan.avg_defense),
                        COLOR_PURPLE,
                        ACCENT_PRIMARY_SOFT,
                    );
                    if can_remove {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Remove").clicked() {
                                remove_idx = Some(i);
                            }
                        });
                    }
                });
                ui.add_space(6.0_f32);
                ui.columns(2, |cols| {
                    cols[0].add(Slider::new(&mut formation.battalions, 6..=200).text("Battalions"));
                    cols[0].horizontal(|ui| {
                        ui.label("Doctrine:");
                        ComboBox::from_id_salt(("army_doc", i))
                            .selected_text(formation.doctrine.label())
                            .show_ui(ui, |ui| {
                                for d in ArmyDoctrine::ALL {
                                    ui.selectable_value(&mut formation.doctrine, d, d.label());
                                }
                            });
                    });
                    cols[0].horizontal(|ui| {
                        ui.label("Tech Tier:");
                        ComboBox::from_id_salt(("army_tier", i))
                            .selected_text(formation.tier.label())
                            .show_ui(ui, |ui| {
                                for t in ArmyTechTier::ALL {
                                    ui.selectable_value(&mut formation.tier, t, t.label());
                                }
                            });
                    });
                    cols[0].label(
                        RichText::new(format!("Role: {}", rep.recommended_role))
                            .size(12.5_f32)
                            .color(COLOR_GREEN),
                    );
                    cols[0].label(
                        RichText::new(format!("Commander Traits: {}", rep.commander_traits))
                            .size(12.0_f32)
                            .color(TEXT_MUTED),
                    );
                    cols[0].label(
                        RichText::new(rep.plan.kill_rate_note)
                            .size(12.0_f32)
                            .color(TEXT_SECONDARY),
                    );

                    cols[1].label(
                        RichText::new("Mobilization Options")
                            .size(13.0_f32)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    cols[1].checkbox(&mut formation.mob.chocolate, "Chocolate (+Morale / Stats)");
                    cols[1].checkbox(&mut formation.mob.liquor, "Liquor (+Offense / Defense)");
                    cols[1].checkbox(&mut formation.mob.first_aid, "First Aid / Opium (Fewer deaths)");
                    cols[1].checkbox(&mut formation.mob.radios, "Radios / Recon (+15% late game)");
                    cols[1].checkbox(&mut formation.mob.forced_march, "Forced March / Extra Supplies");
                });
            });
            ui.add_space(8.0_f32);
        }
        if let Some(idx) = remove_idx {
            app.formations.remove(idx);
        }

        ui.add_space(4.0_f32);
        ui.columns(2, |cols| {
            card_panel(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("Combined Empire Wartime Supply Demand")
                        .size(15.0_f32)
                        .strong()
                        .color(COLOR_AMBER),
                );
                ui.add_space(4.0_f32);
                for (good, units) in &summary.combined_goods {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(*good).strong().color(TEXT_PRIMARY));
                        ui.label(
                            RichText::new(format!("~{:.0}/wk", units))
                                .font(num_font(13.0_f32))
                                .color(ACCENT_PRIMARY),
                        );
                    });
                }
                ui.add_space(6.0_f32);
                ui.label(
                    RichText::new("Patch 1.15 War Support Note: hitting 0% no longer auto-capitulates. Hold objectives to enforce mid-war and defend against infamy-free Mirror retakes.")
                        .size(12.5_f32)
                        .color(COLOR_CRIMSON),
                );
            });

            card_panel(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                section_heading(ui, "Navy Builder (1.13–1.15 4-Class)");
                ui.add_space(4.0_f32);
                ui.add(Slider::new(&mut app.navy_ships, 8..=240).text("Total Ships"));
                ui.horizontal(|ui| {
                    ui.label("Doctrine:");
                    ComboBox::from_id_salt("navy_doc")
                        .selected_text(app.navy_doctrine.label())
                        .show_ui(ui, |ui| {
                            for d in NavyDoctrine::ALL {
                                ui.selectable_value(&mut app.navy_doctrine, d, d.label());
                            }
                        });
                });
                ui.add_space(8.0_f32);
                ui.horizontal_wrapped(|ui| {
                    pill_badge(ui, &format!("Capital: {}", navy.capital_ships), COLOR_AMBER, COLOR_AMBER_BG);
                    pill_badge(ui, &format!("Cruiser: {}", navy.cruisers), ACCENT_PRIMARY, ACCENT_PRIMARY_SOFT);
                    pill_badge(ui, &format!("Torpedo: {}", navy.torpedo_escorts), COLOR_CRIMSON, COLOR_CRIMSON_BG);
                    pill_badge(ui, &format!("Supply: {}", navy.supply_ships), COLOR_GREEN, COLOR_GREEN_BG);
                });
                ui.add_space(6.0_f32);
                pill_badge(
                    ui,
                    &format!("Safe Landing Cap: {} bn", navy.max_invasion_battalions),
                    COLOR_GREEN,
                    COLOR_GREEN_BG,
                );
                ui.add_space(6.0_f32);
                ui.label(
                    RichText::new(navy.recommendation)
                        .size(13.0_f32)
                        .color(TEXT_SECONDARY),
                );
            });
        });
    });
}

// ==================== 6. "WHAT SHOULD I BUILD NEXT?" MARKET HELPER ====================

pub fn render_market_helper(app: &mut Vic3App, ui: &mut Ui) {
    let rank = app.active_country_profile().rank;
    let era = app.state.era;

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        card_panel(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                section_heading(ui, "What Should I Build Next? (Market Helper)");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Clear All").clicked() {
                        app.market_pressures.clear();
                    }
                    if ui.small_button("1.15 Electrics & Copper").clicked() {
                        app.market_pressures.clear();
                        app.market_pressures.insert(MarketGood::Electricity, PricePressure::Shortage);
                        app.market_pressures.insert(MarketGood::Copper, PricePressure::Shortage);
                        app.market_pressures.insert(MarketGood::Coal, PricePressure::Expensive);
                        app.market_pressures.insert(MarketGood::Rubber, PricePressure::Expensive);
                    }
                    if ui.small_button("Steel-Frame Transition").clicked() {
                        app.market_pressures.clear();
                        app.market_pressures.insert(MarketGood::Steel, PricePressure::Shortage);
                        app.market_pressures.insert(MarketGood::Glass, PricePressure::Expensive);
                        app.market_pressures.insert(MarketGood::Explosives, PricePressure::Expensive);
                        app.market_pressures.insert(MarketGood::Transportation, PricePressure::Expensive);
                    }
                    if ui.small_button("Iron-Frame Loop").clicked() {
                        app.market_pressures.clear();
                        app.market_pressures.insert(MarketGood::Iron, PricePressure::Shortage);
                        app.market_pressures.insert(MarketGood::Tools, PricePressure::Expensive);
                        app.market_pressures.insert(MarketGood::Wood, PricePressure::Expensive);
                    }
                });
            });
            ui.label(
                RichText::new("Mark any goods that are currently Expensive (+25%+) or in Shortage in your market to get an instant prioritized build queue.")
                    .size(13.5_f32)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(10.0_f32);

            ui.columns(2, |cols| {
                for (idx, good) in MarketGood::ALL.iter().enumerate() {
                    let ui = &mut cols[idx % 2];
                    let cur = app
                        .market_pressures
                        .get(good)
                        .copied()
                        .unwrap_or(PricePressure::Normal);

                    subtle_box().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(good.label()).strong().color(TEXT_PRIMARY));
                                ui.label(RichText::new(good.group()).size(11.5_f32).color(TEXT_MUTED));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                for p in [PricePressure::Shortage, PricePressure::Expensive, PricePressure::Normal] {
                                    let active = cur == p;
                                    let (fg, bg) = match p {
                                        PricePressure::Shortage => (COLOR_CRIMSON, COLOR_CRIMSON_BG),
                                        PricePressure::Expensive => (COLOR_AMBER, COLOR_AMBER_BG),
                                        PricePressure::Normal => (TEXT_SECONDARY, ACCENT_PRIMARY_SOFT),
                                    };
                                    let btn = egui::Button::new(
                                        RichText::new(p.label())
                                            .size(12.0_f32)
                                            .color(if active { fg } else { TEXT_MUTED }),
                                    )
                                    .fill(if active { bg } else { egui::Color32::TRANSPARENT });
                                    if ui.add(btn).clicked() {
                                        if p == PricePressure::Normal {
                                            app.market_pressures.remove(good);
                                        } else {
                                            app.market_pressures.insert(*good, p);
                                        }
                                    }
                                }
                            });
                        });
                    });
                    ui.add_space(5.0_f32);
                }
            });
        });

        ui.add_space(12.0_f32);

        let pairs: Vec<(MarketGood, PricePressure)> = app
            .market_pressures
            .iter()
            .map(|(k, v)| (*k, *v))
            .collect();
        let actions = advise_build_order(&pairs, rank, era);

        if actions.is_empty() {
            verdict_box(
                ui,
                "All Goods Balanced",
                "Mark any expensive (+25%+) or shortage goods above (or click a preset button) to generate your prioritized build order.",
                COLOR_GREEN,
                COLOR_GREEN_BG,
            );
        } else {
            card_panel(ui, |ui| {
                section_heading(ui, &format!("Prioritized Build Queue ({})", actions.len()));
                ui.add_space(6.0_f32);
                for act in actions {
                    let (fg, bg) = match act.pressure {
                        PricePressure::Shortage => (COLOR_CRIMSON, COLOR_CRIMSON_BG),
                        _ => (COLOR_AMBER, COLOR_AMBER_BG),
                    };
                    subtle_box().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            pill_badge(
                                ui,
                                &format!("#{}", act.priority_rank),
                                ACCENT_PRIMARY,
                                ACCENT_PRIMARY_SOFT,
                            );
                            pill_badge(ui, act.urgency, fg, bg);
                            pill_badge(ui, act.sourcing, COLOR_GREEN, COLOR_GREEN_BG);
                            ui.label(
                                RichText::new(format!("{}: {}", act.good.label(), act.action_title))
                                    .strong()
                                    .size(14.5_f32)
                                    .color(TEXT_PRIMARY),
                            );
                        });
                        ui.add_space(2.0_f32);
                        ui.label(
                            RichText::new(&act.detail)
                                .size(13.0_f32)
                                .color(TEXT_SECONDARY),
                        );
                    });
                    ui.add_space(6.0_f32);
                }
            });
        }
    });
}

// ==================== 4. DIPLOMACY, INFAMY & POWER BLOC ====================

pub fn render_diplo_tool(app: &mut Vic3App, ui: &mut Ui) {
    let dir_prof = crate::data::direction_profile(app.state.direction);
    let rep = calc_infamy_plan(
        app.diplo_infamy,
        app.diplo_influence_bonus,
        app.diplo_planned_add,
    );

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        card_panel(ui, |ui| {
            section_heading(ui, "Infamy Threshold & Decay Calculator");
            ui.add_space(6.0_f32);
            ui.add(Slider::new(&mut app.diplo_infamy, 0.0..=150.0).text("Current Infamy"));
            ui.add(Slider::new(&mut app.diplo_planned_add, 0.0..=80.0).text("Planned War Goal Infamy"));
            ui.add(
                Slider::new(&mut app.diplo_influence_bonus, -25.0..=25.0)
                    .text("Influence Decay Modifier (%)"),
            );
        });

        ui.add_space(12.0_f32);
        ui.horizontal_wrapped(|ui| {
            metric_tile(
                ui,
                "Projected Infamy",
                &format!("{:.1}", rep.projected_infamy),
                rep.tier_label,
                match rep.level {
                    VerdictLevel::Good => COLOR_GREEN,
                    VerdictLevel::Warning => COLOR_AMBER,
                    VerdictLevel::Danger => COLOR_CRIMSON,
                },
            );
            metric_tile(
                ui,
                "Decay Rate",
                &format!("{:.2}/yr", rep.annual_decay),
                "Base 5.0 + Influence",
                ACCENT_PRIMARY,
            );
            metric_tile(
                ui,
                "Time to < 25",
                &format!("{:.1} yrs", rep.years_below_25),
                "Reputable window",
                COLOR_AMBER,
            );
            metric_tile(
                ui,
                "Time to 0",
                &format!("{:.1} yrs", rep.years_to_zero),
                "Full cooldown",
                TEXT_PRIMARY,
            );
        });

        ui.add_space(12.0_f32);
        let (fg, bg) = verdict_colors(rep.level);
        verdict_box(ui, rep.warning_title, &rep.warning_body, fg, bg);

        ui.add_space(12.0_f32);
        card_panel(ui, |ui| {
            section_heading(ui, "Power Blocs, Treaties & Patch 1.15 War Support");
            ui.label(
                RichText::new(format!("Preferred Bloc: {}", dir_prof.preferred_bloc))
                    .size(14.0_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(4.0_f32);
            for p in dir_prof.bloc_principles {
                ui.label(
                    RichText::new(format!("• {}", p))
                        .size(13.5_f32)
                        .color(TEXT_SECONDARY),
                );
            }
            ui.add_space(10.0_f32);
            ui.label(
                RichText::new("Patch 1.15.3 Diplomatic & War Tips")
                    .size(14.0_f32)
                    .strong()
                    .color(ACCENT_PRIMARY),
            );
            ui.label(RichText::new("• Liberate Country (0 Infamy) — shatter GPs before vassalizing.").size(13.0_f32).color(TEXT_SECONDARY));
            ui.label(RichText::new("• War Reps (0 Infamy) — milk rich targets for 5 years.").size(13.0_f32).color(TEXT_SECONDARY));
            ui.label(RichText::new("• New in 1.15.3: Become Protectorate & Become Tributary treaty articles.").size(13.0_f32).color(COLOR_GREEN));
            ui.label(RichText::new("• New in 1.15: War Support is dynamic 0–100%; Mid-War Enforcement transfers held goals without ending the war (Mirror retakes cost 0 Infamy).").size(13.0_f32).color(COLOR_CRIMSON));
        });
    });
}

// ==================== 5. STATE & MAPI HUB EVALUATOR ====================

pub fn render_state_planner(app: &mut Vic3App, ui: &mut Ui) {
    let rep = evaluate_state_hub(app.state_traits);

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        card_panel(ui, |ui| {
            section_heading(ui, "State & MAPI Hub Scanner (1.15 Copper)");
            ui.label(
                RichText::new("Check the resources and modifiers of any state to score its ideal role and vertical building stack.")
                    .size(13.5_f32)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(10.0_f32);

            ui.columns(3, |cols| {
                cols[0].label(
                    RichText::new("Core Industrial")
                        .strong()
                        .color(COLOR_AMBER),
                );
                cols[0].checkbox(&mut app.state_traits.has_iron, "Iron Mines");
                cols[0].checkbox(&mut app.state_traits.has_coal, "Coal Mines");
                cols[0].checkbox(&mut app.state_traits.has_copper, "Copper Mines (1.15 Electrics)");
                cols[0].checkbox(&mut app.state_traits.has_wood, "Logging Camps (Wood)");
                cols[0].checkbox(&mut app.state_traits.has_gold, "Gold Fields / Mines");

                cols[1].label(
                    RichText::new("Advanced & Late Game")
                        .strong()
                        .color(ACCENT_PRIMARY),
                );
                cols[1].checkbox(&mut app.state_traits.has_sulfur, "Sulfur Mines");
                cols[1].checkbox(&mut app.state_traits.has_lead, "Lead Mines (Glass)");
                cols[1].checkbox(&mut app.state_traits.has_oil, "Oil Reserves");
                cols[1].checkbox(&mut app.state_traits.has_rubber, "Rubber Plantations");

                cols[2].label(
                    RichText::new("MAPI & Modifiers")
                        .strong()
                        .color(COLOR_GREEN),
                );
                cols[2].checkbox(&mut app.state_traits.has_river_mapi, "River (+5% MAPI)");
                cols[2].checkbox(&mut app.state_traits.has_harbor, "Natural Harbor / Coaling Port");
                cols[2].checkbox(&mut app.state_traits.has_large_pop, "High Population Pool");
                if cols[2].small_button("Reset Traits").clicked() {
                    app.state_traits = Default::default();
                }
            });
        });

        ui.add_space(12.0_f32);
        ui.horizontal_wrapped(|ui| {
            metric_tile(
                ui,
                "Construction Hub",
                &format!("{}/100", rep.construction_score),
                "MAPI loop score",
                COLOR_AMBER,
            );
            metric_tile(
                ui,
                "Heavy Industry",
                &format!("{}/100", rep.heavy_industry_score),
                "Steel / Copper / Chem",
                COLOR_CRIMSON,
            );
            metric_tile(
                ui,
                "Consumer / Trade",
                &format!("{}/100", rep.consumer_trade_score),
                "Factories / Trade / Unis",
                ACCENT_PRIMARY,
            );
        });

        ui.add_space(12.0_f32);
        verdict_box(
            ui,
            &format!("Best Role: {}", rep.best_role),
            "Stack buildings vertically inside this state to minimize MAPI losses and maximize Economy of Scale throughput bonuses (+1% per level up to +50%).",
            COLOR_GREEN,
            COLOR_GREEN_BG,
        );

        ui.add_space(12.0_f32);
        card_panel(ui, |ui| {
            ui.label(
                RichText::new("Recommended Building Stack")
                    .size(15.0_f32)
                    .strong()
                    .color(ACCENT_PRIMARY),
            );
            ui.add_space(4.0_f32);
            for line in &rep.build_stack {
                ui.label(
                    RichText::new(format!("• {}", line))
                        .size(13.5_f32)
                        .color(TEXT_PRIMARY),
                );
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::CampaignState;
    use crate::ui::{DashboardTab, Screen};

    fn test_app() -> Vic3App {
        let mut state = CampaignState::default();
        state.current_laws.economic = EconomicLaw::CooperativeOwnership;
        state.current_laws.land_reform = LandReformLaw::CommercializedAgriculture;
        state.current_laws.taxation = TaxationLaw::ConsumptionBased;
        state.current_laws.citizenship = CitizenshipLaw::NationalSupremacy;
        Vic3App {
            screen: Screen::Dashboard,
            active_tab: DashboardTab::LawTaxTool,
            state,
            show_notes: false,
            launcher_search: String::new(),
            launcher_group: crate::data::CountriesFilterGroup::All,
            use_custom_country: false,
            roadmap_phase_filter: None,
            roadmap_hide_done: false,
            tech_tree_filter: None,
            tech_hide_done: false,
            comp_search: String::new(),
            comp_category: None,
            comp_era: None,
            comp_super_companies_only: false,
            cons_pm: ConstructionPM::IronFrame,
            cons_sectors: 15,
            cons_weekly_surplus: 25_000.0,
            cons_price_mods: Default::default(),
            tax_peasant_pct: 45.0,
            tax_worker_pct: 45.0,
            tax_upper_pct: 10.0,
            formations: Vec::new(),
            navy_ships: 60,
            navy_doctrine: NavyDoctrine::BalancedScreen,
            market_pressures: std::collections::HashMap::new(),
            diplo_infamy: 12.0,
            diplo_planned_add: 18.0,
            diplo_influence_bonus: 15.0,
            state_traits: Default::default(),
        }
    }

    #[test]
    fn test_law_tax_tool_fits_narrow_screens() {
        for panel_width in [1100.0_f32, 700.0_f32, 520.0_f32, 380.0_f32, 280.0_f32] {
            let ctx = egui::Context::default();
            crate::theme::apply_theme(&ctx);
            let mut app = test_app();
            let mut panel_right = 0.0_f32;

            // Run 2 frames so egui settles layout sizing memory
            for _ in 0..2 {
                let raw_input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::pos2(0.0, 0.0),
                        egui::vec2(panel_width, 800.0),
                    )),
                    ..Default::default()
                };
                let _ = ctx.run(raw_input, |ctx| {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::new().inner_margin(egui::Margin::same(16)))
                        .show(ctx, |ui| {
                            panel_right = ui.max_rect().right();
                            render_law_tax_tool(&mut app, ui);
                        });
                });
            }

            let raw_input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::pos2(0.0, 0.0),
                    egui::vec2(panel_width, 800.0),
                )),
                ..Default::default()
            };
            let output = ctx.run(raw_input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().inner_margin(egui::Margin::same(16)))
                    .show(ctx, |ui| {
                        panel_right = ui.max_rect().right();
                        render_law_tax_tool(&mut app, ui);
                    });
            });

            let max_shape_right = output
                .shapes
                .iter()
                .map(|cs| cs.shape.visual_bounding_rect().right())
                .fold(0.0_f32, f32::max);

            assert!(
                max_shape_right <= panel_right + 1.0,
                "Content overflowed viewport at width {panel_width}: max_shape_right={max_shape_right} > panel_right={panel_right}"
            );
        }
    }
}
