use crate::models::*;
use crate::workspace::{item_to_yaml_mapping, load_workspace, upsert_item};
use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use serde_yaml::{Mapping, Value as YamlValue};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackExportReport {
    pub pack_name: String,
    pub out_path: String,
    pub item_count: usize,
    pub mythiclib_skill_count: usize,
    pub mythicmobs_skill_count: usize,
    pub set_filter: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackImportReport {
    pub pack_name: String,
    pub items_imported: usize,
    pub mythiclib_skills_imported: usize,
    pub mythicmobs_skills_imported: usize,
    pub tiers_merged: usize,
    pub sets_merged: usize,
}

/// Exports either a specific Item Set (with all linked MythicLib & MythicMobs skills + tier/set defs)
/// or the entire workspace into a single self-contained `.ifpack.yml` file.
pub fn export_pack(
    ws: &WorkspaceData,
    pack_name: &str,
    set_filter: Option<&str>,
    out_path: &Path,
) -> Result<PackExportReport> {
    let filter_norm = set_filter
        .map(|s| s.trim())
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("ALL"));

    let selected_items: Vec<&ItemDocument> = ws
        .items
        .iter()
        .filter(|it| match filter_norm {
            Some(sf) => it.set.as_deref().unwrap_or("").eq_ignore_ascii_case(sf),
            None => true,
        })
        .collect();

    // Collect referenced tiers, sets, MythicLib skills, and MythicMobs skills
    let mut used_tiers = BTreeSet::new();
    let mut used_sets = BTreeSet::new();
    let mut used_ml_skills = BTreeSet::new();
    let mut used_mm_skills = BTreeSet::new();

    for it in &selected_items {
        if let Some(t) = it.tier.as_ref().filter(|s| !s.trim().is_empty()) {
            used_tiers.insert(t.to_uppercase());
        }
        if let Some(s) = it.set.as_ref().filter(|s| !s.trim().is_empty()) {
            used_sets.insert(s.to_uppercase());
        }
        for ab in &it.abilities {
            used_ml_skills.insert(ab.skill_type.to_uppercase().replace('-', "_"));
        }
    }

    // If exporting full workspace (no set filter), include all skills, tiers, and sets
    let ml_skills: Vec<&MythicLibSkill> = ws
        .mythiclib_skills
        .iter()
        .filter(|sk| filter_norm.is_none() || used_ml_skills.contains(&sk.id.to_uppercase()))
        .collect();

    for ml in &ml_skills {
        if !ml.mythicmobs_skill_id.trim().is_empty() {
            used_mm_skills.insert(ml.mythicmobs_skill_id.clone());
        }
    }

    let mm_skills: Vec<&MythicMobsSkill> = ws
        .mythicmobs_skills
        .iter()
        .filter(|sk| filter_norm.is_none() || used_mm_skills.contains(&sk.id))
        .collect();

    let mut root = Mapping::new();
    root.insert(
        YamlValue::String("format".into()),
        YamlValue::String("pufferfish-itemforge-pack/v1".into()),
    );
    root.insert(
        YamlValue::String("pack_name".into()),
        YamlValue::String(pack_name.to_string()),
    );
    if let Some(sf) = filter_norm {
        root.insert(
            YamlValue::String("set_filter".into()),
            YamlValue::String(sf.to_string()),
        );
    }

    // Tiers section
    let mut tiers_map = Mapping::new();
    for tr in &ws.tiers {
        if filter_norm.is_none() || used_tiers.contains(&tr.id.to_uppercase()) {
            let mut tm = Mapping::new();
            tm.insert(YamlValue::String("name".into()), YamlValue::String(tr.name.clone()));
            let mut unid = Mapping::new();
            unid.insert(YamlValue::String("prefix".into()), YamlValue::String(tr.prefix.clone()));
            tm.insert(YamlValue::String("unidentification".into()), YamlValue::Mapping(unid));
            tiers_map.insert(YamlValue::String(tr.id.clone()), YamlValue::Mapping(tm));
        }
    }
    if !tiers_map.is_empty() {
        root.insert(YamlValue::String("tiers".into()), YamlValue::Mapping(tiers_map));
    }

    // Sets section
    let mut sets_map = Mapping::new();
    for st in &ws.sets {
        if filter_norm.is_none() || used_sets.contains(&st.id.to_uppercase()) {
            let mut sm = Mapping::new();
            sm.insert(YamlValue::String("name".into()), YamlValue::String(st.name.clone()));
            if !st.lore_tag.is_empty() {
                sm.insert(
                    YamlValue::String("lore-tag".into()),
                    YamlValue::Sequence(st.lore_tag.iter().cloned().map(YamlValue::String).collect()),
                );
            }
            sets_map.insert(YamlValue::String(st.id.clone()), YamlValue::Mapping(sm));
        }
    }
    if !sets_map.is_empty() {
        root.insert(YamlValue::String("sets".into()), YamlValue::Mapping(sets_map));
    }

    // MythicMobs skills (file_name -> raw yaml string)
    let mut mm_map = Mapping::new();
    for mm in &mm_skills {
        let fname = if mm.file_name.is_empty() {
            format!("{}.yml", mm.id.to_lowercase())
        } else {
            mm.file_name.clone()
        };
        let entry = mm_map
            .entry(YamlValue::String(fname))
            .or_insert_with(|| YamlValue::String(String::new()));
        if let YamlValue::String(s) = entry {
            if !s.is_empty() {
                s.push('\n');
            }
            s.push_str(&mm.raw_yaml);
        }
    }
    if !mm_map.is_empty() {
        root.insert(
            YamlValue::String("mythicmobs_skills".into()),
            YamlValue::Mapping(mm_map),
        );
    }

    // MythicLib skills (file_name -> raw yaml string)
    let mut ml_map = Mapping::new();
    for ml in &ml_skills {
        let fname = if ml.file_name.is_empty() {
            format!("{}.yml", ml.id.to_lowercase().replace('_', "-"))
        } else {
            ml.file_name.clone()
        };
        ml_map.insert(
            YamlValue::String(fname),
            YamlValue::String(ml.raw_yaml.clone()),
        );
    }
    if !ml_map.is_empty() {
        root.insert(
            YamlValue::String("mythiclib_skills".into()),
            YamlValue::Mapping(ml_map),
        );
    }

    // MMOItems grouped by item_type -> item_id -> entry
    let mut mmo_map = Mapping::new();
    for it in &selected_items {
        let type_entry = mmo_map
            .entry(YamlValue::String(it.item_type.clone()))
            .or_insert_with(|| YamlValue::Mapping(Mapping::new()));
        if let YamlValue::Mapping(type_items) = type_entry {
            type_items.insert(
                YamlValue::String(it.id.clone()),
                item_to_yaml_mapping(it, None),
            );
        }
    }
    if !mmo_map.is_empty() {
        root.insert(YamlValue::String("mmoitems".into()), YamlValue::Mapping(mmo_map));
    }

    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let yaml_out = serde_yaml::to_string(&YamlValue::Mapping(root))?;
    fs::write(out_path, yaml_out)?;

    Ok(PackExportReport {
        pack_name: pack_name.to_string(),
        out_path: out_path.to_string_lossy().to_string(),
        item_count: selected_items.len(),
        mythiclib_skill_count: ml_skills.len(),
        mythicmobs_skill_count: mm_skills.len(),
        set_filter: filter_norm.map(String::from),
    })
}

/// Imports a `.ifpack.yml` bundle into a server's `plugins/` directory, safely merging
/// into existing MMOItems / MythicLib / MythicMobs files without wiping untouched entries.
pub fn import_pack(plugins_dir: &Path, pack_path: &Path) -> Result<PackImportReport> {
    let raw = fs::read_to_string(pack_path)
        .with_context(|| format!("Cannot read pack file: {}", pack_path.display()))?;
    let val: YamlValue = serde_yaml::from_str(&raw).context("Invalid pack YAML")?;
    let root = val
        .as_mapping()
        .ok_or_else(|| anyhow!("Pack root must be a YAML mapping"))?;

    let pack_name = root
        .get(YamlValue::String("pack_name".into()))
        .and_then(|v| v.as_str())
        .unwrap_or("unnamed-pack")
        .to_string();

    let mut tiers_merged = 0usize;
    let mut sets_merged = 0usize;
    let mut mm_imported = 0usize;
    let mut ml_imported = 0usize;
    let mut items_imported = 0usize;

    let mmo_dir = plugins_dir.join("MMOItems");
    fs::create_dir_all(mmo_dir.join("item"))?;

    if let Some(tiers) = root
        .get(YamlValue::String("tiers".into()))
        .and_then(|v| v.as_mapping())
    {
        tiers_merged = merge_yaml_file(&mmo_dir.join("item-tiers.yml"), tiers)?;
    }

    if let Some(sets) = root
        .get(YamlValue::String("sets".into()))
        .and_then(|v| v.as_mapping())
    {
        sets_merged = merge_yaml_file(&mmo_dir.join("item-sets.yml"), sets)?;
    }

    if let Some(mm_map) = root
        .get(YamlValue::String("mythicmobs_skills".into()))
        .and_then(|v| v.as_mapping())
    {
        let mm_dir = plugins_dir.join("MythicMobs").join("Skills");
        fs::create_dir_all(&mm_dir)?;
        for (k, v) in mm_map {
            if let (Some(fname), Some(content)) = (k.as_str(), v.as_str()) {
                fs::write(mm_dir.join(fname), content)?;
                mm_imported += 1;
            }
        }
    }

    if let Some(ml_map) = root
        .get(YamlValue::String("mythiclib_skills".into()))
        .and_then(|v| v.as_mapping())
    {
        let ml_dir = plugins_dir.join("MythicLib").join("skill");
        fs::create_dir_all(&ml_dir)?;
        for (k, v) in ml_map {
            if let (Some(fname), Some(content)) = (k.as_str(), v.as_str()) {
                fs::write(ml_dir.join(fname), content)?;
                ml_imported += 1;
            }
        }
    }

    if let Some(mmo_map) = root
        .get(YamlValue::String("mmoitems".into()))
        .and_then(|v| v.as_mapping())
    {
        for (type_k, type_v) in mmo_map {
            let Some(item_type) = type_k.as_str() else { continue };
            let Some(items_map) = type_v.as_mapping() else { continue };
            for (id_k, entry_v) in items_map {
                let Some(id) = id_k.as_str() else { continue };
                let doc = crate::workspace::parse_item_entry(id, item_type, "", entry_v)?;
                upsert_item(plugins_dir, &doc)?;
                items_imported += 1;
            }
        }
    }

    // Touch load_workspace check to confirm consistency
    let _ = load_workspace(plugins_dir, None)?;

    Ok(PackImportReport {
        pack_name,
        items_imported,
        mythiclib_skills_imported: ml_imported,
        mythicmobs_skills_imported: mm_imported,
        tiers_merged,
        sets_merged,
    })
}

fn merge_yaml_file(target_path: &Path, incoming: &Mapping) -> Result<usize> {
    let mut existing = if target_path.exists() {
        let content = fs::read_to_string(target_path)?;
        serde_yaml::from_str::<YamlValue>(&content)
            .ok()
            .and_then(|v| v.as_mapping().cloned())
            .unwrap_or_default()
    } else {
        Mapping::new()
    };

    let mut count = 0usize;
    for (k, v) in incoming {
        existing.insert(k.clone(), v.clone());
        count += 1;
    }
    fs::write(target_path, serde_yaml::to_string(&YamlValue::Mapping(existing))?)?;
    Ok(count)
}
