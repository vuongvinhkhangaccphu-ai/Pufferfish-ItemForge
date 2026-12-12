use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

/// Represents either a fixed numeric stat or an MMOItems numeric formula/range.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum NumericStat {
    Fixed(f64),
    Formula {
        base: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        scale: Option<f64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spread: Option<f64>,
        #[serde(
            rename = "max-spread",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        max_spread: Option<f64>,
    },
}

impl NumericStat {
    pub fn effective_value(&self) -> f64 {
        match self {
            NumericStat::Fixed(v) => *v,
            NumericStat::Formula { base, .. } => *base,
        }
    }

    pub fn format_display(&self) -> String {
        match self {
            NumericStat::Fixed(v) => format_num(*v),
            NumericStat::Formula {
                base,
                spread,
                max_spread,
                ..
            } => {
                if let Some(sp) = spread.filter(|s| *s > 0.0) {
                    let cap = max_spread.unwrap_or(sp * 2.0).min(sp * 2.0);
                    let lo = (base * (1.0 - cap)).max(0.0);
                    let hi = base * (1.0 + cap);
                    format!("{}-{}", format_num(lo), format_num(hi))
                } else {
                    format_num(*base)
                }
            }
        }
    }
}

pub fn format_num(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{}", v.round() as i64)
    } else {
        let s = format!("{:.2}", v);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ItemAbility {
    pub id: String,
    pub skill_type: String,
    pub mode: String,
    #[serde(default)]
    pub modifiers: IndexMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct UpgradeConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workbench: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CraftingRecipe {
    pub shaped: bool,
    /// 9 slots (3x3 grid) in "MATERIAL" or "MMOITEM:TYPE:ID" format; empty string for air.
    pub grid: Vec<String>,
    pub output_amount: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemDocument {
    pub id: String,
    pub item_type: String,
    pub source_file: String,
    pub material: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set: Option<String>,
    #[serde(default)]
    pub lore: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_model_data: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dye_color: Option<String>,
    #[serde(default)]
    pub unbreakable: bool,
    #[serde(default)]
    pub hide_flags: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required_level: Option<i32>,
    #[serde(default)]
    pub required_class: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub soulbound_level: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gem_color: Option<String>,
    #[serde(default)]
    pub gem_sockets: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upgrade: Option<UpgradeConfig>,
    #[serde(default)]
    pub numeric_stats: IndexMap<String, NumericStat>,
    #[serde(default)]
    pub elements: IndexMap<String, IndexMap<String, f64>>,
    #[serde(default)]
    pub enchants: IndexMap<String, i32>,
    #[serde(default)]
    pub perm_effects: IndexMap<String, i32>,
    #[serde(default)]
    pub abilities: Vec<ItemAbility>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crafting: Option<CraftingRecipe>,
    /// Preserves unknown / custom stats for safe round-trip YAML serialization.
    #[serde(default)]
    pub extra_stats: IndexMap<String, serde_json::Value>,
    /// Raw YAML text for this item's block (computed when reading/rendering).
    #[serde(default)]
    pub raw_yaml: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemTier {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub prefix: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemSet {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub lore_tag: Vec<String>,
    #[serde(default)]
    pub bonuses: IndexMap<String, IndexMap<String, f64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpgradeTemplate {
    pub id: String,
    #[serde(default)]
    pub modifiers: IndexMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomStatDef {
    pub id: String,
    pub key: String,
    pub name: String,
    pub stat_type: String,
    #[serde(default)]
    pub lore_format: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MythicLibSkill {
    pub id: String,
    pub file_name: String,
    pub name: String,
    pub mythicmobs_skill_id: String,
    #[serde(default)]
    pub modifiers: Vec<String>,
    #[serde(default)]
    pub lore: Vec<String>,
    #[serde(default)]
    pub raw_yaml: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MythicMobsSkill {
    pub id: String,
    pub file_name: String,
    #[serde(default)]
    pub cooldown: Option<String>,
    #[serde(default)]
    pub conditions: Vec<String>,
    #[serde(default)]
    pub target_conditions: Vec<String>,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub raw_yaml: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillBundleInput {
    /// Wrapper ID in MythicLib (e.g. "SOLAR_CLEAVE" -> file solar-cleave.yml)
    pub skill_id: String,
    pub display_name: String,
    /// Skill key in MythicMobs (e.g. "SolarCleave")
    pub mythicmobs_skill_id: String,
    #[serde(default)]
    pub cooldown_expr: Option<String>,
    pub modifiers: Vec<String>,
    #[serde(default)]
    pub lore: Vec<String>,
    pub mechanics: Vec<String>,
    #[serde(default)]
    pub conditions: Vec<String>,
    #[serde(default)]
    pub attach_to_item: Option<AttachItemTarget>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachItemTarget {
    pub item_type: String,
    pub item_id: String,
    pub mode: String,
    #[serde(default)]
    pub modifier_values: IndexMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillBundleResult {
    pub mythicmobs_file: String,
    pub mythiclib_file: String,
    pub attached_item_file: Option<String>,
    pub mythiclib_skill: MythicLibSkill,
    pub mythicmobs_skill: MythicMobsSkill,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum IssueSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationIssue {
    pub severity: IssueSeverity,
    pub code: String,
    pub message: String,
    pub file: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    #[serde(default)]
    pub suggestions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemBalanceMetrics {
    pub item_id: String,
    pub item_type: String,
    pub name: String,
    pub tier: String,
    pub required_level: i32,
    pub attack_damage: f64,
    pub attack_speed: f64,
    pub dps: f64,
    pub crit_dps: f64,
    pub effective_hp: f64,
    pub defense: f64,
    pub ability_count: usize,
    pub power_score: f64,
    pub expected_power: f64,
    pub deviation_pct: f64,
    pub status: String, // "balanced" | "overpowered" | "underpowered"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TierSummary {
    pub tier: String,
    pub count: usize,
    pub min_level: i32,
    pub max_level: i32,
    pub min_dps: f64,
    pub avg_dps: f64,
    pub max_dps: f64,
    pub avg_power: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceReport {
    pub item_type: String,
    pub total_items: usize,
    pub items: Vec<ItemBalanceMetrics>,
    pub tier_summaries: Vec<TierSummary>,
    pub outliers: Vec<ItemBalanceMetrics>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkAdjustRequest {
    pub item_type: String,
    pub tier_filter: Option<String>,
    pub stat_key: String,
    pub percent_delta: f64, // e.g. +12.0 means * 1.12
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkAdjustDiff {
    pub item_id: String,
    pub item_type: String,
    pub stat_key: String,
    pub old_value: f64,
    pub new_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TooltipSpan {
    pub text: String,
    pub color: String,
    pub bold: bool,
    pub italic: bool,
    pub underlined: bool,
    pub strikethrough: bool,
    pub obfuscated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TooltipLine {
    pub raw: String,
    pub spans: Vec<TooltipSpan>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TooltipRenderResult {
    pub title: TooltipLine,
    pub lines: Vec<TooltipLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceData {
    pub root_path: String,
    pub resource_pack_path: Option<String>,
    pub item_types: Vec<String>,
    pub items: Vec<ItemDocument>,
    pub tiers: Vec<ItemTier>,
    pub sets: Vec<ItemSet>,
    pub upgrade_templates: Vec<UpgradeTemplate>,
    pub custom_stats: Vec<CustomStatDef>,
    pub lore_format: Vec<String>,
    pub mythiclib_skills: Vec<MythicLibSkill>,
    pub mythicmobs_skills: Vec<MythicMobsSkill>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JarExtractReport {
    pub jar_path: String,
    pub plugin_kind: String,
    pub extracted_stats: Vec<String>,
    pub extracted_skills: Vec<String>,
    pub extracted_mechanics: Vec<String>,
    pub extracted_targeters: Vec<String>,
    pub extracted_conditions: Vec<String>,
}
