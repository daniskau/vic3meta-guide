use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameEra {
    Early1836,
    Mid1855,
    Late1885,
    Endgame1910,
}

impl GameEra {
    pub const ALL: [GameEra; 4] = [
        GameEra::Early1836,
        GameEra::Mid1855,
        GameEra::Late1885,
        GameEra::Endgame1910,
    ];

    pub fn short_label(self) -> &'static str {
        match self {
            GameEra::Early1836 => "1836",
            GameEra::Mid1855 => "1855",
            GameEra::Late1885 => "1885",
            GameEra::Endgame1910 => "1910",
        }
    }

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            GameEra::Early1836 => "Early (1836–1854)",
            GameEra::Mid1855 => "Mid (1855–1884)",
            GameEra::Late1885 => "Late (1885–1909)",
            GameEra::Endgame1910 => "Endgame (1910–1936)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CountryRank {
    GreatPower,
    MajorPower,
    MinorPower,
    UnrecognizedMajor,
    UnrecognizedMinor,
    Subject,
}

impl CountryRank {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            CountryRank::GreatPower => "Great Power",
            CountryRank::MajorPower => "Major Power",
            CountryRank::MinorPower => "Minor Power",
            CountryRank::UnrecognizedMajor => "Unrecognized Major",
            CountryRank::UnrecognizedMinor => "Unrecognized Minor",
            CountryRank::Subject => "Subject",
        }
    }

    pub fn is_recognized(self) -> bool {
        matches!(
            self,
            CountryRank::GreatPower | CountryRank::MajorPower | CountryRank::MinorPower
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlayDirection {
    IndustrialHegemon,
    MilitaryConquest,
    TallUtopia,
    ColonialTradeEmpire,
    RapidModernization,
    DiplomaticHegemon,
    UnificationRush,
    EgalitarianSnowball,
}

impl PlayDirection {
    pub const ALL: [PlayDirection; 8] = [
        PlayDirection::IndustrialHegemon,
        PlayDirection::MilitaryConquest,
        PlayDirection::TallUtopia,
        PlayDirection::ColonialTradeEmpire,
        PlayDirection::RapidModernization,
        PlayDirection::DiplomaticHegemon,
        PlayDirection::UnificationRush,
        PlayDirection::EgalitarianSnowball,
    ];

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            PlayDirection::IndustrialHegemon => "Hyper-Industrial GDP Maxing",
            PlayDirection::MilitaryConquest => "Map Painting & World Domination",
            PlayDirection::TallUtopia => "Playing Tall & Max SoL",
            PlayDirection::ColonialTradeEmpire => "Colonial & World Market Monopoly",
            PlayDirection::RapidModernization => "Unrecognized Modernization",
            PlayDirection::DiplomaticHegemon => "Subject Swarm & Power Bloc",
            PlayDirection::UnificationRush => "Fast Unification / Formable Rush",
            PlayDirection::EgalitarianSnowball => "Trade Union & Cooperative Snowball",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            PlayDirection::IndustrialHegemon => "Industrial GDP",
            PlayDirection::MilitaryConquest => "World Conquest",
            PlayDirection::TallUtopia => "Tall Utopia",
            PlayDirection::ColonialTradeEmpire => "Colonial Trade",
            PlayDirection::RapidModernization => "Modernization",
            PlayDirection::DiplomaticHegemon => "Subject Swarm",
            PlayDirection::UnificationRush => "Unification",
            PlayDirection::EgalitarianSnowball => "Co-op Snowball",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EconomicLaw {
    Traditionalism,
    Agrarianism,
    Interventionism,
    LaissezFaire,
    CommandEconomy,
    CooperativeOwnership,
}

impl EconomicLaw {
    pub const ALL: [EconomicLaw; 6] = [
        EconomicLaw::Traditionalism,
        EconomicLaw::Agrarianism,
        EconomicLaw::Interventionism,
        EconomicLaw::LaissezFaire,
        EconomicLaw::CommandEconomy,
        EconomicLaw::CooperativeOwnership,
    ];

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            EconomicLaw::Traditionalism => "Traditionalism",
            EconomicLaw::Agrarianism => "Agrarianism",
            EconomicLaw::Interventionism => "Interventionism",
            EconomicLaw::LaissezFaire => "Laissez-Faire",
            EconomicLaw::CommandEconomy => "Command Economy",
            EconomicLaw::CooperativeOwnership => "Cooperative Ownership",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TradeLaw {
    Isolationism,
    Mercantilism,
    Protectionism,
    FreeTrade,
}

impl TradeLaw {
    pub const ALL: [TradeLaw; 4] = [
        TradeLaw::Isolationism,
        TradeLaw::Mercantilism,
        TradeLaw::Protectionism,
        TradeLaw::FreeTrade,
    ];

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            TradeLaw::Isolationism => "Isolationism",
            TradeLaw::Mercantilism => "Mercantilism",
            TradeLaw::Protectionism => "Protectionism",
            TradeLaw::FreeTrade => "Free Trade",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TaxationLaw {
    ConsumptionBased,
    LandBased,
    PerCapita,
    Proportional,
    Graduated,
}

impl TaxationLaw {
    pub const ALL: [TaxationLaw; 5] = [
        TaxationLaw::ConsumptionBased,
        TaxationLaw::LandBased,
        TaxationLaw::PerCapita,
        TaxationLaw::Proportional,
        TaxationLaw::Graduated,
    ];

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            TaxationLaw::ConsumptionBased => "Consumption-Based",
            TaxationLaw::LandBased => "Land-Based",
            TaxationLaw::PerCapita => "Per Capita",
            TaxationLaw::Proportional => "Proportional",
            TaxationLaw::Graduated => "Graduated",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LandReformLaw {
    Serfdom,
    TenantFarmers,
    CommercializedAgriculture,
    Homesteading,
    CollectivizedAgriculture,
}

impl LandReformLaw {
    pub const ALL: [LandReformLaw; 5] = [
        LandReformLaw::Serfdom,
        LandReformLaw::TenantFarmers,
        LandReformLaw::CommercializedAgriculture,
        LandReformLaw::Homesteading,
        LandReformLaw::CollectivizedAgriculture,
    ];

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            LandReformLaw::Serfdom => "Serfdom",
            LandReformLaw::TenantFarmers => "Tenant Farmers",
            LandReformLaw::CommercializedAgriculture => "Commercialized Agriculture",
            LandReformLaw::Homesteading => "Homesteading",
            LandReformLaw::CollectivizedAgriculture => "Collectivized Agriculture",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CitizenshipLaw {
    Ethnostate,
    NationalSupremacy,
    RacialSegregation,
    CulturalExclusion,
    Multiculturalism,
}

impl CitizenshipLaw {
    pub const ALL: [CitizenshipLaw; 5] = [
        CitizenshipLaw::Ethnostate,
        CitizenshipLaw::NationalSupremacy,
        CitizenshipLaw::RacialSegregation,
        CitizenshipLaw::CulturalExclusion,
        CitizenshipLaw::Multiculturalism,
    ];

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            CitizenshipLaw::Ethnostate => "Ethnostate",
            CitizenshipLaw::NationalSupremacy => "National Supremacy",
            CitizenshipLaw::RacialSegregation => "Racial Segregation",
            CitizenshipLaw::CulturalExclusion => "Cultural Exclusion",
            CitizenshipLaw::Multiculturalism => "Multiculturalism",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EducationLaw {
    NoSchools,
    ReligiousSchools,
    PrivateSchools,
    PublicSchools,
}

impl EducationLaw {
    pub const ALL: [EducationLaw; 4] = [
        EducationLaw::NoSchools,
        EducationLaw::ReligiousSchools,
        EducationLaw::PrivateSchools,
        EducationLaw::PublicSchools,
    ];

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            EducationLaw::NoSchools => "No Schools",
            EducationLaw::ReligiousSchools => "Religious Schools",
            EducationLaw::PrivateSchools => "Private Schools",
            EducationLaw::PublicSchools => "Public Schools",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PolicingLaw {
    NoPolice,
    LocalPolice,
    DedicatedPolice,
    MilitarizedPolice,
}

impl PolicingLaw {
    pub const ALL: [PolicingLaw; 4] = [
        PolicingLaw::NoPolice,
        PolicingLaw::LocalPolice,
        PolicingLaw::DedicatedPolice,
        PolicingLaw::MilitarizedPolice,
    ];

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            PolicingLaw::NoPolice => "No Police",
            PolicingLaw::LocalPolice => "Local Police Force",
            PolicingLaw::DedicatedPolice => "Dedicated Police Force",
            PolicingLaw::MilitarizedPolice => "Militarized Police Force",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurrentLaws {
    pub economic: EconomicLaw,
    pub trade: TradeLaw,
    pub taxation: TaxationLaw,
    pub land_reform: LandReformLaw,
    pub citizenship: CitizenshipLaw,
    pub education: EducationLaw,
    pub policing: PolicingLaw,
}

impl Default for CurrentLaws {
    fn default() -> Self {
        Self {
            economic: EconomicLaw::Interventionism,
            trade: TradeLaw::Protectionism,
            taxation: TaxationLaw::PerCapita,
            land_reform: LandReformLaw::TenantFarmers,
            citizenship: CitizenshipLaw::CulturalExclusion,
            education: EducationLaw::ReligiousSchools,
            policing: PolicingLaw::LocalPolice,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CountryProfile {
    #[allow(dead_code)]
    pub id: &'static str,
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub region: &'static str,
    pub rank: CountryRank,
    pub tier: &'static str,
    #[allow(dead_code)]
    pub is_archetype: bool,
    pub summary: &'static str,
    pub starting_laws: CurrentLaws,
    pub starting_techs: &'static [&'static str],
    pub key_states: &'static [&'static str],
    pub bottlenecks: &'static [&'static str],
    pub day_one_moves: &'static [&'static str],
    pub early_expansion: &'static [&'static str],
    pub signature_mechanics: &'static [&'static str],
    pub recommended_bloc: &'static str,
    pub recommended_companies: &'static [&'static str],
    pub best_directions: &'static [PlayDirection],
}

#[derive(Debug, Clone)]
pub struct DirectionProfile {
    pub direction: PlayDirection,
    pub tagline: &'static str,
    pub philosophy: &'static str,
    pub target_laws: &'static [&'static str],
    pub preferred_bloc: &'static str,
    pub bloc_principles: &'static [&'static str],
    pub priority_techs: &'static [&'static str],
    pub early_milestones: &'static [&'static str],
    pub mid_milestones: &'static [&'static str],
    pub late_milestones: &'static [&'static str],
    pub recommended_companies: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MetaCategory {
    EconomyConstruction,
    LawsPolitics,
    TechRush,
    CompaniesWorldMarket,
    PowerBlocsDiplomacy,
    MilitaryWarfare,
    CountryOpeners,
}

impl MetaCategory {
    pub const ALL: [MetaCategory; 7] = [
        MetaCategory::EconomyConstruction,
        MetaCategory::LawsPolitics,
        MetaCategory::TechRush,
        MetaCategory::CompaniesWorldMarket,
        MetaCategory::PowerBlocsDiplomacy,
        MetaCategory::MilitaryWarfare,
        MetaCategory::CountryOpeners,
    ];

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            MetaCategory::EconomyConstruction => "Economy & Construction",
            MetaCategory::LawsPolitics => "Laws & Politics",
            MetaCategory::TechRush => "Tech Rush",
            MetaCategory::CompaniesWorldMarket => "Companies & World Market",
            MetaCategory::PowerBlocsDiplomacy => "Power Blocs & Diplomacy",
            MetaCategory::MilitaryWarfare => "Military & Naval",
            MetaCategory::CountryOpeners => "Country Openers",
        }
    }
}

#[derive(Debug, Clone)]
pub struct MetaGuideEntry {
    #[allow(dead_code)]
    pub id: &'static str,
    pub title: &'static str,
    pub category: MetaCategory,
    pub tier: &'static str,
    pub era: GameEra,
    pub summary: &'static str,
    pub bullets: &'static [&'static str],
    pub key_numbers: &'static str,
    pub common_mistakes: &'static str,
    pub tags: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RoadmapPhase {
    DayZero,
    EarlyGame,
    MidGame,
    LateGame,
}

impl RoadmapPhase {
    pub const ALL: [RoadmapPhase; 4] = [
        RoadmapPhase::DayZero,
        RoadmapPhase::EarlyGame,
        RoadmapPhase::MidGame,
        RoadmapPhase::LateGame,
    ];

    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            RoadmapPhase::DayZero => "Day 0 Setup",
            RoadmapPhase::EarlyGame => "Early Game (1836–1854)",
            RoadmapPhase::MidGame => "Mid Game (1855–1884)",
            RoadmapPhase::LateGame => "Late Game (1885–1936)",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            RoadmapPhase::DayZero => "Day 0",
            RoadmapPhase::EarlyGame => "Early",
            RoadmapPhase::MidGame => "Mid",
            RoadmapPhase::LateGame => "Late",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepPriority {
    Critical,
    High,
    Recommended,
}

impl StepPriority {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            StepPriority::Critical => "CRITICAL",
            StepPriority::High => "HIGH",
            StepPriority::Recommended => "META",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RoadmapStep {
    pub id: String,
    pub phase: RoadmapPhase,
    pub category: &'static str,
    pub title: String,
    pub detail: String,
    pub priority: StepPriority,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TechTree {
    Production,
    Society,
    Military,
}

impl TechTree {
    pub const ALL: [TechTree; 3] = [TechTree::Production, TechTree::Society, TechTree::Military];

    pub fn label(self) -> &'static str {
        match self {
            TechTree::Production => "Production",
            TechTree::Society => "Society",
            TechTree::Military => "Military",
        }
    }
}

#[derive(Debug, Clone)]
pub struct TechEntry {
    pub id: &'static str,
    pub name: &'static str,
    pub tree: TechTree,
    pub tier_num: u8,
    pub era: GameEra,
    pub prereqs: &'static [&'static str],
    pub summary: &'static str,
    pub why_meta_115: &'static str,
    pub directions: &'static [PlayDirection],
    pub base_priority: u32,
}

fn default_ui_zoom() -> f32 {
    1.0_f32
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedCampaign {
    pub key: String,
    pub display_name: String,
    pub country_id: String,
    pub custom_country_name: String,
    pub custom_archetype_id: String,
    pub direction: PlayDirection,
    pub era: GameEra,
    pub completed_steps: HashSet<String>,
    pub researched_techs: HashSet<String>,
    pub current_laws: CurrentLaws,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CampaignState {
    pub active_country_id: String,
    pub custom_country_name: String,
    pub custom_archetype_id: String,
    pub direction: PlayDirection,
    pub era: GameEra,
    pub completed_steps: HashSet<String>,
    pub current_laws: CurrentLaws,
    pub notes: String,
    pub always_on_top: bool,
    pub recent_campaigns: Vec<(String, PlayDirection)>,
    #[serde(default = "default_ui_zoom")]
    pub ui_zoom: f32,
    #[serde(default)]
    pub researched_techs: HashSet<String>,
    #[serde(default)]
    pub active_campaign_key: String,
    #[serde(default)]
    pub saved_campaigns: HashMap<String, SavedCampaign>,
}

impl Default for CampaignState {
    fn default() -> Self {
        Self {
            active_country_id: "prussia".to_string(),
            custom_country_name: String::new(),
            custom_archetype_id: "custom_euro_minor".to_string(),
            direction: PlayDirection::UnificationRush,
            era: GameEra::Early1836,
            completed_steps: HashSet::new(),
            current_laws: CurrentLaws::default(),
            notes: String::new(),
            always_on_top: false,
            recent_campaigns: Vec::new(),
            ui_zoom: default_ui_zoom(),
            researched_techs: HashSet::new(),
            active_campaign_key: String::new(),
            saved_campaigns: HashMap::new(),
        }
    }
}
