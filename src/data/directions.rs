use crate::models::{DirectionProfile, PlayDirection};

pub fn direction_profile(direction: PlayDirection) -> &'static DirectionProfile {
    DIRECTIONS
        .iter()
        .find(|d| d.direction == direction)
        .expect("Every PlayDirection variant has a profile")
}

static DIRECTIONS: &[DirectionProfile] = &[
    DirectionProfile {
        direction: PlayDirection::IndustrialHegemon,
        tagline: "Turn every peasant into a factory worker and dominate global GDP.",
        philosophy: "Exponential construction snowballing. Keep construction goods dirt cheap in concentrated MAPI hubs, switch to Laissez-Faire as soon as possible, and run controlled deficit spending (recognized nations only) while depeasanting your entire population.",
        target_laws: &[
            "Laissez-Faire (massive Investment Pool + free company slot)",
            "Free Trade or Protectionism (Free Trade for massive World Market volume)",
            "Proportional Taxation (peak industrial tax efficiency)",
            "Public Schools + Regulatory Bodies / Protected Speech",
            "Multiculturalism or Cultural Exclusion (max workforce + migration)",
        ],
        preferred_bloc: "Trade League",
        bloc_principles: &[
            "Construction III (S-tier: huge efficiency & building speed)",
            "Transport III (cheap infra & railways globally)",
            "External Trade III / Market Unification III",
            "Creative Legislature III (force Laissez-Faire & reforms fast)",
        ],
        priority_techs: &[
            "Stock Exchange -> Atmospheric Engine -> Railways",
            "Water-Tube Boiler -> Nitroglycerin -> Bessemer Process",
            "Steel-Frame Buildings -> Mutual Funds -> Pumpjacks",
            "Arc-Welding -> Conveyors -> Radio / Telephone",
        ],
        early_milestones: &[
            "Stack Iron-Frame Construction Sectors in 1–2 Coal+Iron states.",
            "Enact Laissez-Faire & drop Land-Based Taxation.",
            "Build Universities to stay ahead on Production tech tree.",
        ],
        mid_milestones: &[
            "Transition to Steel-Frame Construction & Publicly Traded/Mutual Funds.",
            "Unlock 3–5 Companies aligned with Steel, Tools, Oil, and Motors.",
            "Enact Proportional Taxation once wages dominate GDP.",
        ],
        late_milestones: &[
            "Switch to Arc-Welded Buildings & Electrical Generation (scale Copper mines first!).",
            "Run labor-saving PMs everywhere once peasant pool hits 0%.",
            "Secure global Oil, Rubber & Copper via Trade Treaties, Subjects, or Conquest.",
        ],
        recommended_companies: &[
            "Steel & Ironworks Co. (core construction loop)",
            "Tooling / Engine Conglomerate",
            "Oil Syndicate (late-game bottleneck solver)",
            "Railway / Transport Company",
        ],
    },
    DirectionProfile {
        direction: PlayDirection::MilitaryConquest,
        tagline: "Out-tech, out-supply, and paint the map with 50/50 Infantry/Artillery stacks.",
        philosophy: "In Victoria 3, economy IS warfare. Build a rock-solid industrial base supplying cheap Small Arms, Artillery, and Munitions, then leverage superior military tech and disciplined infamy management to dismantle Great Powers and annex prime resource states.",
        target_laws: &[
            "Laissez-Faire or Interventionism (fund massive war economy)",
            "Professional Army (highest quality & training rate)",
            "Militarized or Dedicated Police (crush conquered-state turmoil!)",
            "Proportional Taxation (war-chest scaling)",
            "Cultural Exclusion / Multiculturalism (assimilate & hire pops)",
        ],
        preferred_bloc: "Sovereign Empire",
        bloc_principles: &[
            "Military Industry III / Offensive Coordination III",
            "Construction III (rebuild & integrate conquests)",
            "Subjugation III (cheap puppet/dominion upkeep)",
            "Internal Trade III (supply lines immune to blockades)",
        ],
        priority_techs: &[
            "Line Infantry -> Napoleon Warfare -> Shrapnel Artillery",
            "Skirmish Infantry -> General Staff -> Breach-Loading Artillery",
            "Trench Infantry -> Siege Artillery -> War Propaganda",
            "Stormtroopers / Tanks -> Aircraft Carriers -> Radio",
        ],
        early_milestones: &[
            "Standardize main field armies to 50% Infantry / 50% Artillery.",
            "Create 100% Infantry defense armies to pin secondary fronts cheaply.",
            "Grab Gold states (Transvaal/Oranje/Borneo) early for war chest.",
        ],
        mid_milestones: &[
            "Split generals cleanly into Attack-trait vs Defense-trait armies on shared fronts.",
            "Build domestic Munitions, Artillery, and Small Arms hubs inside core states.",
            "Stay below 100 Infamy until you can defeat any GP coalition simultaneously.",
        ],
        late_milestones: &[
            "Enable full Mobilization Options (Chocolate, Liquor, Forced March, Radios, First Aid).",
            "Maintain screened 4-class fleets (Capitals/Cruisers/Torpedo Craft/Supply) + single high-rank admirals.",
            "Use 1.15 Mid-War Goal Enforcement to lock down territory before stalemate, and watch Cold System sea freezes.",
        ],
        recommended_companies: &[
            "Arms & Artillery Foundry (Krupp / Putilov / Schneider)",
            "Steel & Munitions Conglomerate",
            "Shipping & Oil Company for naval supply lines",
        ],
    },
    DirectionProfile {
        direction: PlayDirection::TallUtopia,
        tagline: "Maximize Standard of Living, literacy, and GDP per capita with clean borders.",
        philosophy: "Keep infamy near zero, hyper-optimize MAPI in 1–4 elite states, import raw inputs from the World Market while exporting luxury finished goods, and skyrocket SoL past 25 via Multiculturalism, Public Healthcare, and low taxes.",
        target_laws: &[
            "Laissez-Faire early -> Cooperative Ownership / Command late (for peak SoL)",
            "Free Trade (cheap food/raw inputs + peak luxury exports)",
            "Graduated Taxation (shift burden off lower strata!)",
            "Public Schools + Public Health Insurance + Workers' Protections",
            "Multiculturalism + Total Separation (maximum migration)",
        ],
        preferred_bloc: "Trade League",
        bloc_principles: &[
            "Freedom of Movement III (insane mass migration magnet)",
            "Construction III",
            "Food Standardization III (+SoL boost across entire bloc!)",
            "Education / Research III",
        ],
        priority_techs: &[
            "Stock Exchange -> Pharmaceuticals -> Railways",
            "Mutual Funds -> Steel-Frame -> Human Rights",
            "Labor Movement -> Social Security -> Antibiotics",
            "Arc-Welding -> Radio -> Automobile / Electrical Capacitors",
        ],
        early_milestones: &[
            "Pass Public Schools & Healthcare laws ASAP.",
            "Focus on high-margin Clothes, Furniture, Glass, and Porcelain.",
            "Keep basic food (Grain/Fish/Meat) cheap via World Market imports.",
        ],
        mid_milestones: &[
            "Transition to Graduated Taxation once middle/upper strata wealth balloons.",
            "Enable labor-saving PMs early so wages jump drastically per pop.",
            "Attract mass migrations with High SoL + Freedom of Movement + Multiculturalism.",
        ],
        late_milestones: &[
            "Drop tax rate to Very Low / Low to supercharge consumer SoL.",
            "Consider Cooperative Ownership if aiming for 28–32+ average SoL.",
            "Export Prestige Luxury Goods via specialized companies.",
        ],
        recommended_companies: &[
            "Prestige Textiles / Luxury Furniture Company",
            "Food / Grocery Processing Company (lowers staple costs!)",
            "Precision Tools & Electrics",
        ],
    },
    DirectionProfile {
        direction: PlayDirection::ColonialTradeEmpire,
        tagline: "Corner global Rubber, Oil, Opium, Coffee & Silk and rule the World Market.",
        philosophy: "In Victoria 3 1.9+, Trade Centers, Treaties, and Prestige Goods print astronomical wealth. Build a massive navy, secure high-value tropical colonies, sign favorable Trade Treaties, and turn your capital into the World Market's clearinghouse.",
        target_laws: &[
            "Free Trade (maximum Trade Center competitiveness & volume)",
            "Laissez-Faire (extra Company slot + Investment Pool)",
            "Colonial Exploitation (maximize plantation/resource throughput)",
            "Proportional Taxation",
            "Merchant Guilds / Free Trade aligned IGs",
        ],
        preferred_bloc: "Trade League",
        bloc_principles: &[
            "External Trade III (S-tier trade advantage & prestige)",
            "Market Unification III",
            "Construction III",
            "Colonial Offices III (faster colonization speed)",
        ],
        priority_techs: &[
            "Quinine -> Railways -> Stock Exchange",
            "Malaria Prevention -> Ironclads -> Rubber Mastication",
            "Pumpjacks -> Dreadnoughts -> Oil Turbine",
            "Radio -> Telephone -> Commercial Agriculture",
        ],
        early_milestones: &[
            "Grab Borneo, Niger Delta, Zanzibar, or Indochina before rivals lock them.",
            "Rush Quinine so African & Pacific colonization starts ahead of AI.",
            "Stack Trade Centers in high-harbor states and export surplus industrial goods.",
        ],
        mid_milestones: &[
            "Rush Malaria Prevention to claim Central Africa's rubber & Congo basin.",
            "Use Treaties & Trade Privileges to secure guaranteed buyers for your Prestige Goods.",
            "Grow Navy to protect sea nodes and prevent wartime trade-route raiding.",
        ],
        late_milestones: &[
            "Corner global Oil, Rubber, and Luxury Tea/Coffee/Opium supply.",
            "Run huge Trade Center hubs feeding high-tier consumer factories at home.",
            "Use economic leverage to pull resource-rich minors into your Trade League.",
        ],
        recommended_companies: &[
            "Prestige Plantation Co. (Coffee / Tea / Opium / Silk)",
            "Rubber Syndicate",
            "Global Oil Giant (Shell / Standard / Branobel)",
            "Shipping & Merchant Marine Co.",
        ],
    },
    DirectionProfile {
        direction: PlayDirection::RapidModernization,
        tagline: "Break Traditionalism, crush debt risk, and achieve Great Power Recognition.",
        philosophy: "Unrecognized nations play by completely different rules: debt interest rates will bankrupt you. Stay cash-positive, exploit Open Market demands peacefully, weaponize Corn Laws/Agitators to break Landowners, and punch one weak GP for Recognition.",
        target_laws: &[
            "Escape Traditionalism -> Interventionism or Laissez-Faire",
            "Escape Serfdom -> Tenant Farmers or Homesteading",
            "Escape Isolationism -> Protectionism or Free Trade",
            "Escape Land-Based Tax -> Per Capita -> Proportional",
            "Enact Public Schools (critical to erase tech deficit!)",
        ],
        preferred_bloc: "Join a GP Trade League early -> Sovereign Empire / Trade League post-recognition",
        bloc_principles: &[
            "Construction III",
            "Creative Legislature III (accelerate law reforms)",
            "Education / Research III",
            "Internal Trade III",
        ],
        priority_techs: &[
            "Stock Exchange -> Atmospheric Engine -> Line Infantry",
            "Empiricism -> Dialectics (University throughput!) -> Railways",
            "Skirmish Infantry -> Shrapnel Artillery (Recognition war toolkit!)",
            "Water-Tube Boiler -> Bessemer Process -> Mutual Funds",
        ],
        early_milestones: &[
            "NEVER deficit spend while unrecognized — keep weekly balance slightly green.",
            "Build Universities as soon as paper/wood budget allows to close tech gap.",
            "Do NOT fight Great Powers early over Open Market — backing down frees you from Isolationism!",
        ],
        mid_milestones: &[
            "Wait until you reach Line/Skirmish Infantry + Artillery parity.",
            "Pick ONE isolated or distracted GP (e.g. Ottomans/Russia/Portugal) and force Recognition + War Reps.",
            "Immediately expand construction using lower recognized interest rates once Recognized!",
        ],
        late_milestones: &[
            "Transition cleanly into standard Industrial Hegemon or Military Conquest loop.",
            "Form regional union (India / Arabia / pan-East Asian empire) if applicable.",
            "Build full Steel-Frame & Arc-Welded industrial core.",
        ],
        recommended_companies: &[
            "Basic Mining & Ironworks (de-bottleneck early construction)",
            "Export Cash Crop (Opium / Silk / Tea) for trade gold",
            "Steel & Arms Co. (for Recognition war)",
        ],
    },
    DirectionProfile {
        direction: PlayDirection::DiplomaticHegemon,
        tagline: "Build a sprawling Power Bloc and subject swarm with minimal infamy.",
        philosophy: "Subjects generate tribute, resources, and loyal troops without forcing you to pay integration bureaucracy or suffer conquered turmoil. Combine Investment Rights, Bankrolling, Trade Treaties, and Sovereign Empire/Trade League leverage to peacefully absorb half the world.",
        target_laws: &[
            "Interventionism or Laissez-Faire (invest in foreign economies for Leverage!)",
            "Free Trade (boosts Trade Advantage & Power Bloc pull)",
            "Proportional Taxation",
            "Cultural Exclusion / Multiculturalism",
            "Dedicated Police",
        ],
        preferred_bloc: "Sovereign Empire (or Trade League for peaceful GDP pull)",
        bloc_principles: &[
            "Subjugation III / Vassalization III (massive tribute & liberty control)",
            "External Trade III / Leverage generation",
            "Construction III",
            "Market Unification III",
        ],
        priority_techs: &[
            "Stock Exchange -> Railways -> Mutual Funds",
            "Pan-nationalism -> Civilizing Mission (more Influence!)",
            "Multilateral Alliances -> Steel-Frame -> Electrical Generation",
            "Radio -> Mass Propaganda",
        ],
        early_milestones: &[
            "Found or optimize your Power Bloc on Day 1.",
            "Sign Foreign Investment Rights + Trade Treaties with target minors to spike Leverage.",
            "Keep Influence positive and bankroll key strategic partners into joining your bloc.",
        ],
        mid_milestones: &[
            "Build resource extraction (Oil, Rubber, Opium, Gold) directly inside subjects via Foreign Investment.",
            "Reduce autonomy gradually once Liberty Desire drops below 25.",
            "Keep infamy low (<25) so diplomatic acceptance penalties never stall bloc growth.",
        ],
        late_milestones: &[
            "Rotate high-value puppets toward Dominion/Annexation only when strategically optimal.",
            "Maintain global dominance using 50+ subject armies and free tribute cash.",
            "Push Power Bloc Mandate levels to III across all 4 slots.",
        ],
        recommended_companies: &[
            "Foreign-Investment Mining & Oil Company",
            "Railway & Transport Conglomerate",
            "Consumer Export Monopoly",
        ],
    },
    DirectionProfile {
        direction: PlayDirection::UnificationRush,
        tagline: "Race Nationalism & Pan-nationalism to form your super-nation in record time.",
        philosophy: "Formables like Super Germany, Italy, Scandinavia, Arabia, or India multiply your GDP and military ceiling instantaneously for virtually zero infamy. Balance diplomatic relations, key leadership wars, and early industrial build-up around your exact unification trigger.",
        target_laws: &[
            "Interventionism or Laissez-Faire (stay ahead economically of rivals)",
            "Per Capita -> Proportional Taxation",
            "Public Schools (accelerate Society tech rush to Pan-nationalism!)",
            "Professional Army (win the critical Leadership war decisively)",
            "Cultural Exclusion",
        ],
        preferred_bloc: "Trade League (Zollverein-style magnetic pull of same-culture minors)",
        bloc_principles: &[
            "Creative Legislature III",
            "Construction III",
            "Market Unification III",
            "Defensive / Military Cooperation III",
        ],
        priority_techs: &[
            "Nationalism -> Stock Exchange -> Atmospheric Engine",
            "Pan-nationalism (absolute rush priority!)",
            "Shrapnel Artillery -> Skirmish Infantry (win Leadership war cleanly)",
            "Railways -> Steel-Frame -> Bessemer Process",
        ],
        early_milestones: &[
            "Immediately max relations + sign Trade/Bankroll deals with all same-culture minors.",
            "Concentrate early Construction in your single best Coal+Iron hub.",
            "Build Universities to shave years off Nationalism & Pan-nationalism.",
        ],
        mid_milestones: &[
            "Trigger Leadership War early (before rivals ally Great Powers); take ONLY Leadership, avoid unnecessary infamy.",
            "If going Super Germany, improve relations with defeated rival immediately post-war!",
            "Press Form Nation once all required states are under your flag or supporting you.",
        ],
        late_milestones: &[
            "Consolidate newly annexed state PMs & connect rail infrastructure across the union.",
            "Rebalance Construction Sectors across your new god-tier resource hubs.",
            "Pivot to Industrial Hegemon or Military Conquest for endgame supremacy.",
        ],
        recommended_companies: &[
            "Flagship Steel / Arms Co. (Krupp / Skoda / Fiat)",
            "Coal & Iron Mining Syndicate",
            "Railway Transport Co.",
        ],
    },
    DirectionProfile {
        direction: PlayDirection::EgalitarianSnowball,
        tagline: "Use Factory Councils to unlock Council Republic, empower Trade Unions, and skyrocket SoL.",
        philosophy: "Build a massive capitalist industrial base first using Laissez-Faire to rapidly expand construction and depeasant everyone, then pivot through the 1.15 *State & Revolution* path: enact **Factory Councils** (often via insurrectionary socialist movement pressure!) to unlock **Council Republic + Cooperative Ownership + Graduated Tax**.",
        target_laws: &[
            "Phase 1: Laissez-Faire (build factories fast & grow Trade Unions!)",
            "Phase 2 (1.15): Factory Councils prerequisite -> Council Republic",
            "Phase 3: Cooperative Ownership + Graduated Taxation + Public Health/Schools",
            "Multiculturalism + Women's Suffrage (max workforce + female commanders!)",
            "Compulsory Primary School + Old Age Pensions",
        ],
        preferred_bloc: "Ideological Union (or Trade League for raw materials)",
        bloc_principles: &[
            "Creative Legislature III (force progressive reforms smoothly)",
            "Food Standardization III",
            "Construction III",
            "Education / Health III",
        ],
        priority_techs: &[
            "Stock Exchange -> Atmospheric Engine -> Railways",
            "Egalitarianism -> Labor Movement -> Socialism",
            "Mutual Funds -> Steel-Frame -> Human Rights",
            "Political Agitation -> Feminism -> Arc-Welding",
        ],
        early_milestones: &[
            "Use Laissez-Faire initially — DO NOT rush early Command Economy before building factories!",
            "Build massive Urban/Heavy Industry hubs to grow Machinists & Laborers (Trade Union clout).",
            "Enact Public Schools & Universal Suffrage as soon as viable.",
        ],
        mid_milestones: &[
            "Bolster Trade Unions and Intelligentsia once industrial workforce hits critical mass.",
            "Pass Labor Movement -> Human Rights -> Graduated Taxation.",
            "Build strong domestic consumer supply (Grain, Clothes, Furniture, Services).",
        ],
        late_milestones: &[
            "In 1.15, Factory Councils is required for Council Republic — engage socialist movements carefully instead of expecting a trivial peaceful vote.",
            "Expect Trade Unions to autonomously push laws and purge hostile leaders once Factory Councils are active (and you can export it via Regime Change!).",
            "Drop tax rates after switching to Cooperative Ownership to supercharge consumer SoL past 28+.",
        ],
        recommended_companies: &[
            "Food & Grocery Conglomerate (cheap staples for all)",
            "Textiles & Furniture Co.",
            "Steel & Electrics Co.",
        ],
    },
];
