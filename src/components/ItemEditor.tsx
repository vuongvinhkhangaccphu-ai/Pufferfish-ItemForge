import React, { useEffect, useMemo, useState } from "react";
import {
  Sliders,
  Swords,
  Wand2,
  Gem,
  FileCode2,
  Columns2,
  Undo2,
  Redo2,
  Plus,
  Trash2,
  Sparkles,
  Hammer,
} from "lucide-react";
import {
  ItemAbility,
  ItemDocument,
  Lang,
  NumericStat,
  SchemaRegistry,
  WorkspaceData,
} from "../types";
import { exportCraftingStation, parseItemYaml, renderItemYaml } from "../api/tauriBridge";
import { t } from "../i18n";

type EditorTab = "basic" | "stats" | "abilities" | "gemcraft" | "yaml";

interface ItemEditorProps {
  lang: Lang;
  item: ItemDocument | null;
  workspace: WorkspaceData;
  schema: SchemaRegistry;
  canUndo: boolean;
  canRedo: boolean;
  onUndo: () => void;
  onRedo: () => void;
  onChange: (updated: ItemDocument) => void;
  onNotify: (msg: string) => void;
}

const GRADIENT_PRESETS = [
  { label: "Legendary", start: "#F59E0B", end: "#EF4444" },
  { label: "Mythic", start: "#F43F5E", end: "#A855F7" },
  { label: "Frost", start: "#38BDF8", end: "#6366F1" },
  { label: "Emerald", start: "#10B981", end: "#84CC16" },
];

const OptionToggle: React.FC<{
  label: string;
  enabled: boolean;
  onToggle: (next: boolean) => void;
}> = ({ label, enabled, onToggle }) => (
  <button
    type="button"
    onClick={() => onToggle(!enabled)}
    className="flex items-center justify-between gap-2 w-full text-left group"
  >
    <span className={`text-[11px] font-medium ${enabled ? "text-slate-200" : "text-slate-500"}`}>
      {label}
    </span>
    <span
      className={`relative inline-flex h-4 w-7 items-center rounded-full transition ${
        enabled ? "bg-[#F59E0B]" : "bg-[#1E293B]"
      }`}
    >
      <span
        className={`inline-block h-3 w-3 rounded-full bg-white transition transform ${
          enabled ? "translate-x-3.5" : "translate-x-0.5"
        }`}
      />
    </span>
  </button>
);

export const ItemEditor: React.FC<ItemEditorProps> = ({
  lang,
  item,
  workspace,
  schema,
  canUndo,
  canRedo,
  onUndo,
  onRedo,
  onChange,
  onNotify,
}) => {
  const [tab, setTab] = useState<EditorTab>("basic");
  const [splitYaml, setSplitYaml] = useState(false);
  const [yamlDraft, setYamlDraft] = useState("");
  const [yamlError, setYamlError] = useState<string | null>(null);
  const [newStatKey, setNewStatKey] = useState("attack-damage");
  const [stationName, setStationName] = useState("blacksmith");
  const [newElemName, setNewElemName] = useState("fire");
  const [newElemType, setNewElemType] = useState("damage");
  const [newElemVal, setNewElemVal] = useState(15);
  const [newEnchantKey, setNewEnchantKey] = useState("sharpness");
  const [newEnchantLvl, setNewEnchantLvl] = useState(5);
  const [newEffectKey, setNewEffectKey] = useState("SPEED");
  const [newEffectLvl, setNewEffectLvl] = useState(1);

  useEffect(() => {
    if (!item) {
      setYamlDraft("");
      return;
    }
    let cancelled = false;
    renderItemYaml(item)
      .then((yml) => {
        if (!cancelled) {
          setYamlDraft(yml);
          setYamlError(null);
        }
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [item]);

  const numericStatSchemas = useMemo(
    () => schema.stats.filter((s) => s.value_type === "numeric"),
    [schema]
  );

  if (!item) {
    return (
      <main className="flex-1 bg-[#0B0F17] flex items-center justify-center text-slate-500 text-sm">
        {lang === "vi"
          ? "Chọn một vật phẩm hoặc bấm '+ Tạo Item' để bắt đầu."
          : "Select an item or click '+ New Item' to begin."}
      </main>
    );
  }

  const update = (patch: Partial<ItemDocument>) => {
    onChange({ ...item, ...patch });
  };

  const applyGradientPreset = (start: string, end: string) => {
    const plain = item.name
      .replace(/<\/?bold>/gi, "")
      .replace(/<\/?b>/gi, "")
      .replace(/<gradient:[^>]+>/gi, "")
      .replace(/<\/gradient>/gi, "")
      .replace(/&[0-9a-flmno kr]/gi, "");
    update({ name: `<bold><gradient:${start}:${end}>${plain || item.id}</gradient></bold>` });
  };

  const handleYamlChange = async (text: string) => {
    setYamlDraft(text);
    try {
      const parsed = await parseItemYaml(item.id, item.item_type, item.source_file, text);
      setYamlError(null);
      onChange(parsed);
    } catch (err) {
      setYamlError(String(err));
    }
  };

  const setNumericStat = (key: string, val: NumericStat) => {
    update({ numeric_stats: { ...item.numeric_stats, [key]: val } });
  };

  const removeNumericStat = (key: string) => {
    const next = { ...item.numeric_stats };
    delete next[key];
    update({ numeric_stats: next });
  };

  const toggleStatMode = (key: string) => {
    const cur = item.numeric_stats[key];
    if (typeof cur === "number") {
      setNumericStat(key, { base: cur, scale: 0.2, spread: 0.05, "max-spread": 0.1 });
    } else if (cur) {
      setNumericStat(key, cur.base);
    }
  };

  const addAbility = () => {
    const defaultSkill = workspace.mythiclib_skills[0]?.id || schema.builtin_skills[0]?.id || "FIREBOLT";
    const mods: Record<string, number> = {};
    const ml = workspace.mythiclib_skills.find((s) => s.id === defaultSkill);
    const bi = schema.builtin_skills.find((s) => s.id === defaultSkill);
    for (const m of ml?.modifiers || bi?.modifiers || ["damage", "cooldown", "mana"]) {
      mods[m] = m === "cooldown" ? 8 : m === "mana" ? 15 : 20;
    }
    const next: ItemAbility = {
      id: `ability${item.abilities.length + 1}`,
      skill_type: defaultSkill,
      mode: "RIGHT_CLICK",
      modifiers: mods,
    };
    update({ abilities: [...item.abilities, next] });
  };

  const updateAbilitySkill = (idx: number, skillId: string) => {
    const ml = workspace.mythiclib_skills.find((s) => s.id === skillId);
    const bi = schema.builtin_skills.find((s) => s.id === skillId);
    const mods: Record<string, number> = {};
    for (const m of ml?.modifiers || bi?.modifiers || ["damage", "cooldown"]) {
      mods[m] = item.abilities[idx].modifiers[m] ?? (m === "cooldown" ? 8 : m === "mana" ? 15 : 20);
    }
    const list = [...item.abilities];
    list[idx] = { ...list[idx], skill_type: skillId, modifiers: mods };
    update({ abilities: list });
  };

  const crafting = item.crafting || { shaped: true, grid: Array(9).fill(""), output_amount: 1 };

  const tabs: { id: EditorTab; label: string; icon: React.ReactNode }[] = [
    { id: "basic", label: t(lang, "tabBasic"), icon: <Sliders className="w-3.5 h-3.5" /> },
    { id: "stats", label: t(lang, "tabStats"), icon: <Swords className="w-3.5 h-3.5" /> },
    { id: "abilities", label: t(lang, "tabAbilities"), icon: <Wand2 className="w-3.5 h-3.5" /> },
    { id: "gemcraft", label: t(lang, "tabGemCraft"), icon: <Gem className="w-3.5 h-3.5" /> },
    { id: "yaml", label: t(lang, "tabYaml"), icon: <FileCode2 className="w-3.5 h-3.5" /> },
  ];

  return (
    <main className="flex-1 bg-[#0B0F17] flex flex-col min-w-0 min-h-0">
      {/* Sub-header Tabs + Undo/Redo + Split View */}
      <div className="px-3 py-1.5 bg-[#111827] border-b border-[#1E293B] flex items-center justify-between gap-2 shrink-0">
        <div className="flex items-center gap-1 overflow-x-auto">
          {tabs.map((tb) => (
            <button
              key={tb.id}
              onClick={() => setTab(tb.id)}
              className={`flex items-center gap-1.5 px-2.5 py-1 rounded text-xs font-medium transition shrink-0 ${
                tab === tb.id
                  ? "bg-[#151C2C] text-[#F59E0B] border border-[#F59E0B]/40"
                  : "text-slate-400 hover:text-slate-200 hover:bg-[#151C2C]/60 border border-transparent"
              }`}
            >
              {tb.icon}
              <span>{tb.label}</span>
            </button>
          ))}
        </div>

        <div className="flex items-center gap-1 shrink-0">
          <button
            disabled={!canUndo}
            onClick={onUndo}
            title={t(lang, "undo")}
            className="p-1 rounded bg-[#151C2C] hover:bg-[#1E293B] border border-[#1E293B] text-slate-300 disabled:opacity-35"
          >
            <Undo2 className="w-3.5 h-3.5" />
          </button>
          <button
            disabled={!canRedo}
            onClick={onRedo}
            title={t(lang, "redo")}
            className="p-1 rounded bg-[#151C2C] hover:bg-[#1E293B] border border-[#1E293B] text-slate-300 disabled:opacity-35"
          >
            <Redo2 className="w-3.5 h-3.5" />
          </button>
          <button
            onClick={() => setSplitYaml((v) => !v)}
            className={`flex items-center gap-1 px-2 py-1 rounded text-xs border transition ${
              splitYaml
                ? "bg-[#F59E0B]/15 border-[#F59E0B]/50 text-[#F59E0B]"
                : "bg-[#151C2C] border-[#1E293B] text-slate-300 hover:bg-[#1E293B]"
            }`}
          >
            <Columns2 className="w-3.5 h-3.5" />
            <span className="hidden lg:inline">{t(lang, "splitView")}</span>
          </button>
        </div>
      </div>

      {/* Editor Body (Single or Split YAML) */}
      <div className="flex-1 flex min-h-0 overflow-hidden">
        {tab !== "yaml" && (
          <div className="flex-1 overflow-y-auto p-4 space-y-4">
            {/* TAB 1: BASIC & DISPLAY */}
            {tab === "basic" && (
              <div className="space-y-4 max-w-3xl">
                <div className="grid grid-cols-3 gap-3">
                  <div>
                    <label className="block text-[11px] text-slate-400 mb-1">Item ID</label>
                    <input
                      value={item.id}
                      onChange={(e) => update({ id: e.target.value.toUpperCase().replace(/\s+/g, "_") })}
                      className="w-full px-2.5 py-1.5 rounded bg-[#151C2C] border border-[#1E293B] font-mono text-xs text-slate-100 focus:border-[#F59E0B] focus:outline-none"
                    />
                  </div>
                  <div>
                    <label className="block text-[11px] text-slate-400 mb-1">Item Type</label>
                    <select
                      value={item.item_type}
                      onChange={(e) => update({ item_type: e.target.value })}
                      className="w-full px-2.5 py-1.5 rounded bg-[#151C2C] border border-[#1E293B] font-mono text-xs text-slate-100"
                    >
                      {schema.item_types.map((tp) => (
                        <option key={tp} value={tp}>
                          {tp}
                        </option>
                      ))}
                    </select>
                  </div>
                  <div>
                    <label className="block text-[11px] text-slate-400 mb-1">Material</label>
                    <input
                      list="mc-materials"
                      value={item.material}
                      onChange={(e) => update({ material: e.target.value.toUpperCase() })}
                      className="w-full px-2.5 py-1.5 rounded bg-[#151C2C] border border-[#1E293B] font-mono text-xs text-slate-100 focus:border-[#F59E0B] focus:outline-none"
                    />
                    <datalist id="mc-materials">
                      {schema.materials.map((m) => (
                        <option key={m} value={m} />
                      ))}
                    </datalist>
                  </div>
                </div>

                {/* Display Name + Quick Gradient Toolbar */}
                <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3 space-y-2">
                  <div className="flex items-center justify-between">
                    <label className="text-[11px] font-medium text-slate-300">
                      Display Name (Legacy &amp; / Hex &#38;#RRGGBB / MiniMessage Gradient)
                    </label>
                    <div className="flex items-center gap-1">
                      {GRADIENT_PRESETS.map((gp) => (
                        <button
                          key={gp.label}
                          onClick={() => applyGradientPreset(gp.start, gp.end)}
                          className="px-1.5 py-0.5 rounded text-[10px] font-medium border border-[#1E293B] bg-[#0B0F17] hover:border-[#F59E0B] text-slate-200 flex items-center gap-1"
                        >
                          <Sparkles className="w-2.5 h-2.5" style={{ color: gp.start }} />
                          {gp.label}
                        </button>
                      ))}
                    </div>
                  </div>
                  <input
                    value={item.name}
                    onChange={(e) => update({ name: e.target.value })}
                    className="w-full px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100 focus:border-[#F59E0B] focus:outline-none"
                  />
                </div>

                {/* Optional Toggles: Tier, Set, Model, Dye */}
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                  {/* Tier (Độ hiếm) */}
                  <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-2.5 space-y-2">
                    <OptionToggle
                      label={lang === "vi" ? "Độ hiếm (Tier)" : "Item Tier"}
                      enabled={!!item.tier}
                      onToggle={(on) =>
                        update({ tier: on ? workspace.tiers[0]?.id || "COMMON" : null })
                      }
                    />
                    {item.tier && (
                      <select
                        value={item.tier}
                        onChange={(e) => update({ tier: e.target.value || null })}
                        className="w-full px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] text-xs text-slate-100"
                      >
                        {workspace.tiers.map((tr) => (
                          <option key={tr.id} value={tr.id}>
                            {tr.id}
                          </option>
                        ))}
                      </select>
                    )}
                  </div>

                  {/* Item Set (Bộ trang bị) */}
                  <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-2.5 space-y-2">
                    <OptionToggle
                      label={lang === "vi" ? "Bộ trang bị (Item Set)" : "Item Set"}
                      enabled={!!item.set}
                      onToggle={(on) =>
                        update({ set: on ? workspace.sets[0]?.id || "SOLAR_GUARDIAN" : null })
                      }
                    />
                    {item.set && (
                      <select
                        value={item.set}
                        onChange={(e) => update({ set: e.target.value || null })}
                        className="w-full px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] text-xs text-slate-100"
                      >
                        {workspace.sets.map((st) => (
                          <option key={st.id} value={st.id}>
                            {st.id}
                          </option>
                        ))}
                      </select>
                    )}
                  </div>

                  {/* Custom Model Data / 1.21.4 item-model */}
                  <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-2.5 space-y-2">
                    <OptionToggle
                      label={lang === "vi" ? "Model tùy chỉnh (CMD / item-model)" : "Custom Model"}
                      enabled={item.custom_model_data != null || !!item.item_model}
                      onToggle={(on) =>
                        update(
                          on
                            ? { custom_model_data: 10001 }
                            : { custom_model_data: null, item_model: null }
                        )
                      }
                    />
                    {(item.custom_model_data != null || !!item.item_model) && (
                      <div className="grid grid-cols-2 gap-2">
                        <input
                          type="number"
                          value={item.custom_model_data ?? ""}
                          onChange={(e) =>
                            update({
                              custom_model_data: e.target.value ? Number(e.target.value) : null,
                            })
                          }
                          placeholder="CMD: 10001"
                          className="w-full px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                        />
                        <input
                          value={item.item_model || ""}
                          onChange={(e) => update({ item_model: e.target.value || null })}
                          placeholder="ns:item_model"
                          className="w-full px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                        />
                      </div>
                    )}
                  </div>

                  {/* Dye Color */}
                  <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-2.5 space-y-2">
                    <OptionToggle
                      label={lang === "vi" ? "Màu nhuộm (Dye Color)" : "Dye Color"}
                      enabled={!!item.dye_color}
                      onToggle={(on) => update({ dye_color: on ? "245 158 11" : null })}
                    />
                    {item.dye_color && (
                      <input
                        value={item.dye_color}
                        onChange={(e) => update({ dye_color: e.target.value || null })}
                        placeholder="245 158 11"
                        className="w-full px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                      />
                    )}
                  </div>

                  {/* Required Level */}
                  <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-2.5 space-y-2">
                    <OptionToggle
                      label={lang === "vi" ? "Cấp yêu cầu (Level)" : "Required Level"}
                      enabled={item.required_level != null}
                      onToggle={(on) => update({ required_level: on ? 10 : null })}
                    />
                    {item.required_level != null && (
                      <input
                        type="number"
                        value={item.required_level}
                        onChange={(e) =>
                          update({ required_level: e.target.value ? Number(e.target.value) : null })
                        }
                        className="w-full px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                      />
                    )}
                  </div>

                  {/* Required Class (Hệ phái) */}
                  <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-2.5 space-y-2">
                    <OptionToggle
                      label={lang === "vi" ? "Hệ phái yêu cầu (Class)" : "Required Class"}
                      enabled={item.required_class.length > 0}
                      onToggle={(on) => update({ required_class: on ? ["Warrior"] : [] })}
                    />
                    {item.required_class.length > 0 && (
                      <input
                        value={item.required_class.join(", ")}
                        onChange={(e) =>
                          update({
                            required_class: e.target.value
                              .split(",")
                              .map((s) => s.trim())
                              .filter(Boolean),
                          })
                        }
                        placeholder="Warrior, Paladin"
                        className="w-full px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] text-xs text-slate-100"
                      />
                    )}
                  </div>

                  {/* Soulbound */}
                  <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-2.5 space-y-2 sm:col-span-2">
                    <OptionToggle
                      label={lang === "vi" ? "Khóa linh hồn (Soulbound)" : "Soulbound"}
                      enabled={item.soulbound_level != null}
                      onToggle={(on) => update({ soulbound_level: on ? 1 : null })}
                    />
                    {item.soulbound_level != null && (
                      <input
                        type="number"
                        value={item.soulbound_level}
                        onChange={(e) =>
                          update({ soulbound_level: e.target.value ? Number(e.target.value) : null })
                        }
                        className="w-32 px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                      />
                    )}
                  </div>
                </div>

                {/* Flags */}
                <div className="flex flex-wrap items-center gap-4 bg-[#151C2C] border border-[#1E293B] rounded-md p-3">
                  <label className="flex items-center gap-1.5 text-xs text-slate-200 cursor-pointer">
                    <input
                      type="checkbox"
                      checked={item.unbreakable}
                      onChange={(e) => update({ unbreakable: e.target.checked })}
                      className="accent-[#F59E0B]"
                    />
                    Unbreakable
                  </label>
                  <label className="flex items-center gap-1.5 text-xs text-slate-200 cursor-pointer">
                    <input
                      type="checkbox"
                      checked={item.hide_flags}
                      onChange={(e) => update({ hide_flags: e.target.checked })}
                      className="accent-[#F59E0B]"
                    />
                    Hide Enchants (hide-enchants)
                  </label>
                </div>

                {/* Lore Editor */}
                <div>
                  <label className="block text-[11px] text-slate-400 mb-1">
                    Lore (mỗi dòng 1 câu, hỗ trợ &amp; màu &amp; MiniMessage)
                  </label>
                  <textarea
                    rows={5}
                    value={item.lore.join("\n")}
                    onChange={(e) =>
                      update({ lore: e.target.value ? e.target.value.split("\n") : [] })
                    }
                    className="w-full p-2.5 rounded bg-[#151C2C] border border-[#1E293B] font-mono text-xs text-slate-100 focus:border-[#F59E0B] focus:outline-none"
                  />
                </div>
              </div>
            )}

            {/* TAB 2: COMBAT & RPG STATS */}
            {tab === "stats" && (
              <div className="space-y-3 max-w-3xl">
                <div className="flex items-center gap-2 bg-[#151C2C] p-2.5 rounded-md border border-[#1E293B]">
                  <select
                    value={newStatKey}
                    onChange={(e) => setNewStatKey(e.target.value)}
                    className="flex-1 px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] text-xs text-slate-200 font-mono"
                  >
                    {numericStatSchemas.map((st) => (
                      <option key={st.key} value={st.key}>
                        {st.key} — {lang === "vi" ? st.label_vi : st.label_en} ({st.category})
                      </option>
                    ))}
                  </select>
                  <button
                    onClick={() => {
                      if (!(newStatKey in item.numeric_stats)) {
                        setNumericStat(newStatKey, 10);
                      }
                    }}
                    className="flex items-center gap-1 px-3 py-1.5 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950 font-medium text-xs"
                  >
                    <Plus className="w-3.5 h-3.5" />
                    {t(lang, "addStat")}
                  </button>
                </div>

                <div className="space-y-2">
                  {Object.entries(item.numeric_stats).map(([key, stat]) => {
                    const meta = schema.stats.find((s) => s.key === key);
                    const isFormula = typeof stat !== "number";
                    return (
                      <div
                        key={key}
                        className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3 space-y-2"
                      >
                        <div className="flex items-center justify-between gap-2">
                          <div>
                            <span className="font-mono text-xs font-semibold text-amber-400">
                              {key}
                            </span>
                            {meta && (
                              <span className="ml-2 text-xs text-slate-400">
                                {lang === "vi" ? meta.label_vi : meta.label_en}
                              </span>
                            )}
                          </div>
                          <div className="flex items-center gap-1.5">
                            <button
                              onClick={() => toggleStatMode(key)}
                              className="px-2 py-0.5 rounded text-[11px] bg-[#0B0F17] border border-[#1E293B] hover:border-[#F59E0B] text-slate-300"
                            >
                              {isFormula ? t(lang, "formulaMode") : t(lang, "fixedMode")}
                            </button>
                            <button
                              onClick={() => removeNumericStat(key)}
                              className="p-1 rounded hover:bg-rose-500/20 text-slate-400 hover:text-rose-400"
                            >
                              <Trash2 className="w-3.5 h-3.5" />
                            </button>
                          </div>
                        </div>

                        {typeof stat === "number" ? (
                          <input
                            type="number"
                            step="0.1"
                            value={stat}
                            onChange={(e) => setNumericStat(key, Number(e.target.value) || 0)}
                            className="w-40 px-2.5 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                          />
                        ) : (
                          <div className="grid grid-cols-4 gap-2">
                            {(["base", "scale", "spread", "max-spread"] as const).map((field) => (
                              <div key={field}>
                                <label className="block text-[10px] font-mono text-slate-500 mb-0.5">
                                  {field}
                                </label>
                                <input
                                  type="number"
                                  step="0.05"
                                  value={stat[field] ?? ""}
                                  onChange={(e) =>
                                    setNumericStat(key, {
                                      ...stat,
                                      [field]: e.target.value === "" ? undefined : Number(e.target.value),
                                    })
                                  }
                                  className="w-full px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                                />
                              </div>
                            ))}
                          </div>
                        )}
                      </div>
                    );
                  })}
                </div>

                {/* Elements (Nguyên tố) */}
                <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3 space-y-2.5">
                  <OptionToggle
                    label={lang === "vi" ? "Nguyên tố (Elements: Fire / Ice / Thunder...)" : "Elements"}
                    enabled={Object.keys(item.elements || {}).length > 0}
                    onToggle={(on) =>
                      update({
                        elements: on ? { fire: { damage: 15 } } : {},
                      })
                    }
                  />
                  {Object.keys(item.elements || {}).length > 0 && (
                    <div className="space-y-2 pt-1">
                      <div className="flex items-center gap-1.5 flex-wrap">
                        <select
                          value={newElemName}
                          onChange={(e) => setNewElemName(e.target.value)}
                          className="px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-200"
                        >
                          {["fire", "ice", "water", "thunder", "earth", "wind", "darkness", "light"].map(
                            (el) => (
                              <option key={el} value={el}>
                                {el}
                              </option>
                            )
                          )}
                        </select>
                        <select
                          value={newElemType}
                          onChange={(e) => setNewElemType(e.target.value)}
                          className="px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-200"
                        >
                          <option value="damage">damage</option>
                          <option value="damage-percent">damage-percent</option>
                          <option value="defense">defense</option>
                          <option value="defense-percent">defense-percent</option>
                        </select>
                        <input
                          type="number"
                          value={newElemVal}
                          onChange={(e) => setNewElemVal(Number(e.target.value) || 0)}
                          className="w-20 px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                        />
                        <button
                          onClick={() => {
                            const next = { ...(item.elements || {}) };
                            next[newElemName] = {
                              ...(next[newElemName] || {}),
                              [newElemType]: newElemVal,
                            };
                            update({ elements: next });
                          }}
                          className="px-2.5 py-1 rounded bg-[#F59E0B] text-slate-950 font-semibold text-xs"
                        >
                          + Add
                        </button>
                      </div>
                      <div className="flex flex-wrap gap-1.5">
                        {Object.entries(item.elements || {}).flatMap(([el, m]) =>
                          Object.entries(m).map(([st, v]) => (
                            <span
                              key={`${el}:${st}`}
                              className="inline-flex items-center gap-1.5 px-2 py-0.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-[11px] text-amber-300"
                            >
                              {el}.{st}: +{v}
                              <button
                                onClick={() => {
                                  const next = { ...(item.elements || {}) };
                                  const sub = { ...(next[el] || {}) };
                                  delete sub[st];
                                  if (Object.keys(sub).length === 0) delete next[el];
                                  else next[el] = sub;
                                  update({ elements: next });
                                }}
                                className="text-slate-500 hover:text-rose-400"
                              >
                                ×
                              </button>
                            </span>
                          ))
                        )}
                      </div>
                    </div>
                  )}
                </div>

                {/* Vanilla Enchants & Perm Effects */}
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                  <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3 space-y-2">
                    <OptionToggle
                      label={lang === "vi" ? "Phù phép (Enchantments)" : "Enchantments"}
                      enabled={Object.keys(item.enchants || {}).length > 0}
                      onToggle={(on) => update({ enchants: on ? { sharpness: 5 } : {} })}
                    />
                    {Object.keys(item.enchants || {}).length > 0 && (
                      <div className="space-y-2 pt-1">
                        <div className="flex gap-1.5">
                          <select
                            value={newEnchantKey}
                            onChange={(e) => setNewEnchantKey(e.target.value)}
                            className="flex-1 px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-200"
                          >
                            {[
                              "sharpness",
                              "smite",
                              "bane_of_arthropods",
                              "fire_aspect",
                              "looting",
                              "sweeping_edge",
                              "unbreaking",
                              "mending",
                              "protection",
                              "feather_falling",
                              "thorns",
                              "power",
                              "infinity",
                              "efficiency",
                              "fortune",
                            ].map((e) => (
                              <option key={e} value={e}>
                                {e}
                              </option>
                            ))}
                          </select>
                          <input
                            type="number"
                            value={newEnchantLvl}
                            onChange={(e) => setNewEnchantLvl(Number(e.target.value) || 1)}
                            className="w-14 px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                          />
                          <button
                            onClick={() =>
                              update({
                                enchants: { ...(item.enchants || {}), [newEnchantKey]: newEnchantLvl },
                              })
                            }
                            className="px-2 py-1 rounded bg-[#1E293B] hover:bg-slate-700 text-xs text-slate-200"
                          >
                            +
                          </button>
                        </div>
                        <div className="flex flex-wrap gap-1">
                          {Object.entries(item.enchants || {}).map(([ek, lvl]) => (
                            <span
                              key={ek}
                              className="inline-flex items-center gap-1 px-2 py-0.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-[11px] text-blue-300"
                            >
                              {ek} {lvl}
                              <button
                                onClick={() => {
                                  const next = { ...(item.enchants || {}) };
                                  delete next[ek];
                                  update({ enchants: next });
                                }}
                                className="text-slate-500 hover:text-rose-400"
                              >
                                ×
                              </button>
                            </span>
                          ))}
                        </div>
                      </div>
                    )}
                  </div>

                  <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3 space-y-2">
                    <OptionToggle
                      label={lang === "vi" ? "Hiệu ứng nội tại (Perm Effects)" : "Perm Potion Effects"}
                      enabled={Object.keys(item.perm_effects || {}).length > 0}
                      onToggle={(on) => update({ perm_effects: on ? { SPEED: 1 } : {} })}
                    />
                    {Object.keys(item.perm_effects || {}).length > 0 && (
                      <div className="space-y-2 pt-1">
                        <div className="flex gap-1.5">
                          <select
                            value={newEffectKey}
                            onChange={(e) => setNewEffectKey(e.target.value)}
                            className="flex-1 px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-200"
                          >
                            {[
                              "SPEED",
                              "HASTE",
                              "STRENGTH",
                              "JUMP_BOOST",
                              "REGENERATION",
                              "RESISTANCE",
                              "FIRE_RESISTANCE",
                              "WATER_BREATHING",
                              "NIGHT_VISION",
                              "HEALTH_BOOST",
                              "ABSORPTION",
                            ].map((ef) => (
                              <option key={ef} value={ef}>
                                {ef}
                              </option>
                            ))}
                          </select>
                          <input
                            type="number"
                            value={newEffectLvl}
                            onChange={(e) => setNewEffectLvl(Number(e.target.value) || 1)}
                            className="w-14 px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                          />
                          <button
                            onClick={() =>
                              update({
                                perm_effects: {
                                  ...(item.perm_effects || {}),
                                  [newEffectKey]: newEffectLvl,
                                },
                              })
                            }
                            className="px-2 py-1 rounded bg-[#1E293B] hover:bg-slate-700 text-xs text-slate-200"
                          >
                            +
                          </button>
                        </div>
                        <div className="flex flex-wrap gap-1">
                          {Object.entries(item.perm_effects || {}).map(([pk, lvl]) => (
                            <span
                              key={pk}
                              className="inline-flex items-center gap-1 px-2 py-0.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-[11px] text-purple-300"
                            >
                              {pk} {lvl}
                              <button
                                onClick={() => {
                                  const next = { ...(item.perm_effects || {}) };
                                  delete next[pk];
                                  update({ perm_effects: next });
                                }}
                                className="text-slate-500 hover:text-rose-400"
                              >
                                ×
                              </button>
                            </span>
                          ))}
                        </div>
                      </div>
                    )}
                  </div>
                </div>
              </div>
            )}

            {/* TAB 3: ABILITIES & SKILLS */}
            {tab === "abilities" && (
              <div className="space-y-3 max-w-3xl">
                <div className="flex items-center justify-between">
                  <div className="text-xs text-slate-400">
                    {lang === "vi"
                      ? "Hỗ trợ MythicLib Built-in Skills và Custom MythicMobs Skills trong workspace."
                      : "Supports MythicLib Built-in Skills and workspace Custom MythicMobs Skills."}
                  </div>
                  <button
                    onClick={addAbility}
                    className="flex items-center gap-1 px-3 py-1.5 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950 font-medium text-xs"
                  >
                    <Plus className="w-3.5 h-3.5" />
                    {t(lang, "addAbility")}
                  </button>
                </div>

                {item.abilities.map((ab, idx) => (
                  <div
                    key={idx}
                    className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3 space-y-3"
                  >
                    <div className="grid grid-cols-3 gap-2 items-end">
                      <div>
                        <label className="block text-[10px] text-slate-400 mb-1">Skill ID</label>
                        <select
                          value={ab.skill_type}
                          onChange={(e) => updateAbilitySkill(idx, e.target.value)}
                          className="w-full px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                        >
                          <optgroup label="Workspace Custom Skills (MythicLib)">
                            {workspace.mythiclib_skills.map((s) => (
                              <option key={s.id} value={s.id}>
                                {s.id} ({s.mythicmobs_skill_id})
                              </option>
                            ))}
                          </optgroup>
                          <optgroup label="MythicLib Built-in Skills">
                            {schema.builtin_skills.map((s) => (
                              <option key={s.id} value={s.id}>
                                {s.id} — {s.name}
                              </option>
                            ))}
                          </optgroup>
                        </select>
                      </div>
                      <div>
                        <label className="block text-[10px] text-slate-400 mb-1">Trigger Mode</label>
                        <select
                          value={ab.mode}
                          onChange={(e) => {
                            const list = [...item.abilities];
                            list[idx] = { ...ab, mode: e.target.value };
                            update({ abilities: list });
                          }}
                          className="w-full px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                        >
                          {schema.ability_triggers.map((tr) => (
                            <option key={tr} value={tr}>
                              {tr}
                            </option>
                          ))}
                        </select>
                      </div>
                      <div className="flex justify-end">
                        <button
                          onClick={() =>
                            update({ abilities: item.abilities.filter((_, i) => i !== idx) })
                          }
                          className="px-2 py-1.5 rounded bg-rose-500/15 hover:bg-rose-500/25 text-rose-400 text-xs flex items-center gap-1"
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                          {t(lang, "delete")}
                        </button>
                      </div>
                    </div>

                    {/* Modifiers Grid */}
                    <div className="grid grid-cols-2 sm:grid-cols-4 gap-2">
                      {Object.entries(ab.modifiers).map(([mk, mv]) => (
                        <div key={mk}>
                          <label className="block text-[10px] font-mono text-slate-400 mb-0.5">
                            {mk}
                          </label>
                          <input
                            type="number"
                            step="0.5"
                            value={mv}
                            onChange={(e) => {
                              const list = [...item.abilities];
                              list[idx] = {
                                ...ab,
                                modifiers: { ...ab.modifiers, [mk]: Number(e.target.value) || 0 },
                              };
                              update({ abilities: list });
                            }}
                            className="w-full px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                          />
                        </div>
                      ))}
                    </div>
                  </div>
                ))}
              </div>
            )}

            {/* TAB 4: GEMS, UPGRADE & 3x3 CRAFTING (ALL TOGGLEABLE) */}
            {tab === "gemcraft" && (
              <div className="space-y-3 max-w-3xl">
                {/* Gems & Upgrade */}
                <div className="grid grid-cols-1 sm:grid-cols-2 gap-3">
                  <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3 space-y-2">
                    <OptionToggle
                      label={lang === "vi" ? "Lỗ khảm ngọc / Màu ngọc (Gems)" : "Gem Sockets & Color"}
                      enabled={item.gem_sockets.length > 0 || !!item.gem_color}
                      onToggle={(on) =>
                        update(
                          on
                            ? { gem_sockets: ["Red"], gem_color: null }
                            : { gem_sockets: [], gem_color: null }
                        )
                      }
                    />
                    {(item.gem_sockets.length > 0 || !!item.gem_color) && (
                      <div className="space-y-2 pt-1">
                        <div>
                          <label className="block text-[10px] text-slate-400 mb-1">
                            Gem Sockets (VD: Red, Blue, Yellow)
                          </label>
                          <input
                            value={item.gem_sockets.join(", ")}
                            onChange={(e) =>
                              update({
                                gem_sockets: e.target.value
                                  .split(",")
                                  .map((s) => s.trim())
                                  .filter(Boolean),
                              })
                            }
                            className="w-full px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] text-xs text-slate-100"
                          />
                        </div>
                        <div>
                          <label className="block text-[10px] text-slate-400 mb-1">
                            Gem Color (nếu là GEM_STONE)
                          </label>
                          <input
                            value={item.gem_color || ""}
                            onChange={(e) => update({ gem_color: e.target.value || null })}
                            className="w-full px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] text-xs text-slate-100"
                          />
                        </div>
                      </div>
                    )}
                  </div>

                  <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3 space-y-2">
                    <OptionToggle
                      label={lang === "vi" ? "Cường hóa (Upgrade Template)" : "Upgrade Template"}
                      enabled={!!item.upgrade}
                      onToggle={(on) =>
                        update({
                          upgrade: on
                            ? {
                                template: workspace.upgrade_templates[0]?.id || "WEAPON_STANDARD",
                                max: 10,
                                workbench: null,
                              }
                            : null,
                        })
                      }
                    />
                    {item.upgrade && (
                      <div className="space-y-2 pt-1">
                        <div>
                          <label className="block text-[10px] text-slate-400 mb-1">Template</label>
                          <select
                            value={item.upgrade.template || ""}
                            onChange={(e) =>
                              update({
                                upgrade: {
                                  ...item.upgrade,
                                  template: e.target.value || null,
                                },
                              })
                            }
                            className="w-full px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] text-xs text-slate-100"
                          >
                            <option value="">(None)</option>
                            {workspace.upgrade_templates.map((u) => (
                              <option key={u.id} value={u.id}>
                                {u.id}
                              </option>
                            ))}
                          </select>
                        </div>
                        <div>
                          <label className="block text-[10px] text-slate-400 mb-1">Max Upgrade Level</label>
                          <input
                            type="number"
                            value={item.upgrade.max ?? ""}
                            onChange={(e) =>
                              update({
                                upgrade: {
                                  ...item.upgrade,
                                  max: e.target.value ? Number(e.target.value) : null,
                                },
                              })
                            }
                            className="w-full px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                          />
                        </div>
                      </div>
                    )}
                  </div>
                </div>

                {/* 3x3 Crafting Grid + Export Crafting Station */}
                <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3 space-y-3">
                  <OptionToggle
                    label={lang === "vi" ? "Công thức chế tạo (Crafting 3×3)" : "Crafting Recipe (3×3)"}
                    enabled={!!item.crafting}
                    onToggle={(on) =>
                      update({
                        crafting: on
                          ? { shaped: true, grid: Array(9).fill(""), output_amount: 1 }
                          : null,
                      })
                    }
                  />
                  {item.crafting && (
                    <>
                      <div className="flex items-center justify-between flex-wrap gap-2 pt-1">
                        <label className="flex items-center gap-1.5 text-xs text-slate-300">
                          <input
                            type="checkbox"
                            checked={crafting.shaped}
                            onChange={(e) =>
                              update({ crafting: { ...crafting, shaped: e.target.checked } })
                            }
                            className="accent-[#F59E0B]"
                          />
                          Shaped
                        </label>
                        <div className="flex items-center gap-1.5">
                          <input
                            value={stationName}
                            onChange={(e) => setStationName(e.target.value)}
                            placeholder="blacksmith"
                            className="w-28 px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                          />
                          <button
                            onClick={async () => {
                              try {
                                const out = await exportCraftingStation(stationName, item);
                                onNotify(`Exported Crafting Station: ${out}`);
                              } catch (err) {
                                onNotify(String(err));
                              }
                            }}
                            className="flex items-center gap-1 px-2.5 py-1 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950 font-medium text-xs"
                          >
                            <Hammer className="w-3.5 h-3.5" />
                            {t(lang, "exportStation")}
                          </button>
                        </div>
                      </div>

                      <div className="grid grid-cols-3 gap-2 max-w-md">
                        {Array.from({ length: 9 }).map((_, idx) => (
                          <input
                            key={idx}
                            value={crafting.grid[idx] || ""}
                            onChange={(e) => {
                              const nextGrid = [...crafting.grid];
                              while (nextGrid.length < 9) nextGrid.push("");
                              nextGrid[idx] = e.target.value.toUpperCase();
                              update({ crafting: { ...crafting, grid: nextGrid } });
                            }}
                            placeholder={`Slot ${idx + 1}`}
                            className="px-2 py-2 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-[11px] text-center text-slate-200 focus:border-[#F59E0B] focus:outline-none"
                          />
                        ))}
                      </div>
                    </>
                  )}
                </div>
              </div>
            )}
          </div>
        )}

        {/* RAW YAML PANE (Full or Split) */}
        {(tab === "yaml" || splitYaml) && (
          <div
            className={`${
              tab === "yaml" ? "flex-1" : "w-[42%] border-l border-[#1E293B]"
            } flex flex-col bg-[#0B0F17] min-w-0`}
          >
            <div className="px-3 py-1.5 bg-[#111827] border-b border-[#1E293B] flex items-center justify-between text-[11px]">
              <span className="font-mono text-slate-400">
                MMOItems/item/{item.item_type.toLowerCase()}.yml — {item.id}
              </span>
              {yamlError ? (
                <span className="text-[#F43F5E] truncate max-w-[220px]">{yamlError}</span>
              ) : (
                <span className="text-[#10B981]">YAML Sync OK</span>
              )}
            </div>
            <textarea
              value={yamlDraft}
              onChange={(e) => handleYamlChange(e.target.value)}
              spellCheck={false}
              className="flex-1 w-full p-3 bg-[#0B0F17] font-mono text-xs leading-5 text-amber-100 focus:outline-none resize-none"
            />
          </div>
        )}
      </div>
    </main>
  );
};
