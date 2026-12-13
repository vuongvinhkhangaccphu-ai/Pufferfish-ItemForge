import React, { useEffect, useMemo, useState } from "react";
import {
  Sparkles,
  Plus,
  Trash2,
  Save,
  Link2,
  CheckCircle2,
  AlertCircle,
  Terminal,
  Copy,
  Check,
  Box,
  Download,
} from "lucide-react";
import { Lang, SchemaRegistry, SkillBundleInput, WorkspaceData } from "../types";
import { checkSkillSimStatus, parseSkillSimYaml, upsertSkillBundle } from "../api/tauriBridge";
import { t } from "../i18n";

interface SkillStudioProps {
  lang: Lang;
  workspace: WorkspaceData;
  schema: SchemaRegistry;
  selectedSkillId: string | null;
  onSelectSkill: (id: string) => void;
  onBundleSaved: (resp: Awaited<ReturnType<typeof upsertSkillBundle>>) => void;
  onNotify: (msg: string) => void;
}

export const SkillStudio: React.FC<SkillStudioProps> = ({
  lang,
  workspace,
  schema,
  selectedSkillId,
  onSelectSkill,
  onBundleSaved,
  onNotify,
}) => {
  const activeMl = useMemo(
    () =>
      workspace.mythiclib_skills.find((s) => s.id === selectedSkillId) ||
      workspace.mythiclib_skills[0] ||
      null,
    [workspace.mythiclib_skills, selectedSkillId]
  );

  const activeMm = useMemo(
    () =>
      activeMl
        ? workspace.mythicmobs_skills.find((m) => m.id === activeMl.mythicmobs_skill_id) || null
        : null,
    [workspace.mythicmobs_skills, activeMl]
  );

  const [skillId, setSkillId] = useState(activeMl?.id || "SOLAR_CLEAVE");
  const [displayName, setDisplayName] = useState(activeMl?.name || "Solar Cleave");
  const [mmSkillId, setMmSkillId] = useState(activeMl?.mythicmobs_skill_id || "SolarCleave");
  const [cooldownExpr, setCooldownExpr] = useState(activeMm?.cooldown || "");
  const [modifiers, setModifiers] = useState<string[]>(
    activeMl?.modifiers || ["damage", "radius", "cooldown", "mana"]
  );
  const [newMod, setNewMod] = useState("");
  const [loreText, setLoreText] = useState((activeMl?.lore || []).join("\n"));
  const [mechanics, setMechanics] = useState<string[]>(
    activeMm?.skills || [
      "sound{s=entity.blaze.shoot;v=1.0;p=0.9} @Self",
      "particlering{particle=flame;radius=<modifier.radius>;points=32} @Self",
      "damage{a=<modifier.damage>;ia=false} @EIR{r=<modifier.radius>}",
    ]
  );
  const [attachItemKey, setAttachItemKey] = useState("");
  const [attachMode, setAttachMode] = useState("RIGHT_CLICK");
  const [saving, setSaving] = useState(false);
  const [copiedCast, setCopiedCast] = useState(false);
  const [skillSimOnline, setSkillSimOnline] = useState(false);
  const [importSimOpen, setImportSimOpen] = useState(false);
  const [importSimYaml, setImportSimYaml] = useState("");

  useEffect(() => {
    checkSkillSimStatus().then(setSkillSimOnline).catch(() => setSkillSimOnline(false));
  }, []);

  const exportMythicMobsYaml = () => {
    const lines = [
      `${mmSkillId}:`,
      ...(cooldownExpr ? [`  Cooldown: ${cooldownExpr}`] : []),
      "  Skills:",
      ...mechanics.map((m) => `  - ${m}`),
    ];
    navigator.clipboard?.writeText(lines.join("\n"));
    onNotify(
      lang === "vi"
        ? `Đã copy YAML MythicMobs của '${mmSkillId}' — dán vào PufferFish SkillSim 3D để mô phỏng!`
        : `Copied '${mmSkillId}' MythicMobs YAML for PufferFish SkillSim 3D.`
    );
  };

  const handleImportFromSkillSim = async () => {
    if (!importSimYaml.trim()) return;
    try {
      const parsed = await parseSkillSimYaml(importSimYaml);
      setMmSkillId(parsed.mythicmobs_skill_id);
      setSkillId(parsed.mythicmobs_skill_id.replace(/([a-z])([A-Z])/g, "$1_$2").toUpperCase());
      setDisplayName(parsed.mythicmobs_skill_id);
      if (parsed.cooldown_expr) setCooldownExpr(parsed.cooldown_expr);
      if (parsed.mechanics.length > 0) setMechanics(parsed.mechanics);
      setModifiers(parsed.detected_modifiers);
      setImportSimOpen(false);
      setImportSimYaml("");
      onNotify(`Đã nhập ${parsed.mechanics.length} mechanics từ SkillSim 3D (${parsed.mythicmobs_skill_id})`);
    } catch (err) {
      onNotify(String(err));
    }
  };

  const loadSkillIntoForm = (mlId: string) => {
    onSelectSkill(mlId);
    const ml = workspace.mythiclib_skills.find((s) => s.id === mlId);
    if (!ml) return;
    const mm = workspace.mythicmobs_skills.find((m) => m.id === ml.mythicmobs_skill_id);
    setSkillId(ml.id);
    setDisplayName(ml.name);
    setMmSkillId(ml.mythicmobs_skill_id);
    setCooldownExpr(mm?.cooldown || "");
    setModifiers(ml.modifiers);
    setLoreText(ml.lore.join("\n"));
    setMechanics(mm?.skills || []);
  };

  // Detect any <modifier.xxx> used in mechanics but missing from MythicLib modifiers
  const missingModifiers = useMemo(() => {
    const used = new Set<string>();
    const re = /<modifier\.([a-zA-Z0-9_-]+)>/g;
    for (const line of [cooldownExpr, ...mechanics]) {
      let m: RegExpExecArray | null;
      while ((m = re.exec(line)) !== null) {
        used.add(m[1]);
      }
    }
    return Array.from(used).filter((u) => !modifiers.includes(u));
  }, [cooldownExpr, mechanics, modifiers]);

  const handleSaveBundle = async () => {
    setSaving(true);
    try {
      let attach_to_item: SkillBundleInput["attach_to_item"] = null;
      if (attachItemKey) {
        const [item_type, item_id] = attachItemKey.split(":");
        attach_to_item = {
          item_type,
          item_id,
          mode: attachMode,
          modifier_values: {},
        };
      }
      const bundle: SkillBundleInput = {
        skill_id: skillId.trim().toUpperCase().replace(/\s+/g, "_"),
        display_name: displayName.trim() || skillId,
        mythicmobs_skill_id: mmSkillId.trim() || skillId,
        cooldown_expr: cooldownExpr.trim() || null,
        modifiers,
        lore: loreText ? loreText.split("\n") : [],
        mechanics: mechanics.filter((m) => m.trim().length > 0),
        conditions: [],
        attach_to_item,
      };
      const resp = await upsertSkillBundle(bundle);
      onBundleSaved(resp);
      onNotify(
        lang === "vi"
          ? `Đã đồng bộ skill ${bundle.skill_id} (MythicMobs + MythicLib${attach_to_item ? " + Item" : ""})`
          : `Synchronized skill ${bundle.skill_id}`
      );
    } catch (err) {
      onNotify(String(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="flex-1 flex min-h-0 overflow-hidden bg-[#0B0F17]">
      {/* Left Skill List */}
      <aside className="w-[240px] shrink-0 bg-[#111827] border-r border-[#1E293B] flex flex-col">
        <div className="p-2.5 border-b border-[#1E293B] flex items-center justify-between">
          <span className="text-xs font-semibold text-slate-200 flex items-center gap-1.5">
            <Sparkles className="w-3.5 h-3.5 text-[#F59E0B]" />
            Workspace Skills
          </span>
          <button
            onClick={() => {
              setSkillId("NEW_CUSTOM_SKILL");
              setDisplayName("New Custom Skill");
              setMmSkillId("NewCustomSkill");
              setCooldownExpr("");
              setModifiers(["damage", "radius", "cooldown", "mana"]);
              setLoreText("&7Gây &c<modifier.damage> &7sát thương.");
              setMechanics(["damage{a=<modifier.damage>} @EIR{r=<modifier.radius>}"]);
            }}
            className="p-1 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950"
            title="New Skill"
          >
            <Plus className="w-3.5 h-3.5" />
          </button>
        </div>
        <div className="flex-1 overflow-y-auto p-1.5 space-y-1">
          {workspace.mythiclib_skills.map((sk) => (
            <button
              key={sk.id}
              onClick={() => loadSkillIntoForm(sk.id)}
              className={`w-full text-left px-2.5 py-2 rounded border transition ${
                sk.id === skillId
                  ? "bg-[#151C2C] border-[#F59E0B]/60 text-slate-100"
                  : "border-transparent hover:bg-[#151C2C]/60 text-slate-300"
              }`}
            >
              <div className="font-mono text-xs font-medium truncate">{sk.id}</div>
              <div className="text-[10px] text-slate-500 truncate">
                MM: {sk.mythicmobs_skill_id} • {sk.modifiers.length} mods
              </div>
            </button>
          ))}
        </div>
      </aside>

      {/* Main 3-File Sync Studio */}
      <div className="flex-1 overflow-y-auto p-4 space-y-4">
        <div className="flex items-center justify-between flex-wrap gap-2">
          <div>
            <h2 className="text-sm font-semibold text-slate-100">{t(lang, "skillStudioTitle")}</h2>
            <p className="text-xs text-slate-400">
              {lang === "vi"
                ? "Tự động kiểm tra khớp 100% biến <modifier.xxx> giữa MythicMobs và MythicLib."
                : "Automatically verifies 100% <modifier.xxx> sync between MythicMobs and MythicLib."}
            </p>
          </div>
          <div className="flex items-center gap-1.5 flex-wrap">
            <button
              onClick={() => {
                navigator.clipboard?.writeText(`/mm test cast ${mmSkillId}`);
                setCopiedCast(true);
                setTimeout(() => setCopiedCast(false), 1600);
              }}
              className="flex items-center gap-1.5 px-2.5 py-1.5 rounded bg-[#151C2C] hover:bg-[#1E293B] border border-[#1E293B] font-mono text-[11px] text-slate-300"
              title="Copy in-game test command"
            >
              <Terminal className="w-3.5 h-3.5 text-[#F59E0B]" />
              <span>/mm test cast {mmSkillId}</span>
              {copiedCast ? (
                <Check className="w-3 h-3 text-[#10B981]" />
              ) : (
                <Copy className="w-3 h-3 text-slate-500" />
              )}
            </button>

            <button
              onClick={exportMythicMobsYaml}
              className="flex items-center gap-1.5 px-2.5 py-1.5 rounded bg-[#151C2C] hover:bg-[#1E293B] border border-[#1E293B] text-xs text-slate-200"
              title={
                skillSimOnline
                  ? "PufferFish SkillSim 3D detected on 127.0.0.1:47291"
                  : "Copy MythicMobs YAML for PufferFish SkillSim 3D"
              }
            >
              <Box className={`w-3.5 h-3.5 ${skillSimOnline ? "text-[#10B981]" : "text-amber-400"}`} />
              <span>SkillSim 3D</span>
            </button>

            <button
              onClick={() => setImportSimOpen((v) => !v)}
              className="flex items-center gap-1 px-2.5 py-1.5 rounded bg-[#151C2C] hover:bg-[#1E293B] border border-[#1E293B] text-xs text-slate-300"
            >
              <Download className="w-3.5 h-3.5 text-[#F59E0B]" />
              <span>{lang === "vi" ? "Nhập YAML" : "Import YAML"}</span>
            </button>

            <button
              disabled={saving}
              onClick={handleSaveBundle}
              className="flex items-center gap-1.5 px-3 py-1.5 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950 font-semibold text-xs disabled:opacity-50"
            >
              <Save className="w-3.5 h-3.5" />
              {t(lang, "saveSkillBundle")}
            </button>
          </div>
        </div>

        {/* Optional SkillSim 3D Import Drawer */}
        {importSimOpen && (
          <div className="p-3 rounded-md bg-[#151C2C] border border-[#F59E0B]/40 space-y-2">
            <div className="text-xs font-semibold text-[#F59E0B]">
              Nhập MythicMobs Skill YAML từ PufferFish SkillSim 3D (tự tách Mechanics &amp; Modifiers)
            </div>
            <textarea
              rows={5}
              value={importSimYaml}
              onChange={(e) => setImportSimYaml(e.target.value)}
              placeholder={"MySkill:\n  Cooldown: <modifier.cooldown>\n  Skills:\n  - damage{a=<modifier.damage>} @EIR{r=5}"}
              className="w-full p-2 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-emerald-200"
            />
            <div className="flex justify-end gap-2">
              <button
                onClick={() => setImportSimOpen(false)}
                className="px-2.5 py-1 rounded bg-[#0B0F17] text-xs text-slate-400"
              >
                Hủy
              </button>
              <button
                onClick={handleImportFromSkillSim}
                className="px-3 py-1 rounded bg-[#F59E0B] text-slate-950 font-semibold text-xs"
              >
                Phân tích &amp; Nạp vào Skill Studio
              </button>
            </div>
          </div>
        )}

        {/* Modifier Sync Status Banner */}
        {missingModifiers.length > 0 ? (
          <div className="p-2.5 rounded bg-[#F43F5E]/10 border border-[#F43F5E]/40 flex items-center justify-between gap-2 text-xs text-rose-300">
            <span className="flex items-center gap-1.5">
              <AlertCircle className="w-4 h-4 text-[#F43F5E]" />
              Mechanics đang dùng modifier chưa khai báo:{" "}
              <strong className="font-mono">{missingModifiers.join(", ")}</strong>
            </span>
            <button
              onClick={() => setModifiers([...modifiers, ...missingModifiers])}
              className="px-2 py-1 rounded bg-[#F43F5E] text-white text-[11px] font-medium"
            >
              Tự động thêm vào MythicLib
            </button>
          </div>
        ) : (
          <div className="p-2 rounded bg-[#10B981]/10 border border-[#10B981]/30 flex items-center gap-1.5 text-xs text-[#10B981]">
            <CheckCircle2 className="w-4 h-4" />
            Tất cả biến &lt;modifier.xxx&gt; đã khớp 100% giữa 2 file.
          </div>
        )}

        <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
          {/* Panel 1: MythicLib Wrapper */}
          <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3.5 space-y-3">
            <div className="text-xs font-semibold text-[#F59E0B]">{t(lang, "wrapperTitle")}</div>
            <div className="grid grid-cols-2 gap-2.5">
              <div>
                <label className="block text-[11px] text-slate-400 mb-1">MythicLib Skill ID</label>
                <input
                  value={skillId}
                  onChange={(e) => setSkillId(e.target.value.toUpperCase().replace(/\s+/g, "_"))}
                  className="w-full px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                />
              </div>
              <div>
                <label className="block text-[11px] text-slate-400 mb-1">Display Name</label>
                <input
                  value={displayName}
                  onChange={(e) => setDisplayName(e.target.value)}
                  className="w-full px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] text-xs text-slate-100"
                />
              </div>
            </div>
            <div className="grid grid-cols-2 gap-2.5">
              <div>
                <label className="block text-[11px] text-slate-400 mb-1">mythicmobs-skill-id</label>
                <input
                  value={mmSkillId}
                  onChange={(e) => setMmSkillId(e.target.value)}
                  className="w-full px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                />
              </div>
              <div>
                <label className="block text-[11px] text-slate-400 mb-1">
                  MM Cooldown (để trống để MMOItems tự đếm ngược)
                </label>
                <input
                  value={cooldownExpr}
                  onChange={(e) => setCooldownExpr(e.target.value)}
                  placeholder="Để trống (khuyên dùng)"
                  className="w-full px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100 placeholder:text-slate-600"
                />
              </div>
            </div>

            {/* Modifiers Chips */}
            <div>
              <label className="block text-[11px] text-slate-400 mb-1">Modifiers</label>
              <div className="flex flex-wrap gap-1.5 mb-2">
                {modifiers.map((m) => (
                  <span
                    key={m}
                    className="inline-flex items-center gap-1 px-2 py-0.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-[11px] text-amber-300"
                  >
                    {m}
                    <button
                      onClick={() => setModifiers(modifiers.filter((x) => x !== m))}
                      className="text-slate-500 hover:text-rose-400"
                    >
                      ×
                    </button>
                  </span>
                ))}
              </div>
              <div className="flex gap-1.5">
                <input
                  value={newMod}
                  onChange={(e) => setNewMod(e.target.value)}
                  placeholder="duration / knockback..."
                  className="flex-1 px-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                />
                <button
                  onClick={() => {
                    const clean = newMod.trim().toLowerCase();
                    if (clean && !modifiers.includes(clean)) {
                      setModifiers([...modifiers, clean]);
                      setNewMod("");
                    }
                  }}
                  className="px-2.5 py-1 rounded bg-[#1E293B] hover:bg-slate-700 text-xs text-slate-200"
                >
                  + Add
                </button>
              </div>
            </div>

            <div>
              <label className="block text-[11px] text-slate-400 mb-1">Skill Lore</label>
              <textarea
                rows={3}
                value={loreText}
                onChange={(e) => setLoreText(e.target.value)}
                className="w-full p-2 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
              />
            </div>

            {/* 1-Click Attach to MMOItem */}
            <div className="pt-2 border-t border-[#1E293B] space-y-2">
              <div className="text-xs font-semibold text-slate-200 flex items-center gap-1.5">
                <Link2 className="w-3.5 h-3.5 text-[#F59E0B]" />
                {t(lang, "attachToItem")} (1-Click Sync)
              </div>
              <div className="grid grid-cols-2 gap-2">
                <select
                  value={attachItemKey}
                  onChange={(e) => setAttachItemKey(e.target.value)}
                  className="px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-200"
                >
                  <option value="">-- Không gắn --</option>
                  {workspace.items.map((it) => (
                    <option key={`${it.item_type}:${it.id}`} value={`${it.item_type}:${it.id}`}>
                      {it.item_type}:{it.id}
                    </option>
                  ))}
                </select>
                <select
                  value={attachMode}
                  onChange={(e) => setAttachMode(e.target.value)}
                  className="px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-200"
                >
                  {schema.ability_triggers.map((tr) => (
                    <option key={tr} value={tr}>
                      {tr}
                    </option>
                  ))}
                </select>
              </div>
            </div>
          </div>

          {/* Panel 2: MythicMobs Mechanics */}
          <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3.5 space-y-3">
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold text-[#F59E0B]">
                {t(lang, "mechanicsTitle")}
              </span>
              <button
                onClick={() => setMechanics([...mechanics, "damage{a=<modifier.damage>} @Target"])}
                className="flex items-center gap-1 px-2 py-0.5 rounded bg-[#0B0F17] border border-[#1E293B] hover:border-[#F59E0B] text-[11px] text-slate-200"
              >
                <Plus className="w-3 h-3" /> Line
              </button>
            </div>

            <div className="space-y-1.5">
              {mechanics.map((line, idx) => (
                <div key={idx} className="flex items-center gap-1.5">
                  <span className="text-[10px] font-mono text-slate-500 w-4">{idx + 1}</span>
                  <input
                    value={line}
                    onChange={(e) => {
                      const next = [...mechanics];
                      next[idx] = e.target.value;
                      setMechanics(next);
                    }}
                    className="flex-1 px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-emerald-300 focus:border-[#F59E0B] focus:outline-none"
                  />
                  <button
                    onClick={() => setMechanics(mechanics.filter((_, i) => i !== idx))}
                    className="p-1 text-slate-500 hover:text-rose-400"
                  >
                    <Trash2 className="w-3.5 h-3.5" />
                  </button>
                </div>
              ))}
            </div>

            {/* Quick Insert Picker from Schema Registry */}
            <div className="pt-2 border-t border-[#1E293B] space-y-2">
              <div className="text-[11px] font-medium text-slate-400">
                Chèn nhanh Mechanic &amp; Targeter (Schema Registry):
              </div>
              <div className="flex flex-wrap gap-1">
                {schema.mythicmobs_mechanics.slice(0, 12).map((m) => (
                  <button
                    key={m.name}
                    title={m.description}
                    onClick={() => setMechanics([...mechanics, `${m.syntax} @Target`])}
                    className="px-1.5 py-0.5 rounded bg-[#0B0F17] hover:bg-[#1E293B] border border-[#1E293B] font-mono text-[10px] text-slate-300"
                  >
                    +{m.name}
                  </button>
                ))}
              </div>
              <div className="flex flex-wrap gap-1">
                {schema.mythicmobs_targeters.slice(0, 8).map((tg) => (
                  <button
                    key={tg.name}
                    title={tg.description}
                    onClick={() => {
                      if (mechanics.length === 0) return;
                      const next = [...mechanics];
                      next[next.length - 1] = `${next[next.length - 1]} ${tg.syntax}`;
                      setMechanics(next);
                    }}
                    className="px-1.5 py-0.5 rounded bg-[#0B0F17] hover:bg-[#1E293B] border border-amber-500/20 font-mono text-[10px] text-amber-300"
                  >
                    {tg.name}
                  </button>
                ))}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};
