mod compendium;
mod launcher;
mod roadmap;
mod tech_rush;
mod tools;

use eframe::Storage;
use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, TextEdit, Vec2,
    ViewportCommand,
};

use crate::data::{country_by_id, CountriesFilterGroup};
use crate::engine::{
    generate_roadmap, recommend_next_law, recommend_next_techs, ArmyDoctrine, ArmyTechTier,
    ConstructionPM, ConstructionPriceMods, MobilizationOptions, NavyDoctrine, StateTraits,
};
use crate::models::{CampaignState, CountryProfile, GameEra, MetaCategory, RoadmapPhase, TechTree};
use crate::theme::{
    pill_badge, zoom_controls, ACCENT_PRIMARY, ACCENT_PRIMARY_SOFT, BG_CANVAS, BG_ELEVATED,
    BG_INPUT, BG_SIDEBAR, BORDER_SUBTLE, COLOR_AMBER, COLOR_GREEN, COLOR_GREEN_BG, TEXT_MUTED,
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
    TechRush,
    Compendium,
    ConstructionTool,
    LawTaxTool,
    MilitaryTool,
    DiploTool,
    StatePlanner,
}

impl DashboardTab {
    const ALL: [(DashboardTab, &'static str); 8] = [
        (DashboardTab::Roadmap, "Campaign Roadmap"),
        (DashboardTab::TechRush, "Tech Rush Advisor"),
        (DashboardTab::Compendium, "META Guides"),
        (DashboardTab::ConstructionTool, "Construction Calc"),
        (DashboardTab::LawTaxTool, "Law & Tax Advisor"),
        (DashboardTab::MilitaryTool, "Army & Navy Builder"),
        (DashboardTab::DiploTool, "Infamy & Power Blocs"),
        (DashboardTab::StatePlanner, "State MAPI Scanner"),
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

    // Tech Rush UI state
    pub tech_tree_filter: Option<TechTree>,
    pub tech_hide_done: bool,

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
        state.ui_zoom = state.ui_zoom.clamp(0.9_f32, 1.5_f32);
        cc.egui_ctx.set_zoom_factor(state.ui_zoom);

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
            tech_tree_filter: None,
            tech_hide_done: false,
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
        let target_zoom = self.state.ui_zoom.clamp(0.9_f32, 1.5_f32);
        if (ctx.zoom_factor() - target_zoom).abs() > 0.005_f32 {
            ctx.set_zoom_factor(target_zoom);
        }

        match self.screen {
            Screen::Launcher => launcher::render_launcher(self, ctx),
            Screen::Dashboard => render_dashboard(self, ctx),
        }
    }
}

fn render_dashboard(app: &mut Vic3App, ctx: &egui::Context) {
    // Clean Top Bar
    egui::TopBottomPanel::top("top_bar")
        .frame(
            Frame::new()
                .fill(BG_SIDEBAR)
                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                .inner_margin(Margin::symmetric(16, 10)),
        )
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Vic3 Companion")
                        .size(16.0_f32)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                pill_badge(ui, "Patch 1.15.3", ACCENT_PRIMARY, ACCENT_PRIMARY_SOFT);
                ui.separator();

                let cname = app.active_country_display_name();
                pill_badge(ui, &cname, TEXT_PRIMARY, BG_ELEVATED);
                pill_badge(
                    ui,
                    app.state.direction.short_label(),
                    COLOR_GREEN,
                    COLOR_GREEN_BG,
                );

                ui.add_space(4.0_f32);
                ui.label(RichText::new("Era:").size(12.5_f32).color(TEXT_MUTED));
                for era in GameEra::ALL {
                    let sel = app.state.era == era;
                    if ui
                        .selectable_label(
                            sel,
                            RichText::new(era.short_label())
                                .size(12.5_f32)
                                .color(if sel { ACCENT_PRIMARY } else { TEXT_SECONDARY }),
                        )
                        .clicked()
                    {
                        app.state.era = era;
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Change Country").clicked() {
                        app.screen = Screen::Launcher;
                    }

                    let pin_label = if app.state.always_on_top {
                        "Pinned on Top"
                    } else {
                        "Pin on Top"
                    };
                    let pin_btn = egui::Button::new(
                        RichText::new(pin_label)
                            .size(12.5_f32)
                            .color(if app.state.always_on_top {
                                ACCENT_PRIMARY
                            } else {
                                TEXT_SECONDARY
                            }),
                    )
                    .fill(if app.state.always_on_top {
                        ACCENT_PRIMARY_SOFT
                    } else {
                        BG_ELEVATED
                    });
                    if ui
                        .add(pin_btn)
                        .on_hover_text("Keep window floating over Victoria 3 (Borderless Fullscreen)")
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

                    if ui.selectable_label(app.show_notes, "Notes").clicked() {
                        app.show_notes = !app.show_notes;
                    }

                    ui.separator();
                    zoom_controls(ui, &mut app.state.ui_zoom);
                });
            });
        });

    // Left Navigation Sidebar
    let progress_pct = app.roadmap_progress_pct();
    egui::SidePanel::left("nav_sidebar")
        .resizable(false)
        .exact_width(228.0_f32)
        .frame(
            Frame::new()
                .fill(BG_SIDEBAR)
                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                .inner_margin(Margin::same(12)),
        )
        .show(ctx, |ui| {
            ui.label(
                RichText::new("Navigation")
                    .size(12.5_f32)
                    .strong()
                    .color(TEXT_MUTED),
            );
            ui.add_space(4.0_f32);

            for (tab, label) in DashboardTab::ALL {
                let selected = app.active_tab == tab;
                let display = if tab == DashboardTab::Roadmap {
                    format!("{} ({:.0}%)", label, progress_pct)
                } else {
                    label.to_string()
                };

                let btn = egui::Button::new(
                    RichText::new(display)
                        .size(14.0_f32)
                        .strong()
                        .color(if selected {
                            ACCENT_PRIMARY
                        } else {
                            TEXT_PRIMARY
                        }),
                )
                .fill(if selected {
                    ACCENT_PRIMARY_SOFT
                } else {
                    Color32::TRANSPARENT
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected {
                        ACCENT_PRIMARY.linear_multiply(0.7_f32)
                    } else {
                        Color32::TRANSPARENT
                    },
                ))
                .corner_radius(CornerRadius::same(6))
                .min_size(Vec2::new(ui.available_width(), 38.0_f32));

                if ui
                    .add(btn)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    app.active_tab = tab;
                }
                ui.add_space(2.0_f32);
            }

            ui.add_space(16.0_f32);
            ui.separator();
            ui.add_space(8.0_f32);
            ui.label(
                RichText::new("Up Next")
                    .size(12.5_f32)
                    .strong()
                    .color(TEXT_MUTED),
            );
            ui.add_space(4.0_f32);

            let country = app.active_country_profile();
            let roadmap_steps = generate_roadmap(country, app.state.direction);
            let next_step = roadmap_steps
                .iter()
                .find(|s| !app.state.completed_steps.contains(&s.id))
                .map(|s| s.title.as_str())
                .unwrap_or("All roadmap steps complete");

            let tech_advice = recommend_next_techs(
                &app.state.researched_techs,
                app.state.direction,
                country.rank,
                app.state.era,
            );
            let next_tech = tech_advice
                .top_pick
                .as_ref()
                .map(|r| r.tech.name)
                .unwrap_or("All META techs researched");

            let law_recs =
                recommend_next_law(&app.state.current_laws, app.state.direction, country.rank);
            let next_law = law_recs
                .first()
                .map(|r| r.target_law)
                .unwrap_or("Law set aligned with META");

            let up_next_items = [
                ("ROADMAP", next_step, COLOR_GREEN, DashboardTab::Roadmap),
                ("TECH", next_tech, ACCENT_PRIMARY, DashboardTab::TechRush),
                ("LAW", next_law, COLOR_AMBER, DashboardTab::LawTaxTool),
            ];

            for (idx, (tag, text, accent, target_tab)) in up_next_items.into_iter().enumerate() {
                let inner = Frame::new()
                    .fill(BG_INPUT)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(9, 7))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(tag)
                                .size(10.5_f32)
                                .strong()
                                .color(accent),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(text).size(12.5_f32).color(TEXT_PRIMARY),
                            )
                            .wrap(),
                        );
                    });

                let resp = ui
                    .interact(
                        inner.response.rect,
                        ui.id().with(("up_next_card", idx)),
                        egui::Sense::click(),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(format!("Jump to {}", tag));

                if resp.hovered() {
                    ui.painter().rect_stroke(
                        inner.response.rect,
                        CornerRadius::same(6),
                        Stroke::new(1.0_f32, accent),
                        egui::StrokeKind::Inside,
                    );
                }
                if resp.clicked() {
                    app.active_tab = target_tab;
                }
                ui.add_space(5.0_f32);
            }
        });

    // Optional Right Notes Drawer
    if app.show_notes {
        egui::SidePanel::right("notes_panel")
            .resizable(true)
            .default_width(280.0_f32)
            .min_width(220.0_f32)
            .frame(
                Frame::new()
                    .fill(BG_SIDEBAR)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .inner_margin(Margin::same(12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Campaign Notes")
                            .size(15.0_f32)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("Close").clicked() {
                            app.show_notes = false;
                        }
                    });
                });
                ui.label(
                    RichText::new("Saved automatically between sessions.")
                        .size(12.0_f32)
                        .color(TEXT_MUTED),
                );
                ui.add_space(6.0_f32);
                let avail_h = ui.available_height();
                ui.add(
                    TextEdit::multiline(&mut app.state.notes)
                        .desired_width(f32::INFINITY)
                        .desired_rows((avail_h / 20.0_f32).max(8.0_f32) as usize)
                        .hint_text("Truce timers, target states, Copper/Oil needs, law plans..."),
                );
            });
    }

    // Main Content Area
    egui::CentralPanel::default()
        .frame(Frame::new().fill(BG_CANVAS).inner_margin(Margin::same(16)))
        .show(ctx, |ui| match app.active_tab {
            DashboardTab::Roadmap => roadmap::render_roadmap(app, ui),
            DashboardTab::TechRush => tech_rush::render_tech_rush(app, ui),
            DashboardTab::Compendium => compendium::render_compendium(app, ui),
            DashboardTab::ConstructionTool => tools::render_construction_tool(app, ui),
            DashboardTab::LawTaxTool => tools::render_law_tax_tool(app, ui),
            DashboardTab::MilitaryTool => tools::render_military_tool(app, ui),
            DashboardTab::DiploTool => tools::render_diplo_tool(app, ui),
            DashboardTab::StatePlanner => tools::render_state_planner(app, ui),
        });
}
