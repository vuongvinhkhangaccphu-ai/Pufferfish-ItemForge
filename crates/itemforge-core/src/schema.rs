use crate::models::{JarExtractReport, WorkspaceData};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatSchema {
    pub key: String,
    pub label_vi: String,
    pub label_en: String,
    pub category: String,
    pub value_type: String, // "numeric", "string", "string_list", "boolean", "material", "color"
    pub description: String,
    #[serde(default)]
    pub unit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuiltinSkillSchema {
    pub id: String,
    pub name: String,
    pub modifiers: Vec<String>,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MythicEntrySchema {
    pub name: String,
    pub syntax: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaRegistry {
    pub stats: Vec<StatSchema>,
    pub item_types: Vec<String>,
    pub ability_triggers: Vec<String>,
    pub materials: Vec<String>,
    pub builtin_skills: Vec<BuiltinSkillSchema>,
    pub mythicmobs_mechanics: Vec<MythicEntrySchema>,
    pub mythicmobs_targeters: Vec<MythicEntrySchema>,
    pub mythicmobs_conditions: Vec<MythicEntrySchema>,
}

impl SchemaRegistry {
    pub fn embedded() -> Self {
        let stats = embedded_stats();
        let item_types = vec![
            "SWORD",
            "AXE",
            "BOW",
            "CROSSBOW",
            "STAFF",
            "WAND",
            "DAGGER",
            "SPEAR",
            "HAMMER",
            "HALBERD",
            "KATANA",
            "GREATSWORD",
            "ARMOR",
            "SHIELD",
            "ACCESSORY",
            "CONSUMABLE",
            "GEM_STONE",
            "MATERIAL",
            "TOOL",
            "MISCELLANEOUS",
            "CATALYST",
            "ORNAMENT",
            "SKIN",
            "BLOCK",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        let ability_triggers = vec![
            "RIGHT_CLICK",
            "LEFT_CLICK",
            "SHIFT_RIGHT_CLICK",
            "SHIFT_LEFT_CLICK",
            "ATTACK",
            "DAMAGED",
            "KILL_ENTITY",
            "TIMER",
            "SNEAK",
            "ARROW_HIT",
            "ARROW_TICK",
            "ARROW_LAND",
            "DROP_ITEM",
            "CONSUME",
            "MINE_BLOCK",
            "PLACE_BLOCK",
            "BLOCK",
            "PARRY",
            "DODGE",
            "EQUIP",
            "UNEQUIP",
        ]
        .into_iter()
        .map(String::from)
        .collect();

        let materials = embedded_materials();
        let builtin_skills = embedded_builtin_skills();
        let mythicmobs_mechanics = embedded_mechanics();
        let mythicmobs_targeters = embedded_targeters();
        let mythicmobs_conditions = embedded_conditions();

        Self {
            stats,
            item_types,
            ability_triggers,
            materials,
            builtin_skills,
            mythicmobs_mechanics,
            mythicmobs_targeters,
            mythicmobs_conditions,
        }
    }

    pub fn merge_workspace(&mut self, ws: &WorkspaceData) {
        let mut known_stats: HashSet<String> = self.stats.iter().map(|s| s.key.clone()).collect();
        for cs in &ws.custom_stats {
            if known_stats.insert(cs.key.clone()) {
                self.stats.push(StatSchema {
                    key: cs.key.clone(),
                    label_vi: cs.name.clone(),
                    label_en: cs.name.clone(),
                    category: "Custom".into(),
                    value_type: if cs.stat_type.eq_ignore_ascii_case("DOUBLE")
                        || cs.stat_type.eq_ignore_ascii_case("NUMBER")
                    {
                        "numeric".into()
                    } else {
                        "string".into()
                    },
                    description: format!("Custom stat from workspace ({})", cs.id),
                    unit: String::new(),
                });
            }
        }

        let mut known_types: HashSet<String> = self.item_types.iter().cloned().collect();
        for t in &ws.item_types {
            if known_types.insert(t.clone()) {
                self.item_types.push(t.clone());
            }
        }
    }

    pub fn merge_jar_report(&mut self, report: &JarExtractReport) {
        let mut known_stats: HashSet<String> = self.stats.iter().map(|s| s.key.clone()).collect();
        for st in &report.extracted_stats {
            if known_stats.insert(st.clone()) {
                self.stats.push(StatSchema {
                    key: st.clone(),
                    label_vi: st.clone(),
                    label_en: st.clone(),
                    category: "JAR Extracted".into(),
                    value_type: "numeric".into(),
                    description: format!("Extracted from {}", report.plugin_kind),
                    unit: String::new(),
                });
            }
        }

        let mut known_skills: HashSet<String> =
            self.builtin_skills.iter().map(|s| s.id.clone()).collect();
        for sk in &report.extracted_skills {
            if known_skills.insert(sk.clone()) {
                self.builtin_skills.push(BuiltinSkillSchema {
                    id: sk.clone(),
                    name: sk.clone(),
                    modifiers: vec!["damage".into(), "cooldown".into(), "mana".into()],
                    description: format!("Extracted from {}", report.plugin_kind),
                });
            }
        }

        let mut known_mechs: HashSet<String> = self
            .mythicmobs_mechanics
            .iter()
            .map(|m| m.name.to_lowercase())
            .collect();
        for m in &report.extracted_mechanics {
            if known_mechs.insert(m.to_lowercase()) {
                self.mythicmobs_mechanics.push(MythicEntrySchema {
                    name: m.clone(),
                    syntax: format!("{}{{}}", m),
                    description: format!("Extracted from {}", report.plugin_kind),
                });
            }
        }
    }

    pub fn is_valid_stat_key(&self, key: &str) -> bool {
        let norm = key.to_lowercase().replace('_', "-");
        self.stats.iter().any(|s| s.key == norm)
    }

    pub fn is_numeric_stat(&self, key: &str) -> bool {
        let norm = key.to_lowercase().replace('_', "-");
        self.stats
            .iter()
            .find(|s| s.key == norm)
            .map(|s| s.value_type == "numeric")
            .unwrap_or(false)
    }

    pub fn is_valid_material(&self, mat: &str) -> bool {
        let up = mat.trim().to_uppercase();
        self.materials.iter().any(|m| m == &up)
    }

    pub fn is_valid_trigger(&self, trigger: &str) -> bool {
        let up = trigger.trim().to_uppercase();
        self.ability_triggers.iter().any(|t| t == &up)
    }

    pub fn suggest_stat_keys(&self, query: &str, limit: usize) -> Vec<String> {
        let keys: Vec<String> = self.stats.iter().map(|s| s.key.clone()).collect();
        fuzzy_suggest(&query.to_lowercase().replace('_', "-"), &keys, limit)
    }

    pub fn suggest_materials(&self, query: &str, limit: usize) -> Vec<String> {
        fuzzy_suggest(&query.to_uppercase(), &self.materials, limit)
    }

    pub fn suggest_triggers(&self, query: &str, limit: usize) -> Vec<String> {
        fuzzy_suggest(&query.to_uppercase(), &self.ability_triggers, limit)
    }

    pub fn search(&self, category: &str, query: &str) -> serde_json::Value {
        let q = query.trim().to_lowercase();
        match category.to_lowercase().as_str() {
            "stats" | "stat" => {
                let hits: Vec<&StatSchema> = self
                    .stats
                    .iter()
                    .filter(|s| {
                        q.is_empty()
                            || s.key.contains(&q)
                            || s.label_vi.to_lowercase().contains(&q)
                            || s.label_en.to_lowercase().contains(&q)
                            || s.category.to_lowercase().contains(&q)
                    })
                    .take(30)
                    .collect();
                serde_json::json!({ "category": "stats", "count": hits.len(), "results": hits })
            }
            "triggers" | "trigger" => {
                let hits: Vec<&String> = self
                    .ability_triggers
                    .iter()
                    .filter(|t| q.is_empty() || t.to_lowercase().contains(&q))
                    .collect();
                serde_json::json!({ "category": "triggers", "count": hits.len(), "results": hits })
            }
            "skills" | "skill" | "mythiclib" => {
                let hits: Vec<&BuiltinSkillSchema> = self
                    .builtin_skills
                    .iter()
                    .filter(|s| {
                        q.is_empty()
                            || s.id.to_lowercase().contains(&q)
                            || s.name.to_lowercase().contains(&q)
                            || s.description.to_lowercase().contains(&q)
                    })
                    .take(30)
                    .collect();
                serde_json::json!({ "category": "builtin_skills", "count": hits.len(), "results": hits })
            }
            "mechanics" | "mechanic" => {
                let hits: Vec<&MythicEntrySchema> = self
                    .mythicmobs_mechanics
                    .iter()
                    .filter(|m| {
                        q.is_empty()
                            || m.name.to_lowercase().contains(&q)
                            || m.description.to_lowercase().contains(&q)
                    })
                    .take(30)
                    .collect();
                serde_json::json!({ "category": "mechanics", "count": hits.len(), "results": hits })
            }
            "targeters" | "targeter" => {
                let hits: Vec<&MythicEntrySchema> = self
                    .mythicmobs_targeters
                    .iter()
                    .filter(|m| {
                        q.is_empty()
                            || m.name.to_lowercase().contains(&q)
                            || m.description.to_lowercase().contains(&q)
                    })
                    .take(30)
                    .collect();
                serde_json::json!({ "category": "targeters", "count": hits.len(), "results": hits })
            }
            "conditions" | "condition" => {
                let hits: Vec<&MythicEntrySchema> = self
                    .mythicmobs_conditions
                    .iter()
                    .filter(|m| {
                        q.is_empty()
                            || m.name.to_lowercase().contains(&q)
                            || m.description.to_lowercase().contains(&q)
                    })
                    .take(30)
                    .collect();
                serde_json::json!({ "category": "conditions", "count": hits.len(), "results": hits })
            }
            "materials" | "material" => {
                let hits: Vec<&String> = self
                    .materials
                    .iter()
                    .filter(|m| q.is_empty() || m.to_lowercase().contains(&q))
                    .take(40)
                    .collect();
                serde_json::json!({ "category": "materials", "count": hits.len(), "results": hits })
            }
            _ => {
                let stats: Vec<&StatSchema> = self
                    .stats
                    .iter()
                    .filter(|s| q.is_empty() || s.key.contains(&q) || s.label_en.to_lowercase().contains(&q))
                    .take(15)
                    .collect();
                let skills: Vec<&BuiltinSkillSchema> = self
                    .builtin_skills
                    .iter()
                    .filter(|s| q.is_empty() || s.id.to_lowercase().contains(&q))
                    .take(10)
                    .collect();
                let mechanics: Vec<&MythicEntrySchema> = self
                    .mythicmobs_mechanics
                    .iter()
                    .filter(|m| q.is_empty() || m.name.to_lowercase().contains(&q))
                    .take(10)
                    .collect();
                serde_json::json!({
                    "category": "all",
                    "stats": stats,
                    "builtin_skills": skills,
                    "mechanics": mechanics,
                    "ability_triggers": self.ability_triggers,
                })
            }
        }
    }
}

pub fn fuzzy_suggest(query: &str, candidates: &[String], limit: usize) -> Vec<String> {
    let mut scored: Vec<(usize, &String)> = candidates
        .iter()
        .map(|c| {
            let dist = if c.contains(query) || query.contains(c.as_str()) {
                0
            } else {
                levenshtein(query, c)
            };
            (dist, c)
        })
        .collect();
    scored.sort_by_key(|(d, s)| (*d, s.len()));
    scored
        .into_iter()
        .filter(|(d, _)| *d <= 6)
        .take(limit)
        .map(|(_, s)| s.clone())
        .collect()
}

fn levenshtein(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let (m, n) = (a_chars.len(), b_chars.len());
    if m == 0 {
        return n;
    }
    if n == 0 {
        return m;
    }
    let mut prev: Vec<usize> = (0..=n).collect();
    let mut curr = vec![0; n + 1];
    for i in 1..=m {
        curr[0] = i;
        for j in 1..=n {
            let cost = usize::from(a_chars[i - 1] != b_chars[j - 1]);
            curr[j] = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[n]
}

fn s(
    key: &str,
    label_vi: &str,
    label_en: &str,
    category: &str,
    value_type: &str,
    unit: &str,
    description: &str,
) -> StatSchema {
    StatSchema {
        key: key.into(),
        label_vi: label_vi.into(),
        label_en: label_en.into(),
        category: category.into(),
        value_type: value_type.into(),
        unit: unit.into(),
        description: description.into(),
    }
}

fn embedded_stats() -> Vec<StatSchema> {
    vec![
        // Display & Basic
        s("material", "Vật liệu", "Material", "Basic", "material", "", "Vanilla Minecraft Material ID"),
        s("name", "Tên hiển thị", "Display Name", "Basic", "string", "", "Item display name with color/gradient codes"),
        s("tier", "Phẩm chất (Tier)", "Item Tier", "Basic", "string", "", "Item tier defined in item-tiers.yml"),
        s("set", "Bộ trang bị (Set)", "Item Set", "Basic", "string", "", "Item set defined in item-sets.yml"),
        s("lore", "Mô tả (Lore)", "Lore", "Basic", "string_list", "", "Custom lore lines"),
        s("custom-model-data", "Custom Model Data", "Custom Model Data", "Display", "numeric", "", "Integer CustomModelData for Resource Packs"),
        s("item-model", "Item Model (1.21.4+)", "Item Model", "Display", "string", "", "Namespaced item_model component key"),
        s("dye-color", "Màu nhuộm", "Dye Color", "Display", "color", "", "RGB color 'R G B' for leather armor / potions"),
        s("unbreakable", "Không thể phá hủy", "Unbreakable", "Display", "boolean", "", "Prevents durability loss"),
        s("hide-enchants", "Ẩn phù phép", "Hide Enchants", "Display", "boolean", "", "Hides enchantments in tooltip (MMOItems 6.10+)"),
        s("hide-dye", "Ẩn thẻ nhuộm", "Hide Dye", "Display", "boolean", "", "Hides leather dye tag in tooltip"),
        s("hide-armor-trim", "Ẩn viền giáp", "Hide Armor Trim", "Display", "boolean", "", "Hides armor trim tooltip"),
        s("hide-durability-bar", "Ẩn thanh độ bền", "Hide Durability Bar", "Display", "boolean", "", "Hides vanilla durability bar"),
        s("disable-enchanting", "Cấm phù phép", "Disable Enchanting", "Utility", "boolean", "", "Disables enchanting table"),
        s("disable-repairing", "Cấm sửa chữa", "Disable Repairing", "Utility", "boolean", "", "Disables anvil repair"),
        s("disable-smithing", "Cấm bàn rèn", "Disable Smithing", "Utility", "boolean", "", "Disables smithing table"),
        s("disable-smelting", "Cấm nung", "Disable Smelting", "Utility", "boolean", "", "Disables furnace smelting"),
        s("disable-crafting", "Cấm chế tạo", "Disable Crafting", "Utility", "boolean", "", "Prevents using as vanilla ingredient"),
        s("disable-drop-on-death", "Giữ khi chết", "Keep on Death", "Utility", "boolean", "", "Prevents dropping on death"),
        s("two-handed", "Vũ khí 2 tay", "Two Handed", "Combat", "boolean", "", "Applies slowness if off-hand is occupied"),
        s("max-durability", "Độ bền tối đa", "Max Durability", "Utility", "numeric", "", "Custom MMOItems durability"),
        s("will-break", "Vỡ khi hết bền", "Will Break", "Utility", "boolean", "", "Item breaks when reaching 0 durability"),
        // Requirements
        s("required-level", "Cấp yêu cầu", "Required Level", "Requirements", "numeric", "", "Minimum RPG level required"),
        s("required-class", "Hệ phái yêu cầu", "Required Class", "Requirements", "string_list", "", "Allowed player classes"),
        s("soulbound-level", "Cấp khóa linh hồn", "Soulbound Level", "Requirements", "numeric", "", "Soulbound binding tier"),
        s("permission", "Quyền yêu cầu", "Permission", "Requirements", "string_list", "", "Permission nodes required"),
        // Combat Offense
        s("attack-damage", "Sát thương vật lý", "Attack Damage", "Combat", "numeric", "", "Base melee attack damage"),
        s("attack-speed", "Tốc độ đánh", "Attack Speed", "Combat", "numeric", "/s", "Attacks per second"),
        s("critical-strike-chance", "Tỉ lệ chí mạng", "Critical Strike Chance", "Combat", "numeric", "%", "Chance to land a critical hit"),
        s("critical-strike-power", "Sát thương chí mạng", "Critical Strike Power", "Combat", "numeric", "%", "Extra crit damage multiplier"),
        s("skill-critical-strike-chance", "Chí mạng kỹ năng", "Skill Crit Chance", "Combat", "numeric", "%", "Crit chance for skills"),
        s("skill-critical-strike-power", "ST chí mạng kỹ năng", "Skill Crit Power", "Combat", "numeric", "%", "Extra crit power for skills"),
        s("pve-damage", "Sát thương PvE", "PvE Damage", "Combat", "numeric", "%", "Bonus damage against mobs"),
        s("pvp-damage", "Sát thương PvP", "PvP Damage", "Combat", "numeric", "%", "Bonus damage against players"),
        s("weapon-damage", "Sát thương vũ khí", "Weapon Damage", "Combat", "numeric", "%", "Percent bonus weapon damage"),
        s("physical-damage", "Sát thương vật lý %", "Physical Damage", "Combat", "numeric", "%", "Percent bonus physical damage"),
        s("projectile-damage", "Sát thương tầm xa", "Projectile Damage", "Combat", "numeric", "%", "Percent bonus projectile damage"),
        s("magic-damage", "Sát thương phép", "Magic Damage", "Magic", "numeric", "%", "Percent bonus magic damage"),
        s("skill-damage", "Sát thương kỹ năng", "Skill Damage", "Magic", "numeric", "%", "Percent bonus ability/skill damage"),
        s("undead-damage", "Sát thương Undead", "Undead Damage", "Combat", "numeric", "%", "Bonus damage vs undead mobs"),
        s("lifesteal", "Hút máu", "Lifesteal", "Combat", "numeric", "%", "Heals for a % of attack damage dealt"),
        s("spell-vampirism", "Hút máu phép", "Spell Vampirism", "Magic", "numeric", "%", "Heals for a % of skill damage dealt"),
        s("armor-penetration", "Xuyên giáp", "Armor Penetration", "Combat", "numeric", "", "Flat armor/defense ignored"),
        s("armor-penetration-flat", "Xuyên giáp cố định", "Flat Armor Penetration", "Combat", "numeric", "", "Flat defense penetration"),
        s("knockback-resistance", "Kháng đẩy lùi", "Knockback Resistance", "Defense", "numeric", "%", "Resistance to knockback"),
        s("arrow-velocity", "Tốc độ mũi tên", "Arrow Velocity", "Combat", "numeric", "", "Bow/crossbow arrow speed multiplier"),
        s("range", "Tầm đánh", "Range", "Combat", "numeric", "m", "Attack/staff raycast reach"),
        s("mana-cost", "Tiêu hao Mana", "Mana Cost", "Magic", "numeric", "", "Mana consumed on attack/use"),
        s("stamina-cost", "Tiêu hao Thể lực", "Stamina Cost", "Combat", "numeric", "", "Stamina consumed on attack/use"),
        // Defense & Survival
        s("max-health", "Máu tối đa", "Max Health", "Defense", "numeric", "", "Bonus max HP"),
        s("armor", "Giáp Vanilla", "Armor", "Defense", "numeric", "", "Vanilla armor points"),
        s("armor-toughness", "Độ cứng giáp", "Armor Toughness", "Defense", "numeric", "", "Vanilla armor toughness"),
        s("defense", "Phòng thủ RPG", "Defense", "Defense", "numeric", "", "MythicLib RPG Defense stat"),
        s("damage-reduction", "Giảm sát thương", "Damage Reduction", "Defense", "numeric", "%", "General damage reduction %"),
        s("physical-damage-reduction", "Giảm ST vật lý", "Physical Damage Reduction", "Defense", "numeric", "%", "Physical damage reduction %"),
        s("magic-damage-reduction", "Giảm ST phép", "Magic Damage Reduction", "Defense", "numeric", "%", "Magic damage reduction %"),
        s("projectile-damage-reduction", "Giảm ST tầm xa", "Projectile Damage Reduction", "Defense", "numeric", "%", "Projectile damage reduction %"),
        s("fire-damage-reduction", "Kháng lửa", "Fire Damage Reduction", "Defense", "numeric", "%", "Fire damage reduction %"),
        s("fall-damage-reduction", "Giảm ST rơi", "Fall Damage Reduction", "Defense", "numeric", "%", "Fall damage reduction %"),
        s("pve-damage-reduction", "Giảm ST PvE", "PvE Damage Reduction", "Defense", "numeric", "%", "PvE damage reduction %"),
        s("pvp-damage-reduction", "Giảm ST PvP", "PvP Damage Reduction", "Defense", "numeric", "%", "PvP damage reduction %"),
        s("dodge-rating", "Tỉ lệ né tránh", "Dodge Rating", "Defense", "numeric", "%", "Chance to dodge incoming attacks"),
        s("dodge-cooldown-reduction", "Giảm hồi chiêu né", "Dodge CDR", "Defense", "numeric", "%", "Dodge cooldown reduction"),
        s("parry-rating", "Tỉ lệ đỡ đòn", "Parry Rating", "Defense", "numeric", "%", "Chance to parry attacks"),
        s("block-rating", "Tỉ lệ chặn khiên", "Block Rating", "Defense", "numeric", "%", "Chance to block damage"),
        s("block-power", "Sức mạnh chặn", "Block Power", "Defense", "numeric", "%", "Percent of damage blocked"),
        // RPG Resources & Utility
        s("movement-speed", "Tốc độ chạy", "Movement Speed", "RPG", "numeric", "", "Movement speed bonus"),
        s("max-mana", "Năng lượng tối đa", "Max Mana", "Magic", "numeric", "", "Bonus max mana"),
        s("mana-regeneration", "Hồi năng lượng", "Mana Regeneration", "Magic", "numeric", "/s", "Mana regenerated per second"),
        s("max-stamina", "Thể lực tối đa", "Max Stamina", "RPG", "numeric", "", "Bonus max stamina"),
        s("stamina-regeneration", "Hồi thể lực", "Stamina Regeneration", "RPG", "numeric", "/s", "Stamina regenerated per second"),
        s("cooldown-reduction", "Giảm hồi chiêu", "Cooldown Reduction", "Magic", "numeric", "%", "Skill cooldown reduction %"),
        s("additional-experience", "Kinh nghiệm thêm", "Additional Experience", "RPG", "numeric", "%", "Bonus XP gained %"),
        s("max-absorption", "Khiên hấp thụ", "Max Absorption", "Defense", "numeric", "", "Bonus absorption hearts"),
        // Consumable
        s("restore-health", "Hồi phục máu", "Restore Health", "Consumable", "numeric", "", "HP restored on consume"),
        s("restore-food", "Hồi độ no", "Restore Food", "Consumable", "numeric", "", "Food points restored"),
        s("restore-saturation", "Hồi bão hòa", "Restore Saturation", "Consumable", "numeric", "", "Saturation restored"),
        s("restore-mana", "Hồi Mana", "Restore Mana", "Consumable", "numeric", "", "Mana restored on consume"),
        s("restore-stamina", "Hồi Thể lực", "Restore Stamina", "Consumable", "numeric", "", "Stamina restored on consume"),
        s("item-cooldown", "Hồi chiêu vật phẩm", "Item Cooldown", "Consumable", "numeric", "s", "Cooldown between uses"),
        // Gem & Upgrade
        s("gem-color", "Màu ngọc", "Gem Color", "Gem", "string", "", "Gem socket color for GEM_STONE items"),
        s("gem-sockets", "Lỗ khảm ngọc", "Gem Sockets", "Gem", "string_list", "", "Available gem socket colors"),
        s("success-rate", "Tỉ lệ thành công", "Success Rate", "Gem", "numeric", "%", "Gem/upgrade success chance %"),
        s("upgrade", "Cấu hình cường hóa", "Upgrade Config", "Gem", "object", "", "Upgrade template and max level"),
        s("ability", "Kỹ năng (Abilities)", "Abilities", "Combat", "object", "", "Attached MythicLib / MythicMobs abilities"),
        s("crafting", "Công thức chế tạo", "Crafting Recipe", "Crafting", "object", "", "Shaped/Shapeless recipe definition"),
    ]
}

fn embedded_materials() -> Vec<String> {
    vec![
        "WOODEN_SWORD", "STONE_SWORD", "IRON_SWORD", "GOLDEN_SWORD", "DIAMOND_SWORD", "NETHERITE_SWORD",
        "WOODEN_AXE", "STONE_AXE", "IRON_AXE", "GOLDEN_AXE", "DIAMOND_AXE", "NETHERITE_AXE",
        "WOODEN_PICKAXE", "STONE_PICKAXE", "IRON_PICKAXE", "GOLDEN_PICKAXE", "DIAMOND_PICKAXE", "NETHERITE_PICKAXE",
        "WOODEN_SHOVEL", "STONE_SHOVEL", "IRON_SHOVEL", "GOLDEN_SHOVEL", "DIAMOND_SHOVEL", "NETHERITE_SHOVEL",
        "WOODEN_HOE", "STONE_HOE", "IRON_HOE", "GOLDEN_HOE", "DIAMOND_HOE", "NETHERITE_HOE",
        "BOW", "CROSSBOW", "TRIDENT", "MACE", "SHIELD", "FISHING_ROD", "STICK", "BLAZE_ROD", "BREEZE_ROD",
        "LEATHER_HELMET", "LEATHER_CHESTPLATE", "LEATHER_LEGGINGS", "LEATHER_BOOTS",
        "CHAINMAIL_HELMET", "CHAINMAIL_CHESTPLATE", "CHAINMAIL_LEGGINGS", "CHAINMAIL_BOOTS",
        "IRON_HELMET", "IRON_CHESTPLATE", "IRON_LEGGINGS", "IRON_BOOTS",
        "GOLDEN_HELMET", "GOLDEN_CHESTPLATE", "GOLDEN_LEGGINGS", "GOLDEN_BOOTS",
        "DIAMOND_HELMET", "DIAMOND_CHESTPLATE", "DIAMOND_LEGGINGS", "DIAMOND_BOOTS",
        "NETHERITE_HELMET", "NETHERITE_CHESTPLATE", "NETHERITE_LEGGINGS", "NETHERITE_BOOTS",
        "TURTLE_HELMET", "ELYTRA", "PLAYER_HEAD", "CARVED_PUMPKIN",
        "EMERALD", "DIAMOND", "AMETHYST_SHARD", "NETHER_STAR", "HEART_OF_THE_SEA", "ECHO_SHARD",
        "GOLD_INGOT", "IRON_INGOT", "NETHERITE_INGOT", "COPPER_INGOT", "NETHERITE_SCRAP",
        "RUBY", "QUARTZ", "PRISMARINE_CRYSTALS", "PRISMARINE_SHARD", "LAPIS_LAZULI", "REDSTONE",
        "GLOWSTONE_DUST", "BLAZE_POWDER", "ENDER_PEARL", "ENDER_EYE", "FIRE_CHARGE", "MAGMA_CREAM",
        "APPLE", "GOLDEN_APPLE", "ENCHANTED_GOLDEN_APPLE", "COOKED_BEEF", "BREAD", "POTION",
        "SPLASH_POTION", "LINGERING_POTION", "HONEY_BOTTLE", "MILK_BUCKET", "SUSPICIOUS_STEW",
        "BOOK", "ENCHANTED_BOOK", "WRITTEN_BOOK", "PAPER", "MAP", "COMPASS", "CLOCK", "SPYGLASS",
        "TOTEM_OF_UNDYING", "FEATHER", "FLINT", "BONE", "STRING", "LEATHER", "RABBIT_HIDE",
        "PHANTOM_MEMBRANE", "GHAST_TEAR", "SHULKER_SHELL", "DRAGON_BREATH", "SCUTE",
        "COAL", "CHARCOAL", "SLIME_BALL", "SPIDER_EYE", "FERMENTED_SPIDER_EYE", "GUNPOWDER",
        "SNOWBALL", "EGG", "ARROW", "SPECTRAL_ARROW", "TIPPED_ARROW", "LANTERN", "SOUL_LANTERN",
        "ANVIL", "SMITHING_TABLE", "EXPERIENCE_BOTTLE", "LEAD", "NAME_TAG", "SADDLE", "NAUTILUS_SHELL",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

fn bs(id: &str, name: &str, modifiers: &[&str], description: &str) -> BuiltinSkillSchema {
    BuiltinSkillSchema {
        id: id.into(),
        name: name.into(),
        modifiers: modifiers.iter().map(|s| s.to_string()).collect(),
        description: description.into(),
    }
}

fn embedded_builtin_skills() -> Vec<BuiltinSkillSchema> {
    vec![
        bs("FIREBOLT", "Firebolt", &["damage", "ignite", "cooldown", "mana"], "Launches a fiery bolt that damages and ignites targets."),
        bs("LIGHTNING", "Lightning", &["damage", "cooldown", "mana"], "Strikes target with a bolt of lightning."),
        bs("HEAL", "Heal", &["heal", "cooldown", "mana"], "Restores caster health."),
        bs("BLINK", "Blink", &["range", "cooldown", "mana"], "Teleports caster forward instantly."),
        bs("LEAP", "Leap", &["force", "cooldown", "mana"], "Launches caster forward into the air."),
        bs("LIFE_ENDER", "Life Ender", &["damage", "radius", "cooldown", "mana"], "Summons a massive meteor impact at target location."),
        bs("CURSED_BEAM", "Cursed Beam", &["damage", "duration", "cooldown", "mana"], "Fires a dark beam dealing damage and applying curse."),
        bs("FREEZE_AURA", "Freeze Aura", &["duration", "radius", "amplifier", "cooldown", "mana"], "Slows nearby enemies in an icy aura."),
        bs("FIRE_METEOR", "Fire Meteor", &["damage", "knockback", "cooldown", "mana"], "Calls down a blazing meteor."),
        bs("ICE_CRYSTAL", "Ice Crystal", &["damage", "duration", "amplifier", "cooldown", "mana"], "Fires an ice crystal that slows on hit."),
        bs("SHOCKWAVE", "Shockwave", &["length", "duration", "cooldown", "mana"], "Sends a ground shockwave knocking enemies up."),
        bs("CORRUPT", "Corrupt", &["damage", "duration", "radius", "cooldown", "mana"], "Corrupts an area dealing wither damage over time."),
        bs("MINOR_EXPLOSION", "Minor Explosion", &["damage", "radius", "cooldown", "mana"], "Creates a localized explosion at target."),
        bs("STARFALL", "Starfall", &["damage", "cooldown", "mana"], "Calls down a star beam onto the target."),
        bs("WEAKEN_TARGET", "Weaken Target", &["duration", "extra-damage", "cooldown", "mana"], "Increases damage taken by the target."),
        bs("SPARKLE", "Sparkle", &["damage", "limit", "radius", "cooldown", "mana"], "Chains lightning sparks between nearby enemies."),
        bs("TELEPORT", "Teleport", &["range", "cooldown", "mana"], "Teleports to targeted block."),
        bs("THROW_UP", "Throw Up", &["damage", "duration", "cooldown", "mana"], "Launches enemies upward."),
        bs("MAGICAL_SHIELD", "Magical Shield", &["power", "radius", "duration", "cooldown", "mana"], "Creates a protective barrier reducing damage."),
        bs("STUN", "Stun", &["duration", "cooldown", "mana"], "Stuns the target in place."),
        bs("POISON", "Poison", &["duration", "amplifier", "cooldown", "mana"], "Inflicts poison effect."),
        bs("WITHER", "Wither", &["duration", "amplifier", "cooldown", "mana"], "Inflicts wither effect."),
        bs("VAMPIRISM", "Vampirism", &["drain", "cooldown", "mana"], "Drains health from enemies on hit."),
        bs("HEAVY_CHARGE", "Heavy Charge", &["damage", "knockback", "cooldown", "mana"], "Dashes forward dealing impact damage."),
        bs("SHADOW_VEIL", "Shadow Veil", &["duration", "deception", "cooldown", "mana"], "Grants invisibility and speed briefly."),
    ]
}

fn me(name: &str, syntax: &str, description: &str) -> MythicEntrySchema {
    MythicEntrySchema {
        name: name.into(),
        syntax: syntax.into(),
        description: description.into(),
    }
}

fn embedded_mechanics() -> Vec<MythicEntrySchema> {
    vec![
        me("damage", "damage{a=<modifier.damage>;ia=false}", "Deals damage to target entities."),
        me("heal", "heal{a=<modifier.heal>}", "Heals target entities."),
        me("potion", "potion{type=SLOWNESS;duration=80;level=2}", "Applies a potion effect (1.20.5+/1.21+ uses SLOWNESS)."),
        me("velocity", "velocity{m=add;x=0;y=0.8;z=0}", "Applies velocity/knockback vector."),
        me("sound", "sound{s=entity.blaze.shoot;v=1.0;p=1.0}", "Plays a Minecraft sound effect."),
        me("particles", "particles{particle=flame;amount=20;hS=0.5;vS=0.5;speed=0.05}", "Spawns particles at target."),
        me("particleline", "particleline{particle=crit;distanceBetween=0.4}", "Draws a particle beam to target."),
        me("particlering", "particlering{particle=flame;radius=<modifier.radius>;points=32;amount=2}", "Spawns a ring of particles."),
        me("projectile", "projectile{oT=ProjTick;oH=ProjHit;v=16;i=1;hR=1;vR=1}", "Launches a custom projectile."),
        me("missile", "missile{oT=MissileTick;oH=MissileHit;v=10;i=1;hR=1}", "Launches a homing missile."),
        me("aura", "aura{auraName=MyAura;duration=100;onTick=AuraTick;i=20}", "Applies a timed aura."),
        me("skill", "skill{s=SubSkillName}", "Executes another MythicMobs skill."),
        me("delay", "delay 20", "Waits N ticks before next mechanic."),
        me("ignite", "ignite{ticks=60}", "Sets target on fire."),
        me("lightning", "lightning{d=<modifier.damage>}", "Strikes lightning at target."),
        me("explosion", "explosion{yield=2;bd=false;f=false}", "Triggers an explosion."),
        me("throw", "throw{velocity=10;velocityY=4}", "Throws target away from caster."),
        me("pull", "pull{velocity=6}", "Pulls target toward caster."),
        me("teleport", "teleport{}", "Teleports caster to target location."),
        me("message", "message{m=\"&6Skill activated!\"}", "Sends a chat message."),
        me("command", "command{c=\"effect give <target.name> speed 5 1\"}", "Executes a server command."),
        me("shield", "shield{amount=10;duration=100}", "Grants temporary absorption shield."),
        me("stun", "stun{d=40}", "Stuns target for N ticks."),
    ]
}

fn embedded_targeters() -> Vec<MythicEntrySchema> {
    vec![
        me("@Self", "@Self", "Targets the caster."),
        me("@Target", "@Target", "Targets the current targeted entity."),
        me("@Trigger", "@Trigger", "Targets the entity that triggered the skill."),
        me("@EIR", "@EIR{r=<modifier.radius>}", "All entities in radius."),
        me("@PIR", "@PIR{r=<modifier.radius>}", "All players in radius."),
        me("@MIR", "@MIR{r=<modifier.radius>}", "All mobs in radius."),
        me("@Forward", "@Forward{f=4;y=0}", "Location N blocks in front of caster."),
        me("@TargetLocation", "@TargetLocation", "Location of the current target."),
        me("@Origin", "@Origin", "Origin location of the skill."),
        me("@LivingInCone", "@LivingInCone{a=60;r=8}", "Living entities in a frontal cone."),
        me("@EntitiesInLine", "@EntitiesInLine{l=10}", "Entities along a forward line."),
        me("@Ring", "@Ring{r=4;p=12}", "Ring of locations around caster."),
    ]
}

fn embedded_conditions() -> Vec<MythicEntrySchema> {
    vec![
        me("health", "health{h=>50%}", "Checks entity health threshold."),
        me("distance", "distance{d=<10}", "Checks distance to target."),
        me("incombat", "incombat true", "Checks if caster is in combat."),
        me("onground", "onground true", "Checks if caster is standing on ground."),
        me("sneaking", "sneaking true", "Checks if caster is sneaking."),
        me("haspotioneffect", "haspotioneffect{t=STRENGTH}", "Checks for an active potion effect."),
        me("biome", "biome{b=DESERT}", "Checks current biome."),
        me("world", "world{w=world}", "Checks current world name."),
        me("day", "day true", "Checks if it is daytime."),
        me("night", "night true", "Checks if it is nighttime."),
    ]
}
