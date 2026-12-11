use crate::models::*;
use crate::workspace::upsert_item;
use anyhow::Result;
use std::collections::BTreeMap;
use std::path::Path;

fn stat_val(item: &ItemDocument, key: &str) -> f64 {
    item.numeric_stats
        .get(key)
        .map(|s| s.effective_value())
        .unwrap_or(0.0)
}

fn tier_weight(tier: &str) -> f64 {
    match tier.to_uppercase().as_str() {
        "COMMON" => 1.0,
        "UNCOMMON" => 1.15,
        "RARE" => 1.35,
        "EPIC" => 1.6,
        "LEGENDARY" => 1.9,
        "MYTHIC" => 2.25,
        _ => 1.2,
    }
}

pub fn compute_item_metrics(item: &ItemDocument) -> ItemBalanceMetrics {
    let dmg = stat_val(item, "attack-damage");
    let spd = stat_val(item, "attack-speed");
    let effective_spd = if spd > 0.0 { spd } else if dmg > 0.0 { 1.6 } else { 0.0 };
    let crit_chance = (stat_val(item, "critical-strike-chance") / 100.0).clamp(0.0, 1.0);
    let crit_power = 1.5 + (stat_val(item, "critical-strike-power") / 100.0);
    let skill_dmg_bonus = stat_val(item, "skill-damage") + stat_val(item, "magic-damage");

    let dps = dmg * effective_spd;
    let crit_dps = dps * (1.0 - crit_chance + crit_chance * crit_power);

    let max_hp = stat_val(item, "max-health");
    let armor = stat_val(item, "armor");
    let defense = stat_val(item, "defense");
    let dmg_red = (stat_val(item, "damage-reduction") / 100.0).clamp(0.0, 0.75);
    // MythicLib-style EHP approximation
    let base_hp = 20.0 + max_hp;
    let mit = 1.0 + (defense / 100.0) + (armor * 0.04);
    let effective_hp = (base_hp * mit) / (1.0 - dmg_red).max(0.25);

    let tier = item
        .tier
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "NONE".into());
    let req_level = item.required_level.unwrap_or(1).max(1);
    let ability_count = item.abilities.len();

    let power_score = crit_dps * 1.4
        + skill_dmg_bonus * 0.6
        + (effective_hp - 20.0).max(0.0) * 0.55
        + (ability_count as f64) * 12.0;

    ItemBalanceMetrics {
        item_id: item.id.clone(),
        item_type: item.item_type.clone(),
        name: item.name.clone(),
        tier,
        required_level: req_level,
        attack_damage: round2(dmg),
        attack_speed: round2(effective_spd),
        dps: round2(dps),
        crit_dps: round2(crit_dps),
        effective_hp: round2(effective_hp),
        defense: round2(defense),
        ability_count,
        power_score: round2(power_score),
        expected_power: 0.0,
        deviation_pct: 0.0,
        status: "balanced".into(),
    }
}

pub fn analyze_balance(ws: &WorkspaceData, item_type: &str) -> BalanceReport {
    let target_type = item_type.to_uppercase();
    let filtered: Vec<&ItemDocument> = ws
        .items
        .iter()
        .filter(|i| target_type == "ALL" || i.item_type.eq_ignore_ascii_case(&target_type))
        .collect();

    let mut metrics: Vec<ItemBalanceMetrics> = filtered.iter().map(|i| compute_item_metrics(i)).collect();

    // Compute baseline power per (level + tier weight) using median ratio to be robust against outliers
    let mut ratios: Vec<f64> = metrics
        .iter()
        .filter(|m| m.power_score > 0.0)
        .map(|m| m.power_score / ((m.required_level as f64 + 5.0) * tier_weight(&m.tier)))
        .collect();
    ratios.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let baseline_k = if ratios.is_empty() {
        1.5
    } else {
        ratios[ratios.len() / 2]
    };

    let mut outliers = Vec::new();
    for m in &mut metrics {
        let expected = ((m.required_level as f64 + 5.0) * tier_weight(&m.tier) * baseline_k).max(1.0);
        let dev = ((m.power_score - expected) / expected) * 100.0;
        m.expected_power = round2(expected);
        m.deviation_pct = round2(dev);
        if dev >= 35.0 {
            m.status = "overpowered".into();
            outliers.push(m.clone());
        } else if dev <= -35.0 {
            m.status = "underpowered".into();
            outliers.push(m.clone());
        } else {
            m.status = "balanced".into();
        }
    }

    // Group tier summaries
    let mut by_tier: BTreeMap<String, Vec<&ItemBalanceMetrics>> = BTreeMap::new();
    for m in &metrics {
        by_tier.entry(m.tier.clone()).or_default().push(m);
    }

    let tier_summaries: Vec<TierSummary> = by_tier
        .into_iter()
        .map(|(tier, group)| {
            let count = group.len();
            let min_level = group.iter().map(|g| g.required_level).min().unwrap_or(0);
            let max_level = group.iter().map(|g| g.required_level).max().unwrap_or(0);
            let min_dps = group
                .iter()
                .map(|g| g.dps)
                .fold(f64::INFINITY, f64::min);
            let max_dps = group
                .iter()
                .map(|g| g.dps)
                .fold(0.0_f64, f64::max);
            let avg_dps = group.iter().map(|g| g.dps).sum::<f64>() / (count as f64);
            let avg_power = group.iter().map(|g| g.power_score).sum::<f64>() / (count as f64);
            TierSummary {
                tier,
                count,
                min_level,
                max_level,
                min_dps: round2(if min_dps.is_finite() { min_dps } else { 0.0 }),
                avg_dps: round2(avg_dps),
                max_dps: round2(max_dps),
                avg_power: round2(avg_power),
            }
        })
        .collect();

    BalanceReport {
        item_type: target_type,
        total_items: metrics.len(),
        items: metrics,
        tier_summaries,
        outliers,
    }
}

pub fn preview_bulk_adjust(ws: &WorkspaceData, req: &BulkAdjustRequest) -> Vec<BulkAdjustDiff> {
    let factor = 1.0 + (req.percent_delta / 100.0);
    let stat_key = req.stat_key.to_lowercase().replace('_', "-");
    let mut diffs = Vec::new();

    for item in &ws.items {
        if req.item_type != "ALL" && !item.item_type.eq_ignore_ascii_case(&req.item_type) {
            continue;
        }
        if let Some(tf) = req.tier_filter.as_ref().filter(|s| !s.trim().is_empty() && *s != "ALL") {
            let item_tier = item.tier.as_deref().unwrap_or("");
            if !item_tier.eq_ignore_ascii_case(tf) {
                continue;
            }
        }
        if let Some(stat) = item.numeric_stats.get(&stat_key) {
            let old_val = stat.effective_value();
            let new_val = round2(old_val * factor);
            diffs.push(BulkAdjustDiff {
                item_id: item.id.clone(),
                item_type: item.item_type.clone(),
                stat_key: stat_key.clone(),
                old_value: round2(old_val),
                new_value: new_val,
            });
        }
    }
    diffs
}

pub fn apply_bulk_adjust(
    plugins_dir: &Path,
    ws: &WorkspaceData,
    req: &BulkAdjustRequest,
) -> Result<Vec<BulkAdjustDiff>> {
    let factor = 1.0 + (req.percent_delta / 100.0);
    let stat_key = req.stat_key.to_lowercase().replace('_', "-");
    let mut diffs = Vec::new();

    for item in &ws.items {
        if req.item_type != "ALL" && !item.item_type.eq_ignore_ascii_case(&req.item_type) {
            continue;
        }
        if let Some(tf) = req.tier_filter.as_ref().filter(|s| !s.trim().is_empty() && *s != "ALL") {
            let item_tier = item.tier.as_deref().unwrap_or("");
            if !item_tier.eq_ignore_ascii_case(tf) {
                continue;
            }
        }
        if let Some(stat) = item.numeric_stats.get(&stat_key) {
            let mut updated = item.clone();
            let old_val = stat.effective_value();
            let new_stat = match stat {
                NumericStat::Fixed(v) => NumericStat::Fixed(round2(*v * factor)),
                NumericStat::Formula {
                    base,
                    scale,
                    spread,
                    max_spread,
                } => NumericStat::Formula {
                    base: round2(*base * factor),
                    scale: *scale,
                    spread: *spread,
                    max_spread: *max_spread,
                },
            };
            let new_val = new_stat.effective_value();
            updated.numeric_stats.insert(stat_key.clone(), new_stat);
            upsert_item(plugins_dir, &updated)?;
            diffs.push(BulkAdjustDiff {
                item_id: item.id.clone(),
                item_type: item.item_type.clone(),
                stat_key: stat_key.clone(),
                old_value: round2(old_val),
                new_value: round2(new_val),
            });
        }
    }
    Ok(diffs)
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
