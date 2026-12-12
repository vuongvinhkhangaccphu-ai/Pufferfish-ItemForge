use crate::models::*;
use crate::schema::SchemaRegistry;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

fn modifier_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<modifier\.([a-zA-Z0-9_-]+)>").expect("valid modifier regex"))
}

pub fn validate_workspace(ws: &WorkspaceData, schema: &SchemaRegistry) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    let mut seen_ids: HashMap<(String, String), String> = HashMap::new();

    for item in &ws.items {
        let key = (item.item_type.to_uppercase(), item.id.to_uppercase());
        if let Some(prev_file) = seen_ids.insert(key, item.source_file.clone()) {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                code: "DUPLICATE_ITEM_ID".into(),
                message: format!(
                    "Trùng Item ID '{}' trong loại '{}' (đã tồn tại ở {})",
                    item.id, item.item_type, prev_file
                ),
                file: item.source_file.clone(),
                item_type: Some(item.item_type.clone()),
                item_id: Some(item.id.clone()),
                skill_id: None,
                field: Some("id".into()),
                suggestions: Vec::new(),
            });
        }
        issues.extend(validate_item(item, ws, schema));
    }

    // Validate MythicLib <-> MythicMobs cross-references and modifiers
    let mm_map: HashMap<&str, &MythicMobsSkill> = ws
        .mythicmobs_skills
        .iter()
        .map(|s| (s.id.as_str(), s))
        .collect();

    for ml in &ws.mythiclib_skills {
        if ml.mythicmobs_skill_id.trim().is_empty() {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                code: "MISSING_MYTHICMOBS_SKILL_ID".into(),
                message: format!("MythicLib skill '{}' thiếu trường 'mythicmobs-skill-id'", ml.id),
                file: format!("MythicLib/skill/{}", ml.file_name),
                item_type: None,
                item_id: None,
                skill_id: Some(ml.id.clone()),
                field: Some("mythicmobs-skill-id".into()),
                suggestions: mm_map.keys().take(5).map(|s| s.to_string()).collect(),
            });
            continue;
        }

        match mm_map.get(ml.mythicmobs_skill_id.as_str()) {
            None => {
                issues.push(ValidationIssue {
                    severity: IssueSeverity::Error,
                    code: "UNKNOWN_MYTHICMOBS_SKILL".into(),
                    message: format!(
                        "MythicLib skill '{}' tham chiếu tới MythicMobs skill '{}' không tồn tại",
                        ml.id, ml.mythicmobs_skill_id
                    ),
                    file: format!("MythicLib/skill/{}", ml.file_name),
                    item_type: None,
                    item_id: None,
                    skill_id: Some(ml.id.clone()),
                    field: Some("mythicmobs-skill-id".into()),
                    suggestions: crate::schema::fuzzy_suggest(
                        &ml.mythicmobs_skill_id,
                        &ws.mythicmobs_skills.iter().map(|s| s.id.clone()).collect::<Vec<_>>(),
                        4,
                    ),
                });
            }
            Some(mm) => {
                let declared: HashSet<&str> = ml.modifiers.iter().map(|s| s.as_str()).collect();
                let mut used_in_mm = HashSet::new();
                for line in mm
                    .skills
                    .iter()
                    .chain(mm.conditions.iter())
                    .chain(mm.cooldown.iter())
                {
                    for cap in modifier_regex().captures_iter(line) {
                        if let Some(m) = cap.get(1) {
                            used_in_mm.insert(m.as_str().to_string());
                        }
                    }
                }
                for used in &used_in_mm {
                    if !declared.contains(used.as_str()) {
                        issues.push(ValidationIssue {
                            severity: IssueSeverity::Error,
                            code: "UNDECLARED_SKILL_MODIFIER".into(),
                            message: format!(
                                "MythicMobs skill '{}' dùng <modifier.{}> nhưng MythicLib wrapper '{}' chưa khai báo trong modifiers",
                                mm.id, used, ml.id
                            ),
                            file: format!("MythicLib/skill/{}", ml.file_name),
                            item_type: None,
                            item_id: None,
                            skill_id: Some(ml.id.clone()),
                            field: Some("modifiers".into()),
                            suggestions: vec![used.clone()],
                        });
                    }
                }
            }
        }
    }

    issues
}

pub fn validate_item(
    item: &ItemDocument,
    ws: &WorkspaceData,
    schema: &SchemaRegistry,
) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    let file = if item.source_file.is_empty() {
        format!("MMOItems/item/{}.yml", item.item_type.to_lowercase())
    } else {
        item.source_file.clone()
    };

    // 1. Material check
    if item.material.trim().is_empty() || !schema.is_valid_material(&item.material) {
        issues.push(ValidationIssue {
            severity: IssueSeverity::Error,
            code: "INVALID_MATERIAL".into(),
            message: format!(
                "Material '{}' không hợp lệ trên item '{}'",
                item.material, item.id
            ),
            file: file.clone(),
            item_type: Some(item.item_type.clone()),
            item_id: Some(item.id.clone()),
            skill_id: None,
            field: Some("material".into()),
            suggestions: schema.suggest_materials(&item.material, 5),
        });
    }

    // 2. Tier check
    if let Some(tier) = item.tier.as_ref().filter(|s| !s.trim().is_empty()) {
        if !ws.tiers.is_empty() && !ws.tiers.iter().any(|t| t.id.eq_ignore_ascii_case(tier)) {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                code: "UNKNOWN_TIER".into(),
                message: format!(
                    "Tier '{}' chưa được khai báo trong item-tiers.yml (item '{}')",
                    tier, item.id
                ),
                file: file.clone(),
                item_type: Some(item.item_type.clone()),
                item_id: Some(item.id.clone()),
                skill_id: None,
                field: Some("tier".into()),
                suggestions: ws.tiers.iter().map(|t| t.id.clone()).collect(),
            });
        }
    }

    // 3. Set check
    if let Some(set_id) = item.set.as_ref().filter(|s| !s.trim().is_empty()) {
        if !ws.sets.is_empty() && !ws.sets.iter().any(|s| s.id.eq_ignore_ascii_case(set_id)) {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                code: "UNKNOWN_SET".into(),
                message: format!(
                    "Item Set '{}' chưa được khai báo trong item-sets.yml (item '{}')",
                    set_id, item.id
                ),
                file: file.clone(),
                item_type: Some(item.item_type.clone()),
                item_id: Some(item.id.clone()),
                skill_id: None,
                field: Some("set".into()),
                suggestions: ws.sets.iter().map(|s| s.id.clone()).collect(),
            });
        }
    }

    // 4. Upgrade template check
    if let Some(up) = &item.upgrade {
        if let Some(tpl) = up.template.as_ref().filter(|s| !s.trim().is_empty()) {
            if !ws.upgrade_templates.is_empty()
                && !ws
                    .upgrade_templates
                    .iter()
                    .any(|u| u.id.eq_ignore_ascii_case(tpl))
            {
                issues.push(ValidationIssue {
                    severity: IssueSeverity::Warning,
                    code: "UNKNOWN_UPGRADE_TEMPLATE".into(),
                    message: format!(
                        "Upgrade template '{}' không tồn tại trong upgrade-templates.yml",
                        tpl
                    ),
                    file: file.clone(),
                    item_type: Some(item.item_type.clone()),
                    item_id: Some(item.id.clone()),
                    skill_id: None,
                    field: Some("upgrade.template".into()),
                    suggestions: ws.upgrade_templates.iter().map(|u| u.id.clone()).collect(),
                });
            }
        }
    }

    // 5. Numeric stat key & value validation
    for (k, val) in &item.numeric_stats {
        if !schema.is_valid_stat_key(k) {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                code: "UNKNOWN_STAT_KEY".into(),
                message: format!("Stat key '{}' không tồn tại trong schema MMOItems", k),
                file: file.clone(),
                item_type: Some(item.item_type.clone()),
                item_id: Some(item.id.clone()),
                skill_id: None,
                field: Some(k.clone()),
                suggestions: schema.suggest_stat_keys(k, 5),
            });
        } else if !schema.is_numeric_stat(k) {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                code: "INVALID_STAT_TYPE".into(),
                message: format!("Stat '{}' không phải kiểu số/công thức", k),
                file: file.clone(),
                item_type: Some(item.item_type.clone()),
                item_id: Some(item.id.clone()),
                skill_id: None,
                field: Some(k.clone()),
                suggestions: Vec::new(),
            });
        }
        if let NumericStat::Formula {
            spread, max_spread, ..
        } = val
        {
            if let (Some(sp), Some(ms)) = (spread, max_spread) {
                if *sp < 0.0 || *ms < 0.0 {
                    issues.push(ValidationIssue {
                        severity: IssueSeverity::Error,
                        code: "INVALID_STAT_RANGE".into(),
                        message: format!("Stat '{}' có spread/max-spread âm không hợp lệ", k),
                        file: file.clone(),
                        item_type: Some(item.item_type.clone()),
                        item_id: Some(item.id.clone()),
                        skill_id: None,
                        field: Some(k.clone()),
                        suggestions: Vec::new(),
                    });
                }
            }
        }
    }

    // 6. Extra stats key check (catch typos in non-numeric stats too)
    for (ek, ev) in &item.extra_stats {
        if !schema.is_valid_stat_key(ek) {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Warning,
                code: "UNRECOGNIZED_EXTRA_STAT".into(),
                message: format!(
                    "Stat tùy chỉnh '{}' không nằm trong schema chuẩn (sẽ được giữ nguyên khi lưu)",
                    ek
                ),
                file: file.clone(),
                item_type: Some(item.item_type.clone()),
                item_id: Some(item.id.clone()),
                skill_id: None,
                field: Some(ek.clone()),
                suggestions: schema.suggest_stat_keys(ek, 4),
            });
        } else if schema.is_numeric_stat(ek) && !ev.is_number() && !ev.is_object() {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                code: "INVALID_STAT_TYPE".into(),
                message: format!(
                    "Stat '{}' yêu cầu kiểu số hoặc công thức {{base, scale, spread}}, không phải {:?}",
                    ek, ev
                ),
                file: file.clone(),
                item_type: Some(item.item_type.clone()),
                item_id: Some(item.id.clone()),
                skill_id: None,
                field: Some(ek.clone()),
                suggestions: Vec::new(),
            });
        }
    }

    // 7. Ability trigger & skill cross-reference validation
    for ab in &item.abilities {
        if !schema.is_valid_trigger(&ab.mode) {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                code: "INVALID_ABILITY_TRIGGER".into(),
                message: format!(
                    "Ability trigger '{}' không hợp lệ trên item '{}'",
                    ab.mode, item.id
                ),
                file: file.clone(),
                item_type: Some(item.item_type.clone()),
                item_id: Some(item.id.clone()),
                skill_id: None,
                field: Some(format!("ability.{}.mode", ab.id)),
                suggestions: schema.suggest_triggers(&ab.mode, 5),
            });
        }

        let norm_skill = ab.skill_type.to_uppercase().replace('-', "_");
        let builtin = schema
            .builtin_skills
            .iter()
            .find(|b| b.id.eq_ignore_ascii_case(&norm_skill));
        let custom_ml = ws
            .mythiclib_skills
            .iter()
            .find(|m| m.id.eq_ignore_ascii_case(&norm_skill));

        if builtin.is_none() && custom_ml.is_none() {
            let mut all_skills: Vec<String> = schema.builtin_skills.iter().map(|b| b.id.clone()).collect();
            all_skills.extend(ws.mythiclib_skills.iter().map(|m| m.id.clone()));
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                code: "UNKNOWN_ABILITY_SKILL".into(),
                message: format!(
                    "Ability skill '{}' không tồn tại trong MythicLib built-in hoặc workspace",
                    ab.skill_type
                ),
                file: file.clone(),
                item_type: Some(item.item_type.clone()),
                item_id: Some(item.id.clone()),
                skill_id: Some(ab.skill_type.clone()),
                field: Some(format!("ability.{}.type", ab.id)),
                suggestions: crate::schema::fuzzy_suggest(&norm_skill, &all_skills, 5),
            });
        } else {
            let allowed_mods: HashSet<String> = if let Some(b) = builtin {
                b.modifiers.iter().cloned().collect()
            } else if let Some(m) = custom_ml {
                m.modifiers.iter().cloned().collect()
            } else {
                HashSet::new()
            };
            for mk in ab.modifiers.keys() {
                if !allowed_mods.is_empty()
                    && !allowed_mods.contains(mk)
                    && mk != "cooldown"
                    && mk != "mana"
                    && mk != "stamina"
                {
                    issues.push(ValidationIssue {
                        severity: IssueSeverity::Warning,
                        code: "UNKNOWN_ABILITY_MODIFIER".into(),
                        message: format!(
                            "Modifier '{}' chưa được khai báo trên skill '{}'",
                            mk, ab.skill_type
                        ),
                        file: file.clone(),
                        item_type: Some(item.item_type.clone()),
                        item_id: Some(item.id.clone()),
                        skill_id: Some(ab.skill_type.clone()),
                        field: Some(format!("ability.{}.{}", ab.id, mk)),
                        suggestions: allowed_mods.iter().cloned().collect(),
                    });
                }
            }
        }
    }

    // 8. MiniMessage tag balance check (name + lore)
    check_minimessage_tags(&item.name, "name", &file, item, &mut issues);
    for (idx, line) in item.lore.iter().enumerate() {
        check_minimessage_tags(line, &format!("lore[{}]", idx), &file, item, &mut issues);
    }

    issues
}

fn check_minimessage_tags(
    text: &str,
    field: &str,
    file: &str,
    item: &ItemDocument,
    issues: &mut Vec<ValidationIssue>,
) {
    let lower = text.to_lowercase();
    let open_grad = lower.matches("<gradient:").count();
    let close_grad = lower.matches("</gradient>").count();
    if open_grad != close_grad {
        issues.push(ValidationIssue {
            severity: IssueSeverity::Error,
            code: "UNBALANCED_MINIMESSAGE".into(),
            message: format!(
                "Thẻ MiniMessage <gradient> không cân bằng tại '{}' (mở: {}, đóng: {})",
                field, open_grad, close_grad
            ),
            file: file.to_string(),
            item_type: Some(item.item_type.clone()),
            item_id: Some(item.id.clone()),
            skill_id: None,
            field: Some(field.to_string()),
            suggestions: vec!["Đóng đủ thẻ </gradient>".into()],
        });
    }

    // Paper 1.20.5+/1.21.4 MiniMessage does NOT parse legacy `&l`/`&o` inside `<gradient:...>`
    if open_grad > 0 {
        let legacy_inside = ["&l", "&o", "&n", "&m", "&k", "&r"]
            .iter()
            .any(|code| lower.contains(code));
        if legacy_inside {
            issues.push(ValidationIssue {
                severity: IssueSeverity::Error,
                code: "LEGACY_CODE_IN_MINIMESSAGE".into(),
                message: format!(
                    "Không được trộn mã legacy (&l/&o/...) bên trong thẻ MiniMessage <gradient> tại '{}' (trong game 1.21+ sẽ hiện nguyên chữ '&l')",
                    field
                ),
                file: file.to_string(),
                item_type: Some(item.item_type.clone()),
                item_id: Some(item.id.clone()),
                skill_id: None,
                field: Some(field.to_string()),
                suggestions: vec!["Dùng <bold><gradient:#A:#B>Tên</gradient></bold> thay cho &l".into()],
            });
        }
    }
}
