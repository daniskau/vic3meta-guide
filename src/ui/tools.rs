use egui::{ComboBox, ProgressBar, RichText, ScrollArea, Slider, Ui};

use crate::engine::{
    calc_army_plan, calc_construction_loop, calc_infamy_plan, calc_navy_plan, calc_tax_comparison,
    evaluate_state_hub, recommend_next_law, ArmyDoctrine, ArmyTechTier, ConstructionPM,
    VerdictLevel,
};
use crate::models::{
    CitizenshipLaw, EconomicLaw, EducationLaw, LandReformLaw, PolicingLaw, TaxationLaw, TradeLaw,
};
use crate::theme::{
    card_frame, metric_tile, pill_badge, section_heading, subtle_box, verdict_box, ACCENT_GOLD,
    ACCENT_GOLD_SOFT, COLOR_AMBER, COLOR_AMBER_BG, COLOR_BLUE, COLOR_BLUE_BG, COLOR_CRIMSON,
    COLOR_CRIMSON_BG, COLOR_EMERALD, COLOR_EMERALD_BG, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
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

fn verdict_colors(level: VerdictLevel) -> (egui::Color32, egui::Color32) {
    match level {
        VerdictLevel::Good => (COLOR_EMERALD, COLOR_EMERALD_BG),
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
        card_frame().show(ui, |ui| {
            section_heading(ui, "Construction Loop & Deficit Spending Calculator");
            ui.label(
                RichText::new("Tune your Construction PM, sector count, weekly surplus, and local market price % to calculate exact goods demand, £/CP, and safe expansion.")
                    .size(12.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(10.0);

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

                cols[0].add(
                    Slider::new(&mut app.cons_sectors, 1..=200)
                        .text("Construction Sectors"),
                );

                cols[0].add(
                    Slider::new(&mut app.cons_weekly_surplus, -250_000.0..=500_000.0)
                        .text("Current Weekly Balance (£)")
                        .step_by(500.0),
                );

                cols[0].label(
                    RichText::new(format!(
                        "Active Nation Rank: {} ({})",
                        rank.label(),
                        if rank.is_recognized() {
                            "Low-interest debt ok"
                        } else {
                            "STAY GREEN!"
                        }
                    ))
                    .size(11.5)
                    .color(TEXT_MUTED),
                );

                cols[1].label(
                    RichText::new("Local Hub Price Modifiers (%)")
                        .strong()
                        .size(12.0)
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
                if cols[1].small_button("Reset Prices to Base (0%)").clicked() {
                    app.cons_price_mods = Default::default();
                }
            });
        });

        ui.add_space(10.0);

        // Metrics Strip
        ui.horizontal_wrapped(|ui| {
            metric_tile(
                ui,
                "TOTAL CONSTRUCTION",
                &format!("{:.0} CP", rep.total_cp),
                &format!("{} sectors", app.cons_sectors),
                ACCENT_GOLD,
            );
            metric_tile(
                ui,
                "WEEKLY TOTAL COST",
                &fmt_pounds(rep.total_weekly_cost),
                &format!("Goods {} + Wages {}", fmt_pounds(rep.weekly_goods_cost), fmt_pounds(rep.weekly_wages)),
                COLOR_BLUE,
            );
            metric_tile(
                ui,
                "COST PER CP",
                &fmt_pounds(rep.cost_per_cp),
                "Lower = faster snowball",
                COLOR_EMERALD,
            );
            metric_tile(
                ui,
                "TREASURY-SAFE TARGET",
                &format!("{} sectors", rep.max_sustainable_sectors),
                "100% state-funded estimate",
                COLOR_AMBER,
            );
        });

        ui.add_space(10.0);
        let (fg, bg) = verdict_colors(rep.verdict_level);
        verdict_box(ui, rep.verdict_title, &rep.verdict_body, fg, bg);

        ui.add_space(10.0);
        ui.columns(2, |cols| {
            card_frame().show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Weekly Goods Demand").strong().color(ACCENT_GOLD));
                ui.add_space(4.0);
                for d in &rep.demands {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(d.name).strong().color(TEXT_PRIMARY));
                        ui.label(RichText::new(format!("{:.0} units", d.units)).color(TEXT_SECONDARY));
                        ui.label(
                            RichText::new(format!("({}/wk)", fmt_pounds(d.adjusted_cost)))
                                .color(COLOR_BLUE),
                        );
                    });
                }
            });

            card_frame().show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Recommended Supporting Hub Buildings").strong().color(COLOR_EMERALD));
                ui.add_space(4.0);
                for b in &rep.support_buildings {
                    ui.horizontal(|ui| {
                        pill_badge(ui, &format!("Lvl {}", b.levels), COLOR_EMERALD, COLOR_EMERALD_BG);
                        ui.label(RichText::new(b.name).color(TEXT_PRIMARY));
                    });
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Tip: Under Laissez-Faire, private queue covers ~75% of construction — you can support roughly 3–4× more sectors than raw treasury alone.")
                        .size(11.0)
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
        card_frame().show(ui, |ui| {
            section_heading(ui, "Law Reform Advisor");
            ui.label(
                RichText::new("Set your current laws to get the top 3 highest-impact next reforms tailored to your nation's rank and direction.")
                    .size(12.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(8.0);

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
                if ui.small_button("Load Country Starting Laws").clicked() {
                    app.state.current_laws = app.active_country_profile().starting_laws;
                }
            });

            ui.add_space(10.0);
            let recs = recommend_next_law(&app.state.current_laws, direction, rank);
            if recs.is_empty() {
                verdict_box(
                    ui,
                    "ELITE LAW SET ACHIEVED",
                    "Your current laws are already fully aligned with the modern META for your direction!",
                    COLOR_EMERALD,
                    COLOR_EMERALD_BG,
                );
            } else {
                for (i, r) in recs.iter().enumerate() {
                    subtle_box().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            pill_badge(ui, &format!("#{}", i + 1), ACCENT_GOLD, ACCENT_GOLD_SOFT);
                            pill_badge(ui, r.impact, COLOR_EMERALD, COLOR_EMERALD_BG);
                            ui.label(
                                RichText::new(format!("{}: {}", r.category, r.target_law))
                                    .strong()
                                    .size(13.5)
                                    .color(TEXT_PRIMARY),
                            );
                        });
                        ui.label(RichText::new(r.rationale).size(12.0).color(TEXT_SECONDARY));
                        ui.label(
                            RichText::new(format!(
                                "Supporters: {}  |  Opposers: {}",
                                r.supporters, r.opposers
                            ))
                            .size(11.0)
                            .color(TEXT_MUTED),
                        );
                    });
                    ui.add_space(5.0);
                }
            }
        });

        ui.add_space(10.0);

        // Tax Comparison Simulator
        card_frame().show(ui, |ui| {
            section_heading(ui, "Taxation Law Yield Comparator");
            ui.label(
                RichText::new("Adjust your approximate workforce composition to compare relative efficiency across all 5 taxation laws.")
                    .size(12.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(6.0);

            ui.add(Slider::new(&mut app.tax_peasant_pct, 0.0..=95.0).text("Subsistence Peasants %"));
            ui.add(Slider::new(&mut app.tax_worker_pct, 0.0..=95.0).text("Laborers / Machinists / Clerks %"));
            ui.add(Slider::new(&mut app.tax_upper_pct, 0.0..=80.0).text("Capitalists / Aristocrats (Dividends) %"));

            let report = calc_tax_comparison(
                app.tax_peasant_pct,
                app.tax_worker_pct,
                app.tax_upper_pct,
                app.state.current_laws.taxation,
            );
            ui.add_space(8.0);
            verdict_box(
                ui,
                &format!("OPTIMAL TAX LAW: {}", report.best_law.label().to_uppercase()),
                &report.recommendation,
                COLOR_EMERALD,
                COLOR_EMERALD_BG,
            );
            ui.add_space(8.0);

            let max_score = report
                .entries
                .iter()
                .map(|e| e.index_score)
                .fold(1.0_f64, f64::max);
            for e in &report.entries {
                let frac = (e.index_score / max_score) as f32;
                let is_best = e.law == report.best_law;
                let is_cur = e.law == app.state.current_laws.taxation;
                ui.horizontal(|ui| {
                    ui.set_min_width(140.0);
                    let mut name = e.law.label().to_string();
                    if is_cur {
                        name.push_str(" (Current)");
                    }
                    ui.label(
                        RichText::new(name)
                            .strong()
                            .color(if is_best { ACCENT_GOLD } else { TEXT_PRIMARY }),
                    );
                });
                ui.add(
                    ProgressBar::new(frac)
                        .desired_width(ui.available_width() - 20.0)
                        .text(format!("Index {:.0} — {}", e.index_score, e.note))
                        .fill(if is_best { ACCENT_GOLD } else { COLOR_BLUE }),
                );
                ui.add_space(3.0);
            }

            ui.add_space(8.0);
            ui.label(RichText::new("Best Consumption Tax Targets (Authority):").strong().color(ACCENT_GOLD));
            for tgt in report.consumption_targets {
                ui.label(RichText::new(format!("• {}", tgt)).size(11.5).color(TEXT_SECONDARY));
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
    let navy = calc_navy_plan(app.navy_flotillas);

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        card_frame().show(ui, |ui| {
            section_heading(ui, "Army Composition Builder (1.9+ 50/50 META)");
            ui.add_space(6.0);

            ui.columns(2, |cols| {
                cols[0].add(Slider::new(&mut app.army_battalions, 10..=300).text("Total Battalions"));
                cols[0].horizontal(|ui| {
                    ui.label("Doctrine:");
                    ComboBox::from_id_salt("army_doc")
                        .selected_text(app.army_doctrine.label())
                        .show_ui(ui, |ui| {
                            for d in ArmyDoctrine::ALL {
                                ui.selectable_value(&mut app.army_doctrine, d, d.label());
                            }
                        });
                });
                cols[0].horizontal(|ui| {
                    ui.label("Tech Tier:");
                    ComboBox::from_id_salt("army_tier")
                        .selected_text(app.army_tier.label())
                        .show_ui(ui, |ui| {
                            for t in ArmyTechTier::ALL {
                                ui.selectable_value(&mut app.army_tier, t, t.label());
                            }
                        });
                });

                cols[1].label(RichText::new("Mobilization Options (Toggle for GP Wars)").strong().color(TEXT_PRIMARY));
                cols[1].checkbox(&mut app.army_mob.chocolate, "Chocolate (+Morale/Stats)");
                cols[1].checkbox(&mut app.army_mob.liquor, "Liquor (+Offense/Defense)");
                cols[1].checkbox(&mut app.army_mob.first_aid, "First Aid / Opium (Slashes deaths!)");
                cols[1].checkbox(&mut app.army_mob.radios, "Radios / Recon (Huge late-game boost)");
                cols[1].checkbox(&mut app.army_mob.forced_march, "Forced March / Extra Supplies");
            });
        });

        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            metric_tile(ui, "INFANTRY", &format!("{}", army.infantry), "Frontline & Org anchor", COLOR_BLUE);
            metric_tile(ui, "ARTILLERY", &format!("{}", army.artillery), "Primary kill-rate DPS", COLOR_CRIMSON);
            metric_tile(ui, "CAVALRY", &format!("{}", army.cavalry), "Rapid occupation", COLOR_AMBER);
            metric_tile(
                ui,
                "EST. STATS",
                &format!("{:.1} / {:.1}", army.avg_offense, army.avg_defense),
                "Avg Offense / Defense",
                ACCENT_GOLD,
            );
            metric_tile(
                ui,
                "GENERALS SPLIT",
                &format!("{} Atk / {} Def", army.attack_generals, army.defense_generals),
                "Assign by trait!",
                COLOR_EMERALD,
            );
        });

        ui.add_space(10.0);
        verdict_box(ui, "DOCTRINE ASSESSMENT", army.kill_rate_note, ACCENT_GOLD, ACCENT_GOLD_SOFT);

        ui.add_space(10.0);
        ui.columns(2, |cols| {
            card_frame().show(&mut cols[0], |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Estimated Wartime Supply Demand").strong().color(ACCENT_GOLD));
                ui.add_space(4.0);
                for (good, units) in &army.goods_demand {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(*good).strong().color(TEXT_PRIMARY));
                        ui.label(RichText::new(format!("~{:.0} units/wk", units)).color(TEXT_SECONDARY));
                    });
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Warning: Verify domestic or World Market supply before clicking Mobilize — shortages crush combat stats up to -75%!")
                        .size(11.0)
                        .color(COLOR_CRIMSON),
                );
            });

            card_frame().show(&mut cols[1], |ui| {
                ui.set_width(ui.available_width());
                section_heading(ui, "Navy & Naval Invasion Planner");
                ui.add_space(4.0);
                ui.add(Slider::new(&mut app.navy_flotillas, 5..=200).text("Total Flotillas"));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    pill_badge(
                        ui,
                        &format!("Light: {}", navy.light_ships),
                        COLOR_BLUE,
                        COLOR_BLUE_BG,
                    );
                    pill_badge(
                        ui,
                        &format!("Capital: {}", navy.capital_ships),
                        ACCENT_GOLD,
                        ACCENT_GOLD_SOFT,
                    );
                    pill_badge(
                        ui,
                        &format!("Max Safe Landing: {} bn", navy.max_invasion_battalions),
                        COLOR_EMERALD,
                        COLOR_EMERALD_BG,
                    );
                });
                ui.add_space(6.0);
                ui.label(RichText::new(navy.recommendation).size(12.0).color(TEXT_SECONDARY));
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
        card_frame().show(ui, |ui| {
            section_heading(ui, "Infamy Threshold & Decay Calculator");
            ui.add_space(6.0);
            ui.add(Slider::new(&mut app.diplo_infamy, 0.0..=150.0).text("Current Infamy"));
            ui.add(Slider::new(&mut app.diplo_planned_add, 0.0..=80.0).text("Planned War Goal Infamy"));
            ui.add(
                Slider::new(&mut app.diplo_influence_bonus, -25.0..=25.0)
                    .text("Influence Decay Modifier (%)"),
            );
        });

        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            metric_tile(
                ui,
                "PROJECTED INFAMY",
                &format!("{:.1}", rep.projected_infamy),
                rep.tier_label,
                match rep.level {
                    VerdictLevel::Good => COLOR_EMERALD,
                    VerdictLevel::Warning => COLOR_AMBER,
                    VerdictLevel::Danger => COLOR_CRIMSON,
                },
            );
            metric_tile(
                ui,
                "DECAY RATE",
                &format!("{:.2}/yr", rep.annual_decay),
                "Base 5.0 + Influence bonus",
                COLOR_BLUE,
            );
            metric_tile(
                ui,
                "TIME TO < 25",
                &format!("{:.1} yrs", rep.years_below_25),
                "Reputable diplomacy window",
                ACCENT_GOLD,
            );
            metric_tile(
                ui,
                "TIME TO 0",
                &format!("{:.1} yrs", rep.years_to_zero),
                "Full cooldown",
                TEXT_PRIMARY,
            );
        });

        ui.add_space(10.0);
        let (fg, bg) = verdict_colors(rep.level);
        verdict_box(ui, rep.warning_title, &rep.warning_body, fg, bg);

        ui.add_space(10.0);
        card_frame().show(ui, |ui| {
            section_heading(ui, "Recommended Power Bloc & Principles");
            ui.label(
                RichText::new(format!("Preferred Type: {}", dir_prof.preferred_bloc))
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(4.0);
            for p in dir_prof.bloc_principles {
                ui.label(RichText::new(format!("• {}", p)).size(12.0).color(TEXT_SECONDARY));
            }
            ui.add_space(8.0);
            ui.label(RichText::new("Zero-Infamy Expansion Tricks:").strong().color(ACCENT_GOLD));
            ui.label(RichText::new("• Liberate Country (0 Infamy) → shatter Austria/Russia/Ottomans/Qing, then protectorate pieces.").size(12.0).color(TEXT_SECONDARY));
            ui.label(RichText::new("• War Reps (0 Infamy) → milk rich GPs for 5 years to supercharge early construction.").size(12.0).color(TEXT_SECONDARY));
            ui.label(RichText::new("• Transfer Subject > Direct Conquest for huge colonies (e.g., Dutch East Indies, Cuba).").size(12.0).color(TEXT_SECONDARY));
        });
    });
}

// ==================== 5. STATE & MAPI HUB EVALUATOR ====================

pub fn render_state_planner(app: &mut Vic3App, ui: &mut Ui) {
    let rep = evaluate_state_hub(app.state_traits);

    ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
        card_frame().show(ui, |ui| {
            section_heading(ui, "State & MAPI Hub Evaluator");
            ui.label(
                RichText::new("Check the traits of any state in your empire to score its optimal role and get the ideal vertical building stack.")
                    .size(12.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(8.0);

            ui.columns(3, |cols| {
                cols[0].label(RichText::new("Core Industrial").strong().color(ACCENT_GOLD));
                cols[0].checkbox(&mut app.state_traits.has_iron, "Iron Mines");
                cols[0].checkbox(&mut app.state_traits.has_coal, "Coal Mines");
                cols[0].checkbox(&mut app.state_traits.has_wood, "Logging Camps (Wood)");
                cols[0].checkbox(&mut app.state_traits.has_gold, "Gold Fields / Mines");

                cols[1].label(RichText::new("Advanced & Late Game").strong().color(COLOR_BLUE));
                cols[1].checkbox(&mut app.state_traits.has_sulfur, "Sulfur Mines");
                cols[1].checkbox(&mut app.state_traits.has_lead, "Lead Mines (Glass)");
                cols[1].checkbox(&mut app.state_traits.has_oil, "Oil Reserves");
                cols[1].checkbox(&mut app.state_traits.has_rubber, "Rubber Plantations");

                cols[2].label(RichText::new("MAPI & Modifiers").strong().color(COLOR_EMERALD));
                cols[2].checkbox(&mut app.state_traits.has_river_mapi, "River (+5% MAPI)");
                cols[2].checkbox(&mut app.state_traits.has_harbor, "Natural Harbor / Coast");
                cols[2].checkbox(&mut app.state_traits.has_large_pop, "High Population Pool");
                if cols[2].small_button("Reset State Traits").clicked() {
                    app.state_traits = Default::default();
                }
            });
        });

        ui.add_space(10.0);
        ui.horizontal_wrapped(|ui| {
            metric_tile(
                ui,
                "CONSTRUCTION HUB",
                &format!("{}/100", rep.construction_score),
                "MAPI loop score",
                ACCENT_GOLD,
            );
            metric_tile(
                ui,
                "HEAVY INDUSTRY",
                &format!("{}/100", rep.heavy_industry_score),
                "Steel / Chem / Mil",
                COLOR_CRIMSON,
            );
            metric_tile(
                ui,
                "CONSUMER & TRADE",
                &format!("{}/100", rep.consumer_trade_score),
                "Factories / Trade / Unis",
                COLOR_BLUE,
            );
        });

        ui.add_space(10.0);
        verdict_box(
            ui,
            &format!("BEST ROLE: {}", rep.best_role.to_uppercase()),
            "Stack buildings vertically inside this state to minimize MAPI losses and maximize Economy of Scale throughput bonuses (+1% per level up to +50%).",
            COLOR_EMERALD,
            COLOR_EMERALD_BG,
        );

        ui.add_space(10.0);
        card_frame().show(ui, |ui| {
            ui.label(RichText::new("Recommended Building Stack").strong().color(ACCENT_GOLD));
            ui.add_space(4.0);
            for line in &rep.build_stack {
                ui.label(RichText::new(format!("▸ {}", line)).size(12.5).color(TEXT_PRIMARY));
            }
        });
    });
}
