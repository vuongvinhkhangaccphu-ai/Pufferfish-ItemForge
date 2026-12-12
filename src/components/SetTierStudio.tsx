import React, { useState } from "react";
import { Layers, Award, FileText, Plus, Save, Trash2, Sparkles } from "lucide-react";
import {
  ItemSet,
  ItemTier,
  Lang,
  SchemaRegistry,
  WorkspaceBundleResponse,
  WorkspaceData,
} from "../types";
import {
  deleteItemSet,
  deleteItemTier,
  saveLoreFormat,
  upsertItemSet,
  upsertItemTier,
} from "../api/tauriBridge";

interface SetTierStudioProps {
  lang: Lang;
  workspace: WorkspaceData;
  schema: SchemaRegistry;
  onWorkspaceUpdated: (bundle: WorkspaceBundleResponse) => void;
  onNotify: (msg: string) => void;
}

type SubTab = "sets" | "tiers" | "lore";

export const SetTierStudio: React.FC<SetTierStudioProps> = ({
  lang,
  workspace,
  schema,
  onWorkspaceUpdated,
  onNotify,
}) => {
  const [subTab, setSubTab] = useState<SubTab>("sets");

  // --- SET EDITOR STATE ---
  const [setDraft, setSetDraft] = useState<ItemSet>(
    () =>
      workspace.sets[0] || {
        id: "NEW_SET",
        name: "&6Bộ Trang Bị Mới",
        lore_tag: [
          "&8&m------------------------",
          "&6Bộ Trang Bị Mới &7({pieces}/4)",
          "&7(2) &e+15% Sát thương kỹ năng",
        ],
        bonuses: { "2": { "skill-damage": 15 } },
      }
  );
  const [newPieceCount, setNewPieceCount] = useState("2");
  const [newBonusStat, setNewBonusStat] = useState("max-health");
  const [newBonusVal, setNewBonusVal] = useState(20);

  // --- TIER EDITOR STATE ---
  const [tierDraft, setTierDraft] = useState<ItemTier>(
    () =>
      workspace.tiers[0] || {
        id: "LEGENDARY",
        name: "<gradient:#F59E0B:#FDE047>Huyền Thoại</gradient>",
        prefix: "&6",
      }
  );

  // --- LORE FORMAT STATE ---
  const [loreText, setLoreText] = useState(() => workspace.lore_format.join("\n"));

  const numericStatKeys = schema.stats
    .filter((s) => s.value_type === "numeric")
    .map((s) => s.key);

  const addSetBonus = () => {
    const piece = newPieceCount.trim() || "2";
    const next = { ...setDraft.bonuses };
    next[piece] = { ...(next[piece] || {}), [newBonusStat]: newBonusVal };
    setSetDraft({ ...setDraft, bonuses: next });
  };

  const removeSetBonus = (piece: string, statKey: string) => {
    const next = { ...setDraft.bonuses };
    if (next[piece]) {
      const inner = { ...next[piece] };
      delete inner[statKey];
      if (Object.keys(inner).length === 0) delete next[piece];
      else next[piece] = inner;
    }
    setSetDraft({ ...setDraft, bonuses: next });
  };

  return (
    <div className="flex-1 flex flex-col bg-[#0B0F17] min-h-0 overflow-hidden">
      {/* Sub-tab header */}
      <div className="px-4 py-2 bg-[#111827] border-b border-[#1E293B] flex items-center gap-2">
        <button
          onClick={() => setSubTab("sets")}
          className={`flex items-center gap-1.5 px-3 py-1 rounded text-xs font-medium border transition ${
            subTab === "sets"
              ? "bg-[#151C2C] text-[#F59E0B] border-[#F59E0B]/40"
              : "text-slate-400 border-transparent hover:text-slate-200"
          }`}
        >
          <Layers className="w-3.5 h-3.5" />
          <span>Item Sets ({workspace.sets.length})</span>
        </button>
        <button
          onClick={() => setSubTab("tiers")}
          className={`flex items-center gap-1.5 px-3 py-1 rounded text-xs font-medium border transition ${
            subTab === "tiers"
              ? "bg-[#151C2C] text-[#F59E0B] border-[#F59E0B]/40"
              : "text-slate-400 border-transparent hover:text-slate-200"
          }`}
        >
          <Award className="w-3.5 h-3.5" />
          <span>Item Tiers ({workspace.tiers.length})</span>
        </button>
        <button
          onClick={() => {
            setLoreText(workspace.lore_format.join("\n"));
            setSubTab("lore");
          }}
          className={`flex items-center gap-1.5 px-3 py-1 rounded text-xs font-medium border transition ${
            subTab === "lore"
              ? "bg-[#151C2C] text-[#F59E0B] border-[#F59E0B]/40"
              : "text-slate-400 border-transparent hover:text-slate-200"
          }`}
        >
          <FileText className="w-3.5 h-3.5" />
          <span>lore-format.yml</span>
        </button>
      </div>

      {/* SUBTAB 1: ITEM SETS */}
      {subTab === "sets" && (
        <div className="flex-1 flex min-h-0 overflow-hidden">
          <aside className="w-[240px] shrink-0 bg-[#111827] border-r border-[#1E293B] flex flex-col">
            <div className="p-2.5 border-b border-[#1E293B] flex items-center justify-between">
              <span className="text-xs font-semibold text-slate-200">item-sets.yml</span>
              <button
                onClick={() =>
                  setSetDraft({
                    id: `SET_${Math.floor(100 + Math.random() * 900)}`,
                    name: "&6Bộ Trang Bị Mới",
                    lore_tag: [
                      "&8&m------------------------",
                      "&6Bộ Trang Bị Mới &7({pieces}/4)",
                      "&7(2) &e+15% Sát thương kỹ năng",
                    ],
                    bonuses: { "2": { "skill-damage": 15 } },
                  })
                }
                className="p-1 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950"
                title="New Set"
              >
                <Plus className="w-3.5 h-3.5" />
              </button>
            </div>
            <div className="flex-1 overflow-y-auto p-1.5 space-y-1">
              {workspace.sets.map((st) => (
                <button
                  key={st.id}
                  onClick={() => setSetDraft(structuredClone(st))}
                  className={`w-full text-left px-2.5 py-2 rounded border transition ${
                    st.id === setDraft.id
                      ? "bg-[#151C2C] border-[#F59E0B]/60 text-slate-100"
                      : "border-transparent hover:bg-[#151C2C]/60 text-slate-300"
                  }`}
                >
                  <div className="font-mono text-xs font-medium truncate">{st.id}</div>
                  <div className="text-[10px] text-slate-500 truncate">
                    {Object.keys(st.bonuses || {}).length} mốc bonus
                  </div>
                </button>
              ))}
            </div>
          </aside>

          <div className="flex-1 overflow-y-auto p-4 space-y-4 max-w-3xl">
            <div className="flex items-center justify-between">
              <h3 className="text-sm font-semibold text-slate-100">
                {lang === "vi" ? "Chỉnh sửa Item Set & Set Bonus" : "Edit Item Set & Set Bonuses"}
              </h3>
              <div className="flex items-center gap-2">
                <button
                  onClick={async () => {
                    const updated = await deleteItemSet(setDraft.id);
                    onWorkspaceUpdated(updated);
                    onNotify(`Deleted Set ${setDraft.id}`);
                  }}
                  className="px-2.5 py-1.5 rounded bg-rose-500/15 hover:bg-rose-500/25 text-rose-400 text-xs flex items-center gap-1"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                  {lang === "vi" ? "Xóa Set" : "Delete"}
                </button>
                <button
                  onClick={async () => {
                    const updated = await upsertItemSet(setDraft);
                    onWorkspaceUpdated(updated);
                    onNotify(`Đã lưu Set ${setDraft.id} vào item-sets.yml`);
                  }}
                  className="px-3 py-1.5 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950 font-semibold text-xs flex items-center gap-1.5"
                >
                  <Save className="w-3.5 h-3.5" />
                  {lang === "vi" ? "Lưu Set" : "Save Set"}
                </button>
              </div>
            </div>

            <div className="grid grid-cols-2 gap-3 bg-[#151C2C] border border-[#1E293B] rounded-md p-3">
              <div>
                <label className="block text-[11px] text-slate-400 mb-1">Set ID</label>
                <input
                  value={setDraft.id}
                  onChange={(e) =>
                    setSetDraft({ ...setDraft, id: e.target.value.toUpperCase().replace(/\s+/g, "_") })
                  }
                  className="w-full px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                />
              </div>
              <div>
                <label className="block text-[11px] text-slate-400 mb-1">Display Name</label>
                <input
                  value={setDraft.name}
                  onChange={(e) => setSetDraft({ ...setDraft, name: e.target.value })}
                  className="w-full px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                />
              </div>
            </div>

            <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3 space-y-2">
              <label className="block text-[11px] text-slate-400">
                Lore Tag (hiển thị trong Tooltip, dùng <code>{"{pieces}"}</code> cho số mảnh đang mặc)
              </label>
              <textarea
                rows={4}
                value={setDraft.lore_tag.join("\n")}
                onChange={(e) =>
                  setSetDraft({
                    ...setDraft,
                    lore_tag: e.target.value ? e.target.value.split("\n") : [],
                  })
                }
                className="w-full p-2.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
              />
            </div>

            {/* Piece Bonuses */}
            <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3 space-y-3">
              <div className="text-xs font-semibold text-[#F59E0B]">
                Set Bonuses (chỉ số cộng thêm theo số mảnh mặc)
              </div>
              <div className="flex items-center gap-2 flex-wrap">
                <input
                  value={newPieceCount}
                  onChange={(e) => setNewPieceCount(e.target.value)}
                  placeholder="2"
                  className="w-16 px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-center text-slate-100"
                />
                <select
                  value={newBonusStat}
                  onChange={(e) => setNewBonusStat(e.target.value)}
                  className="flex-1 min-w-[160px] px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-200"
                >
                  {numericStatKeys.map((k) => (
                    <option key={k} value={k}>
                      {k}
                    </option>
                  ))}
                </select>
                <input
                  type="number"
                  step="0.5"
                  value={newBonusVal}
                  onChange={(e) => setNewBonusVal(Number(e.target.value) || 0)}
                  className="w-24 px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                />
                <button
                  onClick={addSetBonus}
                  className="px-3 py-1.5 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950 font-semibold text-xs"
                >
                  + Thêm Bonus
                </button>
              </div>

              <div className="space-y-2">
                {Object.entries(setDraft.bonuses || {}).map(([pieces, stats]) => (
                  <div
                    key={pieces}
                    className="p-2.5 rounded bg-[#0B0F17] border border-[#1E293B] space-y-1.5"
                  >
                    <div className="text-[11px] font-semibold text-amber-400">
                      Mốc ({pieces} mảnh):
                    </div>
                    <div className="flex flex-wrap gap-1.5">
                      {Object.entries(stats).map(([sk, sv]) => (
                        <span
                          key={sk}
                          className="inline-flex items-center gap-1.5 px-2 py-0.5 rounded bg-[#151C2C] border border-[#1E293B] font-mono text-[11px] text-slate-200"
                        >
                          {sk}: <strong className="text-[#10B981]">+{sv}</strong>
                          <button
                            onClick={() => removeSetBonus(pieces, sk)}
                            className="text-slate-500 hover:text-rose-400"
                          >
                            ×
                          </button>
                        </span>
                      ))}
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </div>
      )}

      {/* SUBTAB 2: ITEM TIERS */}
      {subTab === "tiers" && (
        <div className="flex-1 flex min-h-0 overflow-hidden">
          <aside className="w-[240px] shrink-0 bg-[#111827] border-r border-[#1E293B] flex flex-col">
            <div className="p-2.5 border-b border-[#1E293B] flex items-center justify-between">
              <span className="text-xs font-semibold text-slate-200">item-tiers.yml</span>
              <button
                onClick={() =>
                  setTierDraft({
                    id: "ANCIENT",
                    name: "<gradient:#38BDF8:#A855F7>Cổ Đại</gradient>",
                    prefix: "&b",
                  })
                }
                className="p-1 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950"
                title="New Tier"
              >
                <Plus className="w-3.5 h-3.5" />
              </button>
            </div>
            <div className="flex-1 overflow-y-auto p-1.5 space-y-1">
              {workspace.tiers.map((tr) => (
                <button
                  key={tr.id}
                  onClick={() => setTierDraft({ ...tr })}
                  className={`w-full text-left px-2.5 py-2 rounded border transition ${
                    tr.id === tierDraft.id
                      ? "bg-[#151C2C] border-[#F59E0B]/60 text-slate-100"
                      : "border-transparent hover:bg-[#151C2C]/60 text-slate-300"
                  }`}
                >
                  <div className="font-mono text-xs font-medium truncate">{tr.id}</div>
                  <div className="text-[10px] text-slate-500 truncate">{tr.name}</div>
                </button>
              ))}
            </div>
          </aside>

          <div className="flex-1 overflow-y-auto p-4 space-y-4 max-w-2xl">
            <div className="flex items-center justify-between">
              <h3 className="text-sm font-semibold text-slate-100">
                {lang === "vi" ? "Chỉnh sửa Phẩm chất (Item Tier)" : "Edit Item Tier"}
              </h3>
              <div className="flex items-center gap-2">
                <button
                  onClick={async () => {
                    const updated = await deleteItemTier(tierDraft.id);
                    onWorkspaceUpdated(updated);
                    onNotify(`Deleted Tier ${tierDraft.id}`);
                  }}
                  className="px-2.5 py-1.5 rounded bg-rose-500/15 hover:bg-rose-500/25 text-rose-400 text-xs flex items-center gap-1"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                  {lang === "vi" ? "Xóa Tier" : "Delete"}
                </button>
                <button
                  onClick={async () => {
                    const updated = await upsertItemTier(tierDraft);
                    onWorkspaceUpdated(updated);
                    onNotify(`Đã lưu Tier ${tierDraft.id} vào item-tiers.yml`);
                  }}
                  className="px-3 py-1.5 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950 font-semibold text-xs flex items-center gap-1.5"
                >
                  <Save className="w-3.5 h-3.5" />
                  {lang === "vi" ? "Lưu Tier" : "Save Tier"}
                </button>
              </div>
            </div>

            <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3.5 space-y-3">
              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className="block text-[11px] text-slate-400 mb-1">Tier ID</label>
                  <input
                    value={tierDraft.id}
                    onChange={(e) =>
                      setTierDraft({
                        ...tierDraft,
                        id: e.target.value.toUpperCase().replace(/\s+/g, "_"),
                      })
                    }
                    className="w-full px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                  />
                </div>
                <div>
                  <label className="block text-[11px] text-slate-400 mb-1">
                    Unidentification Prefix
                  </label>
                  <input
                    value={tierDraft.prefix}
                    onChange={(e) => setTierDraft({ ...tierDraft, prefix: e.target.value })}
                    placeholder="&6"
                    className="w-full px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                  />
                </div>
              </div>
              <div>
                <div className="flex items-center justify-between mb-1">
                  <label className="text-[11px] text-slate-400">Display Name (hỗ trợ Gradient)</label>
                  <button
                    onClick={() =>
                      setTierDraft({
                        ...tierDraft,
                        name: `<gradient:#F59E0B:#EF4444>${tierDraft.id}</gradient>`,
                      })
                    }
                    className="text-[10px] px-1.5 py-0.5 rounded bg-[#0B0F17] border border-[#1E293B] text-amber-400 flex items-center gap-1"
                  >
                    <Sparkles className="w-2.5 h-2.5" /> Gradient
                  </button>
                </div>
                <input
                  value={tierDraft.name}
                  onChange={(e) => setTierDraft({ ...tierDraft, name: e.target.value })}
                  className="w-full px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
                />
              </div>
            </div>
          </div>
        </div>
      )}

      {/* SUBTAB 3: LORE FORMAT */}
      {subTab === "lore" && (
        <div className="flex-1 overflow-y-auto p-4 space-y-3 max-w-3xl">
          <div className="flex items-center justify-between">
            <div>
              <h3 className="text-sm font-semibold text-slate-100">MMOItems/lore-format.yml</h3>
              <p className="text-xs text-slate-400">
                Thứ tự các dòng &amp; biến hiển thị trên Live Minecraft Tooltip.
              </p>
            </div>
            <button
              onClick={async () => {
                const lines = loreText.split("\n").filter((l) => l.trim().length > 0);
                const updated = await saveLoreFormat(lines);
                onWorkspaceUpdated(updated);
                onNotify("Đã lưu lore-format.yml");
              }}
              className="px-3 py-1.5 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950 font-semibold text-xs flex items-center gap-1.5"
            >
              <Save className="w-3.5 h-3.5" />
              Lưu Lore Format
            </button>
          </div>

          <div className="flex flex-wrap gap-1">
            {[
              "{tier}",
              "{item-type}",
              "{attack-damage}",
              "{attack-speed}",
              "{critical-strike-chance}",
              "{max-health}",
              "{defense}",
              "{ability}",
              "{gem-stones}",
              "{set}",
              "{lore}",
              "{bar}",
              "{required-level}",
              "{required-class}",
            ].map((ph) => (
              <button
                key={ph}
                onClick={() => setLoreText((prev) => (prev ? `${prev}\n${ph}` : ph))}
                className="px-2 py-0.5 rounded bg-[#151C2C] hover:border-[#F59E0B] border border-[#1E293B] font-mono text-[10px] text-amber-300"
              >
                +{ph}
              </button>
            ))}
          </div>

          <textarea
            rows={18}
            value={loreText}
            onChange={(e) => setLoreText(e.target.value)}
            spellCheck={false}
            className="w-full p-3 rounded bg-[#151C2C] border border-[#1E293B] font-mono text-xs leading-5 text-emerald-200 focus:border-[#F59E0B] focus:outline-none"
          />
        </div>
      )}
    </div>
  );
};
