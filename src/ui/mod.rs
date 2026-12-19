mod compendium;
mod launcher;
mod roadmap;
mod tools;

use eframe::Storage;
use egui::{
    pos2, Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, TextEdit, Vec2,
    ViewportCommand,
};

use crate::data::{country_by_id, CountriesFilterGroup};
use crate::engine::{
    generate_roadmap, ArmyDoctrine, ArmyTechTier, ConstructionPM, ConstructionPriceMods,
    MobilizationOptions, NavyDoctrine, StateTraits,
};
use crate::models::{CampaignState, CountryProfile, GameEra, MetaCategory, RoadmapPhase};
use crate::theme::{
    cyber_stripe_divider, cyber_tag, mono_font, paint_cyber_backdrop, ACCENT_YELLOW,
    ACCENT_YELLOW_SOFT, BG_ELEVATED, BG_SIDEBAR, BORDER_CYAN_DIM, BORDER_DIM, COLOR_CRIMSON,
    COLOR_CRIMSON_BG, COLOR_CYAN, COLOR_CYAN_BG, COLOR_GREEN, COLOR_GREEN_BG, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY,
};

const STORAGE_KEY: &str = "vic3meta_campaign_state_v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Launcher,
    Dashboard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DashboardTab {
    Roadmap,
    Compendium,
    ConstructionTool,
    LawTaxTool,
    MilitaryTool,
    DiploTool,
    StatePlanner,
}

impl DashboardTab {
    const ALL: [(DashboardTab, &'static str); 7] = [
        (DashboardTab::Roadmap, "CAMPAIGN ROADMAP"),
        (DashboardTab::Compendium, "META ARCHIVE"),
        (DashboardTab::ConstructionTool, "CONSTRUCTION CALC"),
        (DashboardTab::LawTaxTool, "LAW & TAX ADVISOR"),
        (DashboardTab::MilitaryTool, "ARMY & NAVY HUD"),
        (DashboardTab::DiploTool, "INFAMY & BLOCS"),
        (DashboardTab::StatePlanner, "STATE MAPI SCAN"),
    ];
}

pub struct Vic3App {
    pub screen: Screen,
    pub active_tab: DashboardTab,
    pub state: CampaignState,
    pub show_notes: bool,

    // Launcher UI state
    pub launcher_search: String,
    pub launcher_group: CountriesFilterGroup,
    pub use_custom_country: bool,

    // Roadmap UI state
    pub roadmap_phase_filter: Option<RoadmapPhase>,
    pub roadmap_hide_done: bool,

    // Compendium UI state
    pub comp_search: String,
    pub comp_category: Option<MetaCategory>,
    pub comp_era: Option<GameEra>,

    // Construction tool state
    pub cons_pm: ConstructionPM,
    pub cons_sectors: u32,
    pub cons_weekly_surplus: f64,
    pub cons_price_mods: ConstructionPriceMods,

    // Tax tool state
    pub tax_peasant_pct: f64,
    pub tax_worker_pct: f64,
    pub tax_upper_pct: f64,

    // Military tool state
    pub army_battalions: u32,
    pub army_doctrine: ArmyDoctrine,
    pub army_tier: ArmyTechTier,
    pub army_mob: MobilizationOptions,
    pub navy_ships: u32,
    pub navy_doctrine: NavyDoctrine,

    // Diplomacy tool state
    pub diplo_infamy: f64,
    pub diplo_planned_add: f64,
    pub diplo_influence_bonus: f64,

    // State planner tool state
    pub state_traits: StateTraits,
}

impl Vic3App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::theme::apply_theme(&cc.egui_ctx);

        let mut state = CampaignState::default();
        if let Some(storage) = cc.storage {
            if let Some(saved) = storage
                .get_string(STORAGE_KEY)
                .and_then(|s| serde_json::from_str::<CampaignState>(&s).ok())
            {
                state = saved;
            }
        }

        if state.always_on_top {
            cc.egui_ctx
                .send_viewport_cmd(ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        }

        let use_custom = !state.custom_country_name.is_empty();
        Self {
            screen: Screen::Launcher,
            active_tab: DashboardTab::Roadmap,
            state,
            show_notes: false,
            launcher_search: String::new(),
            launcher_group: CountriesFilterGroup::All,
            use_custom_country: use_custom,
            roadmap_phase_filter: None,
            roadmap_hide_done: false,
            comp_search: String::new(),
            comp_category: None,
            comp_era: None,
            cons_pm: ConstructionPM::IronFrame,
            cons_sectors: 15,
            cons_weekly_surplus: 25_000.0,
            cons_price_mods: ConstructionPriceMods::default(),
            tax_peasant_pct: 45.0,
            tax_worker_pct: 45.0,
            tax_upper_pct: 10.0,
            army_battalions: 60,
            army_doctrine: ArmyDoctrine::Standard5050,
            army_tier: ArmyTechTier::Skirmish,
            army_mob: MobilizationOptions::default(),
            navy_ships: 60,
            navy_doctrine: NavyDoctrine::BalancedScreen,
            diplo_infamy: 12.0,
            diplo_planned_add: 18.0,
            diplo_influence_bonus: 15.0,
            state_traits: StateTraits {
                has_iron: true,
                has_coal: true,
                has_copper: true,
                has_wood: true,
                has_river_mapi: true,
                has_large_pop: true,
                ..Default::default()
            },
        }
    }

    pub fn active_country_profile(&self) -> &'static CountryProfile {
        country_by_id(&self.state.active_country_id)
            .or_else(|| country_by_id(&self.state.custom_archetype_id))
            .unwrap_or_else(|| country_by_id("prussia").expect("prussia preset exists"))
    }

    pub fn active_country_display_name(&self) -> String {
        if self.use_custom_country && !self.state.custom_country_name.trim().is_empty() {
            self.state.custom_country_name.trim().to_string()
        } else {
            self.active_country_profile().name.to_string()
        }
    }

    pub fn select_country_id(&mut self, id: &str) {
        if let Some(c) = country_by_id(id) {
            self.state.active_country_id = c.id.to_string();
            self.state.current_laws = c.starting_laws;
            if let Some(best) = c.best_directions.first() {
                self.state.direction = *best;
            }
        }
    }

    pub fn enter_dashboard(&mut self) {
        let key = (self.state.active_country_id.clone(), self.state.direction);
        self.state.recent_campaigns.retain(|r| r != &key);
        self.state.recent_campaigns.insert(0, key);
        self.state.recent_campaigns.truncate(6);

        self.active_tab = DashboardTab::Roadmap;
        self.screen = Screen::Dashboard;
    }

    fn roadmap_progress_pct(&self) -> f32 {
        let country = self.active_country_profile();
        let steps = generate_roadmap(country, self.state.direction);
        if steps.is_empty() {
            return 0.0_f32;
        }
        let done = steps
            .iter()
            .filter(|s| self.state.completed_steps.contains(&s.id))
            .count();
        (done as f32 / steps.len() as f32) * 100.0_f32
    }
}

impl eframe::App for Vic3App {
    fn save(&mut self, storage: &mut dyn Storage) {
        if let Ok(json) = serde_json::to_string(&self.state) {
            storage.set_string(STORAGE_KEY, json);
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        match self.screen {
            Screen::Launcher => launcher::render_launcher(self, ctx),
            Screen::Dashboard => render_dashboard(self, ctx),
        }
    }
}

fn render_dashboard(app: &mut Vic3App, ctx: &egui::Context) {
    // TOP TELEMETRY BAR
    egui::TopBottomPanel::top("top_bar")
        .frame(
            Frame::new()
                .fill(BG_SIDEBAR)
                .inner_margin(Margin::symmetric(14, 7)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("VIC3 // NETRUNNER")
                        .font(mono_font(14.0_f32))
                        .strong()
                        .color(ACCENT_YELLOW),
                );
                cyber_tag(ui, "1.15.3", COLOR_CYAN, COLOR_CYAN_BG);
                ui.separator();

                let cname = app.active_country_display_name().to_uppercase();
                cyber_tag(ui, &cname, ACCENT_YELLOW, ACCENT_YELLOW_SOFT);
                cyber_tag(
                    ui,
                    &app.state.direction.short_label().to_uppercase(),
                    COLOR_GREEN,
                    COLOR_GREEN_BG,
                );

                ui.add_space(6.0_f32);
                ui.label(
                    RichText::new("ERA:")
                        .font(mono_font(10.5_f32))
                        .color(TEXT_MUTED),
                );
                for era in GameEra::ALL {
                    let sel = app.state.era == era;
                    if ui
                        .selectable_label(
                            sel,
                            RichText::new(era.short_label())
                                .font(mono_font(11.0_f32))
                                .color(if sel { ACCENT_YELLOW } else { TEXT_SECONDARY }),
                        )
                        .clicked()
                    {
                        app.state.era = era;
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .button(
                            RichText::new("SWITCH TARGET")
                                .font(mono_font(11.0_f32))
                                .color(ACCENT_YELLOW),
                        )
                        .clicked()
                    {
                        app.screen = Screen::Launcher;
                    }

                    let pin_label = if app.state.always_on_top {
                        "PIN: ACTIVE"
                    } else {
                        "PIN ON TOP"
                    };
                    let pin_btn = egui::Button::new(
                        RichText::new(pin_label)
                            .font(mono_font(10.5_f32))
                            .color(if app.state.always_on_top {
                                COLOR_CYAN
                            } else {
                                TEXT_SECONDARY
                            }),
                    )
                    .fill(if app.state.always_on_top {
                        COLOR_CYAN_BG
                    } else {
                        BG_ELEVATED
                    })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if app.state.always_on_top {
                            COLOR_CYAN
                        } else {
                            BORDER_DIM
                        },
                    ));
                    if ui
                        .add(pin_btn)
                        .on_hover_text("Keep HUD floating over Victoria 3 (Borderless Fullscreen)")
                        .clicked()
                    {
                        app.state.always_on_top = !app.state.always_on_top;
                        let level = if app.state.always_on_top {
                            egui::WindowLevel::AlwaysOnTop
                        } else {
                            egui::WindowLevel::Normal
                        };
                        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(level));
                    }

                    if ui
                        .selectable_label(
                            app.show_notes,
                            RichText::new("SCRATCHPAD").font(mono_font(10.5_f32)),
                        )
                        .clicked()
                    {
                        app.show_notes = !app.show_notes;
                    }
                });
            });
            ui.add_space(4.0_f32);
            cyber_stripe_divider(ui, 2.5_f32);
        });

    // LEFT NAVIGATION RAIL
    let progress_pct = app.roadmap_progress_pct();
    egui::SidePanel::left("nav_sidebar")
        .resizable(false)
        .exact_width(222.0_f32)
        .frame(
            Frame::new()
                .fill(BG_SIDEBAR)
                .stroke(Stroke::new(1.0_f32, BORDER_CYAN_DIM))
                .inner_margin(Margin::same(10)),
        )
        .show(ctx, |ui| {
            ui.label(
                RichText::new("// MODULES")
                    .font(mono_font(10.5_f32))
                    .strong()
                    .color(COLOR_CYAN),
            );
            ui.add_space(4.0_f32);

            for (tab, label) in DashboardTab::ALL {
                let selected = app.active_tab == tab;
                let display = if tab == DashboardTab::Roadmap {
                    format!("// {} [{:.0}%]", label, progress_pct)
                } else {
                    format!("// {}", label)
                };

                let btn = egui::Button::new(
                    RichText::new(display)
                        .font(mono_font(11.0_f32))
                        .strong()
                        .color(if selected {
                            ACCENT_YELLOW
                        } else {
                            TEXT_PRIMARY
                        }),
                )
                .fill(if selected {
                    ACCENT_YELLOW_SOFT
                } else {
                    Color32::TRANSPARENT
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected {
                        ACCENT_YELLOW
                    } else {
                        BORDER_DIM
                    },
                ))
                .corner_radius(CornerRadius::same(1))
                .min_size(Vec2::new(ui.available_width(), 34.0_f32));

                let resp = ui
                    .add(btn)
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if selected {
                    let r = resp.rect;
                    ui.painter().line_segment(
                        [pos2(r.left() + 1.5_f32, r.top()), pos2(r.left() + 1.5_f32, r.bottom())],
                        Stroke::new(3.5_f32, ACCENT_YELLOW),
                    );
                }
                if resp.clicked() {
                    app.active_tab = tab;
                }
                ui.add_space(3.0_f32);
            }

            ui.add_space(12.0_f32);
            cyber_stripe_divider(ui, 2.0_f32);
            ui.add_space(8.0_f32);
            ui.label(
                RichText::new("// 1.15.3 CHEAT SHEET")
                    .font(mono_font(10.0_f32))
                    .strong()
                    .color(COLOR_CRIMSON),
            );
            ui.add_space(4.0_f32);
            let tips = [
                ("ARMY", "50% Inf / 50% Art"),
                ("NAVY", "4-Class + 1 Adm/Fleet"),
                ("WAR", "0-100% / Mid-War Enforce"),
                ("GOOD", "Copper → Electrics spike"),
                ("SOC", "Factory Councils → CR"),
                ("DEBT", "Unrec: NEVER red!"),
            ];
            for (k, v) in tips {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{}:", k))
                            .font(mono_font(10.0_f32))
                            .strong()
                            .color(COLOR_CYAN),
                    );
                    ui.label(RichText::new(v).size(10.5_f32).color(TEXT_SECONDARY));
                });
            }

            ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                cyber_tag(ui, "IVAN-CHAI READY", COLOR_CRIMSON, COLOR_CRIMSON_BG);
            });
        });

    // OPTIONAL RIGHT SCRATCHPAD
    if app.show_notes {
        egui::SidePanel::right("notes_panel")
            .resizable(true)
            .default_width(268.0_f32)
            .min_width(210.0_f32)
            .frame(
                Frame::new()
                    .fill(BG_SIDEBAR)
                    .stroke(Stroke::new(1.0_f32, BORDER_CYAN_DIM))
                    .inner_margin(Margin::same(10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("// NETRUNNER NOTES")
                            .font(mono_font(11.5_f32))
                            .strong()
                            .color(ACCENT_YELLOW),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("X").clicked() {
                            app.show_notes = false;
                        }
                    });
                });
                ui.label(
                    RichText::new("Auto-synced locally across sessions.")
                        .size(10.5_f32)
                        .color(TEXT_MUTED),
                );
                ui.add_space(6.0_f32);
                let avail_h = ui.available_height();
                ui.add(
                    TextEdit::multiline(&mut app.state.notes)
                        .font(mono_font(11.5_f32))
                        .desired_width(f32::INFINITY)
                        .desired_rows((avail_h / 18.0_f32).max(8.0_f32) as usize)
                        .hint_text("Truce timers, Copper/Oil targets, Mirror goal defenses..."),
                );
            });
    }

    // MAIN VIEWPORT WITH NIGHT CITY GRID BACKDROP
    egui::CentralPanel::default()
        .frame(Frame::new().fill(Color32::TRANSPARENT).inner_margin(Margin::same(14)))
        .show(ctx, |ui| {
            paint_cyber_backdrop(ui);
            match app.active_tab {
                DashboardTab::Roadmap => roadmap::render_roadmap(app, ui),
                DashboardTab::Compendium => compendium::render_compendium(app, ui),
                DashboardTab::ConstructionTool => tools::render_construction_tool(app, ui),
                DashboardTab::LawTaxTool => tools::render_law_tax_tool(app, ui),
                DashboardTab::MilitaryTool => tools::render_military_tool(app, ui),
                DashboardTab::DiploTool => tools::render_diplo_tool(app, ui),
                DashboardTab::StatePlanner => tools::render_state_planner(app, ui),
            }
        });
}
