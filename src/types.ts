export type NumericStat =
  | number
  | {
      base: number;
      scale?: number | null;
      spread?: number | null;
      "max-spread"?: number | null;
    };

export interface ItemAbility {
  id: string;
  skill_type: string;
  mode: string;
  modifiers: Record<string, number>;
}

export interface UpgradeConfig {
  template?: string | null;
  max?: number | null;
  workbench?: boolean | null;
}

export interface CraftingRecipe {
  shaped: boolean;
  grid: string[];
  output_amount: number;
}

export interface ItemDocument {
  id: string;
  item_type: string;
  source_file: string;
  material: string;
  name: string;
  tier?: string | null;
  set?: string | null;
  lore: string[];
  custom_model_data?: number | null;
  item_model?: string | null;
  dye_color?: string | null;
  unbreakable: boolean;
  hide_flags: boolean;
  required_level?: number | null;
  required_class: string[];
  soulbound_level?: number | null;
  gem_color?: string | null;
  gem_sockets: string[];
  upgrade?: UpgradeConfig | null;
  numeric_stats: Record<string, NumericStat>;
  elements: Record<string, Record<string, number>>;
  enchants: Record<string, number>;
  perm_effects: Record<string, number>;
  abilities: ItemAbility[];
  crafting?: CraftingRecipe | null;
  extra_stats: Record<string, unknown>;
  raw_yaml: string;
}

export interface ItemTier {
  id: string;
  name: string;
  prefix: string;
}

export interface ItemSet {
  id: string;
  name: string;
  lore_tag: string[];
  bonuses: Record<string, Record<string, number>>;
}

export interface UpgradeTemplate {
  id: string;
  modifiers: Record<string, number>;
}

export interface CustomStatDef {
  id: string;
  key: string;
  name: string;
  stat_type: string;
  lore_format?: string | null;
}

export interface MythicLibSkill {
  id: string;
  file_name: string;
  name: string;
  mythicmobs_skill_id: string;
  modifiers: string[];
  lore: string[];
  raw_yaml: string;
}

export interface MythicMobsSkill {
  id: string;
  file_name: string;
  cooldown?: string | null;
  conditions: string[];
  target_conditions: string[];
  skills: string[];
  raw_yaml: string;
}

export interface WorkspaceData {
  root_path: string;
  resource_pack_path?: string | null;
  item_types: string[];
  items: ItemDocument[];
  tiers: ItemTier[];
  sets: ItemSet[];
  upgrade_templates: UpgradeTemplate[];
  custom_stats: CustomStatDef[];
  lore_format: string[];
  mythiclib_skills: MythicLibSkill[];
  mythicmobs_skills: MythicMobsSkill[];
}

export interface StatSchema {
  key: string;
  label_vi: string;
  label_en: string;
  category: string;
  value_type: string;
  description: string;
  unit: string;
}

export interface BuiltinSkillSchema {
  id: string;
  name: string;
  modifiers: string[];
  description: string;
}

export interface MythicEntrySchema {
  name: string;
  syntax: string;
  description: string;
}

export interface SchemaRegistry {
  stats: StatSchema[];
  item_types: string[];
  ability_triggers: string[];
  materials: string[];
  builtin_skills: BuiltinSkillSchema[];
  mythicmobs_mechanics: MythicEntrySchema[];
  mythicmobs_targeters: MythicEntrySchema[];
  mythicmobs_conditions: MythicEntrySchema[];
}

export interface ValidationIssue {
  severity: "error" | "warning" | "info";
  code: string;
  message: string;
  file: string;
  item_type?: string | null;
  item_id?: string | null;
  skill_id?: string | null;
  field?: string | null;
  suggestions: string[];
}

export interface WorkspaceBundleResponse {
  workspace: WorkspaceData;
  schema: SchemaRegistry;
  issues: ValidationIssue[];
  bridge_addr: string;
}

export interface TooltipSpan {
  text: string;
  color: string;
  bold: boolean;
  italic: boolean;
  underlined: boolean;
  strikethrough: boolean;
  obfuscated: boolean;
}

export interface TooltipLine {
  raw: string;
  spans: TooltipSpan[];
}

export interface TooltipRenderResult {
  title: TooltipLine;
  lines: TooltipLine[];
}

export interface ItemBalanceMetrics {
  item_id: string;
  item_type: string;
  name: string;
  tier: string;
  required_level: number;
  attack_damage: number;
  attack_speed: number;
  dps: number;
  crit_dps: number;
  effective_hp: number;
  defense: number;
  ability_count: number;
  power_score: number;
  expected_power: number;
  deviation_pct: number;
  status: "balanced" | "overpowered" | "underpowered" | string;
}

export interface TierSummary {
  tier: string;
  count: number;
  min_level: number;
  max_level: number;
  min_dps: number;
  avg_dps: number;
  max_dps: number;
  avg_power: number;
}

export interface BalanceReport {
  item_type: string;
  total_items: number;
  items: ItemBalanceMetrics[];
  tier_summaries: TierSummary[];
  outliers: ItemBalanceMetrics[];
}

export interface BulkAdjustRequest {
  item_type: string;
  tier_filter?: string | null;
  stat_key: string;
  percent_delta: number;
}

export interface BulkAdjustDiff {
  item_id: string;
  item_type: string;
  stat_key: string;
  old_value: number;
  new_value: number;
}

export interface SkillBundleInput {
  skill_id: string;
  display_name: string;
  mythicmobs_skill_id: string;
  cooldown_expr?: string | null;
  modifiers: string[];
  lore: string[];
  mechanics: string[];
  conditions: string[];
  attach_to_item?: {
    item_type: string;
    item_id: string;
    mode: string;
    modifier_values: Record<string, number>;
  } | null;
}

export interface JarExtractReport {
  jar_path: string;
  plugin_kind: string;
  extracted_stats: string[];
  extracted_skills: string[];
  extracted_mechanics: string[];
  extracted_targeters: string[];
  extracted_conditions: string[];
}

export type AppMode = "items" | "sets" | "skills" | "balance" | "settings";
export type Lang = "vi" | "en";
