pub mod balance;
pub mod jar_extractor;
pub mod models;
pub mod pack;
pub mod schema;
pub mod tooltip;
pub mod validator;
pub mod workspace;

pub use balance::{analyze_balance, apply_bulk_adjust, compute_item_metrics, preview_bulk_adjust};
pub use jar_extractor::extract_schema_from_jar;
pub use models::*;
pub use pack::{export_pack, export_pack_selective, import_pack, PackExportFilter, PackExportReport, PackImportReport};
pub use schema::SchemaRegistry;
pub use tooltip::{parse_mc_line, render_item_tooltip};
pub use validator::{validate_item, validate_workspace};
pub use workspace::{
    delete_item, delete_item_set, delete_item_tier, export_crafting_station_recipe, load_workspace,
    normalize_cross_os_path, parse_item_yaml, read_active_workspace_state, render_item_yaml,
    resolve_item_texture, save_lore_format, upsert_item, upsert_item_set, upsert_item_tier,
    upsert_skill_bundle, write_active_workspace_state,
};

#[cfg(test)]
mod tests {
    use super::*;
    use indexmap::IndexMap;
    use std::fs;
    use tempfile::tempdir;

    fn setup_temp_workspace() -> tempfile::TempDir {
        let dir = tempdir().unwrap();
        let plugins = dir.path().join("plugins");
        fs::create_dir_all(plugins.join("MMOItems/item")).unwrap();
        fs::create_dir_all(plugins.join("MythicLib/skill")).unwrap();
        fs::create_dir_all(plugins.join("MythicMobs/Skills")).unwrap();

        fs::write(
            plugins.join("MMOItems/item-tiers.yml"),
            "COMMON:\n  name: '&fCommon'\nLEGENDARY:\n  name: '<gradient:#F59E0B:#EF4444>Legendary</gradient>'\n",
        )
        .unwrap();

        fs::write(
            plugins.join("MMOItems/lore-format.yml"),
            "lore-format:\n  - '&8[ {tier} &8] &7{item-type}'\n  - '{attack-damage}'\n  - '{critical-strike-chance}'\n  - '{lore}'\n",
        )
        .unwrap();

        fs::write(
            plugins.join("MMOItems/item/sword.yml"),
            r#"FIRST_BLADE:
  base:
    material: IRON_SWORD
    name: '&fFirst Blade'
    tier: COMMON
    required-level: 10
    attack-damage: 12.0
    attack-speed: 1.6
    custom-unlisted-flag: 'keep-me-intact'
SECOND_BLADE:
  base:
    material: DIAMOND_SWORD
    name: '&bSecond Blade'
    tier: LEGENDARY
    required-level: 20
    attack-damage: 28.0
    attack-speed: 1.6
"#,
        )
        .unwrap();

        dir
    }

    #[test]
    fn test_round_trip_yaml_preserves_order_and_custom_stats() {
        let dir = setup_temp_workspace();
        let plugins = dir.path().join("plugins");
        let ws = load_workspace(&plugins, None).unwrap();
        assert_eq!(ws.items.len(), 2);

        let mut first = ws.items.iter().find(|i| i.id == "FIRST_BLADE").unwrap().clone();
        assert_eq!(
            first.extra_stats.get("custom-unlisted-flag").and_then(|v| v.as_str()),
            Some("keep-me-intact")
        );

        first
            .numeric_stats
            .insert("attack-damage".into(), NumericStat::Fixed(16.0));
        upsert_item(&plugins, &first).unwrap();

        // Reload and verify SECOND_BLADE is untouched, order preserved, and custom stat preserved
        let raw = fs::read_to_string(plugins.join("MMOItems/item/sword.yml")).unwrap();
        let pos_first = raw.find("FIRST_BLADE:").unwrap();
        let pos_second = raw.find("SECOND_BLADE:").unwrap();
        assert!(pos_first < pos_second, "Item order must be preserved");
        assert!(raw.contains("custom-unlisted-flag: keep-me-intact") || raw.contains("custom-unlisted-flag: 'keep-me-intact'"));

        let ws2 = load_workspace(&plugins, None).unwrap();
        let reloaded = ws2.items.iter().find(|i| i.id == "FIRST_BLADE").unwrap();
        assert_eq!(reloaded.numeric_stats.get("attack-damage"), Some(&NumericStat::Fixed(16.0)));
        assert_eq!(
            reloaded.extra_stats.get("custom-unlisted-flag").and_then(|v| v.as_str()),
            Some("keep-me-intact")
        );
    }

    #[test]
    fn test_tooltip_color_gradient_and_lore_format() {
        let dir = setup_temp_workspace();
        let plugins = dir.path().join("plugins");
        let ws = load_workspace(&plugins, None).unwrap();
        let mut item = ws.items.iter().find(|i| i.id == "SECOND_BLADE").unwrap().clone();
        item.name = "<bold><gradient:#F59E0B:#EF4444>Solar Blade</gradient></bold>".into();
        item.lore = vec!["&#10B981Forged in &eFire".into()];

        let rendered = render_item_tooltip(&item, &ws, false);
        assert!(rendered.title.spans.len() >= 5, "Gradient should emit per-character color spans");
        assert!(rendered.title.spans.iter().all(|s| s.bold));
        assert_eq!(rendered.title.spans.first().unwrap().color, "#F59E0B");
        assert_eq!(rendered.title.spans.last().unwrap().color, "#EF4444");

        // Check lore-format expansion
        let all_text: String = rendered
            .lines
            .iter()
            .flat_map(|l| l.spans.iter().map(|s| s.text.as_str()))
            .collect::<Vec<_>>()
            .join(" ");
        assert!(all_text.contains("SWORD"));
        assert!(all_text.contains("28"));
        assert!(all_text.contains("Forged in "));
        assert!(all_text.contains("Fire"));
    }

    #[test]
    fn test_validator_catches_bad_stat_trigger_and_missing_skill_modifier() {
        let dir = setup_temp_workspace();
        let plugins = dir.path().join("plugins");

        // Create a mismatched MythicLib / MythicMobs skill pair
        fs::write(
            plugins.join("MythicLib/skill/bad-skill.yml"),
            "name: Bad Skill\nmythicmobs-skill-id: BadSkillMM\nmodifiers:\n  - damage\n",
        )
        .unwrap();
        fs::write(
            plugins.join("MythicMobs/Skills/bad-skill.yml"),
            "BadSkillMM:\n  Skills:\n  - damage{a=<modifier.damage>} @EIR{r=<modifier.radius>}\n",
        )
        .unwrap();

        let mut ws = load_workspace(&plugins, None).unwrap();
        let mut schema = SchemaRegistry::embedded();
        schema.merge_workspace(&ws);

        let mut bad_item = ws.items[0].clone();
        bad_item.id = "BROKEN_ITEM".into();
        bad_item.material = "NOT_A_REAL_SWORD".into();
        bad_item.name = "<gradient:#F59E0B:#EF4444>&lBad Mix</gradient>".into();
        bad_item.numeric_stats.insert("atack-damge".into(), NumericStat::Fixed(10.0));
        bad_item.abilities.push(ItemAbility {
            id: "ab1".into(),
            skill_type: "NON_EXISTENT_SKILL".into(),
            mode: "SUPER_CLICK".into(),
            modifiers: IndexMap::new(),
        });
        ws.items.push(bad_item);

        let issues = validate_workspace(&ws, &schema);
        let codes: Vec<&str> = issues.iter().map(|i| i.code.as_str()).collect();
        assert!(codes.contains(&"INVALID_MATERIAL"));
        assert!(codes.contains(&"UNKNOWN_STAT_KEY"));
        assert!(codes.contains(&"INVALID_ABILITY_TRIGGER"));
        assert!(codes.contains(&"UNKNOWN_ABILITY_SKILL"));
        assert!(codes.contains(&"UNDECLARED_SKILL_MODIFIER"));
        assert!(codes.contains(&"LEGACY_CODE_IN_MINIMESSAGE"));
    }

    #[test]
    fn test_upsert_skill_bundle_syncs_three_files_cleanly() {
        let dir = setup_temp_workspace();
        let plugins = dir.path().join("plugins");

        let mut mod_vals = IndexMap::new();
        mod_vals.insert("damage".into(), 45.0);
        mod_vals.insert("radius".into(), 6.0);
        mod_vals.insert("cooldown".into(), 9.0);

        let bundle = SkillBundleInput {
            skill_id: "DRAGON_SLASH".into(),
            display_name: "Dragon Slash".into(),
            mythicmobs_skill_id: "DragonSlash".into(),
            cooldown_expr: Some("<modifier.cooldown>".into()),
            modifiers: vec!["damage".into(), "radius".into(), "cooldown".into()],
            lore: vec!["&7Slashes for &c<modifier.damage> &7damage.".into()],
            mechanics: vec![
                "damage{a=<modifier.damage>} @EIR{r=<modifier.radius>}".into(),
                "sound{s=entity.ender_dragon.growl;v=1;p=1} @Self".into(),
            ],
            conditions: vec![],
            attach_to_item: Some(AttachItemTarget {
                item_type: "SWORD".into(),
                item_id: "FIRST_BLADE".into(),
                mode: "RIGHT_CLICK".into(),
                modifier_values: mod_vals,
            }),
        };

        let res = upsert_skill_bundle(&plugins, &bundle).unwrap();
        assert!(res.attached_item_file.is_some());
        assert!(
            res.mythiclib_skill.raw_yaml.starts_with("DRAGON_SLASH:"),
            "MythicLib skill file must wrap config under <SKILL_ID>: root section, got:\n{}",
            res.mythiclib_skill.raw_yaml
        );

        let ws = load_workspace(&plugins, None).unwrap();
        let mut schema = SchemaRegistry::embedded();
        schema.merge_workspace(&ws);

        let errors: Vec<_> = validate_workspace(&ws, &schema)
            .into_iter()
            .filter(|i| i.severity == IssueSeverity::Error)
            .collect();
        assert!(errors.is_empty(), "Expected 0 validation errors, got: {:?}", errors);

        let sword = ws.items.iter().find(|i| i.id == "FIRST_BLADE").unwrap();
        assert!(sword.abilities.iter().any(|a| a.skill_type == "DRAGON_SLASH"));
    }

    #[test]
    fn test_balance_engine_computes_dps_and_detects_outlier() {
        let dir = setup_temp_workspace();
        let plugins = dir.path().join("plugins");
        let mut ws = load_workspace(&plugins, None).unwrap();

        let mut op = ws.items[1].clone();
        op.id = "OP_SWORD".into();
        op.required_level = Some(20);
        op.numeric_stats.insert("attack-damage".into(), NumericStat::Fixed(180.0));
        op.numeric_stats.insert("attack-speed".into(), NumericStat::Fixed(2.0));
        ws.items.push(op);

        let report = analyze_balance(&ws, "SWORD");
        assert_eq!(report.total_items, 3);
        let op_metrics = report.items.iter().find(|i| i.item_id == "OP_SWORD").unwrap();
        assert_eq!(op_metrics.dps, 360.0);
        assert_eq!(op_metrics.status, "overpowered");
        assert!(report.outliers.iter().any(|o| o.item_id == "OP_SWORD"));
    }

    #[test]
    fn test_export_and_import_pack_round_trip() {
        let src_dir = setup_temp_workspace();
        let src_plugins = src_dir.path().join("plugins");
        let ws = load_workspace(&src_plugins, None).unwrap();

        let pack_file = src_dir.path().join("test-pack.ifpack.yml");
        let exp = export_pack(&ws, "test-pack", None, &pack_file).unwrap();
        assert_eq!(exp.item_count, 2);
        assert!(pack_file.exists());

        let dst_dir = tempdir().unwrap();
        let dst_plugins = dst_dir.path().join("plugins");
        let imp = import_pack(&dst_plugins, &pack_file).unwrap();
        assert_eq!(imp.items_imported, 2);
        assert_eq!(imp.tiers_merged, 2);

        let dst_ws = load_workspace(&dst_plugins, None).unwrap();
        let mut schema = SchemaRegistry::embedded();
        schema.merge_workspace(&dst_ws);
        let errors: Vec<_> = validate_workspace(&dst_ws, &schema)
            .into_iter()
            .filter(|i| i.severity == IssueSeverity::Error)
            .collect();
        assert!(errors.is_empty(), "Imported pack should validate cleanly: {:?}", errors);
    }

    #[test]
    fn test_set_tier_crud_and_elements_enchants_round_trip() {
        let dir = setup_temp_workspace();
        let plugins = dir.path().join("plugins");

        let mut bonuses = IndexMap::new();
        let mut b2 = IndexMap::new();
        b2.insert("magic-damage".into(), 18.0);
        bonuses.insert("2".into(), b2);

        upsert_item_set(
            &plugins,
            &ItemSet {
                id: "FROST_KING".into(),
                name: "&bBộ Vua Băng".into(),
                lore_tag: vec!["&bBộ Vua Băng &7({pieces}/4)".into()],
                bonuses,
            },
        )
        .unwrap();

        upsert_item_tier(
            &plugins,
            &ItemTier {
                id: "ANCIENT".into(),
                name: "<gradient:#38BDF8:#A855F7>Cổ Đại</gradient>".into(),
                prefix: "&b".into(),
            },
        )
        .unwrap();

        let ws = load_workspace(&plugins, None).unwrap();
        assert!(ws.sets.iter().any(|s| s.id == "FROST_KING" && s.bonuses.contains_key("2")));
        assert!(ws.tiers.iter().any(|t| t.id == "ANCIENT"));

        let mut item = ws.items[0].clone();
        item.tier = Some("ANCIENT".into());
        item.set = Some("FROST_KING".into());
        let mut fire_map = IndexMap::new();
        fire_map.insert("damage".into(), 22.0);
        item.elements.insert("fire".into(), fire_map);
        item.enchants.insert("sharpness".into(), 5);
        item.perm_effects.insert("SPEED".into(), 1);
        upsert_item(&plugins, &item).unwrap();

        let ws2 = load_workspace(&plugins, None).unwrap();
        let reloaded = ws2.items.iter().find(|i| i.id == item.id).unwrap();
        assert_eq!(reloaded.elements["fire"]["damage"], 22.0);
        assert_eq!(reloaded.enchants["sharpness"], 5);
        assert_eq!(reloaded.perm_effects["SPEED"], 1);
    }

    #[test]
    fn test_resolve_item_texture_from_zip_archive() {
        use std::io::Write;
        let dir = tempdir().unwrap();
        let zip_path = dir.path().join("pack.zip");
        let file = fs::File::create(&zip_path).unwrap();
        let mut zw = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default();
        zw.start_file("assets/minecraft/textures/item/diamond_sword_10401.png", opts)
            .unwrap();
        zw.write_all(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A])
            .unwrap();
        zw.finish().unwrap();

        let resolved = resolve_item_texture(&zip_path, "DIAMOND_SWORD", Some(10401), None);
        assert!(resolved.is_some());
        assert!(resolved.unwrap().starts_with("data:image/png;base64,"));
    }
}
