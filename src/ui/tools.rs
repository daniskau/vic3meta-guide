use egui::{Color32, ComboBox, RichText, ScrollArea, Slider, Ui};

use crate::engine::{
    calc_army_plan, calc_construction_loop, calc_infamy_plan, calc_navy_plan, calc_tax_comparison,
    evaluate_state_hub, recommend_next_law, ArmyDoctrine, ArmyTechTier, ConstructionPM,
    NavyDoctrine, VerdictLevel,
};
use crate::models::{
    CitizenshipLaw, EconomicLaw, EducationLaw, LandReformLaw, PolicingLaw, TaxationLaw, TradeLaw,
};
use crate::theme::{
    cyber_heading, cyber_metric_tile, cyber_panel, cyber_progress_bar, cyber_subtle_box,
    cyber_tag, cyber_verdict_box, mono_font, ACCENT_YELLOW, ACCENT_YELLOW_SOFT, BORDER_CYAN_DIM,
    BORDER_DIM, COLOR_AMBER, COLOR_AMBER_BG, COLOR_CRIMSON, COLOR_CRIMSON_BG, COLOR_CYAN,
    COLOR_CYAN_BG, COLOR_GREEN, COLOR_GREEN_BG, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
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
        cyber_panel(ui, BORDER_CYAN_DIM, Some(ACCENT_YELLOW), 12.0_f32, |ui| {
            cyber_heading(ui, "Construction Loop & Deficit Calculator");
            ui.label(
                RichText::new("Depress input goods (-15% to -30%) before upgrading Construction PMs, and stagger upgrades state-by-state in 1.15.")
                    .size(11.5_f32)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(10.0_f32);

            ui.columns(2, |cols| {
                cols[0].horizontal(|ui| {
                    ui.label(RichText::new("PM:").font(mono_font(11.5_f32)).color(COLOR_CYAN));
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
                        "// TARGET RANK: {} ({})",
                        rank.label().to_uppercase(),
                        if rank.is_recognized() {
                            "LOW-INTEREST DEBT OK"
                        } else {
                            "STAY GREEN!"
                        }
                    ))
                    .font(mono_font(10.5_f32))
                    .color(if rank.is_recognized() { COLOR_CYAN } else { COLOR_CRIMSON }),
                );

                cols[1].label(
                    RichText::new("// LOCAL HUB PRICE MODIFIERS (%)")
                        .font(mono_font(10.5_f32))
                        .strong()
                        .color(COLOR_CYAN),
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
                if cols[1]
                    .small_button(RichText::new("RESET PRICES").font(mono_font(10.0_f32)))
                    .clicked()
                {
                    app.cons_price_mods = Default::default();
                }
            });
        });

        ui.add_space(10.0_f32);
        ui.horizontal_wrapped(|ui| {
            cyber_metric_tile(
                ui,
                "TOTAL CP",
                &format!("{:.0} CP", rep.total_cp),
                &format!("{} sectors", app.cons_sectors),
                ACCENT_YELLOW,
            );
            cyber_metric_tile(
                ui,
                "WEEKLY COST",
                &fmt_pounds(rep.total_weekly_cost),
                &format!("Goods {} + Wages {}", fmt_pounds(rep.weekly_goods_cost), fmt_pounds(rep.weekly_wages)),
                COLOR_CYAN,
            );
            cyber_metric_tile(
                ui,
                "COST / CP",
                &fmt_pounds(rep.cost_per_cp),
                "Lower = faster snowball",
                COLOR_GREEN,
            );
            cyber_metric_tile(
                ui,
                "TREASURY TARGET",
                &format!("{} sec", rep.max_sustainable_sectors),
                "100% state-funded",
                COLOR_AMBER,
            );
        });

        ui.add_space(10.0_f32);
        let (fg, bg) = verdict_colors(rep.verdict_level);
        cyber_verdict_box(ui, rep.verdict_title, &rep.verdict_body, fg, bg);

        ui.add_space(10.0_f32);
        ui.columns(2, |cols| {
            cyber_panel(&mut cols[0], BORDER_DIM, Some(COLOR_CYAN), 10.0_f32, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("// WEEKLY GOODS DEMAND")
                        .font(mono_font(11.0_f32))
                        .strong()
                        .color(COLOR_CYAN),
                );
                ui.add_space(4.0_f32);
                for d in &rep.demands {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(d.name).strong().color(TEXT_PRIMARY));
                        ui.label(RichText::new(format!("{:.0} units", d.units)).color(TEXT_SECONDARY));
                        ui.label(
                            RichText::new(format!("({}/wk)", fmt_pounds(d.adjusted_cost)))
                                .font(mono_font(11.0_f32))
                                .color(ACCENT_YELLOW),
                        );
                    });
                }
            });

            cyber_panel(&mut cols[1], BORDER_DIM, Some(COLOR_GREEN), 10.0_f32, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("// SUPPORTING HUB BUILDINGS")
                        .font(mono_font(11.0_f32))
                        .strong()
                        .color(COLOR_GREEN),
                );
                ui.add_space(4.0_f32);
                for b in &rep.support_buildings {
                    ui.horizontal(|ui| {
                        cyber_tag(ui, &format!("LVL {}", b.levels), COLOR_GREEN, COLOR_GREEN_BG);
                        ui.label(RichText::new(b.name).color(TEXT_PRIMARY));
                    });
                }
                ui.add_space(4.0_f32);
                ui.label(
                    RichText::new("1.15.3 Tip: Use Bulk Building Actions to privatize government-built mines/factories instantly under Laissez-Faire.")
                        .size(11.0_f32)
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
        cyber_panel(ui, BORDER_CYAN_DIM, Some(ACCENT_YELLOW), 12.0_f32, |ui| {
            cyber_heading(ui, "Law Reform Advisor (1.15 Politics)");
            ui.label(
                RichText::new("Configure current laws to surface the top 3 highest-ROI next reforms (includes 1.15 Factory Councils prerequisite for Council Republic).")
                    .size(11.5_f32)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(8.0_f32);

            ui.horizontal_wrapped(|ui| {
                ComboBox::from_id_salt("law_econ")
                    .selected_text(format!("Econ: {}", app.state.current_laws.economic.label()))
                    .show_ui(ui, |ui| {
                        for l in EconomicLaw::ALL {
                            ui.selectable_value(&mut app.state.current_laws.economic, l, l.label());
                        }
                    });
                ComboBox::from_id_salt("law_trade")
                    .selected_text(format!("Trade: {}", app.state.current_laws.trade.label()))
                    .show_ui(ui, |ui| {
                        for l in TradeLaw::ALL {
                            ui.selectable_value(&mut app.state.current_laws.trade, l, l.label());
                        }
                    });
                ComboBox::from_id_salt("law_tax")
                    .selected_text(format!("Tax: {}", app.state.current_laws.taxation.label()))
                    .show_ui(ui, |ui| {
                        for l in TaxationLaw::ALL {
                            ui.selectable_value(&mut app.state.current_laws.taxation, l, l.label());
                        }
                    });
                ComboBox::from_id_salt("law_land")
                    .selected_text(format!("Land: {}", app.state.current_laws.land_reform.label()))
                    .show_ui(ui, |ui| {
                        for l in LandReformLaw::ALL {
                            ui.selectable_value(&mut app.state.current_laws.land_reform, l, l.label());
                        }
                    });
                ComboBox::from_id_salt("law_edu")
                    .selected_text(format!("Schools: {}", app.state.current_laws.education.label()))
                    .show_ui(ui, |ui| {
                        for l in EducationLaw::ALL {
                            ui.selectable_value(&mut app.state.current_laws.education, l, l.label());
                        }
                    });
                ComboBox::from_id_salt("law_pol")
                    .selected_text(format!("Police: {}", app.state.current_laws.policing.label()))
                    .show_ui(ui, |ui| {
                        for l in PolicingLaw::ALL {
                            ui.selectable_value(&mut app.state.current_laws.policing, l, l.label());
                        }
                    });
                ComboBox::from_id_salt("law_cit")
                    .selected_text(format!("Citizen: {}", app.state.current_laws.citizenship.label()))
                    .show_ui(ui, |ui| {
                        for l in CitizenshipLaw::ALL {
                            ui.selectable_value(&mut app.state.current_laws.citizenship, l, l.label());
                        }
                    });
                if ui
                    .small_button(RichText::new("LOAD 1836 DEFAULTS").font(mono_font(10.0_f32)))
                    .clicked()
                {
                    app.state.current_laws = app.active_country_profile().starting_laws;
                }
            });

            ui.add_space(10.0_f32);
            let recs = recommend_next_law(&app.state.current_laws, direction, rank);
            if recs.is_empty() {
                cyber_verdict_box(
                    ui,
                    "ELITE LAW SET ACHIEVED",
                    "Current laws match the Patch 1.15.3 META for your active directive.",
                    COLOR_GREEN,
                    COLOR_GREEN_BG,
                );
            } else {
                for (i, r) in recs.iter().enumerate() {
                    cyber_subtle_box().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            cyber_tag(ui, &format!("#{}", i + 1), ACCENT_YELLOW, ACCENT_YELLOW_SOFT);
                            cyber_tag(ui, r.impact, COLOR_GREEN, COLOR_GREEN_BG);
                            ui.label(
                                RichText::new(format!("{}: {}", r.category, r.target_law))
                                    .strong()
                                    .size(13.0_f32)
                                    .color(TEXT_PRIMARY),
                            );
                        });
                        ui.label(RichText::new(r.rationale).size(11.5_f32).color(TEXT_SECONDARY));
                        ui.label(
                            RichText::new(format!(
                                "Supporters: {}  |  Opposers: {}",
                                r.supporters, r.opposers
                            ))
                            .font(mono_font(10.5_f32))
                            .color(TEXT_MUTED),
                        );
                    });
                    ui.add_space(5.0_f32);
                }
            }
        });

        ui.add_space(10.0_f32);

        cyber_panel(ui, BORDER_DIM, Some(COLOR_CYAN), 12.0_f32, |ui| {
            cyber_heading(ui, "Taxation Yield Comparator");
            ui.add_space(6.0_f32);
            ui.add(Slider::new(&mut app.tax_peasant_pct, 0.0..=95.0).text("Subsistence Peasants %"));
            ui.add(Slider::new(&mut app.tax_worker_pct, 0.0..=95.0).text("Workers / Machinists / Clerks %"));
            ui.add(Slider::new(&mut app.tax_upper_pct, 0.0..=80.0).text("Capitalists / Aristocrats %"));

            let report = calc_tax_comparison(
                app.tax_peasant_pct,
                app.tax_worker_pct,
                app.tax_upper_pct,
                app.state.current_laws.taxation,
            );
            ui.add_space(8.0_f32);
            cyber_verdict_box(
                ui,
                &format!("OPTIMAL: {}", report.best_law.label().to_uppercase()),
                &report.recommendation,
                COLOR_GREEN,
                COLOR_GREEN_BG,
            );
            ui.add_space(8.0_f32);

            let max_score = report
                .entries
                .iter()
                .map(|e| e.index_score)
                .fold(1.0_f64, f64::max);
            for e in &report.entries {
                let frac = (e.index_score / max_score) as f32;
                let is_best = e.law == report.best_law;
                let is_cur = e.law == app.state.current_laws.taxation;
                let mut name = e.law.label().to_uppercase();
                if is_cur {
                    name.push_str(" [CURRENT]");
                }
                ui.label(
                    RichText::new(format!("{} — {}", name, e.note))
                        .font(mono_font(10.5_f32))
                        .color(if is_best { ACCENT_YELLOW } else { TEXT_PRIMARY }),
                );
                cyber_progress_bar(
                    ui,
                    frac,
                    &format!("INDEX {:.0}", e.index_score),
                    (ui.available_width() - 8.0_f32).max(160.0_f32),
                    18.0_f32,
                    if is_best { ACCENT_YELLOW } else { COLOR_CYAN },
                );
                ui.add_space(4.0_f32);
            }

            ui.add_space(6.0_f32);
            ui.label(
                RichText::new("// BEST AUTHORITY CONSUMPTION TAXES")
                    .font(mono_font(10.5_f32))
                    .strong()
                    .color(COLOR_CYAN),
            );
            for tgt in report.consumption_targets {
                ui.label(RichText::new(format!("> {}", tgt)).size(11.0_f32).color(TEXT_SECONDARY));
            }
        });
    });
}

// ==================== 3. ARMY & NAVY BUILDER ====================

pub fn render_military_tool(app: &mut Vic3App, ui: &mut Ui) {
    let army = calc_army_plan(
        app.army_battalions,
        app.army_doctrine,
        app.army_tier,
        app.army_mob,
    );
    let navy = calc_navy_plan(app.navy_ships, app.navy_doctrine);

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        cyber_panel(ui, BORDER_CYAN_DIM, Some(COLOR_CRIMSON), 12.0_f32, |ui| {
            cyber_heading(ui, "Army Composition Builder (50/50 META)");
            ui.add_space(6.0_f32);

            ui.columns(2, |cols| {
                cols[0].add(Slider::new(&mut app.army_battalions, 10..=300).text("Battalions"));
                cols[0].horizontal(|ui| {
                    ui.label(RichText::new("Doctrine:").font(mono_font(11.0_f32)).color(COLOR_CYAN));
                    ComboBox::from_id_salt("army_doc")
                        .selected_text(app.army_doctrine.label())
                        .show_ui(ui, |ui| {
                            for d in ArmyDoctrine::ALL {
                                ui.selectable_value(&mut app.army_doctrine, d, d.label());
                            }
                        });
                });
                cols[0].horizontal(|ui| {
                    ui.label(RichText::new("Tier:").font(mono_font(11.0_f32)).color(COLOR_CYAN));
                    ComboBox::from_id_salt("army_tier")
                        .selected_text(app.army_tier.label())
                        .show_ui(ui, |ui| {
                            for t in ArmyTechTier::ALL {
                                ui.selectable_value(&mut app.army_tier, t, t.label());
                            }
                        });
                });

                cols[1].label(
                    RichText::new("// MOBILIZATION OPTIONS (GP WARS)")
                        .font(mono_font(10.5_f32))
                        .strong()
                        .color(COLOR_CYAN),
                );
                cols[1].checkbox(&mut app.army_mob.chocolate, "Chocolate (+Morale/Stats)");
                cols[1].checkbox(&mut app.army_mob.liquor, "Liquor (+Offense/Defense)");
                cols[1].checkbox(&mut app.army_mob.first_aid, "First Aid / Opium (Slashes deaths!)");
                cols[1].checkbox(&mut app.army_mob.radios, "Radios / Recon (Late-game spike)");
                cols[1].checkbox(&mut app.army_mob.forced_march, "Forced March / Extra Supplies");
            });
        });

        ui.add_space(10.0_f32);
        ui.horizontal_wrapped(|ui| {
            cyber_metric_tile(ui, "INFANTRY", &format!("{}", army.infantry), "Frontline & Org anchor", COLOR_CYAN);
            cyber_metric_tile(ui, "ARTILLERY", &format!("{}", army.artillery), "Primary kill-rate DPS", COLOR_CRIMSON);
            cyber_metric_tile(ui, "CAVALRY", &format!("{}", army.cavalry), "Rapid occupation", COLOR_AMBER);
            cyber_metric_tile(
                ui,
                "EST. STATS",
                &format!("{:.1}/{:.1}", army.avg_offense, army.avg_defense),
                "Offense / Defense",
                ACCENT_YELLOW,
            );
            cyber_metric_tile(
                ui,
                "GENERALS",
                &format!("{}A / {}D", army.attack_generals, army.defense_generals),
                "Split by trait!",
                COLOR_GREEN,
            );
        });

        ui.add_space(10.0_f32);
        cyber_verdict_box(ui, "DOCTRINE ASSESSMENT", army.kill_rate_note, ACCENT_YELLOW, ACCENT_YELLOW_SOFT);

        ui.add_space(10.0_f32);
        ui.columns(2, |cols| {
            cyber_panel(&mut cols[0], BORDER_DIM, Some(ACCENT_YELLOW), 10.0_f32, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("// WARTIME SUPPLY DEMAND")
                        .font(mono_font(11.0_f32))
                        .strong()
                        .color(ACCENT_YELLOW),
                );
                ui.add_space(4.0_f32);
                for (good, units) in &army.goods_demand {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(*good).strong().color(TEXT_PRIMARY));
                        ui.label(
                            RichText::new(format!("~{:.0}/wk", units))
                                .font(mono_font(11.0_f32))
                                .color(COLOR_CYAN),
                        );
                    });
                }
                ui.add_space(6.0_f32);
                ui.label(
                    RichText::new("1.15 War Support Note: reaching 0% no longer auto-capitulates! Hold war goals to enforce MID-WAR and watch for infamy-free Mirror retake goals.")
                        .size(11.0_f32)
                        .color(COLOR_CRIMSON),
                );
            });

            cyber_panel(&mut cols[1], BORDER_CYAN_DIM, Some(COLOR_CYAN), 10.0_f32, |ui| {
                ui.set_width(ui.available_width());
                cyber_heading(ui, "Navy Builder (1.13–1.15 4-Class)");
                ui.add_space(4.0_f32);
                ui.add(Slider::new(&mut app.navy_ships, 8..=240).text("Total Physical Ships"));
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Doctrine:").font(mono_font(11.0_f32)).color(COLOR_CYAN));
                    ComboBox::from_id_salt("navy_doc")
                        .selected_text(app.navy_doctrine.label())
                        .show_ui(ui, |ui| {
                            for d in NavyDoctrine::ALL {
                                ui.selectable_value(&mut app.navy_doctrine, d, d.label());
                            }
                        });
                });
                ui.add_space(6.0_f32);
                ui.horizontal_wrapped(|ui| {
                    cyber_tag(ui, &format!("CAPITAL: {}", navy.capital_ships), ACCENT_YELLOW, ACCENT_YELLOW_SOFT);
                    cyber_tag(ui, &format!("CRUISER: {}", navy.cruisers), COLOR_CYAN, COLOR_CYAN_BG);
                    cyber_tag(ui, &format!("TORPEDO: {}", navy.torpedo_escorts), COLOR_CRIMSON, COLOR_CRIMSON_BG);
                    cyber_tag(ui, &format!("SUPPLY: {}", navy.supply_ships), COLOR_GREEN, COLOR_GREEN_BG);
                });
                ui.add_space(4.0_f32);
                cyber_tag(
                    ui,
                    &format!("SAFE LANDING CAP: {} BN", navy.max_invasion_battalions),
                    COLOR_GREEN,
                    COLOR_GREEN_BG,
                );
                ui.add_space(6.0_f32);
                ui.label(RichText::new(navy.recommendation).size(11.5_f32).color(TEXT_SECONDARY));
            });
        });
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
        cyber_panel(ui, BORDER_CYAN_DIM, Some(ACCENT_YELLOW), 12.0_f32, |ui| {
            cyber_heading(ui, "Infamy Threshold & Decay Calculator");
            ui.add_space(6.0_f32);
            ui.add(Slider::new(&mut app.diplo_infamy, 0.0..=150.0).text("Current Infamy"));
            ui.add(Slider::new(&mut app.diplo_planned_add, 0.0..=80.0).text("Planned War Goal Infamy"));
            ui.add(
                Slider::new(&mut app.diplo_influence_bonus, -25.0..=25.0)
                    .text("Influence Decay Modifier (%)"),
            );
        });

        ui.add_space(10.0_f32);
        ui.horizontal_wrapped(|ui| {
            cyber_metric_tile(
                ui,
                "PROJECTED",
                &format!("{:.1}", rep.projected_infamy),
                rep.tier_label,
                match rep.level {
                    VerdictLevel::Good => COLOR_GREEN,
                    VerdictLevel::Warning => COLOR_AMBER,
                    VerdictLevel::Danger => COLOR_CRIMSON,
                },
            );
            cyber_metric_tile(
                ui,
                "DECAY RATE",
                &format!("{:.2}/yr", rep.annual_decay),
                "Base 5.0 + Influence",
                COLOR_CYAN,
            );
            cyber_metric_tile(
                ui,
                "TIME TO <25",
                &format!("{:.1} yrs", rep.years_below_25),
                "Reputable window",
                ACCENT_YELLOW,
            );
            cyber_metric_tile(
                ui,
                "TIME TO 0",
                &format!("{:.1} yrs", rep.years_to_zero),
                "Full cooldown",
                TEXT_PRIMARY,
            );
        });

        ui.add_space(10.0_f32);
        let (fg, bg) = verdict_colors(rep.level);
        cyber_verdict_box(ui, rep.warning_title, &rep.warning_body, fg, bg);

        ui.add_space(10.0_f32);
        cyber_panel(ui, BORDER_DIM, Some(COLOR_CYAN), 10.0_f32, |ui| {
            cyber_heading(ui, "Power Bloc, Treaties & 1.15 War Support");
            ui.label(
                RichText::new(format!("Preferred Bloc: {}", dir_prof.preferred_bloc))
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(4.0_f32);
            for p in dir_prof.bloc_principles {
                ui.label(RichText::new(format!("> {}", p)).size(11.5_f32).color(TEXT_SECONDARY));
            }
            ui.add_space(8.0_f32);
            ui.label(
                RichText::new("// 1.15.3 DIPLOMATIC & WAR EXPLOITS")
                    .font(mono_font(10.5_f32))
                    .strong()
                    .color(ACCENT_YELLOW),
            );
            ui.label(RichText::new("> Liberate Country (0 Infamy) → shatter GPs before vassalizing.").size(11.5_f32).color(TEXT_SECONDARY));
            ui.label(RichText::new("> War Reps (0 Infamy) → milk rich targets for 5 yrs.").size(11.5_f32).color(TEXT_SECONDARY));
            ui.label(RichText::new("> NEW in 1.15.3: Become Protectorate & Become Tributary treaty articles!").size(11.5_f32).color(COLOR_CYAN));
            ui.label(RichText::new("> NEW in 1.15: War Support is dynamic 0–100%; Mid-War Enforcement transfers held goals without ending the war (Mirror retakes are 0 Infamy!).").size(11.5_f32).color(COLOR_CRIMSON));
        });
    });
}

// ==================== 5. STATE & MAPI HUB EVALUATOR ====================

pub fn render_state_planner(app: &mut Vic3App, ui: &mut Ui) {
    let rep = evaluate_state_hub(app.state_traits);

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        cyber_panel(ui, BORDER_CYAN_DIM, Some(COLOR_GREEN), 12.0_f32, |ui| {
            cyber_heading(ui, "State & MAPI Hub Scanner (1.15 Copper)");
            ui.label(
                RichText::new("Scan any state's deposits and traits to compute its optimal industrial role and vertical stack.")
                    .size(11.5_f32)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(8.0_f32);

            ui.columns(3, |cols| {
                cols[0].label(
                    RichText::new("// CORE INDUSTRIAL")
                        .font(mono_font(10.5_f32))
                        .strong()
                        .color(ACCENT_YELLOW),
                );
                cols[0].checkbox(&mut app.state_traits.has_iron, "Iron Mines");
                cols[0].checkbox(&mut app.state_traits.has_coal, "Coal Mines");
                cols[0].checkbox(&mut app.state_traits.has_copper, "Copper Mines (1.15 Electrics!)");
                cols[0].checkbox(&mut app.state_traits.has_wood, "Logging Camps (Wood)");
                cols[0].checkbox(&mut app.state_traits.has_gold, "Gold Fields / Mines");

                cols[1].label(
                    RichText::new("// ADVANCED & LATE GAME")
                        .font(mono_font(10.5_f32))
                        .strong()
                        .color(COLOR_CYAN),
                );
                cols[1].checkbox(&mut app.state_traits.has_sulfur, "Sulfur Mines");
                cols[1].checkbox(&mut app.state_traits.has_lead, "Lead Mines (Glass)");
                cols[1].checkbox(&mut app.state_traits.has_oil, "Oil Reserves");
                cols[1].checkbox(&mut app.state_traits.has_rubber, "Rubber Plantations");

                cols[2].label(
                    RichText::new("// MAPI & MODIFIERS")
                        .font(mono_font(10.5_f32))
                        .strong()
                        .color(COLOR_GREEN),
                );
                cols[2].checkbox(&mut app.state_traits.has_river_mapi, "River (+5% MAPI)");
                cols[2].checkbox(&mut app.state_traits.has_harbor, "Natural Harbor / Coaling Port");
                cols[2].checkbox(&mut app.state_traits.has_large_pop, "High Population Pool");
                if cols[2]
                    .small_button(RichText::new("RESET SCAN").font(mono_font(10.0_f32)))
                    .clicked()
                {
                    app.state_traits = Default::default();
                }
            });
        });

        ui.add_space(10.0_f32);
        ui.horizontal_wrapped(|ui| {
            cyber_metric_tile(
                ui,
                "CONSTRUCTION HUB",
                &format!("{}/100", rep.construction_score),
                "MAPI loop score",
                ACCENT_YELLOW,
            );
            cyber_metric_tile(
                ui,
                "HEAVY INDUSTRY",
                &format!("{}/100", rep.heavy_industry_score),
                "Steel / Copper / Chem",
                COLOR_CRIMSON,
            );
            cyber_metric_tile(
                ui,
                "CONSUMER / TRADE",
                &format!("{}/100", rep.consumer_trade_score),
                "Factories / Trade / Unis",
                COLOR_CYAN,
            );
        });

        ui.add_space(10.0_f32);
        cyber_verdict_box(
            ui,
            &format!("OPTIMAL ROLE: {}", rep.best_role.to_uppercase()),
            "Stack buildings vertically inside this state to minimize MAPI losses and maximize Economy of Scale throughput bonuses (+1% per level up to +50%).",
            COLOR_GREEN,
            COLOR_GREEN_BG,
        );

        ui.add_space(10.0_f32);
        cyber_panel(ui, BORDER_DIM, Some(ACCENT_YELLOW), 10.0_f32, |ui| {
            ui.label(
                RichText::new("// RECOMMENDED BUILDING STACK")
                    .font(mono_font(11.0_f32))
                    .strong()
                    .color(ACCENT_YELLOW),
            );
            ui.add_space(4.0_f32);
            for line in &rep.build_stack {
                ui.label(RichText::new(format!("▸ {}", line)).size(12.0_f32).color(TEXT_PRIMARY));
            }
        });
    });
}
