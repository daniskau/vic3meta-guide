mod compendium;
mod launcher;
mod roadmap;
mod tools;

use eframe::Storage;
use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, TextEdit, Vec2,
    ViewportCommand,
};

use crate::data::{country_by_id, CountriesFilterGroup};
use crate::engine::{
    generate_roadmap, ArmyDoctrine, ArmyTechTier, ConstructionPM, ConstructionPriceMods,
    MobilizationOptions, StateTraits,
};
use crate::models::{CampaignState, CountryProfile, GameEra, MetaCategory, RoadmapPhase};
use crate::theme::{
    ACCENT_GOLD, ACCENT_GOLD_SOFT, BG_CANVAS, BG_ELEVATED, BG_SIDEBAR, BORDER_BRASS,
    BORDER_SUBTLE, COLOR_BLUE, COLOR_BLUE_BG, COLOR_EMERALD, COLOR_EMERALD_BG, TEXT_MUTED,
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
        (DashboardTab::Roadmap, "Campaign Roadmap"),
        (DashboardTab::Compendium, "META Compendium"),
        (DashboardTab::ConstructionTool, "Construction Calc"),
        (DashboardTab::LawTaxTool, "Law & Tax Advisor"),
        (DashboardTab::MilitaryTool, "Army & Navy Builder"),
        (DashboardTab::DiploTool, "Infamy & Power Bloc"),
        (DashboardTab::StatePlanner, "State MAPI Evaluator"),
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
    pub navy_flotillas: u32,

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
            navy_flotillas: 60,
            diplo_infamy: 12.0,
            diplo_planned_add: 18.0,
            diplo_influence_bonus: 15.0,
            state_traits: StateTraits {
                has_iron: true,
                has_coal: true,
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
        // Track recent campaigns (unique pair at front)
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
            return 0.0;
        }
        let done = steps
            .iter()
            .filter(|s| self.state.completed_steps.contains(&s.id))
            .count();
        (done as f32 / steps.len() as f32) * 100.0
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
    // TOP BAR
    egui::TopBottomPanel::top("top_bar")
        .frame(
            Frame::new()
                .fill(BG_SIDEBAR)
                .stroke(Stroke::new(1.0, BORDER_BRASS))
                .inner_margin(Margin::symmetric(14, 8)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("VIC3 META")
                        .strong()
                        .size(15.0)
                        .color(ACCENT_GOLD),
                );
                ui.separator();

                let cname = app.active_country_display_name();
                crate::theme::pill_badge(ui, &cname, ACCENT_GOLD, ACCENT_GOLD_SOFT);
                crate::theme::pill_badge(
                    ui,
                    app.state.direction.short_label(),
                    COLOR_EMERALD,
                    COLOR_EMERALD_BG,
                );

                ui.add_space(6.0);
                ui.label(RichText::new("Era:").size(11.5).color(TEXT_MUTED));
                for era in GameEra::ALL {
                    let sel = app.state.era == era;
                    if ui.selectable_label(sel, era.short_label()).clicked() {
                        app.state.era = era;
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Change Country / Direction").clicked() {
                        app.screen = Screen::Launcher;
                    }

                    let pin_label = if app.state.always_on_top {
                        "Pinned Top"
                    } else {
                        "Pin On Top"
                    };
                    let pin_btn = egui::Button::new(
                        RichText::new(pin_label)
                            .size(11.5)
                            .color(if app.state.always_on_top {
                                COLOR_BLUE
                            } else {
                                TEXT_SECONDARY
                            }),
                    )
                    .fill(if app.state.always_on_top {
                        COLOR_BLUE_BG
                    } else {
                        BG_ELEVATED
                    });
                    if ui
                        .add(pin_btn)
                        .on_hover_text("Keep companion above Victoria 3 (Borderless Fullscreen)")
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
                });
            });
        });

    // LEFT NAVIGATION SIDEBAR
    let progress_pct = app.roadmap_progress_pct();
    egui::SidePanel::left("nav_sidebar")
        .resizable(false)
        .exact_width(210.0)
        .frame(
            Frame::new()
                .fill(BG_SIDEBAR)
                .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                .inner_margin(Margin::same(10)),
        )
        .show(ctx, |ui| {
            ui.label(
                RichText::new("NAVIGATION")
                    .size(10.5)
                    .strong()
                    .color(TEXT_MUTED),
            );
            ui.add_space(4.0);

            for (tab, label) in DashboardTab::ALL {
                let selected = app.active_tab == tab;
                let display = if tab == DashboardTab::Roadmap {
                    format!("{} ({:.0}%)", label, progress_pct)
                } else {
                    label.to_string()
                };

                let btn = egui::Button::new(
                    RichText::new(display)
                        .size(12.5)
                        .strong()
                        .color(if selected {
                            ACCENT_GOLD
                        } else {
                            TEXT_PRIMARY
                        }),
                )
                .fill(if selected {
                    ACCENT_GOLD_SOFT
                } else {
                    Color32::TRANSPARENT
                })
                .stroke(Stroke::new(
                    1.0,
                    if selected {
                        ACCENT_GOLD
                    } else {
                        Color32::TRANSPARENT
                    },
                ))
                .corner_radius(CornerRadius::same(6))
                .min_size(Vec2::new(ui.available_width(), 34.0));

                if ui
                    .add(btn)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    app.active_tab = tab;
                }
                ui.add_space(2.0);
            }

            ui.add_space(16.0);
            ui.separator();
            ui.add_space(8.0);
            ui.label(
                RichText::new("QUICK REFERENCE")
                    .size(10.5)
                    .strong()
                    .color(TEXT_MUTED),
            );
            ui.add_space(4.0);
            ui.label(RichText::new("• Army: 50% Inf / 50% Art").size(11.0).color(TEXT_SECONDARY));
            ui.label(RichText::new("• Navy: 50% Light / 50% Cap").size(11.0).color(TEXT_SECONDARY));
            ui.label(RichText::new("• Econ: LF + Proportional Tax").size(11.0).color(TEXT_SECONDARY));
            ui.label(RichText::new("• Infamy: <25 / <50 / <100").size(11.0).color(TEXT_SECONDARY));
            ui.label(RichText::new("• Unrec: NEVER deficit spend").size(11.0).color(TEXT_SECONDARY));
        });

    // OPTIONAL RIGHT NOTES PANEL
    if app.show_notes {
        egui::SidePanel::right("notes_panel")
            .resizable(true)
            .default_width(260.0)
            .min_width(200.0)
            .frame(
                Frame::new()
                    .fill(BG_SIDEBAR)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .inner_margin(Margin::same(10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Campaign Notes")
                            .strong()
                            .color(ACCENT_GOLD),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button("×").clicked() {
                            app.show_notes = false;
                        }
                    });
                });
                ui.label(
                    RichText::new("Auto-saved locally between sessions.")
                        .size(10.5)
                        .color(TEXT_MUTED),
                );
                ui.add_space(6.0);
                let avail_h = ui.available_height();
                ui.add(
                    TextEdit::multiline(&mut app.state.notes)
                        .desired_width(f32::INFINITY)
                        .desired_rows((avail_h / 18.0).max(8.0) as usize)
                        .hint_text("Jot down truce timers, states to grab, law targets, resource deficits..."),
                );
            });
    }

    // MAIN CONTENT AREA
    egui::CentralPanel::default()
        .frame(Frame::new().fill(BG_CANVAS).inner_margin(Margin::same(14)))
        .show(ctx, |ui| match app.active_tab {
            DashboardTab::Roadmap => roadmap::render_roadmap(app, ui),
            DashboardTab::Compendium => compendium::render_compendium(app, ui),
            DashboardTab::ConstructionTool => tools::render_construction_tool(app, ui),
            DashboardTab::LawTaxTool => tools::render_law_tax_tool(app, ui),
            DashboardTab::MilitaryTool => tools::render_military_tool(app, ui),
            DashboardTab::DiploTool => tools::render_diplo_tool(app, ui),
            DashboardTab::StatePlanner => tools::render_state_planner(app, ui),
        });
}
