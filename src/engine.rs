use std::collections::{HashMap, HashSet};

use crate::data::{direction_profile, tech_by_id, tech_entries};
use crate::models::{
    CitizenshipLaw, CountryProfile, CountryRank, CurrentLaws, EconomicLaw, EducationLaw, GameEra,
    LandReformLaw, PlayDirection, PolicingLaw, RoadmapPhase, RoadmapStep, StepPriority,
    TaxationLaw, TechEntry, TradeLaw,
};

// ==================== ROADMAP GENERATOR ====================

pub fn generate_roadmap(country: &CountryProfile, direction: PlayDirection) -> Vec<RoadmapStep> {
    let dir = direction_profile(direction);
    let mut steps = Vec::new();

    // Day 0: Country-specific moves
    for (idx, m) in country.day_one_moves.iter().enumerate() {
        steps.push(RoadmapStep {
            id: format!("{}_{}_d0_{}", country.id, direction.short_label(), idx),
            phase: RoadmapPhase::DayZero,
            category: "Opener",
            title: short_title(m),
            detail: (*m).to_string(),
            priority: if idx == 0 {
                StepPriority::Critical
            } else {
                StepPriority::High
            },
        });
    }

    // Day 0: Universal Authority & Diplomatic check
    steps.push(RoadmapStep {
        id: format!("{}_{}_d0_auth", country.id, direction.short_label()),
        phase: RoadmapPhase::DayZero,
        category: "Authority",
        title: "Spend Authority on Road Maintenance & Luxury Taxes".to_string(),
        detail: "Put Road Maintenance (+10% construction efficiency / +25% infra) on your #1 construction hub state. Spend remaining Authority on Services / Luxury Clothes / Opium consumption taxes.".to_string(),
        priority: StepPriority::High,
    });

    steps.push(RoadmapStep {
        id: format!("{}_{}_d0_bloc", country.id, direction.short_label()),
        phase: RoadmapPhase::DayZero,
        category: "Power Bloc",
        title: format!("Align Power Bloc: {}", dir.preferred_bloc),
        detail: format!(
            "Target Principles: {}. Country fit: {}.",
            dir.bloc_principles.join(", "),
            country.recommended_bloc
        ),
        priority: StepPriority::Recommended,
    });

    // Early Game: Country expansion + Direction milestones
    for (idx, exp) in country.early_expansion.iter().enumerate() {
        steps.push(RoadmapStep {
            id: format!("{}_{}_e_exp_{}", country.id, direction.short_label(), idx),
            phase: RoadmapPhase::EarlyGame,
            category: "Expansion",
            title: format!("Target: {}", short_title(exp)),
            detail: (*exp).to_string(),
            priority: if idx == 0 {
                StepPriority::High
            } else {
                StepPriority::Recommended
            },
        });
    }

    for (idx, m) in dir.early_milestones.iter().enumerate() {
        steps.push(RoadmapStep {
            id: format!("{}_{}_e_dir_{}", country.id, direction.short_label(), idx),
            phase: RoadmapPhase::EarlyGame,
            category: "Strategy",
            title: short_title(m),
            detail: (*m).to_string(),
            priority: if idx == 0 {
                StepPriority::Critical
            } else {
                StepPriority::High
            },
        });
    }

    if !country.rank.is_recognized() {
        steps.push(RoadmapStep {
            id: format!("{}_{}_e_debt", country.id, direction.short_label()),
            phase: RoadmapPhase::EarlyGame,
            category: "Budget",
            title: "Stay Cash-Positive While Unrecognized".to_string(),
            detail: "Unrecognized interest rates will destroy your treasury. Keep balance >= £0/wk until you force Recognition from a Great Power.".to_string(),
            priority: StepPriority::Critical,
        });
    }

    // Mid Game
    for (idx, m) in dir.mid_milestones.iter().enumerate() {
        steps.push(RoadmapStep {
            id: format!("{}_{}_m_dir_{}", country.id, direction.short_label(), idx),
            phase: RoadmapPhase::MidGame,
            category: "Strategy",
            title: short_title(m),
            detail: (*m).to_string(),
            priority: if idx == 0 {
                StepPriority::Critical
            } else {
                StepPriority::High
            },
        });
    }

    steps.push(RoadmapStep {
        id: format!("{}_{}_m_comp", country.id, direction.short_label()),
        phase: RoadmapPhase::MidGame,
        category: "Companies",
        title: "Lock in High-Throughput Flagship Companies".to_string(),
        detail: format!(
            "Country picks: {}. Direction picks: {}.",
            country.recommended_companies.join(", "),
            dir.recommended_companies.join(", ")
        ),
        priority: StepPriority::High,
    });

    steps.push(RoadmapStep {
        id: format!("{}_{}_m_tech", country.id, direction.short_label()),
        phase: RoadmapPhase::MidGame,
        category: "Tech",
        title: "Mid-Game Tech Checkpoint".to_string(),
        detail: format!(
            "Priority path: {}. Build Universities in one paper-rich state to keep Innovation capped.",
            dir.priority_techs.join(" | ")
        ),
        priority: StepPriority::Recommended,
    });

    // Late Game
    for (idx, m) in dir.late_milestones.iter().enumerate() {
        steps.push(RoadmapStep {
            id: format!("{}_{}_l_dir_{}", country.id, direction.short_label(), idx),
            phase: RoadmapPhase::LateGame,
            category: "Endgame",
            title: short_title(m),
            detail: (*m).to_string(),
            priority: if idx == 0 {
                StepPriority::Critical
            } else {
                StepPriority::High
            },
        });
    }

    steps.push(RoadmapStep {
        id: format!("{}_{}_l_oil", country.id, direction.short_label()),
        phase: RoadmapPhase::LateGame,
        category: "Resources",
        title: "Eliminate Oil, Rubber, Copper & Electricity Shortages (1.15)".to_string(),
        detail: "Transition to Arc-Welded Construction & Oil PMs gradually as Baku/Texas/Khuzestan/Borneo/Congo Oil & Rubber ramp up, and expand Copper Mines (Chile/Peru/USA/SW England/Katanga) before Electricity demand explodes.".to_string(),
        priority: StepPriority::High,
    });

    steps
}

fn short_title(text: &str) -> String {
    let clean = text.trim();
    if let Some((head, _)) = clean.split_once(':') {
        if head.len() <= 52 {
            return head.trim().to_string();
        }
    }
    if let Some((head, _)) = clean.split_once('—') {
        if head.len() <= 52 {
            return head.trim().to_string();
        }
    }
    if clean.chars().count() <= 56 {
        clean.to_string()
    } else {
        let mut s: String = clean.chars().take(53).collect();
        s.push_str("...");
        s
    }
}

// ==================== 1. CONSTRUCTION LOOP CALCULATOR ====================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstructionPM {
    Wooden,
    IronFrame,
    SteelFrame,
    ArcWelded,
}

impl ConstructionPM {
    pub const ALL: [ConstructionPM; 4] = [
        ConstructionPM::Wooden,
        ConstructionPM::IronFrame,
        ConstructionPM::SteelFrame,
        ConstructionPM::ArcWelded,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ConstructionPM::Wooden => "Wooden Buildings (2 CP)",
            ConstructionPM::IronFrame => "Iron-Frame Buildings (5 CP)",
            ConstructionPM::SteelFrame => "Steel-Frame Buildings (10 CP)",
            ConstructionPM::ArcWelded => "Arc-Welded Buildings (20 CP)",
        }
    }

    pub fn cp_per_sector(self) -> f64 {
        match self {
            ConstructionPM::Wooden => 2.0,
            ConstructionPM::IronFrame => 5.0,
            ConstructionPM::SteelFrame => 10.0,
            ConstructionPM::ArcWelded => 20.0,
        }
    }

    pub fn base_wage_per_sector(self) -> f64 {
        match self {
            ConstructionPM::Wooden => 500.0,
            ConstructionPM::IronFrame => 650.0,
            ConstructionPM::SteelFrame => 850.0,
            ConstructionPM::ArcWelded => 1100.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GoodDemand {
    pub name: &'static str,
    pub units: f64,
    #[allow(dead_code)]
    pub base_price: f64,
    pub adjusted_cost: f64,
}

#[derive(Debug, Clone)]
pub struct BuildingSuggestion {
    pub name: &'static str,
    pub levels: u32,
}

#[derive(Debug, Clone)]
pub struct ConstructionReport {
    pub total_cp: f64,
    pub weekly_goods_cost: f64,
    pub weekly_wages: f64,
    pub total_weekly_cost: f64,
    pub cost_per_cp: f64,
    pub demands: Vec<GoodDemand>,
    pub support_buildings: Vec<BuildingSuggestion>,
    pub max_sustainable_sectors: u32,
    pub verdict_title: &'static str,
    pub verdict_body: String,
    pub verdict_level: VerdictLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerdictLevel {
    Good,
    Warning,
    Danger,
}

#[derive(Debug, Clone, Copy)]
pub struct ConstructionPriceMods {
    pub wood_pct: f64,
    pub fabric_pct: f64,
    pub iron_pct: f64,
    pub tools_pct: f64,
    pub steel_pct: f64,
    pub glass_pct: f64,
    pub explosives_pct: f64,
    pub electricity_pct: f64,
}

impl Default for ConstructionPriceMods {
    fn default() -> Self {
        Self {
            wood_pct: 0.0,
            fabric_pct: 0.0,
            iron_pct: 0.0,
            tools_pct: 0.0,
            steel_pct: 0.0,
            glass_pct: 0.0,
            explosives_pct: 0.0,
            electricity_pct: 0.0,
        }
    }
}

pub fn calc_construction_loop(
    pm: ConstructionPM,
    sectors: u32,
    weekly_surplus: f64,
    rank: CountryRank,
    mods: ConstructionPriceMods,
) -> ConstructionReport {
    let s = sectors.max(1) as f64;
    let total_cp = pm.cp_per_sector() * s;

    let raw_inputs: Vec<(&'static str, f64, f64, f64)> = match pm {
        // (name, units_per_sector, base_price, price_mod_pct)
        ConstructionPM::Wooden => vec![
            ("Wood", 75.0, 20.0, mods.wood_pct),
            ("Fabric", 25.0, 20.0, mods.fabric_pct),
        ],
        ConstructionPM::IronFrame => vec![
            ("Wood", 40.0, 20.0, mods.wood_pct),
            ("Fabric", 20.0, 20.0, mods.fabric_pct),
            ("Iron", 50.0, 40.0, mods.iron_pct),
            ("Tools", 10.0, 40.0, mods.tools_pct),
        ],
        ConstructionPM::SteelFrame => vec![
            ("Steel", 50.0, 50.0, mods.steel_pct),
            ("Glass", 40.0, 40.0, mods.glass_pct),
            ("Explosives", 10.0, 50.0, mods.explosives_pct),
            ("Tools", 20.0, 40.0, mods.tools_pct),
        ],
        ConstructionPM::ArcWelded => vec![
            ("Steel", 50.0, 50.0, mods.steel_pct),
            ("Glass", 40.0, 40.0, mods.glass_pct),
            ("Explosives", 20.0, 50.0, mods.explosives_pct),
            ("Tools", 20.0, 40.0, mods.tools_pct),
            ("Electricity", 40.0, 30.0, mods.electricity_pct),
        ],
    };

    let mut demands = Vec::new();
    let mut weekly_goods_cost = 0.0;
    for (name, per_sec, base_price, pct) in raw_inputs {
        let units = per_sec * s;
        let mult = (1.0 + pct / 100.0).max(0.25);
        let cost = units * base_price * mult;
        weekly_goods_cost += cost;
        demands.push(GoodDemand {
            name,
            units,
            base_price,
            adjusted_cost: cost,
        });
    }

    let weekly_wages = pm.base_wage_per_sector() * s;
    let total_weekly_cost = weekly_goods_cost + weekly_wages;
    let cost_per_cp = total_weekly_cost / total_cp;
    let cost_per_sector = total_weekly_cost / s;

    // Approximate support building levels (mid-era baseline outputs)
    let support_buildings = match pm {
        ConstructionPM::Wooden => vec![
            BuildingSuggestion {
                name: "Logging Camps",
                levels: ((75.0 * s) / 30.0).ceil() as u32,
            },
            BuildingSuggestion {
                name: "Livestock Ranches (Fabric)",
                levels: ((25.0 * s) / 40.0).ceil() as u32,
            },
        ],
        ConstructionPM::IronFrame => vec![
            BuildingSuggestion {
                name: "Iron Mines (Atmospheric)",
                levels: ((50.0 * s) / 40.0).ceil() as u32,
            },
            BuildingSuggestion {
                name: "Logging Camps (Sawmills)",
                levels: ((40.0 * s) / 60.0).ceil() as u32,
            },
            BuildingSuggestion {
                name: "Tooling Workshops (Wrought)",
                levels: ((10.0 * s) / 60.0).ceil() as u32,
            },
            BuildingSuggestion {
                name: "Livestock / Cotton (Fabric)",
                levels: ((20.0 * s) / 40.0).ceil() as u32,
            },
        ],
        ConstructionPM::SteelFrame => vec![
            BuildingSuggestion {
                name: "Steel Mills (Bessemer)",
                levels: ((50.0 * s) / 65.0).ceil() as u32,
            },
            BuildingSuggestion {
                name: "Glassworks (Leaded/Crystal)",
                levels: ((40.0 * s) / 50.0).ceil() as u32,
            },
            BuildingSuggestion {
                name: "Chemical Plants (Explosives)",
                levels: ((10.0 * s) / 40.0).ceil() as u32,
            },
            BuildingSuggestion {
                name: "Tooling Workshops (Steel)",
                levels: ((20.0 * s) / 80.0).ceil() as u32,
            },
        ],
        ConstructionPM::ArcWelded => vec![
            BuildingSuggestion {
                name: "Steel Mills (Open Hearth)",
                levels: ((50.0 * s) / 90.0).ceil() as u32,
            },
            BuildingSuggestion {
                name: "Glassworks (Automatic)",
                levels: ((40.0 * s) / 80.0).ceil() as u32,
            },
            BuildingSuggestion {
                name: "Chemical Plants (Ammonia/Dyn.)",
                levels: ((20.0 * s) / 60.0).ceil() as u32,
            },
            BuildingSuggestion {
                name: "Tooling Workshops (Steel)",
                levels: ((20.0 * s) / 80.0).ceil() as u32,
            },
            BuildingSuggestion {
                name: "Power Plants (Coal/Oil)",
                levels: ((40.0 * s) / 50.0).ceil() as u32,
            },
        ],
    };

    // Estimate how many *additional* sectors the user's current weekly surplus sustains
    // Under Laissez-Faire, private queue covers ~75% — here we show pure treasury (100% state) estimate
    let extra_sectors = if weekly_surplus > 0.0 && cost_per_sector > 0.0 {
        (weekly_surplus / cost_per_sector).floor() as u32
    } else {
        0
    };
    let max_sustainable_sectors = sectors + extra_sectors;

    let (verdict_title, verdict_body, verdict_level) = if !rank.is_recognized() {
        if weekly_surplus < 0.0 {
            (
                "DANGER: Unrecognized Deficit!",
                format!(
                    "Running £{:.0}/wk negative as an Unrecognized power triggers punitive loan interest! Pause government construction or cut sectors until balance >= £0/wk.",
                    weekly_surplus
                ),
                VerdictLevel::Danger,
            )
        } else if extra_sectors >= 1 {
            (
                "SAFE TO EXPAND (Stay Green)",
                format!(
                    "Your surplus supports ~{} more treasury-funded sector(s) (or ~{}–{} under LF/private queue). Keep balance >= £0/wk until Recognized.",
                    extra_sectors,
                    extra_sectors * 2,
                    extra_sectors * 3
                ),
                VerdictLevel::Good,
            )
        } else {
            (
                "HOLD STEADY (Thin Surplus)",
                "Surplus is close to zero — let your private queue/investment pool build and stabilize iron/wood prices before adding another sector.".to_string(),
                VerdictLevel::Warning,
            )
        }
    } else if rank == CountryRank::GreatPower {
        if weekly_surplus > cost_per_sector * 0.5 {
            (
                "BUILD MORE SECTORS NOW",
                format!(
                    "As a Great Power, surplus of £{:.0}/wk is leaving GDP on the table. Add ~{} sector(s) (more if on Laissez-Faire) and push debt smoothly into 15–40% of credit limit.",
                    weekly_surplus,
                    extra_sectors.max(1)
                ),
                VerdictLevel::Good,
            )
        } else if weekly_surplus >= -cost_per_sector * 1.5 {
            (
                "OPTIMAL GP DEFICIT ZONE",
                "Controlled Great Power deficit spending outpaces low interest rates as long as GDP is climbing and credit bar stays under ~40%.".to_string(),
                VerdictLevel::Good,
            )
        } else {
            (
                "WATCH INTEREST & CREDIT BAR",
                "Deficit is aggressive. Make sure your Investment Pool is actively draining and pause adding sectors if interest exceeds 12–15% of revenue.".to_string(),
                VerdictLevel::Warning,
            )
        }
    } else if weekly_surplus >= cost_per_sector {
        (
            "EXPAND CONSTRUCTION",
            format!(
                "Healthy surplus! You can safely add ~{} more sector(s) without straining interest rates.",
                extra_sectors
            ),
            VerdictLevel::Good,
        )
    } else if weekly_surplus >= 0.0 {
        (
            "STEADY GROWTH",
            "Budget is balanced. Focus on lowering input prices in your main hub state so each sector gets cheaper.".to_string(),
            VerdictLevel::Good,
        )
    } else {
        (
            "TRIM DEFICIT SOON",
            "As a Major/Minor power, avoid deep red balances. Pause government queue temporarily or swap consumption taxes onto Services/Luxuries.".to_string(),
            VerdictLevel::Warning,
        )
    };

    ConstructionReport {
        total_cp,
        weekly_goods_cost,
        weekly_wages,
        total_weekly_cost,
        cost_per_cp,
        demands,
        support_buildings,
        max_sustainable_sectors,
        verdict_title,
        verdict_body,
        verdict_level,
    }
}

// ==================== 2. TAX COMPARISON & LAW ADVISOR ====================

#[derive(Debug, Clone)]
pub struct TaxYieldEntry {
    pub law: TaxationLaw,
    pub index_score: f64,
    pub note: &'static str,
}

#[derive(Debug, Clone)]
pub struct TaxReport {
    pub entries: Vec<TaxYieldEntry>,
    pub best_law: TaxationLaw,
    pub recommendation: String,
    pub consumption_targets: &'static [&'static str],
}

pub fn calc_tax_comparison(
    peasant_pct: f64,
    worker_pct: f64,
    upper_pct: f64,
    current_tax: TaxationLaw,
) -> TaxReport {
    let total = (peasant_pct + worker_pct + upper_pct).max(1.0);
    let p = peasant_pct / total;
    let w = worker_pct / total;
    let u = upper_pct / total;

    // Relative tax revenue index tailored to Vic3 mechanics (normalized roughly 0–150)
    let consumption_score = (w * 62.0 + u * 85.0 + p * 22.0) * 1.15;
    let land_score = p * 82.0 + w * 24.0 + u * 18.0;
    let per_capita_score = p * 48.0 + w * 112.0 + u * 40.0;
    let proportional_score = p * 18.0 + w * 124.0 + u * 138.0;
    let graduated_score = p * 8.0 + w * 78.0 + u * 215.0;

    let mut entries = vec![
        TaxYieldEntry {
            law: TaxationLaw::ConsumptionBased,
            index_score: consumption_score,
            note: "Zero land/income tax; requires huge spare Authority.",
        },
        TaxYieldEntry {
            law: TaxationLaw::LandBased,
            index_score: land_score,
            note: "Only decent when peasants are >65%. Leave ASAP.",
        },
        TaxYieldEntry {
            law: TaxationLaw::PerCapita,
            index_score: per_capita_score,
            note: "Strong early-mid bridge during rapid depeasanting.",
        },
        TaxYieldEntry {
            law: TaxationLaw::Proportional,
            index_score: proportional_score,
            note: "Best all-around industrial tax for mid/late game GDP.",
        },
        TaxYieldEntry {
            law: TaxationLaw::Graduated,
            index_score: graduated_score,
            note: "Peak revenue & SoL once upper-strata dividends dominate.",
        },
    ];
    entries.sort_by(|a, b| b.index_score.total_cmp(&a.index_score));

    let best_law = entries[0].law;
    let recommendation = if best_law == current_tax {
        format!(
            "Your current law ({}) is already optimal for this pop split ({:.0}% peasants / {:.0}% workers / {:.0}% upper).",
            current_tax.label(),
            p * 100.0,
            w * 100.0,
            u * 100.0
        )
    } else {
        let cur_score = entries
            .iter()
            .find(|e| e.law == current_tax)
            .map(|e| e.index_score)
            .unwrap_or(1.0)
            .max(1.0);
        let gain_pct = ((entries[0].index_score - cur_score) / cur_score) * 100.0;
        format!(
            "Switch from {} -> {} for an estimated +{:.0}% relative revenue efficiency with minimal lower-strata pain.",
            current_tax.label(),
            best_law.label(),
            gain_pct.max(0.0)
        )
    };

    TaxReport {
        entries,
        best_law,
        recommendation,
        consumption_targets: &[
            "Services (universal #1 revenue/authority ratio)",
            "Luxury Clothes & Luxury Furniture (zero poor-pop radical hit)",
            "Porcelain & Fine Art (pure upper-strata tax)",
            "Opium / Wine (high yield if demand is strong)",
        ],
    }
}

#[derive(Debug, Clone)]
pub struct LawRecommendation {
    pub category: &'static str,
    pub target_law: &'static str,
    pub score: u32,
    pub impact: &'static str,
    pub rationale: &'static str,
    pub supporters: &'static str,
    pub opposers: &'static str,
}

pub fn recommend_next_law(
    laws: &CurrentLaws,
    direction: PlayDirection,
    rank: CountryRank,
) -> Vec<LawRecommendation> {
    let mut recs = Vec::new();

    // Economic law
    match laws.economic {
        EconomicLaw::Traditionalism => recs.push(LawRecommendation {
            category: "Economic System",
            target_law: "Interventionism -> Laissez-Faire",
            score: 100,
            impact: "GAME-CHANGING",
            rationale: "Removes crippling -15% MAPI penalty and unlocks real Investment Pool compounding.",
            supporters: "Industrialists, Market Liberal Landowners (Corn Laws)",
            opposers: "Landowners, Devout",
        }),
        EconomicLaw::Agrarianism => recs.push(LawRecommendation {
            category: "Economic System",
            target_law: "Laissez-Faire",
            score: 88,
            impact: "HUGE",
            rationale: "Laissez-Faire gives +25% Capitalist investment pool, +1 Company slot, and lower loan interest.",
            supporters: "Industrialists",
            opposers: "Rural Folk, Landowners",
        }),
        EconomicLaw::Interventionism => {
            if direction == PlayDirection::EgalitarianSnowball {
                recs.push(LawRecommendation {
                    category: "Economic System",
                    target_law: "Laissez-Faire (early) -> Cooperative Ownership (late)",
                    score: 84,
                    impact: "HIGH",
                    rationale: "Build factories fast with LF first, then flip dividends to workers with Cooperative Ownership.",
                    supporters: "Industrialists early; Trade Unions late",
                    opposers: "Landowners",
                });
            } else {
                recs.push(LawRecommendation {
                    category: "Economic System",
                    target_law: "Laissez-Faire",
                    score: 90,
                    impact: "HUGE",
                    rationale: "Extra Company slot + 75% private queue allocation multiplies construction scaling.",
                    supporters: "Industrialists",
                    opposers: "Trade Unions (late), Rural Folk",
                });
            }
        }
        EconomicLaw::LaissezFaire if direction == PlayDirection::EgalitarianSnowball => {
            recs.push(LawRecommendation {
                category: "Economic System",
                target_law: "Factory Councils -> Council Republic -> Cooperative Ownership (1.15)",
                score: 92,
                impact: "GAME-CHANGING",
                rationale: "In Patch 1.15 (State & Revolution), Factory Councils is a hard prerequisite for Council Republic — engage socialist movements, then pivot to Cooperative Ownership to skyrocket SoL past 28+.",
                supporters: "Trade Unions, Vanguard/Anarchist leaders",
                opposers: "Industrialists, Landowners (Watch revolution!)",
            });
        }
        _ => {}
    }

    // Land reform
    if laws.land_reform == LandReformLaw::Serfdom {
        recs.push(LawRecommendation {
            category: "Land Reform",
            target_law: "Tenant Farmers or Homesteading",
            score: 96,
            impact: "GAME-CHANGING",
            rationale: "Serfdom locks pops into subsistence poverty and gives Landowners tyrannical clout.",
            supporters: "Intelligentsia, Rural Folk, Trade Unions",
            opposers: "Landowners (high rev risk — weaken first!)",
        });
    }

    // Trade
    if laws.trade == TradeLaw::Isolationism {
        recs.push(LawRecommendation {
            category: "Trade Policy",
            target_law: "Protectionism or Free Trade",
            score: 94,
            impact: "GAME-CHANGING",
            rationale: "Isolationism bans you from World Market inputs & exports. You can even back down to a GP Open Market demand for free!",
            supporters: "Industrialists, Petite Bourgeoisie",
            opposers: "Landowners",
        });
    } else if laws.trade == TradeLaw::Mercantilism {
        recs.push(LawRecommendation {
            category: "Trade Policy",
            target_law: if matches!(
                direction,
                PlayDirection::ColonialTradeEmpire | PlayDirection::TallUtopia
            ) {
                "Free Trade"
            } else {
                "Protectionism or Free Trade"
            },
            score: 76,
            impact: "HIGH",
            rationale: "Unlocks efficient tariff controls or maximizes 1.9 World Market Trade Center competitiveness.",
            supporters: "Industrialists",
            opposers: "Landowners",
        });
    }

    // Taxation
    match laws.taxation {
        TaxationLaw::LandBased => recs.push(LawRecommendation {
            category: "Taxation",
            target_law: "Per Capita Taxation",
            score: 91,
            impact: "HUGE",
            rationale: "Immediately scales treasury as you convert peasants into miners and factory workers.",
            supporters: "Industrialists, Armed Forces",
            opposers: "Landowners, Rural Folk",
        }),
        TaxationLaw::PerCapita => recs.push(LawRecommendation {
            category: "Taxation",
            target_law: "Proportional Taxation",
            score: 85,
            impact: "HUGE",
            rationale: "Gold-standard industrial tax capturing both wages and dividends efficiently.",
            supporters: "Trade Unions, Intelligentsia",
            opposers: "Industrialists, Landowners",
        }),
        TaxationLaw::Proportional
            if matches!(
                direction,
                PlayDirection::TallUtopia | PlayDirection::EgalitarianSnowball
            ) =>
        {
            recs.push(LawRecommendation {
                category: "Taxation",
                target_law: "Graduated Taxation",
                score: 80,
                impact: "HIGH",
                rationale: "Shifts tax burden onto wealthy dividend owners, exploding lower-strata SoL.",
                supporters: "Trade Unions",
                opposers: "Industrialists, Landowners",
            });
        }
        _ => {}
    }

    // Education
    if matches!(
        laws.education,
        EducationLaw::NoSchools | EducationLaw::ReligiousSchools
    ) {
        let boost = if !rank.is_recognized() { 10 } else { 0 };
        recs.push(LawRecommendation {
            category: "Education",
            target_law: "Public Schools",
            score: 82 + boost,
            impact: "HUGE",
            rationale: "Raises Literacy -> Innovation Cap -> faster Tech Rush + Qualifications for heavy factories.",
            supporters: "Intelligentsia, Trade Unions",
            opposers: "Devout, Landowners",
        });
    }

    // Policing
    if laws.policing == PolicingLaw::NoPolice {
        recs.push(LawRecommendation {
            category: "Policing",
            target_law: if direction == PlayDirection::MilitaryConquest {
                "Dedicated / Militarized Police"
            } else {
                "Dedicated Police Force"
            },
            score: 72,
            impact: "HIGH",
            rationale: "Slashes state Turmoil penalties during industrialization and conquest.",
            supporters: "Armed Forces, Petite Bourgeoisie",
            opposers: "Rural Folk",
        });
    }

    // Citizenship
    if matches!(
        laws.citizenship,
        CitizenshipLaw::Ethnostate | CitizenshipLaw::NationalSupremacy
    ) {
        recs.push(LawRecommendation {
            category: "Citizenship",
            target_law: "Cultural Exclusion -> Multiculturalism",
            score: 74,
            impact: "HIGH",
            rationale: "Reduces conquered turmoil and unlocks massive global migration pools.",
            supporters: "Intelligentsia, Trade Unions",
            opposers: "Petite Bourgeoisie, Landowners",
        });
    }

    recs.sort_by(|a, b| b.score.cmp(&a.score));
    recs.truncate(3);
    recs
}

// ==================== 3. ARMY & NAVY BUILDER ====================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmyDoctrine {
    Standard5050,
    EarlyLine7030,
    DefenseInfantry100,
    CavBlitz5050,
    Combined504010,
}

impl ArmyDoctrine {
    pub const ALL: [ArmyDoctrine; 5] = [
        ArmyDoctrine::Standard5050,
        ArmyDoctrine::EarlyLine7030,
        ArmyDoctrine::DefenseInfantry100,
        ArmyDoctrine::CavBlitz5050,
        ArmyDoctrine::Combined504010,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ArmyDoctrine::Standard5050 => "50/50 Standard (Inf / Art) — Shrapnel+",
            ArmyDoctrine::EarlyLine7030 => "70/30 Early Line (Inf / Mobile Art)",
            ArmyDoctrine::DefenseInfantry100 => "100% Infantry (Defense / Garrison)",
            ArmyDoctrine::CavBlitz5050 => "50/50 Cav Blitz (Inf / Cav)",
            ArmyDoctrine::Combined504010 => "50/40/10 Combined Arms",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmyTechTier {
    Line,
    Skirmish,
    Trench,
    Mechanized,
}

impl ArmyTechTier {
    pub const ALL: [ArmyTechTier; 4] = [
        ArmyTechTier::Line,
        ArmyTechTier::Skirmish,
        ArmyTechTier::Trench,
        ArmyTechTier::Mechanized,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ArmyTechTier::Line => "Tier 1: Line + Napoleon/Mobile",
            ArmyTechTier::Skirmish => "Tier 2: Skirmish + Shrapnel",
            ArmyTechTier::Trench => "Tier 3: Trench + Siege Art",
            ArmyTechTier::Mechanized => "Tier 4: Mech / Tanks + Siege",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MobilizationOptions {
    pub chocolate: bool,
    pub liquor: bool,
    pub first_aid: bool,
    pub radios: bool,
    pub forced_march: bool,
}

impl Default for MobilizationOptions {
    fn default() -> Self {
        Self {
            chocolate: true,
            liquor: true,
            first_aid: true,
            radios: false,
            forced_march: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ArmyPlan {
    pub infantry: u32,
    pub artillery: u32,
    pub cavalry: u32,
    pub attack_generals: u32,
    pub defense_generals: u32,
    pub avg_offense: f64,
    pub avg_defense: f64,
    pub kill_rate_note: &'static str,
    pub goods_demand: Vec<(&'static str, f64)>,
}

pub fn calc_army_plan(
    total_battalions: u32,
    doctrine: ArmyDoctrine,
    tier: ArmyTechTier,
    mob: MobilizationOptions,
) -> ArmyPlan {
    let total = total_battalions.max(2);
    let (infantry, artillery, cavalry) = match doctrine {
        ArmyDoctrine::Standard5050 => {
            let art = total / 2;
            (total - art, art, 0)
        }
        ArmyDoctrine::EarlyLine7030 => {
            let art = (total as f64 * 0.30).round() as u32;
            (total.saturating_sub(art), art, 0)
        }
        ArmyDoctrine::DefenseInfantry100 => (total, 0, 0),
        ArmyDoctrine::CavBlitz5050 => {
            let cav = total / 2;
            (total - cav, 0, cav)
        }
        ArmyDoctrine::Combined504010 => {
            let art = (total as f64 * 0.40).round() as u32;
            let cav = (total as f64 * 0.10).round() as u32;
            let inf = total.saturating_sub(art + cav);
            (inf, art, cav)
        }
    };

    // Base unit combat stats per tier (approximate Victoria 3 unit values)
    let (inf_off, inf_def, art_off, art_def, cav_off, cav_def) = match tier {
        ArmyTechTier::Line => (20.0, 25.0, 25.0, 15.0, 22.0, 12.0),
        ArmyTechTier::Skirmish => (25.0, 35.0, 45.0, 25.0, 30.0, 18.0),
        ArmyTechTier::Trench => (30.0, 50.0, 55.0, 30.0, 35.0, 22.0),
        ArmyTechTier::Mechanized => (60.0, 60.0, 65.0, 35.0, 55.0, 30.0),
    };

    let t = total as f64;
    let mut avg_offense =
        (infantry as f64 * inf_off + artillery as f64 * art_off + cavalry as f64 * cav_off) / t;
    let mut avg_defense =
        (infantry as f64 * inf_def + artillery as f64 * art_def + cavalry as f64 * cav_def) / t;

    // Mobilization bonuses (approx)
    if mob.chocolate {
        avg_offense += 1.5;
        avg_defense += 1.5;
    }
    if mob.liquor {
        avg_offense *= 1.05;
        avg_defense *= 1.05;
    }
    if mob.radios {
        avg_offense *= 1.15;
        avg_defense *= 1.15;
    }
    if mob.first_aid {
        avg_defense *= 1.05;
    }

    let (attack_generals, defense_generals) = match doctrine {
        ArmyDoctrine::DefenseInfantry100 => (0, 2),
        ArmyDoctrine::CavBlitz5050 => (2, 1),
        _ => (if total >= 60 { 2 } else { 1 }, 2),
    };

    let kill_rate_note = match doctrine {
        ArmyDoctrine::Standard5050 => "Highest sustained kill rate & offensive breakthrough per £ once Shrapnel unlocks.",
        ArmyDoctrine::EarlyLine7030 => "Cheap early pre-Shrapnel stack: holds line well while keeping Artillery costs manageable.",
        ArmyDoctrine::DefenseInfantry100 => "Minimal upkeep; best for holding trenches, mountains & secondary fronts.",
        ArmyDoctrine::CavBlitz5050 => "Fastest province occupation for weak/undefended fronts; avoid heavy GP trenches.",
        ArmyDoctrine::Combined504010 => "Balanced speed + punch; slightly weaker raw lethality than pure 50/50.",
    };

    let mut goods_demand = Vec::new();
    let arms_mult = match tier {
        ArmyTechTier::Line => 1.0,
        ArmyTechTier::Skirmish => 1.5,
        ArmyTechTier::Trench => 2.0,
        ArmyTechTier::Mechanized => 3.0,
    };
    goods_demand.push(("Small Arms", (infantry + cavalry) as f64 * arms_mult));
    if artillery > 0 {
        goods_demand.push(("Artillery", artillery as f64 * arms_mult));
    }
    if !matches!(tier, ArmyTechTier::Line) {
        goods_demand.push(("Ammunition", total as f64 * (arms_mult * 0.85)));
    }
    if mob.chocolate {
        goods_demand.push(("Sugar / Groceries", total as f64 * 0.5));
    }
    if mob.liquor {
        goods_demand.push(("Liquor", total as f64 * 0.5));
    }
    if mob.first_aid {
        goods_demand.push(("Opium (First Aid)", total as f64 * 0.6));
    }
    if mob.radios {
        goods_demand.push(("Radios", total as f64 * 0.5));
    }
    if mob.forced_march {
        goods_demand.push(("Extra Supplies / Grain", total as f64 * 0.8));
    }

    ArmyPlan {
        infantry,
        artillery,
        cavalry,
        attack_generals,
        defense_generals,
        avg_offense,
        avg_defense,
        kill_rate_note,
        goods_demand,
    }
}

#[derive(Debug, Clone)]
pub struct ArmyFormation {
    pub name: String,
    pub battalions: u32,
    pub doctrine: ArmyDoctrine,
    pub tier: ArmyTechTier,
    pub mob: MobilizationOptions,
}

#[derive(Debug, Clone)]
pub struct FormationReport {
    #[allow(dead_code)]
    pub name: String,
    pub plan: ArmyPlan,
    pub recommended_role: &'static str,
    pub commander_traits: &'static str,
}

#[derive(Debug, Clone)]
pub struct MultiArmySummary {
    pub formations: Vec<FormationReport>,
    pub total_battalions: u32,
    pub total_infantry: u32,
    pub total_artillery: u32,
    pub total_cavalry: u32,
    pub total_attack_generals: u32,
    pub total_defense_generals: u32,
    pub combined_goods: Vec<(&'static str, f64)>,
}

pub fn calc_multi_army_summary(formations: &[ArmyFormation]) -> MultiArmySummary {
    let mut reports = Vec::with_capacity(formations.len());
    let mut total_battalions = 0u32;
    let mut total_infantry = 0u32;
    let mut total_artillery = 0u32;
    let mut total_cavalry = 0u32;
    let mut total_attack_generals = 0u32;
    let mut total_defense_generals = 0u32;
    let mut goods_map: HashMap<&'static str, f64> = HashMap::new();

    for f in formations {
        let plan = calc_army_plan(f.battalions, f.doctrine, f.tier, f.mob);
        total_battalions += plan.infantry + plan.artillery + plan.cavalry;
        total_infantry += plan.infantry;
        total_artillery += plan.artillery;
        total_cavalry += plan.cavalry;
        total_attack_generals += plan.attack_generals;
        total_defense_generals += plan.defense_generals;
        for (g, amt) in &plan.goods_demand {
            *goods_map.entry(*g).or_insert(0.0) += *amt;
        }

        let (recommended_role, commander_traits) = match f.doctrine {
            ArmyDoctrine::Standard5050 => (
                "Primary Breakthrough & Mid-War Enforcement",
                "Offensive Planner, Expert Artillery Commander, Pillager (Attack order)",
            ),
            ArmyDoctrine::EarlyLine7030 => (
                "Early Regional Wars (Pre-Shrapnel)",
                "Balanced Infantry / Offensive Planner",
            ),
            ArmyDoctrine::DefenseInfantry100 => (
                "Frontline Pin & Exhaust Enemy War Support",
                "Stalwart Defender, Expert Defensive Planner, Mountain/Forest (Defend)",
            ),
            ArmyDoctrine::CavBlitz5050 => (
                "Colonial / Undefended Rapid Occupation",
                "Surveyor, Persistent, Aggressive (Advance)",
            ),
            ArmyDoctrine::Combined504010 => (
                "Versatile Field Corps",
                "Offensive Planner + Stalwart Defender mix",
            ),
        };

        reports.push(FormationReport {
            name: f.name.clone(),
            plan,
            recommended_role,
            commander_traits,
        });
    }

    let mut combined_goods: Vec<(&'static str, f64)> = goods_map.into_iter().collect();
    combined_goods.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));

    MultiArmySummary {
        formations: reports,
        total_battalions,
        total_infantry,
        total_artillery,
        total_cavalry,
        total_attack_generals,
        total_defense_generals,
        combined_goods,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavyDoctrine {
    BalancedScreen,
    TorpedoPack,
    Expeditionary,
}

impl NavyDoctrine {
    pub const ALL: [NavyDoctrine; 3] = [
        NavyDoctrine::BalancedScreen,
        NavyDoctrine::TorpedoPack,
        NavyDoctrine::Expeditionary,
    ];

    pub fn label(self) -> &'static str {
        match self {
            NavyDoctrine::BalancedScreen => "Balanced Battlefleet (25/25/35/15)",
            NavyDoctrine::TorpedoPack => "Torpedo / Sub Wolfpack (10/20/55/15)",
            NavyDoctrine::Expeditionary => "Overseas Invasion & Supply (20/20/30/30)",
        }
    }
}

#[derive(Debug, Clone)]
pub struct NavyPlan {
    pub capital_ships: u32,
    pub cruisers: u32,
    pub torpedo_escorts: u32,
    pub supply_ships: u32,
    pub max_invasion_battalions: u32,
    pub recommendation: &'static str,
}

pub fn calc_navy_plan(total_ships: u32, doctrine: NavyDoctrine) -> NavyPlan {
    let total = total_ships.max(4);
    let (cap_r, cru_r, torp_r) = match doctrine {
        NavyDoctrine::BalancedScreen => (0.25_f64, 0.25_f64, 0.35_f64),
        NavyDoctrine::TorpedoPack => (0.10_f64, 0.20_f64, 0.55_f64),
        NavyDoctrine::Expeditionary => (0.20_f64, 0.20_f64, 0.30_f64),
    };
    let capital_ships = (total as f64 * cap_r).round() as u32;
    let cruisers = (total as f64 * cru_r).round() as u32;
    let torpedo_escorts = (total as f64 * torp_r).round() as u32;
    let supply_ships = total.saturating_sub(capital_ships + cruisers + torpedo_escorts);
    let combat_hull_count = total.saturating_sub(supply_ships);

    let recommendation = match doctrine {
        NavyDoctrine::BalancedScreen => {
            "Post-1.13 META all-rounder: heavy Capitals anchor fire, Cruisers scout, Torpedo Craft screen & punish. Assign ONE high-rank admiral per fleet and toggle 1.15 Auto-Replace ON."
        }
        NavyDoctrine::TorpedoPack => {
            "Cost-effective Wolfpack: spams Destroyers/Torpedo Boats/Subs to shred unscreened Capital blobs and choke World Market trade routes. Watch for 1.15 Cold System sea freezes!"
        }
        NavyDoctrine::Expeditionary => {
            "Built for global naval projection & landings: extra Supply Ships prevent overseas attrition. Pair with owned ports/coaling stations near target theaters."
        }
    };

    NavyPlan {
        capital_ships,
        cruisers,
        torpedo_escorts,
        supply_ships,
        max_invasion_battalions: combat_hull_count.max(supply_ships * 2).min(total),
        recommendation,
    }
}

// ==================== 4. INFAMY & DIPLOMACY PLANNER ====================

#[derive(Debug, Clone)]
pub struct InfamyReport {
    pub projected_infamy: f64,
    pub tier_label: &'static str,
    pub annual_decay: f64,
    pub years_below_25: f64,
    pub years_to_zero: f64,
    pub warning_title: &'static str,
    pub warning_body: String,
    pub level: VerdictLevel,
}

pub fn calc_infamy_plan(
    current_infamy: f64,
    influence_bonus_pct: f64,
    planned_infamy_added: f64,
) -> InfamyReport {
    let projected_infamy = (current_infamy + planned_infamy_added).max(0.0);
    let annual_decay = 5.0 * (1.0 + influence_bonus_pct.clamp(-25.0, 25.0) / 100.0);
    let years_below_25 = if projected_infamy > 25.0 {
        (projected_infamy - 25.0) / annual_decay
    } else {
        0.0
    };
    let years_to_zero = projected_infamy / annual_decay;

    let (tier_label, warning_title, warning_body, level) = if projected_infamy < 25.0 {
        (
            "Reputable (0–24)",
            "CLEAN DIPLOMATIC STANDING",
            "Zero infamy penalty. Ideal window for Power Bloc recruitment, Trade Treaties, and peaceful annexations.".to_string(),
            VerdictLevel::Good,
        )
    } else if projected_infamy < 50.0 {
        (
            "Infamous (25–49)",
            "MODERATE EXPANSION ZONE",
            "Mild relation hit — safe for regional expansion. Watch out for rivals backing strong targets.".to_string(),
            VerdictLevel::Good,
        )
    } else if projected_infamy < 100.0 {
        (
            "Notorious (50–99)",
            "HIGH INTERVENTION RISK",
            "Great Powers will intervene much more aggressively. Use Liberate Country (0 Infamy) or Transfer Subject instead of raw conquests.".to_string(),
            VerdictLevel::Warning,
        )
    } else {
        (
            "Pariah (100+)",
            "COALITION ALERT: CUT DOWN TO SIZE!",
            "Every Great Power can declare Cut Down to Size immediately! Only cross 100 once your 50/50 army + navy defeat global coalitions simultaneously.".to_string(),
            VerdictLevel::Danger,
        )
    };

    InfamyReport {
        projected_infamy,
        tier_label,
        annual_decay,
        years_below_25,
        years_to_zero,
        warning_title,
        warning_body,
        level,
    }
}

// ==================== 5. STATE & MAPI HUB EVALUATOR ====================

#[derive(Debug, Clone, Copy, Default)]
pub struct StateTraits {
    pub has_iron: bool,
    pub has_coal: bool,
    pub has_copper: bool,
    pub has_wood: bool,
    pub has_sulfur: bool,
    pub has_lead: bool,
    pub has_oil: bool,
    pub has_rubber: bool,
    pub has_river_mapi: bool,
    pub has_harbor: bool,
    pub has_large_pop: bool,
    pub has_gold: bool,
}

#[derive(Debug, Clone)]
pub struct StateHubReport {
    pub construction_score: u32,
    pub heavy_industry_score: u32,
    pub consumer_trade_score: u32,
    pub best_role: &'static str,
    pub build_stack: Vec<&'static str>,
}

pub fn evaluate_state_hub(t: StateTraits) -> StateHubReport {
    let mut construction = 0u32;
    let mut heavy = 0u32;
    let mut consumer = 0u32;

    if t.has_iron {
        construction += 35;
        heavy += 28;
    }
    if t.has_coal {
        construction += 28;
        heavy += 32;
    }
    if t.has_copper {
        heavy += 22;
        construction += 10;
    }
    if t.has_wood {
        construction += 18;
        consumer += 14;
    }
    if t.has_sulfur {
        heavy += 20;
        construction += 5;
    }
    if t.has_lead {
        construction += 8;
        heavy += 12;
        consumer += 12;
    }
    if t.has_oil {
        heavy += 25;
        consumer += 10;
    }
    if t.has_rubber {
        consumer += 18;
        heavy += 12;
    }
    if t.has_river_mapi {
        construction += 12;
        heavy += 10;
        consumer += 12;
    }
    if t.has_harbor {
        consumer += 28;
        heavy += 6;
    }
    if t.has_large_pop {
        construction += 10;
        heavy += 10;
        consumer += 28;
    }
    if t.has_gold {
        consumer += 10;
    }

    let construction_score = construction.min(100);
    let heavy_industry_score = heavy.min(100);
    let consumer_trade_score = consumer.min(100);

    let best_role = if construction_score >= heavy_industry_score
        && construction_score >= consumer_trade_score
        && construction_score >= 50
    {
        "Premier Construction & MAPI Hub"
    } else if heavy_industry_score >= consumer_trade_score && heavy_industry_score >= 50 {
        "Heavy Industry / Steel & Military Hub"
    } else if consumer_trade_score >= 45 {
        "Consumer Goods, University & Trade Center Hub"
    } else {
        "Secondary / Raw Resource Extraction State"
    };

    let mut build_stack = Vec::new();
    if t.has_gold {
        build_stack.push("Max out Gold Mines immediately (free minting!)");
    }
    if t.has_copper {
        build_stack.push("Copper Mines (demand spikes massively with Electricity, Power Plants & Radios in 1.15!)");
    }
    if t.has_iron && t.has_coal {
        build_stack.push("Stack Construction Sectors + Iron/Coal Mines + Tooling Workshops");
        build_stack.push("Steel Mills + Motor Industries (add Railways early for infra)");
    } else if t.has_iron {
        build_stack.push("Iron Mines + Tooling Workshops (import Coal locally via market)");
    }
    if t.has_wood {
        build_stack.push("Logging Camps (200 CP — fastest early depeasanting!)");
    }
    if t.has_sulfur {
        build_stack.push("Chemical Plants (Explosives/Fertilizer) & Paper Mills");
    }
    if t.has_lead {
        build_stack.push("Glassworks (feeds Steel-Frame Construction & high-value consumer demand)");
    }
    if t.has_oil {
        build_stack.push("Reserve for Pumpjacks / Oil Rigs + Power Plants late game");
    }
    if t.has_rubber {
        build_stack.push("Rubber Plantations -> Automobile / Radio / Electrics synergy");
    }
    if t.has_harbor {
        build_stack.push("Trade Centers + Ports + Shipyards (boost World Market Trade Advantage)");
    }
    if t.has_large_pop {
        build_stack.push("Textiles, Furniture & Universities (economy of scale throughput)");
    }
    if t.has_river_mapi {
        build_stack.push("Apply Road Maintenance + Encourage Manufacturing Decrees here!");
    }
    if build_stack.is_empty() {
        build_stack.push("Keep light: basic agriculture/plantations or reserve for trade imports.");
    }

    StateHubReport {
        construction_score,
        heavy_industry_score,
        consumer_trade_score,
        best_role,
        build_stack,
    }
}

// ==================== 6. TECH RUSH ADVISOR ====================

#[derive(Debug, Clone)]
pub struct TechRecommendation {
    pub tech: &'static TechEntry,
    pub score: u32,
    pub reason: String,
    pub prereqs_met: bool,
}

#[derive(Debug, Clone)]
pub struct TechAdvice {
    pub top_pick: Option<TechRecommendation>,
    pub runner_ups: Vec<TechRecommendation>,
    pub researched_count: usize,
    pub total_count: usize,
}

fn era_order(era: GameEra) -> u8 {
    match era {
        GameEra::Early1836 => 0,
        GameEra::Mid1855 => 1,
        GameEra::Late1885 => 2,
        GameEra::Endgame1910 => 3,
    }
}

pub fn recommend_next_techs(
    researched: &HashSet<String>,
    direction: PlayDirection,
    rank: CountryRank,
    era: GameEra,
) -> TechAdvice {
    let all = tech_entries();
    let total_count = all.len();
    let researched_count = all.iter().filter(|t| researched.contains(t.id)).count();
    let cur_era_idx = era_order(era);

    let mut candidates = Vec::new();
    for tech in all {
        if researched.contains(tech.id) {
            continue;
        }
        let missing_prereqs: Vec<&str> = tech
            .prereqs
            .iter()
            .copied()
            .filter(|p| !researched.contains(*p))
            .collect();
        let prereqs_met = missing_prereqs.is_empty();

        let mut score = tech.base_priority;
        let mut reasons = Vec::new();

        if tech.directions.contains(&direction) {
            score += 30;
            reasons.push(format!("strong match for {}", direction.short_label()));
        }

        let tech_era_idx = era_order(tech.era);
        if tech_era_idx <= cur_era_idx {
            score += 20;
            if tech_era_idx < cur_era_idx {
                score += 8;
                reasons.push("foundational catch-up tech".to_string());
            } else {
                reasons.push("key timing for your current era".to_string());
            }
        } else {
            let gap = (tech_era_idx - cur_era_idx) as u32;
            score = score.saturating_sub(gap * 16);
        }

        if !rank.is_recognized()
            && matches!(
                tech.id,
                "line_infantry" | "empiricism" | "stock_exchange" | "dialectics" | "skirmish_infantry"
            )
        {
            score += 22;
            reasons.push("priority for unrecognized modernization & recognition".to_string());
        }

        if !prereqs_met {
            score = score.saturating_sub(65);
            let names: Vec<&str> = missing_prereqs
                .iter()
                .map(|id| tech_by_id(id).map(|e| e.name).unwrap_or(id))
                .collect();
            reasons.push(format!("requires {} first", names.join(", ")));
        }

        let reason = if reasons.is_empty() {
            tech.why_meta_115.to_string()
        } else {
            let joined = reasons.join(" · ");
            format!("Recommended: {}.", joined)
        };

        candidates.push(TechRecommendation {
            tech,
            score,
            reason,
            prereqs_met,
        });
    }

    candidates.sort_by(|a, b| {
        b.prereqs_met
            .cmp(&a.prereqs_met)
            .then_with(|| b.score.cmp(&a.score))
            .then_with(|| a.tech.tier_num.cmp(&b.tech.tier_num))
    });

    let mut iter = candidates.into_iter();
    let top_pick = iter.next();
    let runner_ups = iter.take(3).collect();

    TechAdvice {
        top_pick,
        runner_ups,
        researched_count,
        total_count,
    }
}

// ==================== 7. "WHAT SHOULD I BUILD NEXT?" MARKET HELPER ====================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MarketGood {
    Iron,
    Coal,
    Wood,
    Tools,
    Steel,
    Glass,
    Explosives,
    Fabric,
    Paper,
    Transportation,
    Electricity,
    Copper,
    Oil,
    Rubber,
    Grain,
    MunitionsArms,
}

impl MarketGood {
    pub const ALL: [MarketGood; 16] = [
        MarketGood::Iron,
        MarketGood::Coal,
        MarketGood::Wood,
        MarketGood::Tools,
        MarketGood::Steel,
        MarketGood::Glass,
        MarketGood::Explosives,
        MarketGood::Fabric,
        MarketGood::Paper,
        MarketGood::Transportation,
        MarketGood::Electricity,
        MarketGood::Copper,
        MarketGood::Oil,
        MarketGood::Rubber,
        MarketGood::Grain,
        MarketGood::MunitionsArms,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MarketGood::Iron => "Iron",
            MarketGood::Coal => "Coal",
            MarketGood::Wood => "Wood",
            MarketGood::Tools => "Tools",
            MarketGood::Steel => "Steel",
            MarketGood::Glass => "Glass",
            MarketGood::Explosives => "Explosives",
            MarketGood::Fabric => "Fabric",
            MarketGood::Paper => "Paper",
            MarketGood::Transportation => "Transportation",
            MarketGood::Electricity => "Electricity",
            MarketGood::Copper => "Copper (1.15)",
            MarketGood::Oil => "Oil",
            MarketGood::Rubber => "Rubber",
            MarketGood::Grain => "Grain / Food",
            MarketGood::MunitionsArms => "Arms & Munitions",
        }
    }

    pub fn group(self) -> &'static str {
        match self {
            MarketGood::Iron
            | MarketGood::Coal
            | MarketGood::Wood
            | MarketGood::Tools
            | MarketGood::Steel
            | MarketGood::Glass
            | MarketGood::Explosives
            | MarketGood::Fabric => "Construction Loop",
            MarketGood::Paper | MarketGood::Transportation | MarketGood::Electricity => {
                "Local / Infra"
            }
            MarketGood::Copper | MarketGood::Oil | MarketGood::Rubber => "Strategic (1.15)",
            MarketGood::Grain | MarketGood::MunitionsArms => "Pops & Military",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PricePressure {
    Normal,
    Expensive,
    Shortage,
}

impl PricePressure {
    pub fn label(self) -> &'static str {
        match self {
            PricePressure::Normal => "Normal",
            PricePressure::Expensive => "+25%+",
            PricePressure::Shortage => "Shortage!",
        }
    }
}

#[derive(Debug, Clone)]
pub struct BuildAction {
    pub good: MarketGood,
    pub pressure: PricePressure,
    pub priority_rank: u32,
    pub urgency: &'static str,
    pub action_title: &'static str,
    pub detail: String,
    pub sourcing: &'static str,
}

pub fn advise_build_order(
    pressures: &[(MarketGood, PricePressure)],
    rank: CountryRank,
    era: GameEra,
) -> Vec<BuildAction> {
    let mut scored: Vec<(u32, BuildAction)> = Vec::new();

    for &(good, pressure) in pressures {
        if pressure == PricePressure::Normal {
            continue;
        }
        let base_urgency = if pressure == PricePressure::Shortage {
            100
        } else {
            40
        };
        let (weight, title, sourcing, mut detail): (u32, &'static str, &'static str, String) =
            match good {
                MarketGood::Electricity => (
                    95,
                    "Build Power Plants in Deficit States",
                    "Build Locally (Non-Tradable)",
                    "Electricity cannot be imported! Check every state with Arc-Welded or electric PMs and build Power Plants locally (watch 1.15 Copper input!).".to_string(),
                ),
                MarketGood::Transportation => (
                    92,
                    "Build Railways in Low-Infra Hubs",
                    "Build Locally (Non-Tradable)",
                    "Transportation is state-local. Add Railways in high-construction MAPI hubs immediately before Market Access falls below 100%.".to_string(),
                ),
                MarketGood::Iron => (
                    88,
                    "Expand Iron Mines in Construction Hub",
                    "Build in MAPI Hub",
                    "Iron drives the entire early/mid construction loop. Stack Iron Mines inside your main Construction state with Atmospheric/Condensing Engine PMs.".to_string(),
                ),
                MarketGood::Tools => (
                    86,
                    "Build Tooling Workshops",
                    "Build in MAPI Hub",
                    "Expensive Tools quietly tax EVERY mine, logging camp, and construction sector. Push Tools down to -10% to -25%.".to_string(),
                ),
                MarketGood::Steel => (
                    85,
                    "Expand Steel Mills (Bessemer/Open Hearth)",
                    "Build in MAPI Hub",
                    "Steel bottlenecks mid/late construction, Engines, and Railways. Co-locate next to Coal + Iron and consider a Heavy/Steel Company.".to_string(),
                ),
                MarketGood::Coal => (
                    82,
                    "Expand Coal Mines",
                    "Build in MAPI Hub",
                    "Coal powers Iron/Steel PMs, Railways, and Power Plants. If lacking domestic Coal, sign World Market Trade Treaties or grab Silesia/Korea/Borneo/Ruhr-tier states.".to_string(),
                ),
                MarketGood::Wood => (
                    76,
                    "Spam Logging Camps (Fast Depeasanting!)",
                    "Build in MAPI Hub",
                    "Logging Camps cost only 200 CP and instantly drop construction & paper costs while converting peasants twice as fast as factories.".to_string(),
                ),
                MarketGood::Glass => (
                    70,
                    "Build Glassworks (Lead + Dye/Porcelain)",
                    "Build in MAPI Hub",
                    "Major Steel-Frame & Arc-Welded input. Upgrade to Leaded/Automatic Glassworks once Lead is cheap.".to_string(),
                ),
                MarketGood::Explosives => (
                    69,
                    "Build Chemical Plants (Sulfur)",
                    "Build in MAPI Hub",
                    "Needed for Steel-Frame/Arc-Welded Construction and Nitroglycerin/Dynamite mines. Secure Sulfur (Sicily, Kyushu, Peru) or import via treaties.".to_string(),
                ),
                MarketGood::Copper => (
                    if matches!(era, GameEra::Late1885 | GameEra::Endgame1910) {
                        87
                    } else {
                        62
                    },
                    "Expand Copper Mines / Secure Copper Colonies",
                    "Build or Import (World Market)",
                    "Patch 1.15 strategic resource! Demand explodes with Electricity, Power Plants, and Radios. Top regions: SW England, USA, Chile, Peru, Australia, Katanga, Northern Rhodesia.".to_string(),
                ),
                MarketGood::Oil => (
                    if matches!(era, GameEra::Late1885 | GameEra::Endgame1910) {
                        89
                    } else {
                        55
                    },
                    "Build Oil Rigs or Acquire Foreign Oil",
                    "Build or Import (World Market)",
                    "Do NOT flip every PM to Oil at once! Expand Baku, Texas, California, Khuzestan, Iraq, or Borneo, or use Investment Rights abroad.".to_string(),
                ),
                MarketGood::Rubber => (
                    74,
                    "Expand Rubber Plantations / Import",
                    "Build or Import (World Market)",
                    "Critical for late-game Radios, Automobiles, and Electrics. Colonize Congo/Niger Delta or take Indochina/Amazonas early.".to_string(),
                ),
                MarketGood::MunitionsArms => (
                    84,
                    "Stabilize Arms, Artillery & Munitions Now",
                    "Build in MAPI Hub",
                    "Shortages crush army Offense/Defense by up to -75%! Keep domestic military factories profitable (subsidize in war if needed) before mobilizing.".to_string(),
                ),
                MarketGood::Paper => (
                    64,
                    "Build Paper Mills (Sulfur PM)",
                    "Build in MAPI Hub",
                    "Paper feeds Universities and Gov. Administrations. Keep Paper cheap inside your Capital University hub.".to_string(),
                ),
                MarketGood::Fabric => (
                    58,
                    "Expand Cotton Plantations / Livestock Ranches",
                    "Build or Import (World Market)",
                    "Cheap Fabric keeps early Construction and Clothes affordable — easy to cover with World Market imports if land is tight.".to_string(),
                ),
                MarketGood::Grain => (
                    60,
                    "Import Food or Build Grain Farms",
                    "Build or Import (World Market)",
                    "Expensive Grain hurts lower-strata SoL and raises radicals. Prefer World Market imports early so you don't strengthen Landowners with farms!".to_string(),
                ),
            };

        if good == MarketGood::Paper && !rank.is_recognized() {
            detail.push_str(" (Unrecognized warning: do NOT spam Gov. Admins for tax capacity — only keep bureaucracy >= 0!)");
        }

        let total_score = base_urgency + weight;
        let urgency = if pressure == PricePressure::Shortage {
            "URGENT SHORTAGE"
        } else if weight >= 80 {
            "HIGH PRIORITY"
        } else {
            "QUEUE SOON"
        };

        scored.push((
            total_score,
            BuildAction {
                good,
                pressure,
                priority_rank: 0,
                urgency,
                action_title: title,
                detail,
                sourcing,
            },
        ));
    }

    scored.sort_by(|a, b| b.0.cmp(&a.0));
    scored
        .into_iter()
        .enumerate()
        .map(|(i, (_, mut act))| {
            act.priority_rank = (i + 1) as u32;
            act
        })
        .collect()
}

// ==================== UNIT TESTS ====================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{archetypes, country_by_id, meta_guides, playable_countries};

    #[test]
    fn test_data_integrity() {
        assert_eq!(playable_countries().len(), 24);
        assert_eq!(archetypes().len(), 4);
        assert!(meta_guides().len() >= 30);
        for dir in PlayDirection::ALL {
            let p = direction_profile(dir);
            assert!(!p.tagline.is_empty());
            assert!(!p.target_laws.is_empty());
            assert!(!p.early_milestones.is_empty());
        }
    }

    #[test]
    fn test_roadmap_generation() {
        let pru = country_by_id("prussia").expect("prussia exists");
        let steps = generate_roadmap(pru, PlayDirection::UnificationRush);
        assert!(steps.len() >= 12);
        assert!(steps.iter().any(|s| s.phase == RoadmapPhase::DayZero));
        assert!(steps.iter().any(|s| s.phase == RoadmapPhase::EarlyGame));
        assert!(steps.iter().any(|s| s.phase == RoadmapPhase::MidGame));
        assert!(steps.iter().any(|s| s.phase == RoadmapPhase::LateGame));
    }

    #[test]
    fn test_construction_loop_math() {
        let mods = ConstructionPriceMods::default();
        let rep = calc_construction_loop(
            ConstructionPM::IronFrame,
            10,
            25_000.0,
            CountryRank::GreatPower,
            mods,
        );
        assert!((rep.total_cp - 50.0).abs() < f64::EPSILON);
        // 10 * (40*20 + 20*20 + 50*40 + 10*40) = 10 * (800 + 400 + 2000 + 400) = 36000
        assert!((rep.weekly_goods_cost - 36_000.0).abs() < f64::EPSILON);
        assert!((rep.weekly_wages - 6_500.0).abs() < f64::EPSILON);
        assert!((rep.total_weekly_cost - 42_500.0).abs() < f64::EPSILON);
        assert!(rep.max_sustainable_sectors >= 15);
    }

    #[test]
    fn test_unrecognized_deficit_danger() {
        let rep = calc_construction_loop(
            ConstructionPM::Wooden,
            5,
            -5_000.0,
            CountryRank::UnrecognizedMajor,
            ConstructionPriceMods::default(),
        );
        assert_eq!(rep.verdict_level, VerdictLevel::Danger);
    }

    #[test]
    fn test_tax_comparison_shifts_with_pops() {
        let agrarian = calc_tax_comparison(80.0, 15.0, 5.0, TaxationLaw::ConsumptionBased);
        assert_eq!(agrarian.best_law, TaxationLaw::LandBased);

        let industrial = calc_tax_comparison(5.0, 60.0, 35.0, TaxationLaw::LandBased);
        assert!(matches!(
            industrial.best_law,
            TaxationLaw::Proportional | TaxationLaw::Graduated
        ));
    }

    #[test]
    fn test_law_advisor_prioritizes_traditionalism_escape() {
        let qing = country_by_id("great_qing").expect("qing exists");
        let recs = recommend_next_law(&qing.starting_laws, PlayDirection::RapidModernization, qing.rank);
        assert_eq!(recs.len(), 3);
        assert_eq!(recs[0].category, "Economic System");
    }

    #[test]
    fn test_army_and_navy_plans() {
        let army = calc_army_plan(
            100,
            ArmyDoctrine::Standard5050,
            ArmyTechTier::Skirmish,
            MobilizationOptions::default(),
        );
        assert_eq!(army.infantry, 50);
        assert_eq!(army.artillery, 50);
        assert_eq!(army.cavalry, 0);
        assert!(army.avg_offense > 35.0);

        let navy = calc_navy_plan(100, NavyDoctrine::BalancedScreen);
        assert_eq!(navy.capital_ships, 25);
        assert_eq!(navy.cruisers, 25);
        assert_eq!(navy.torpedo_escorts, 35);
        assert_eq!(navy.supply_ships, 15);
        assert!(navy.max_invasion_battalions >= 80);
    }

    #[test]
    fn test_infamy_decay_and_coalition() {
        let rep = calc_infamy_plan(80.0, 25.0, 30.0);
        assert_eq!(rep.level, VerdictLevel::Danger);
        assert!((rep.annual_decay - 6.25).abs() < 1e-6);
        assert!((rep.projected_infamy - 110.0).abs() < 1e-6);
        assert!((rep.years_below_25 - 13.6).abs() < 1e-2);
    }

    #[test]
    fn test_state_hub_evaluator() {
        let silesia = StateTraits {
            has_iron: true,
            has_coal: true,
            has_copper: true,
            has_wood: true,
            has_river_mapi: true,
            has_large_pop: true,
            ..Default::default()
        };
        let rep = evaluate_state_hub(silesia);
        assert!(rep.construction_score >= 95);
        assert_eq!(rep.best_role, "Premier Construction & MAPI Hub");
        assert!(rep.build_stack.iter().any(|s| s.contains("Copper")));
    }

    #[test]
    fn test_tech_database_and_prereqs_valid() {
        let all = tech_entries();
        assert_eq!(all.len(), 28);
        for t in all {
            for p in t.prereqs {
                assert!(
                    tech_by_id(p).is_some(),
                    "Missing prereq '{}' referenced by '{}'",
                    p,
                    t.id
                );
            }
        }
    }

    #[test]
    fn test_tech_advisor_respects_prereqs_and_advances() {
        let mut researched = HashSet::new();
        let first = recommend_next_techs(
            &researched,
            PlayDirection::IndustrialHegemon,
            CountryRank::GreatPower,
            GameEra::Early1836,
        );
        let top1 = first.top_pick.expect("has top pick");
        assert!(top1.prereqs_met);
        assert_eq!(first.researched_count, 0);
        assert_eq!(first.total_count, 28);

        // Steel-Frame should not be suggested before Bessemer Process & Railways
        researched.insert(top1.tech.id.to_string());
        let second = recommend_next_techs(
            &researched,
            PlayDirection::IndustrialHegemon,
            CountryRank::GreatPower,
            GameEra::Mid1855,
        );
        let top2 = second.top_pick.expect("has second pick");
        assert_ne!(top2.tech.id, top1.tech.id);
        assert_ne!(top2.tech.id, "steel_frame_buildings");
        assert!(top2.prereqs_met);
        assert_eq!(second.researched_count, 1);

        // Unrecognized modernization boosts empiricism / stock exchange / line infantry
        let unrec = recommend_next_techs(
            &HashSet::new(),
            PlayDirection::RapidModernization,
            CountryRank::UnrecognizedMajor,
            GameEra::Early1836,
        );
        let u_top = unrec.top_pick.expect("has unrec top pick");
        assert!(matches!(
            u_top.tech.id,
            "stock_exchange" | "empiricism" | "line_infantry" | "atmospheric_engine"
        ));

        // Unification Rush scores nationalism ahead of unrelated colonial tech
        let uni = recommend_next_techs(
            &HashSet::new(),
            PlayDirection::UnificationRush,
            CountryRank::GreatPower,
            GameEra::Early1836,
        );
        let uni_all: Vec<_> = uni
            .top_pick
            .into_iter()
            .chain(uni.runner_ups)
            .map(|r| r.tech.id)
            .collect();
        assert!(uni_all.contains(&"nationalism") || uni_all.contains(&"stock_exchange"));
    }

    #[test]
    fn test_all_country_starting_techs_valid() {
        for c in playable_countries().iter().chain(archetypes().iter()) {
            for tid in c.starting_techs {
                assert!(
                    tech_by_id(tid).is_some(),
                    "Country '{}' references unknown starting tech '{}'",
                    c.id,
                    tid
                );
            }
        }
    }

    #[test]
    fn test_super_company_guides_present() {
        let count = meta_guides()
            .iter()
            .filter(|e| e.tags.contains(&"super-company"))
            .count();
        assert_eq!(count, 4);
    }

    #[test]
    fn test_multi_army_summary_aggregates_totals() {
        let formations = vec![
            ArmyFormation {
                name: "Main".to_string(),
                battalions: 60,
                doctrine: ArmyDoctrine::Standard5050,
                tier: ArmyTechTier::Skirmish,
                mob: MobilizationOptions::default(),
            },
            ArmyFormation {
                name: "Wall".to_string(),
                battalions: 40,
                doctrine: ArmyDoctrine::DefenseInfantry100,
                tier: ArmyTechTier::Skirmish,
                mob: MobilizationOptions::default(),
            },
            ArmyFormation {
                name: "Raid".to_string(),
                battalions: 20,
                doctrine: ArmyDoctrine::CavBlitz5050,
                tier: ArmyTechTier::Line,
                mob: MobilizationOptions::default(),
            },
        ];
        let summary = calc_multi_army_summary(&formations);
        assert_eq!(summary.total_battalions, 120);
        assert_eq!(summary.total_infantry, 30 + 40 + 10);
        assert_eq!(summary.total_artillery, 30);
        assert_eq!(summary.total_cavalry, 10);
        assert!(!summary.combined_goods.is_empty());
    }

    #[test]
    fn test_multi_army_combined_goods_deterministic_tie_breaking() {
        let formations = vec![ArmyFormation {
            name: "Main Stack".to_string(),
            battalions: 60,
            doctrine: ArmyDoctrine::Standard5050,
            tier: ArmyTechTier::Trench,
            mob: MobilizationOptions {
                chocolate: true,
                liquor: true,
                first_aid: false,
                radios: true,
                forced_march: false,
            },
        }];

        let expected = calc_multi_army_summary(&formations).combined_goods;
        // Verify tied goods are sorted alphabetically: Artillery before Small Arms,
        // and Liquor -> Radios -> Sugar / Groceries.
        let names: Vec<&str> = expected.iter().map(|(g, _)| *g).collect();
        assert_eq!(
            names,
            vec![
                "Ammunition",
                "Artillery",
                "Small Arms",
                "Liquor",
                "Radios",
                "Sugar / Groceries",
            ]
        );

        for _ in 0..50 {
            let summary = calc_multi_army_summary(&formations);
            assert_eq!(summary.combined_goods, expected);
        }
    }

    #[test]
    fn test_market_helper_prioritizes_shortages_and_local_goods() {
        let input = vec![
            (MarketGood::Fabric, PricePressure::Expensive),
            (MarketGood::Iron, PricePressure::Expensive),
            (MarketGood::Electricity, PricePressure::Shortage),
            (MarketGood::Copper, PricePressure::Shortage),
        ];
        let actions = advise_build_order(&input, CountryRank::GreatPower, GameEra::Late1885);
        assert_eq!(actions.len(), 4);
        assert_eq!(actions[0].good, MarketGood::Electricity);
        assert_eq!(actions[0].sourcing, "Build Locally (Non-Tradable)");
        assert_eq!(actions[1].good, MarketGood::Copper);
        assert_eq!(actions[1].pressure, PricePressure::Shortage);
    }
}
