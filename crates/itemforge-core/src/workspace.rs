use crate::models::*;
use anyhow::{anyhow, Context, Result};
use base64::Engine;
use indexmap::IndexMap;
use serde_yaml::{Mapping, Value as YamlValue};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const KNOWN_EXPLICIT_BASE_KEYS: &[&str] = &[
    "material",
    "name",
    "tier",
    "set",
    "lore",
    "custom-model-data",
    "item-model",
    "dye-color",
    "unbreakable",
    "hide-flags",
    "hide-enchants",
    "required-level",
    "required-class",
    "soulbound-level",
    "gem-color",
    "gem-sockets",
    "upgrade",
    "element",
    "enchants",
    "perm-effects",
    "ability",
    "crafting",
];

pub fn load_workspace(plugins_dir: &Path, resource_pack_path: Option<String>) -> Result<WorkspaceData> {
    let mmoitems_dir = plugins_dir.join("MMOItems");
    let mythiclib_dir = plugins_dir.join("MythicLib");
    let mythicmobs_dir = plugins_dir.join("MythicMobs");

    let tiers = load_tiers(&mmoitems_dir.join("item-tiers.yml"));
    let sets = load_sets(&mmoitems_dir.join("item-sets.yml"));
    let upgrade_templates = load_upgrade_templates(&mmoitems_dir.join("upgrade-templates.yml"));
    let custom_stats = load_custom_stats(&mmoitems_dir.join("custom-stats.yml"));
    let lore_format = load_lore_format(&mmoitems_dir.join("lore-format.yml"));

    let mut item_types = Vec::new();
    let mut items = Vec::new();

    let item_dir = mmoitems_dir.join("item");
    if item_dir.exists() {
        let mut entries: Vec<PathBuf> = fs::read_dir(&item_dir)?
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| {
                p.is_file()
                    && p.extension()
                        .and_then(|e| e.to_str())
                        .map(|e| e.eq_ignore_ascii_case("yml") || e.eq_ignore_ascii_case("yaml"))
                        .unwrap_or(false)
            })
            .collect();
        entries.sort();

        for path in entries {
            let item_type = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("MISCELLANEOUS")
                .to_uppercase();
            if !item_types.contains(&item_type) {
                item_types.push(item_type.clone());
            }
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(YamlValue::Mapping(root_map)) = serde_yaml::from_str::<YamlValue>(&content) {
                    let rel = path.to_string_lossy().to_string();
                    for (k, v) in root_map {
                        if let Some(id) = k.as_str() {
                            if let Ok(doc) = parse_item_entry(id, &item_type, &rel, &v) {
                                items.push(doc);
                            }
                        }
                    }
                }
            }
        }
    }

    let mythiclib_skills = load_mythiclib_skills(&mythiclib_dir.join("skill"));
    let mythicmobs_skills = load_mythicmobs_skills(&mythicmobs_dir.join("Skills"));

    Ok(WorkspaceData {
        root_path: plugins_dir.to_string_lossy().to_string(),
        resource_pack_path,
        item_types,
        items,
        tiers,
        sets,
        upgrade_templates,
        custom_stats,
        lore_format,
        mythiclib_skills,
        mythicmobs_skills,
    })
}

pub fn parse_item_yaml(id: &str, item_type: &str, source_file: &str, raw_yaml: &str) -> Result<ItemDocument> {
    let val: YamlValue = serde_yaml::from_str(raw_yaml).context("Invalid YAML syntax")?;
    if let YamlValue::Mapping(ref map) = val {
        // Support either full block `ITEM_ID: { base: ... }` or inner `{ base: ... }`
        if map.contains_key(YamlValue::String("base".into())) {
            return parse_item_entry(id, item_type, source_file, &val);
        }
        if let Some((first_k, first_v)) = map.iter().next() {
            let parsed_id = first_k.as_str().unwrap_or(id);
            return parse_item_entry(parsed_id, item_type, source_file, first_v);
        }
    }
    Err(anyhow!("YAML must contain a mapping with 'base' section"))
}

pub fn parse_item_entry(
    id: &str,
    item_type: &str,
    source_file: &str,
    entry: &YamlValue,
) -> Result<ItemDocument> {
    let base_map = entry
        .as_mapping()
        .and_then(|m| m.get(YamlValue::String("base".into())))
        .and_then(|v| v.as_mapping())
        .or_else(|| entry.as_mapping())
        .ok_or_else(|| anyhow!("Item '{}' is missing a mapping", id))?;

    let get_str = |k: &str| -> Option<String> {
        base_map
            .get(YamlValue::String(k.into()))
            .and_then(|v| match v {
                YamlValue::String(s) => Some(s.clone()),
                YamlValue::Number(n) => Some(n.to_string()),
                _ => None,
            })
    };

    let get_bool = |k: &str| -> bool {
        base_map
            .get(YamlValue::String(k.into()))
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    };

    let get_i64 = |k: &str| -> Option<i64> {
        base_map
            .get(YamlValue::String(k.into()))
            .and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f as i64)))
    };

    let get_str_list = |k: &str| -> Vec<String> {
        base_map
            .get(YamlValue::String(k.into()))
            .and_then(|v| v.as_sequence())
            .map(|seq| {
                seq.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };

    let material = get_str("material").unwrap_or_else(|| "IRON_SWORD".into());
    let name = get_str("name").unwrap_or_else(|| format!("&f{}", id));
    let tier = get_str("tier");
    let set = get_str("set");
    let lore = get_str_list("lore");
    let custom_model_data = get_i64("custom-model-data");
    let item_model = get_str("item-model");
    let dye_color = get_str("dye-color");
    let unbreakable = get_bool("unbreakable");
    let hide_flags = get_bool("hide-enchants") || get_bool("hide-flags");
    let required_level = get_i64("required-level").map(|n| n as i32);
    let required_class = get_str_list("required-class");
    let soulbound_level = get_i64("soulbound-level").map(|n| n as i32);
    let gem_color = get_str("gem-color");
    let gem_sockets = get_str_list("gem-sockets");

    let upgrade = base_map
        .get(YamlValue::String("upgrade".into()))
        .and_then(|v| v.as_mapping())
        .map(|u| UpgradeConfig {
            template: u
                .get(YamlValue::String("template".into()))
                .and_then(|x| x.as_str().map(String::from)),
            max: u
                .get(YamlValue::String("max".into()))
                .and_then(|x| x.as_i64().map(|n| n as i32)),
            workbench: u
                .get(YamlValue::String("workbench".into()))
                .and_then(|x| x.as_bool()),
        });

    let mut abilities = Vec::new();
    if let Some(ab_map) = base_map
        .get(YamlValue::String("ability".into()))
        .and_then(|v| v.as_mapping())
    {
        for (ab_k, ab_v) in ab_map {
            let ab_id = ab_k.as_str().unwrap_or("ability1").to_string();
            if let Some(m) = ab_v.as_mapping() {
                let skill_type = m
                    .get(YamlValue::String("type".into()))
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string();
                let mode = m
                    .get(YamlValue::String("mode".into()))
                    .and_then(|x| x.as_str())
                    .unwrap_or("RIGHT_CLICK")
                    .to_string();
                let mut modifiers = IndexMap::new();
                for (mk, mv) in m {
                    if let Some(mks) = mk.as_str() {
                        if mks != "type" && mks != "mode" {
                            if let Some(num) = mv.as_f64().or_else(|| mv.as_i64().map(|i| i as f64)) {
                                modifiers.insert(mks.to_string(), num);
                            }
                        }
                    }
                }
                abilities.push(ItemAbility {
                    id: ab_id,
                    skill_type,
                    mode,
                    modifiers,
                });
            }
        }
    }

    let crafting = parse_crafting(base_map.get(YamlValue::String("crafting".into())));

    // Parse elements (e.g., element: { fire: { damage: 25, defense: 10 } })
    let mut elements: IndexMap<String, IndexMap<String, f64>> = IndexMap::new();
    if let Some(el_map) = base_map
        .get(YamlValue::String("element".into()))
        .and_then(|v| v.as_mapping())
    {
        for (ek, ev) in el_map {
            if let (Some(el_name), Some(sub)) = (ek.as_str(), ev.as_mapping()) {
                let mut inner = IndexMap::new();
                for (sk, sv) in sub {
                    if let (Some(sks), Some(num)) = (
                        sk.as_str(),
                        sv.as_f64().or_else(|| sv.as_i64().map(|i| i as f64)),
                    ) {
                        inner.insert(sks.to_lowercase(), num);
                    }
                }
                if !inner.is_empty() {
                    elements.insert(el_name.to_lowercase(), inner);
                }
            }
        }
    }

    // Parse vanilla enchants (e.g., enchants: { sharpness: 5, unbreaking: 3 })
    let mut enchants: IndexMap<String, i32> = IndexMap::new();
    if let Some(en_map) = base_map
        .get(YamlValue::String("enchants".into()))
        .and_then(|v| v.as_mapping())
    {
        for (ek, ev) in en_map {
            if let (Some(eks), Some(lvl)) = (ek.as_str(), ev.as_i64().or_else(|| ev.as_f64().map(|f| f as i64))) {
                enchants.insert(eks.to_lowercase(), lvl as i32);
            }
        }
    }

    // Parse permanent potion effects (e.g., perm-effects: { SPEED: 1 })
    let mut perm_effects: IndexMap<String, i32> = IndexMap::new();
    if let Some(pe_map) = base_map
        .get(YamlValue::String("perm-effects".into()))
        .and_then(|v| v.as_mapping())
    {
        for (pk, pv) in pe_map {
            if let (Some(pks), Some(lvl)) = (pk.as_str(), pv.as_i64().or_else(|| pv.as_f64().map(|f| f as i64))) {
                perm_effects.insert(pks.to_uppercase(), lvl as i32);
            }
        }
    }

    let mut numeric_stats = IndexMap::new();
    let mut extra_stats = IndexMap::new();

    for (k, v) in base_map {
        let Some(ks) = k.as_str() else {
            continue;
        };
        if KNOWN_EXPLICIT_BASE_KEYS.contains(&ks) {
            continue;
        }
        if let Some(ns) = parse_numeric_stat(v) {
            numeric_stats.insert(ks.to_string(), ns);
        } else if let Ok(jv) = serde_json::to_value(v) {
            extra_stats.insert(ks.to_string(), jv);
        }
    }

    let mut single_root = Mapping::new();
    single_root.insert(YamlValue::String(id.to_string()), entry.clone());
    let raw_yaml = serde_yaml::to_string(&YamlValue::Mapping(single_root)).unwrap_or_default();

    Ok(ItemDocument {
        id: id.to_string(),
        item_type: item_type.to_uppercase(),
        source_file: source_file.to_string(),
        material,
        name,
        tier,
        set,
        lore,
        custom_model_data,
        item_model,
        dye_color,
        unbreakable,
        hide_flags,
        required_level,
        required_class,
        soulbound_level,
        gem_color,
        gem_sockets,
        upgrade,
        numeric_stats,
        elements,
        enchants,
        perm_effects,
        abilities,
        crafting,
        extra_stats,
        raw_yaml,
    })
}

fn parse_numeric_stat(v: &YamlValue) -> Option<NumericStat> {
    if let Some(f) = v.as_f64() {
        return Some(NumericStat::Fixed(f));
    }
    if let Some(i) = v.as_i64() {
        return Some(NumericStat::Fixed(i as f64));
    }
    if let Some(m) = v.as_mapping() {
        let base = m
            .get(YamlValue::String("base".into()))
            .and_then(|x| x.as_f64().or_else(|| x.as_i64().map(|i| i as f64)))?;
        let scale = m
            .get(YamlValue::String("scale".into()))
            .and_then(|x| x.as_f64().or_else(|| x.as_i64().map(|i| i as f64)));
        let spread = m
            .get(YamlValue::String("spread".into()))
            .and_then(|x| x.as_f64().or_else(|| x.as_i64().map(|i| i as f64)));
        let max_spread = m
            .get(YamlValue::String("max-spread".into()))
            .and_then(|x| x.as_f64().or_else(|| x.as_i64().map(|i| i as f64)));
        return Some(NumericStat::Formula {
            base,
            scale,
            spread,
            max_spread,
        });
    }
    None
}

fn parse_crafting(v: Option<&YamlValue>) -> Option<CraftingRecipe> {
    let map = v?.as_mapping()?;
    if let Some(shaped_map) = map
        .get(YamlValue::String("shaped".into()))
        .and_then(|x| x.as_mapping())
    {
        if let Some((_, recipe_val)) = shaped_map.iter().next() {
            let rm = recipe_val.as_mapping()?;
            let amount = rm
                .get(YamlValue::String("amount".into()))
                .and_then(|x| x.as_u64())
                .unwrap_or(1) as u32;
            let mut grid = vec![String::new(); 9];
            if let Some(rows) = rm
                .get(YamlValue::String("input".into()))
                .and_then(|x| x.as_sequence())
            {
                for (r_idx, row) in rows.iter().take(3).enumerate() {
                    if let Some(row_str) = row.as_str() {
                        for (c_idx, token) in row_str.split('|').take(3).enumerate() {
                            let t = token.trim();
                            if !t.is_empty() && !t.eq_ignore_ascii_case("AIR") {
                                grid[r_idx * 3 + c_idx] = t.to_string();
                            }
                        }
                    }
                }
            }
            return Some(CraftingRecipe {
                shaped: true,
                grid,
                output_amount: amount,
            });
        }
    }
    None
}

pub fn item_to_yaml_mapping(item: &ItemDocument, existing_entry: Option<&YamlValue>) -> YamlValue {
    let mut entry_map = existing_entry
        .and_then(|v| v.as_mapping().cloned())
        .unwrap_or_default();

    let mut base = Mapping::new();
    base.insert(YamlValue::String("material".into()), YamlValue::String(item.material.clone()));
    base.insert(YamlValue::String("name".into()), YamlValue::String(item.name.clone()));

    if let Some(t) = item.tier.as_ref().filter(|s| !s.trim().is_empty()) {
        base.insert(YamlValue::String("tier".into()), YamlValue::String(t.clone()));
    }
    if let Some(s) = item.set.as_ref().filter(|s| !s.trim().is_empty()) {
        base.insert(YamlValue::String("set".into()), YamlValue::String(s.clone()));
    }
    if let Some(lvl) = item.required_level {
        base.insert(YamlValue::String("required-level".into()), YamlValue::Number(lvl.into()));
    }
    if !item.required_class.is_empty() {
        base.insert(
            YamlValue::String("required-class".into()),
            YamlValue::Sequence(item.required_class.iter().cloned().map(YamlValue::String).collect()),
        );
    }
    if let Some(sb) = item.soulbound_level {
        base.insert(YamlValue::String("soulbound-level".into()), YamlValue::Number(sb.into()));
    }
    if let Some(cmd) = item.custom_model_data {
        base.insert(YamlValue::String("custom-model-data".into()), YamlValue::Number(cmd.into()));
    }
    if let Some(im) = item.item_model.as_ref().filter(|s| !s.trim().is_empty()) {
        base.insert(YamlValue::String("item-model".into()), YamlValue::String(im.clone()));
    }
    if let Some(dc) = item.dye_color.as_ref().filter(|s| !s.trim().is_empty()) {
        base.insert(YamlValue::String("dye-color".into()), YamlValue::String(dc.clone()));
    }
    if let Some(gc) = item.gem_color.as_ref().filter(|s| !s.trim().is_empty()) {
        base.insert(YamlValue::String("gem-color".into()), YamlValue::String(gc.clone()));
    }

    for (k, stat) in &item.numeric_stats {
        let val = match stat {
            NumericStat::Fixed(f) => serde_yaml::to_value(f).unwrap_or(YamlValue::Null),
            NumericStat::Formula {
                base: b,
                scale,
                spread,
                max_spread,
            } => {
                let mut fm = Mapping::new();
                fm.insert(YamlValue::String("base".into()), serde_yaml::to_value(b).unwrap());
                if let Some(sc) = scale {
                    fm.insert(YamlValue::String("scale".into()), serde_yaml::to_value(sc).unwrap());
                }
                if let Some(sp) = spread {
                    fm.insert(YamlValue::String("spread".into()), serde_yaml::to_value(sp).unwrap());
                }
                if let Some(ms) = max_spread {
                    fm.insert(YamlValue::String("max-spread".into()), serde_yaml::to_value(ms).unwrap());
                }
                YamlValue::Mapping(fm)
            }
        };
        base.insert(YamlValue::String(k.clone()), val);
    }

    if !item.lore.is_empty() {
        base.insert(
            YamlValue::String("lore".into()),
            YamlValue::Sequence(item.lore.iter().cloned().map(YamlValue::String).collect()),
        );
    }
    if !item.gem_sockets.is_empty() {
        base.insert(
            YamlValue::String("gem-sockets".into()),
            YamlValue::Sequence(item.gem_sockets.iter().cloned().map(YamlValue::String).collect()),
        );
    }
    if let Some(up) = &item.upgrade {
        if up.template.is_some() || up.max.is_some() || up.workbench.is_some() {
            let mut um = Mapping::new();
            if let Some(tpl) = &up.template {
                if !tpl.trim().is_empty() {
                    um.insert(YamlValue::String("template".into()), YamlValue::String(tpl.clone()));
                }
            }
            if let Some(mx) = up.max {
                um.insert(YamlValue::String("max".into()), YamlValue::Number(mx.into()));
            }
            if let Some(wb) = up.workbench {
                um.insert(YamlValue::String("workbench".into()), YamlValue::Bool(wb));
            }
            if !um.is_empty() {
                base.insert(YamlValue::String("upgrade".into()), YamlValue::Mapping(um));
            }
        }
    }

    if !item.elements.is_empty() {
        let mut el_root = Mapping::new();
        for (el_name, stats) in &item.elements {
            if stats.is_empty() {
                continue;
            }
            let mut sm = Mapping::new();
            for (sk, sv) in stats {
                sm.insert(
                    YamlValue::String(sk.clone()),
                    serde_yaml::to_value(sv).unwrap_or(YamlValue::Null),
                );
            }
            el_root.insert(YamlValue::String(el_name.clone()), YamlValue::Mapping(sm));
        }
        if !el_root.is_empty() {
            base.insert(YamlValue::String("element".into()), YamlValue::Mapping(el_root));
        }
    }
    if !item.enchants.is_empty() {
        let mut em = Mapping::new();
        for (ek, lvl) in &item.enchants {
            em.insert(YamlValue::String(ek.clone()), YamlValue::Number((*lvl).into()));
        }
        base.insert(YamlValue::String("enchants".into()), YamlValue::Mapping(em));
    }
    if !item.perm_effects.is_empty() {
        let mut pm = Mapping::new();
        for (pk, lvl) in &item.perm_effects {
            pm.insert(YamlValue::String(pk.clone()), YamlValue::Number((*lvl).into()));
        }
        base.insert(YamlValue::String("perm-effects".into()), YamlValue::Mapping(pm));
    }

    if !item.abilities.is_empty() {
        let mut ab_root = Mapping::new();
        for (idx, ab) in item.abilities.iter().enumerate() {
            let ab_key = if ab.id.trim().is_empty() {
                format!("ability{}", idx + 1)
            } else {
                ab.id.clone()
            };
            let mut am = Mapping::new();
            am.insert(YamlValue::String("type".into()), YamlValue::String(ab.skill_type.clone()));
            am.insert(YamlValue::String("mode".into()), YamlValue::String(ab.mode.clone()));
            for (mk, mv) in &ab.modifiers {
                am.insert(
                    YamlValue::String(mk.clone()),
                    serde_yaml::to_value(mv).unwrap_or(YamlValue::Null),
                );
            }
            ab_root.insert(YamlValue::String(ab_key), YamlValue::Mapping(am));
        }
        base.insert(YamlValue::String("ability".into()), YamlValue::Mapping(ab_root));
    }

    if let Some(cr) = &item.crafting {
        if cr.grid.iter().any(|s| !s.trim().is_empty()) {
            let mut cr_root = Mapping::new();
            let mut sub_map = Mapping::new();
            let mut rec = Mapping::new();
            rec.insert(
                YamlValue::String("amount".into()),
                YamlValue::Number(cr.output_amount.max(1).into()),
            );
            let mut rows = Vec::new();
            for r in 0..3 {
                let row_cells: Vec<String> = (0..3)
                    .map(|c| {
                        let v = cr.grid.get(r * 3 + c).map(|s| s.trim()).unwrap_or("");
                        if v.is_empty() {
                            "AIR".to_string()
                        } else {
                            v.to_string()
                        }
                    })
                    .collect();
                rows.push(YamlValue::String(row_cells.join("|")));
            }
            rec.insert(YamlValue::String("input".into()), YamlValue::Sequence(rows));
            sub_map.insert(YamlValue::String("1".into()), YamlValue::Mapping(rec));
            let key = if cr.shaped { "shaped" } else { "shapeless" };
            cr_root.insert(YamlValue::String(key.into()), YamlValue::Mapping(sub_map));
            base.insert(YamlValue::String("crafting".into()), YamlValue::Mapping(cr_root));
        }
    }

    if item.unbreakable {
        base.insert(YamlValue::String("unbreakable".into()), YamlValue::Bool(true));
    }
    if item.hide_flags {
        base.insert(YamlValue::String("hide-enchants".into()), YamlValue::Bool(true));
    }

    // Round-trip preserve extra/custom stats
    for (ek, ev) in &item.extra_stats {
        if let Ok(yv) = serde_yaml::to_value(ev) {
            base.insert(YamlValue::String(ek.clone()), yv);
        }
    }

    entry_map.insert(YamlValue::String("base".into()), YamlValue::Mapping(base));
    YamlValue::Mapping(entry_map)
}

pub fn render_item_yaml(item: &ItemDocument) -> String {
    let mut root = Mapping::new();
    root.insert(
        YamlValue::String(item.id.clone()),
        item_to_yaml_mapping(item, None),
    );
    serde_yaml::to_string(&YamlValue::Mapping(root)).unwrap_or_default()
}

/// Round-trip safe upsert: preserves order of all other items in `<type>.yml`
/// and preserves unknown/custom stats on the updated item.
pub fn upsert_item(plugins_dir: &Path, item: &ItemDocument) -> Result<String> {
    let item_dir = plugins_dir.join("MMOItems").join("item");
    fs::create_dir_all(&item_dir)?;
    let file_name = format!("{}.yml", item.item_type.to_lowercase());
    let file_path = item_dir.join(&file_name);

    let mut root_map = if file_path.exists() {
        let content = fs::read_to_string(&file_path)?;
        match serde_yaml::from_str::<YamlValue>(&content)? {
            YamlValue::Mapping(m) => m,
            _ => Mapping::new(),
        }
    } else {
        Mapping::new()
    };

    let key = YamlValue::String(item.id.clone());
    let existing = root_map.get(&key).cloned();
    let updated_entry = item_to_yaml_mapping(item, existing.as_ref());
    root_map.insert(key, updated_entry);

    let out = serde_yaml::to_string(&YamlValue::Mapping(root_map))?;
    fs::write(&file_path, out)?;
    Ok(file_path.to_string_lossy().to_string())
}

pub fn delete_item(plugins_dir: &Path, item_type: &str, item_id: &str) -> Result<bool> {
    let file_path = plugins_dir
        .join("MMOItems")
        .join("item")
        .join(format!("{}.yml", item_type.to_lowercase()));
    if !file_path.exists() {
        return Ok(false);
    }
    let content = fs::read_to_string(&file_path)?;
    let mut root_map = match serde_yaml::from_str::<YamlValue>(&content)? {
        YamlValue::Mapping(m) => m,
        _ => return Ok(false),
    };
    let removed = root_map.remove(YamlValue::String(item_id.to_string())).is_some();
    if removed {
        let out = serde_yaml::to_string(&YamlValue::Mapping(root_map))?;
        fs::write(&file_path, out)?;
    }
    Ok(removed)
}

/// Synchronizes MythicMobs Skill YAML + MythicLib Skill Wrapper YAML + optional MMOItems Item attachment.
pub fn upsert_skill_bundle(plugins_dir: &Path, input: &SkillBundleInput) -> Result<SkillBundleResult> {
    let slug = input.skill_id.to_lowercase().replace('_', "-");
    let mm_dir = plugins_dir.join("MythicMobs").join("Skills");
    let ml_dir = plugins_dir.join("MythicLib").join("skill");
    fs::create_dir_all(&mm_dir)?;
    fs::create_dir_all(&ml_dir)?;

    let mm_file = mm_dir.join(format!("{}.yml", slug));
    let ml_file = ml_dir.join(format!("{}.yml", slug));

    // 1. Write MythicMobs Skill YAML
    // NOTE: Do NOT auto-inject `Cooldown: <modifier.cooldown>` into MythicMobs!
    // MMOItems/MythicLib handles ability cooldown + Cooldown Reduction + countdown messages natively;
    // duplicating `Cooldown:` inside MythicMobs causes silent cooldown blocking without MMOItems's countdown.
    let mut mm_skill_body = Mapping::new();
    if let Some(cd) = input.cooldown_expr.as_ref().filter(|s| !s.trim().is_empty()) {
        mm_skill_body.insert(YamlValue::String("Cooldown".into()), YamlValue::String(cd.clone()));
    }
    if !input.conditions.is_empty() {
        mm_skill_body.insert(
            YamlValue::String("Conditions".into()),
            YamlValue::Sequence(input.conditions.iter().cloned().map(YamlValue::String).collect()),
        );
    }
    mm_skill_body.insert(
        YamlValue::String("Skills".into()),
        YamlValue::Sequence(input.mechanics.iter().cloned().map(YamlValue::String).collect()),
    );

    let mut mm_root = if mm_file.exists() {
        fs::read_to_string(&mm_file)
            .ok()
            .and_then(|c| serde_yaml::from_str::<YamlValue>(&c).ok())
            .and_then(|v| v.as_mapping().cloned())
            .unwrap_or_default()
    } else {
        Mapping::new()
    };
    mm_root.insert(
        YamlValue::String(input.mythicmobs_skill_id.clone()),
        YamlValue::Mapping(mm_skill_body),
    );
    let mm_yaml = serde_yaml::to_string(&YamlValue::Mapping(mm_root))?;
    fs::write(&mm_file, &mm_yaml)?;

    // 2. Write MythicLib Skill Wrapper YAML (official MythicLib 1.6+ section format: `<SKILL_ID>: { ... }`)
    let canonical_ml_id = input.skill_id.trim().to_uppercase().replace('-', "_");
    let mut ml_body = Mapping::new();
    ml_body.insert(
        YamlValue::String("mythicmobs-skill-id".into()),
        YamlValue::String(input.mythicmobs_skill_id.clone()),
    );
    ml_body.insert(
        YamlValue::String("name".into()),
        YamlValue::String(input.display_name.clone()),
    );
    ml_body.insert(
        YamlValue::String("modifiers".into()),
        YamlValue::Sequence(input.modifiers.iter().cloned().map(YamlValue::String).collect()),
    );
    if !input.lore.is_empty() {
        ml_body.insert(
            YamlValue::String("lore".into()),
            YamlValue::Sequence(input.lore.iter().cloned().map(YamlValue::String).collect()),
        );
    }
    let mut ml_root = Mapping::new();
    ml_root.insert(
        YamlValue::String(canonical_ml_id.clone()),
        YamlValue::Mapping(ml_body),
    );
    let ml_yaml = serde_yaml::to_string(&YamlValue::Mapping(ml_root))?;
    fs::write(&ml_file, &ml_yaml)?;

    // 3. Optionally attach to an MMOItem
    let mut attached_item_file = None;
    if let Some(target) = &input.attach_to_item {
        let ws = load_workspace(plugins_dir, None)?;
        if let Some(mut item) = ws
            .items
            .into_iter()
            .find(|i| i.item_type.eq_ignore_ascii_case(&target.item_type) && i.id == target.item_id)
        {
            let skill_type_key = input.skill_id.to_uppercase().replace('-', "_");
            let mut mods = target.modifier_values.clone();
            for m in &input.modifiers {
                mods.entry(m.clone()).or_insert(match m.as_str() {
                    "damage" => 25.0,
                    "cooldown" => 8.0,
                    "mana" => 15.0,
                    "radius" => 5.0,
                    "duration" => 4.0,
                    _ => 1.0,
                });
            }
            if let Some(existing) = item.abilities.iter_mut().find(|a| a.skill_type == skill_type_key) {
                existing.mode = target.mode.clone();
                existing.modifiers = mods;
            } else {
                let next_id = format!("ability{}", item.abilities.len() + 1);
                item.abilities.push(ItemAbility {
                    id: next_id,
                    skill_type: skill_type_key,
                    mode: target.mode.clone(),
                    modifiers: mods,
                });
            }
            let saved_path = upsert_item(plugins_dir, &item)?;
            attached_item_file = Some(saved_path);
        } else {
            return Err(anyhow!(
                "Target item {}:{} not found when attaching skill bundle",
                target.item_type,
                target.item_id
            ));
        }
    }

    let ml_skill = MythicLibSkill {
        id: input.skill_id.to_uppercase().replace('-', "_"),
        file_name: format!("{}.yml", slug),
        name: input.display_name.clone(),
        mythicmobs_skill_id: input.mythicmobs_skill_id.clone(),
        modifiers: input.modifiers.clone(),
        lore: input.lore.clone(),
        raw_yaml: ml_yaml,
    };

    let mm_skill = MythicMobsSkill {
        id: input.mythicmobs_skill_id.clone(),
        file_name: format!("{}.yml", slug),
        cooldown: input.cooldown_expr.clone(),
        conditions: input.conditions.clone(),
        target_conditions: Vec::new(),
        skills: input.mechanics.clone(),
        raw_yaml: mm_yaml,
    };

    Ok(SkillBundleResult {
        mythicmobs_file: mm_file.to_string_lossy().to_string(),
        mythiclib_file: ml_file.to_string_lossy().to_string(),
        attached_item_file,
        mythiclib_skill: ml_skill,
        mythicmobs_skill: mm_skill,
    })
}

pub fn export_crafting_station_recipe(
    plugins_dir: &Path,
    station_name: &str,
    item: &ItemDocument,
) -> Result<String> {
    let station_dir = plugins_dir.join("MMOItems").join("crafting-stations");
    fs::create_dir_all(&station_dir)?;
    let path = station_dir.join(format!("{}.yml", station_name.to_lowercase()));

    let mut root = if path.exists() {
        fs::read_to_string(&path)
            .ok()
            .and_then(|c| serde_yaml::from_str::<YamlValue>(&c).ok())
            .and_then(|v| v.as_mapping().cloned())
            .unwrap_or_default()
    } else {
        let mut m = Mapping::new();
        m.insert(
            YamlValue::String("name".into()),
            YamlValue::String(format!("&6{}", station_name)),
        );
        m.insert(
            YamlValue::String("layout".into()),
            YamlValue::String("default".into()),
        );
        m
    };

    let mut recipes = root
        .get(YamlValue::String("recipes".into()))
        .and_then(|v| v.as_mapping().cloned())
        .unwrap_or_default();

    let mut rec = Mapping::new();
    let mut output = Mapping::new();
    output.insert(
        YamlValue::String("type".into()),
        YamlValue::String(item.item_type.clone()),
    );
    output.insert(YamlValue::String("id".into()), YamlValue::String(item.id.clone()));
    output.insert(
        YamlValue::String("amount".into()),
        YamlValue::Number(
            item.crafting
                .as_ref()
                .map(|c| c.output_amount.max(1))
                .unwrap_or(1)
                .into(),
        ),
    );
    rec.insert(YamlValue::String("output".into()), YamlValue::Mapping(output));

    let mut counts: IndexMap<String, u32> = IndexMap::new();
    if let Some(cr) = &item.crafting {
        for cell in &cr.grid {
            let trimmed = cell.trim();
            if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("AIR") {
                *counts.entry(trimmed.to_string()).or_insert(0) += 1;
            }
        }
    }
    let ingredients: Vec<YamlValue> = counts
        .into_iter()
        .map(|(k, qty)| {
            if k.starts_with("MMOITEM:") {
                let parts: Vec<&str> = k.split(':').collect();
                if parts.len() >= 3 {
                    return YamlValue::String(format!("mmoitem {} {} {}", parts[1], parts[2], qty));
                }
            }
            YamlValue::String(format!("vanilla {} {}", k, qty))
        })
        .collect();
    rec.insert(
        YamlValue::String("ingredients".into()),
        YamlValue::Sequence(ingredients),
    );

    recipes.insert(
        YamlValue::String(item.id.to_lowercase()),
        YamlValue::Mapping(rec),
    );
    root.insert(YamlValue::String("recipes".into()), YamlValue::Mapping(recipes));
    let out = serde_yaml::to_string(&YamlValue::Mapping(root))?;
    fs::write(&path, out)?;
    Ok(path.to_string_lossy().to_string())
}

/// Scans a local Resource Pack / ItemsAdder / Nexo / Oraxen folder OR `.zip` archive
/// for a matching PNG texture and returns a `data:image/png;base64,...` URI if found.
pub fn resolve_item_texture(
    pack_path: &Path,
    material: &str,
    custom_model_data: Option<i64>,
    item_model: Option<&str>,
) -> Option<String> {
    if !pack_path.exists() {
        return None;
    }
    let mut candidates: Vec<String> = Vec::new();
    if let Some(im) = item_model.filter(|s| !s.trim().is_empty()) {
        let leaf = im.split(':').next_back().unwrap_or(im).to_lowercase();
        candidates.push(leaf);
    }
    if let Some(cmd) = custom_model_data {
        candidates.push(cmd.to_string());
        candidates.push(format!("{}_{}", material.to_lowercase(), cmd));
    }
    candidates.push(material.to_lowercase());

    // Direct .zip Resource Pack support (no extraction required)
    if pack_path.is_file()
        && pack_path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("zip"))
            .unwrap_or(false)
    {
        let file = fs::File::open(pack_path).ok()?;
        let mut archive = zip::ZipArchive::new(file).ok()?;
        for i in 0..archive.len() {
            let Ok(mut entry) = archive.by_index(i) else {
                continue;
            };
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().to_lowercase();
            if !name.ends_with(".png") {
                continue;
            }
            let file_name = name.rsplit('/').next().unwrap_or(&name);
            let stem = file_name.strip_suffix(".png").unwrap_or(file_name);
            if candidates.iter().any(|c| stem == *c || stem.ends_with(c)) {
                let mut bytes = Vec::new();
                if std::io::Read::read_to_end(&mut entry, &mut bytes).is_ok() {
                    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
                    return Some(format!("data:image/png;base64,{}", encoded));
                }
            }
        }
        return None;
    }

    for entry in WalkDir::new(pack_path)
        .max_depth(8)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let is_png = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("png"))
            .unwrap_or(false);
        if !is_png {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_lowercase();
        if candidates.iter().any(|c| stem == *c || stem.ends_with(c)) {
            if let Ok(bytes) = fs::read(path) {
                let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
                return Some(format!("data:image/png;base64,{}", encoded));
            }
        }
    }
    None
}

/// Upserts an Item Set in `plugins/MMOItems/item-sets.yml` while preserving other sets.
pub fn upsert_item_set(plugins_dir: &Path, set: &ItemSet) -> Result<String> {
    let mmo_dir = plugins_dir.join("MMOItems");
    fs::create_dir_all(&mmo_dir)?;
    let path = mmo_dir.join("item-sets.yml");

    let mut root = if path.exists() {
        fs::read_to_string(&path)
            .ok()
            .and_then(|c| serde_yaml::from_str::<YamlValue>(&c).ok())
            .and_then(|v| v.as_mapping().cloned())
            .unwrap_or_default()
    } else {
        Mapping::new()
    };

    let mut sm = Mapping::new();
    sm.insert(YamlValue::String("name".into()), YamlValue::String(set.name.clone()));
    if !set.lore_tag.is_empty() {
        sm.insert(
            YamlValue::String("lore-tag".into()),
            YamlValue::Sequence(set.lore_tag.iter().cloned().map(YamlValue::String).collect()),
        );
    }
    if !set.bonuses.is_empty() {
        let mut bm = Mapping::new();
        for (pieces, stats) in &set.bonuses {
            let mut inner = Mapping::new();
            for (sk, sv) in stats {
                inner.insert(
                    YamlValue::String(sk.clone()),
                    serde_yaml::to_value(sv).unwrap_or(YamlValue::Null),
                );
            }
            if !inner.is_empty() {
                bm.insert(YamlValue::String(pieces.clone()), YamlValue::Mapping(inner));
            }
        }
        if !bm.is_empty() {
            sm.insert(YamlValue::String("bonuses".into()), YamlValue::Mapping(bm));
        }
    }

    let id = set.id.trim().to_uppercase().replace(' ', "_");
    root.insert(YamlValue::String(id), YamlValue::Mapping(sm));
    fs::write(&path, serde_yaml::to_string(&YamlValue::Mapping(root))?)?;
    Ok(path.to_string_lossy().to_string())
}

pub fn delete_item_set(plugins_dir: &Path, set_id: &str) -> Result<bool> {
    let path = plugins_dir.join("MMOItems").join("item-sets.yml");
    if !path.exists() {
        return Ok(false);
    }
    let content = fs::read_to_string(&path)?;
    let mut root = match serde_yaml::from_str::<YamlValue>(&content)? {
        YamlValue::Mapping(m) => m,
        _ => return Ok(false),
    };
    let removed = root.remove(YamlValue::String(set_id.to_string())).is_some();
    if removed {
        fs::write(&path, serde_yaml::to_string(&YamlValue::Mapping(root))?)?;
    }
    Ok(removed)
}

/// Upserts an Item Tier in `plugins/MMOItems/item-tiers.yml` while preserving other tiers.
pub fn upsert_item_tier(plugins_dir: &Path, tier: &ItemTier) -> Result<String> {
    let mmo_dir = plugins_dir.join("MMOItems");
    fs::create_dir_all(&mmo_dir)?;
    let path = mmo_dir.join("item-tiers.yml");

    let mut root = if path.exists() {
        fs::read_to_string(&path)
            .ok()
            .and_then(|c| serde_yaml::from_str::<YamlValue>(&c).ok())
            .and_then(|v| v.as_mapping().cloned())
            .unwrap_or_default()
    } else {
        Mapping::new()
    };

    let id = tier.id.trim().to_uppercase().replace(' ', "_");
    let mut tm = root
        .get(YamlValue::String(id.clone()))
        .and_then(|v| v.as_mapping().cloned())
        .unwrap_or_default();
    tm.insert(YamlValue::String("name".into()), YamlValue::String(tier.name.clone()));

    let mut unid = tm
        .get(YamlValue::String("unidentification".into()))
        .and_then(|v| v.as_mapping().cloned())
        .unwrap_or_default();
    unid.insert(
        YamlValue::String("prefix".into()),
        YamlValue::String(if tier.prefix.trim().is_empty() {
            "&f".into()
        } else {
            tier.prefix.clone()
        }),
    );
    unid.entry(YamlValue::String("name".into()))
        .or_insert_with(|| YamlValue::String("Vật phẩm chưa giám định".into()));
    tm.insert(YamlValue::String("unidentification".into()), YamlValue::Mapping(unid));

    root.insert(YamlValue::String(id), YamlValue::Mapping(tm));
    fs::write(&path, serde_yaml::to_string(&YamlValue::Mapping(root))?)?;
    Ok(path.to_string_lossy().to_string())
}

pub fn delete_item_tier(plugins_dir: &Path, tier_id: &str) -> Result<bool> {
    let path = plugins_dir.join("MMOItems").join("item-tiers.yml");
    if !path.exists() {
        return Ok(false);
    }
    let content = fs::read_to_string(&path)?;
    let mut root = match serde_yaml::from_str::<YamlValue>(&content)? {
        YamlValue::Mapping(m) => m,
        _ => return Ok(false),
    };
    let removed = root.remove(YamlValue::String(tier_id.to_string())).is_some();
    if removed {
        fs::write(&path, serde_yaml::to_string(&YamlValue::Mapping(root))?)?;
    }
    Ok(removed)
}

pub fn save_lore_format(plugins_dir: &Path, lines: &[String]) -> Result<String> {
    let mmo_dir = plugins_dir.join("MMOItems");
    fs::create_dir_all(&mmo_dir)?;
    let path = mmo_dir.join("lore-format.yml");
    let mut root = Mapping::new();
    root.insert(
        YamlValue::String("lore-format".into()),
        YamlValue::Sequence(lines.iter().cloned().map(YamlValue::String).collect()),
    );
    fs::write(&path, serde_yaml::to_string(&YamlValue::Mapping(root))?)?;
    Ok(path.to_string_lossy().to_string())
}

/// Converts a Windows drive path (`D:\foo\bar`) into WSL path (`/mnt/d/foo/bar`) when running on Linux,
/// or leaves native paths untouched.
pub fn normalize_cross_os_path(raw: &str) -> PathBuf {
    let trimmed = raw.trim().trim_matches('"');
    #[cfg(unix)]
    {
        let bytes = trimmed.as_bytes();
        if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/') {
            let drive = (bytes[0] as char).to_ascii_lowercase();
            let rest = trimmed[3..].replace('\\', "/");
            return PathBuf::from(format!("/mnt/{}/{}", drive, rest));
        }
    }
    PathBuf::from(trimmed)
}

/// Writes the currently active workspace path into a shared state file so `itemforge-mcp`
/// automatically follows workspace switches made in the Desktop App.
pub fn write_active_workspace_state(state_file: &Path, plugins_dir: &Path) -> Result<()> {
    if let Some(parent) = state_file.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    let payload = serde_json::json!({
        "workspace_path": plugins_dir.to_string_lossy().to_string()
    });
    fs::write(state_file, serde_json::to_string_pretty(&payload)?)?;
    Ok(())
}

pub fn read_active_workspace_state(state_file: &Path) -> Option<PathBuf> {
    let content = fs::read_to_string(state_file).ok()?;
    let val: serde_json::Value = serde_json::from_str(&content).ok()?;
    let raw = val.get("workspace_path")?.as_str()?;
    if raw.trim().is_empty() {
        return None;
    }
    let p = normalize_cross_os_path(raw);
    if p.exists() {
        Some(p)
    } else {
        None
    }
}

fn load_tiers(path: &Path) -> Vec<ItemTier> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(YamlValue::Mapping(map)) = serde_yaml::from_str::<YamlValue>(&content) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (k, v) in map {
        let Some(id) = k.as_str() else { continue };
        let m = v.as_mapping();
        let name = m
            .and_then(|x| x.get(YamlValue::String("name".into())))
            .and_then(|x| x.as_str())
            .unwrap_or(id)
            .to_string();
        let prefix = m
            .and_then(|x| x.get(YamlValue::String("unidentification".into())))
            .and_then(|x| x.as_mapping())
            .and_then(|x| x.get(YamlValue::String("prefix".into())))
            .and_then(|x| x.as_str())
            .unwrap_or("&f")
            .to_string();
        out.push(ItemTier {
            id: id.to_string(),
            name,
            prefix,
        });
    }
    out
}

fn load_sets(path: &Path) -> Vec<ItemSet> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(YamlValue::Mapping(map)) = serde_yaml::from_str::<YamlValue>(&content) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (k, v) in map {
        let Some(id) = k.as_str() else { continue };
        let m = v.as_mapping();
        let name = m
            .and_then(|x| x.get(YamlValue::String("name".into())))
            .and_then(|x| x.as_str())
            .unwrap_or(id)
            .to_string();
        let lore_tag = m
            .and_then(|x| x.get(YamlValue::String("lore-tag".into())))
            .and_then(|x| x.as_sequence())
            .map(|seq| {
                seq.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let mut bonuses: IndexMap<String, IndexMap<String, f64>> = IndexMap::new();
        if let Some(bm) = m
            .and_then(|x| x.get(YamlValue::String("bonuses".into())))
            .and_then(|x| x.as_mapping())
        {
            for (pk, pv) in bm {
                let pieces = match pk {
                    YamlValue::String(s) => s.clone(),
                    YamlValue::Number(n) => n.to_string(),
                    _ => continue,
                };
                if let Some(stat_map) = pv.as_mapping() {
                    let mut inner = IndexMap::new();
                    for (sk, sv) in stat_map {
                        if let (Some(sks), Some(num)) = (
                            sk.as_str(),
                            sv.as_f64().or_else(|| sv.as_i64().map(|i| i as f64)),
                        ) {
                            inner.insert(sks.to_string(), num);
                        }
                    }
                    if !inner.is_empty() {
                        bonuses.insert(pieces, inner);
                    }
                }
            }
        }
        out.push(ItemSet {
            id: id.to_string(),
            name,
            lore_tag,
            bonuses,
        });
    }
    out
}

fn load_upgrade_templates(path: &Path) -> Vec<UpgradeTemplate> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(YamlValue::Mapping(map)) = serde_yaml::from_str::<YamlValue>(&content) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (k, v) in map {
        let Some(id) = k.as_str() else { continue };
        let mut modifiers = IndexMap::new();
        if let Some(mods) = v
            .as_mapping()
            .and_then(|m| m.get(YamlValue::String("modifier".into())))
            .and_then(|m| m.as_mapping())
        {
            for (mk, mv) in mods {
                if let Some(mks) = mk.as_str() {
                    let val = mv
                        .as_f64()
                        .or_else(|| {
                            mv.as_mapping()
                                .and_then(|x| x.get(YamlValue::String("value".into())))
                                .and_then(|x| x.as_f64())
                        })
                        .unwrap_or(0.0);
                    modifiers.insert(mks.to_string(), val);
                }
            }
        }
        out.push(UpgradeTemplate {
            id: id.to_string(),
            modifiers,
        });
    }
    out
}

fn load_custom_stats(path: &Path) -> Vec<CustomStatDef> {
    let Ok(content) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(YamlValue::Mapping(map)) = serde_yaml::from_str::<YamlValue>(&content) else {
        return Vec::new();
    };
    let inner = map
        .get(YamlValue::String("custom-stats".into()))
        .and_then(|v| v.as_mapping())
        .unwrap_or(&map);
    let mut out = Vec::new();
    for (k, v) in inner {
        let Some(id) = k.as_str() else { continue };
        let m = v.as_mapping();
        let name = m
            .and_then(|x| x.get(YamlValue::String("name".into())))
            .and_then(|x| x.as_str())
            .unwrap_or(id)
            .to_string();
        let stat_type = m
            .and_then(|x| x.get(YamlValue::String("type".into())))
            .and_then(|x| x.as_str())
            .unwrap_or("DOUBLE")
            .to_string();
        let lore_format = m
            .and_then(|x| x.get(YamlValue::String("lore-format".into())))
            .and_then(|x| x.as_str())
            .map(String::from);
        out.push(CustomStatDef {
            id: id.to_string(),
            key: id.to_lowercase().replace('_', "-"),
            name,
            stat_type,
            lore_format,
        });
    }
    out
}

fn load_lore_format(path: &Path) -> Vec<String> {
    if let Ok(content) = fs::read_to_string(path) {
        if let Ok(YamlValue::Mapping(map)) = serde_yaml::from_str::<YamlValue>(&content) {
            if let Some(seq) = map
                .get(YamlValue::String("lore-format".into()))
                .and_then(|v| v.as_sequence())
            {
                let lines: Vec<String> = seq
                    .iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect();
                if !lines.is_empty() {
                    return lines;
                }
            }
        }
    }
    vec![
        "&8[ {tier} &8] &7{item-type}".into(),
        "&8&m--------------------------".into(),
        "{attack-damage}".into(),
        "{attack-speed}".into(),
        "{critical-strike-chance}".into(),
        "{critical-strike-power}".into(),
        "{skill-damage}".into(),
        "{armor}".into(),
        "{max-health}".into(),
        "{defense}".into(),
        "{ability}".into(),
        "{gem-stones}".into(),
        "{set}".into(),
        "{lore}".into(),
        "{required-level}".into(),
    ]
}

fn load_mythiclib_skills(dir: &Path) -> Vec<MythicLibSkill> {
    let mut out = Vec::new();
    if !dir.exists() {
        return out;
    }
    let parse_ml_section = |id: String, file_name: String, map: &Mapping, raw_yaml: String| -> MythicLibSkill {
        let name = map
            .get(YamlValue::String("name".into()))
            .and_then(|x| x.as_str())
            .unwrap_or(&id)
            .to_string();
        let mm_id = map
            .get(YamlValue::String("mythicmobs-skill-id".into()))
            .and_then(|x| x.as_str())
            .or_else(|| {
                map.get(YamlValue::String("source".into()))
                    .and_then(|x| x.as_str())
                    .and_then(|s| s.strip_prefix("mythicmobs:"))
            })
            .unwrap_or("")
            .to_string();
        let modifiers = map
            .get(YamlValue::String("modifiers".into()))
            .and_then(|x| x.as_sequence())
            .map(|seq| {
                seq.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let lore = map
            .get(YamlValue::String("lore".into()))
            .and_then(|x| x.as_sequence())
            .map(|seq| {
                seq.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        MythicLibSkill {
            id,
            file_name,
            name,
            mythicmobs_skill_id: mm_id,
            modifiers,
            lore,
            raw_yaml,
        }
    };

    for entry in WalkDir::new(dir).max_depth(3).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if !path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("yml") || e.eq_ignore_ascii_case("yaml"))
            .unwrap_or(false)
        {
            continue;
        }
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };
        let Ok(YamlValue::Mapping(map)) = serde_yaml::from_str::<YamlValue>(&content) else {
            continue;
        };
        let file_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("skill");

        // Support BOTH official MythicLib section format (`SKILL_ID: { mythicmobs-skill-id: ... }`)
        // AND legacy flat root format (`mythicmobs-skill-id: ...`)
        let is_flat = map.contains_key(YamlValue::String("mythicmobs-skill-id".into()))
            || map.contains_key(YamlValue::String("source".into()));

        if is_flat {
            let id = stem.to_uppercase().replace('-', "_");
            out.push(parse_ml_section(id, file_name, &map, content));
        } else {
            for (k, v) in &map {
                let Some(skill_key) = k.as_str() else { continue };
                if skill_key == "extra-skills" {
                    continue;
                }
                if let Some(sub_map) = v.as_mapping() {
                    let mut single = Mapping::new();
                    single.insert(YamlValue::String(skill_key.to_string()), v.clone());
                    let single_yaml = serde_yaml::to_string(&YamlValue::Mapping(single))
                        .unwrap_or_else(|_| content.clone());
                    out.push(parse_ml_section(
                        skill_key.to_uppercase().replace('-', "_"),
                        file_name.clone(),
                        sub_map,
                        single_yaml,
                    ));
                }
            }
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

fn load_mythicmobs_skills(dir: &Path) -> Vec<MythicMobsSkill> {
    let mut out = Vec::new();
    if !dir.exists() {
        return out;
    }
    for entry in WalkDir::new(dir).max_depth(4).into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        if !path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("yml") || e.eq_ignore_ascii_case("yaml"))
            .unwrap_or(false)
        {
            continue;
        }
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };
        let Ok(YamlValue::Mapping(map)) = serde_yaml::from_str::<YamlValue>(&content) else {
            continue;
        };
        let file_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_string();
        for (k, v) in map {
            let Some(id) = k.as_str() else { continue };
            let Some(m) = v.as_mapping() else { continue };
            let cooldown = m
                .get(YamlValue::String("Cooldown".into()))
                .and_then(|x| match x {
                    YamlValue::String(s) => Some(s.clone()),
                    YamlValue::Number(n) => Some(n.to_string()),
                    _ => None,
                });
            let get_list = |key: &str| -> Vec<String> {
                m.get(YamlValue::String(key.into()))
                    .and_then(|x| x.as_sequence())
                    .map(|seq| {
                        seq.iter()
                            .filter_map(|x| x.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let skills = get_list("Skills");
            let conditions = get_list("Conditions");
            let target_conditions = get_list("TargetConditions");
            let mut single = Mapping::new();
            single.insert(YamlValue::String(id.to_string()), v.clone());
            let raw_yaml = serde_yaml::to_string(&YamlValue::Mapping(single)).unwrap_or_default();
            out.push(MythicMobsSkill {
                id: id.to_string(),
                file_name: file_name.clone(),
                cooldown,
                conditions,
                target_conditions,
                skills,
                raw_yaml,
            });
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}
