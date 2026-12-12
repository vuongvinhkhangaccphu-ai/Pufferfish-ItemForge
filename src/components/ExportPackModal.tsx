import React, { useMemo, useState } from "react";
import { X, PackageCheck, Layers, Sparkles, Search, CheckSquare, Square, FolderOutput } from "lucide-react";
import { Lang, WorkspaceData } from "../types";
import { exportPack, pickFolderDialog, pickSavePackDialog } from "../api/tauriBridge";

interface ExportPackModalProps {
  lang: Lang;
  workspace: WorkspaceData;
  initialSetFilter: string | null;
  onClose: () => void;
  onExported: (msg: string) => void;
}

export const ExportPackModal: React.FC<ExportPackModalProps> = ({
  lang,
  workspace,
  initialSetFilter,
  onClose,
  onExported,
}) => {
  const [packName, setPackName] = useState(
    initialSetFilter ? `${initialSetFilter.toLowerCase()}-pack` : "custom-pack"
  );
  const [itemQuery, setItemQuery] = useState("");
  const [exporting, setExporting] = useState(false);
  const [customOutDir, setCustomOutDir] = useState<string>(() => {
    try {
      return localStorage.getItem("itemforge_last_export_dir") || "";
    } catch {
      return "";
    }
  });
  const [customOutFile, setCustomOutFile] = useState<string | null>(null);

  // Pre-select items matching initialSetFilter (or none if user wants to pick manually)
  const [selectedItems, setSelectedItems] = useState<Set<string>>(() => {
    const s = new Set<string>();
    if (initialSetFilter) {
      for (const it of workspace.items) {
        if ((it.set || "").toUpperCase() === initialSetFilter.toUpperCase()) {
          s.add(`${it.item_type}:${it.id}`);
        }
      }
    }
    return s;
  });

  const [selectedSkills, setSelectedSkills] = useState<Set<string>>(() => {
    const s = new Set<string>();
    if (initialSetFilter) {
      const mlIds = new Set(workspace.mythiclib_skills.map((x) => x.id.toUpperCase()));
      for (const it of workspace.items) {
        if ((it.set || "").toUpperCase() === initialSetFilter.toUpperCase()) {
          for (const ab of it.abilities) {
            const norm = ab.skill_type.toUpperCase().replace(/-/g, "_");
            if (mlIds.has(norm)) s.add(norm);
          }
        }
      }
    }
    return s;
  });

  const [selectedStandaloneMm, setSelectedStandaloneMm] = useState<Set<string>>(new Set());

  const allSetIds = useMemo(() => {
    const s = new Set<string>(workspace.sets.map((x) => x.id));
    for (const it of workspace.items) {
      if (it.set && it.set.trim()) s.add(it.set);
    }
    return Array.from(s).sort();
  }, [workspace]);

  const filteredItems = useMemo(() => {
    const q = itemQuery.trim().toLowerCase();
    return workspace.items.filter(
      (it) =>
        !q ||
        it.id.toLowerCase().includes(q) ||
        it.item_type.toLowerCase().includes(q) ||
        (it.set || "").toLowerCase().includes(q)
    );
  }, [workspace.items, itemQuery]);

  const mlIdSet = useMemo(
    () => new Set(workspace.mythiclib_skills.map((s) => s.id.toUpperCase())),
    [workspace.mythiclib_skills]
  );

  const toggleItem = (key: string, autoTickLinkedSkills: boolean) => {
    const next = new Set(selectedItems);
    if (next.has(key)) {
      next.delete(key);
    } else {
      next.add(key);
      if (autoTickLinkedSkills) {
        const found = workspace.items.find((i) => `${i.item_type}:${i.id}` === key);
        if (found) {
          const nextSkills = new Set(selectedSkills);
          for (const ab of found.abilities) {
            const norm = ab.skill_type.toUpperCase().replace(/-/g, "_");
            if (mlIdSet.has(norm)) nextSkills.add(norm);
          }
          setSelectedSkills(nextSkills);
        }
      }
    }
    setSelectedItems(next);
  };

  const quickSelectSet = (setId: string) => {
    const nextItems = new Set<string>();
    const nextSkills = new Set<string>();
    for (const it of workspace.items) {
      if ((it.set || "").toUpperCase() === setId.toUpperCase()) {
        nextItems.add(`${it.item_type}:${it.id}`);
        for (const ab of it.abilities) {
          const norm = ab.skill_type.toUpperCase().replace(/-/g, "_");
          if (mlIdSet.has(norm)) nextSkills.add(norm);
        }
      }
    }
    setSelectedItems(nextItems);
    setSelectedSkills(nextSkills);
    setPackName(`${setId.toLowerCase()}-pack`);
  };

  const selectAll = () => {
    setSelectedItems(new Set(workspace.items.map((i) => `${i.item_type}:${i.id}`)));
    setSelectedSkills(new Set(workspace.mythiclib_skills.map((s) => s.id)));
  };

  const clearAll = () => {
    setSelectedItems(new Set());
    setSelectedSkills(new Set());
    setSelectedStandaloneMm(new Set());
  };

  const resolvedTargetPath = () => {
    if (customOutFile) return customOutFile;
    const slug = (packName.trim() || "custom-pack").toLowerCase().replace(/\s+/g, "-");
    if (customOutDir) {
      const sep = customOutDir.includes("\\") ? "\\" : "/";
      return `${customOutDir.replace(/[\\/]+$/, "")}${sep}${slug}.ifpack.yml`;
    }
    return null;
  };

  const handleExport = async () => {
    setExporting(true);
    try {
      const rep = await exportPack(
        {
          pack_name: packName.trim() || "custom-pack",
          item_keys: Array.from(selectedItems),
          mythiclib_skill_ids: Array.from(selectedSkills),
          mythicmobs_skill_ids: Array.from(selectedStandaloneMm),
        },
        resolvedTargetPath()
      );
      onExported(
        lang === "vi"
          ? `Đã xuất ${rep.item_count} item + ${rep.mythiclib_skill_count} MythicLib skill + ${rep.mythicmobs_skill_count} MythicMobs skill → ${rep.out_path}`
          : `Exported ${rep.item_count} items + ${rep.mythiclib_skill_count} ML skills + ${rep.mythicmobs_skill_count} MM skills → ${rep.out_path}`
      );
      onClose();
    } catch (err) {
      onExported(String(err));
    } finally {
      setExporting(false);
    }
  };

  const totalSelected = selectedItems.size + selectedSkills.size + selectedStandaloneMm.size;

  return (
    <div className="fixed inset-0 z-50 bg-black/70 flex items-center justify-center p-4">
      <div className="w-full max-w-3xl bg-[#111827] border border-[#1E293B] rounded-lg shadow-2xl flex flex-col max-h-[85vh]">
        {/* Header */}
        <div className="px-4 py-3 border-b border-[#1E293B] flex items-center justify-between">
          <div className="flex items-center gap-2">
            <PackageCheck className="w-4 h-4 text-[#10B981]" />
            <h3 className="text-sm font-semibold text-slate-100">
              {lang === "vi"
                ? "Chọn Item & Skill cần xuất (.ifpack.yml)"
                : "Select Items & Skills to Export (.ifpack.yml)"}
            </h3>
          </div>
          <button
            onClick={onClose}
            className="p-1 rounded hover:bg-[#1E293B] text-slate-400 hover:text-slate-200"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Pack Name + Quick Select Bar */}
        <div className="px-4 py-3 border-b border-[#1E293B] bg-[#151C2C] space-y-2.5">
          <div className="flex items-center gap-3 flex-wrap">
            <div className="flex-1 min-w-[200px]">
              <label className="block text-[10px] text-slate-400 mb-1">
                {lang === "vi" ? "Tên gói Pack" : "Pack Name"}
              </label>
              <input
                value={packName}
                onChange={(e) => setPackName(e.target.value)}
                placeholder="solar-guardian-pack"
                className="w-full px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100 focus:border-[#F59E0B] focus:outline-none"
              />
            </div>
            <div className="flex items-end gap-1.5 pt-4">
              <button
                onClick={selectAll}
                className="px-2.5 py-1.5 rounded bg-[#0B0F17] hover:bg-[#1E293B] border border-[#1E293B] text-[11px] text-slate-300"
              >
                {lang === "vi" ? "Chọn tất cả" : "Select All"}
              </button>
              <button
                onClick={clearAll}
                className="px-2.5 py-1.5 rounded bg-[#0B0F17] hover:bg-[#1E293B] border border-[#1E293B] text-[11px] text-slate-400"
              >
                {lang === "vi" ? "Bỏ chọn hết" : "Clear"}
              </button>
            </div>
          </div>

          {allSetIds.length > 0 && (
            <div className="flex items-center gap-1.5 flex-wrap">
              <span className="text-[11px] text-slate-400 flex items-center gap-1">
                <Layers className="w-3 h-3 text-[#F59E0B]" />
                {lang === "vi" ? "Chọn nhanh theo Set:" : "Quick pick Set:"}
              </span>
              {allSetIds.map((sid) => (
                <button
                  key={sid}
                  onClick={() => quickSelectSet(sid)}
                  className="px-2 py-0.5 rounded bg-[#0B0F17] hover:border-[#F59E0B] border border-[#1E293B] font-mono text-[10px] text-amber-300"
                >
                  {sid}
                </button>
              ))}
            </div>
          )}
        </div>

        {/* Two-Column Picker: Items | Skills */}
        <div className="flex-1 grid grid-cols-1 md:grid-cols-2 divide-y md:divide-y-0 md:divide-x divide-[#1E293B] min-h-0 overflow-hidden">
          {/* Left: Items */}
          <div className="flex flex-col min-h-0">
            <div className="p-2.5 border-b border-[#1E293B] space-y-2">
              <div className="flex items-center justify-between text-xs font-semibold text-slate-200">
                <span>Items ({selectedItems.size}/{workspace.items.length})</span>
                <span className="text-[10px] font-normal text-slate-500">
                  {lang === "vi" ? "Tự tick skill gắn kèm" : "Auto-ticks linked skills"}
                </span>
              </div>
              <div className="relative">
                <Search className="w-3.5 h-3.5 text-slate-500 absolute left-2.5 top-2" />
                <input
                  value={itemQuery}
                  onChange={(e) => setItemQuery(e.target.value)}
                  placeholder={lang === "vi" ? "Lọc item..." : "Filter items..."}
                  className="w-full pl-8 pr-2 py-1 rounded bg-[#0B0F17] border border-[#1E293B] text-xs text-slate-200"
                />
              </div>
            </div>
            <div className="flex-1 overflow-y-auto p-2 space-y-1">
              {filteredItems.map((it) => {
                const key = `${it.item_type}:${it.id}`;
                const checked = selectedItems.has(key);
                return (
                  <button
                    key={key}
                    onClick={() => toggleItem(key, true)}
                    className={`w-full text-left px-2.5 py-1.5 rounded flex items-center justify-between gap-2 border transition ${
                      checked
                        ? "bg-[#F59E0B]/10 border-[#F59E0B]/50 text-slate-100"
                        : "bg-[#0B0F17]/60 border-transparent hover:bg-[#151C2C] text-slate-300"
                    }`}
                  >
                    <div className="flex items-center gap-2 min-w-0">
                      {checked ? (
                        <CheckSquare className="w-3.5 h-3.5 text-[#F59E0B] shrink-0" />
                      ) : (
                        <Square className="w-3.5 h-3.5 text-slate-600 shrink-0" />
                      )}
                      <div className="min-w-0">
                        <div className="font-mono text-xs truncate">{it.id}</div>
                        <div className="text-[10px] text-slate-500 truncate">
                          {it.item_type}
                          {it.set ? ` • Set: ${it.set}` : ""}
                          {it.tier ? ` • ${it.tier}` : ""}
                        </div>
                      </div>
                    </div>
                  </button>
                );
              })}
            </div>
          </div>

          {/* Right: Skills (MythicLib + standalone MythicMobs) */}
          <div className="flex flex-col min-h-0">
            <div className="p-2.5 border-b border-[#1E293B] flex items-center justify-between text-xs font-semibold text-slate-200">
              <span className="flex items-center gap-1.5">
                <Sparkles className="w-3.5 h-3.5 text-[#F59E0B]" />
                Skills ({selectedSkills.size}/{workspace.mythiclib_skills.length})
              </span>
              <span className="text-[10px] font-normal text-slate-500">
                MythicLib + MythicMobs
              </span>
            </div>
            <div className="flex-1 overflow-y-auto p-2 space-y-1">
              {workspace.mythiclib_skills.map((sk) => {
                const checked = selectedSkills.has(sk.id);
                return (
                  <button
                    key={sk.id}
                    onClick={() => {
                      const next = new Set(selectedSkills);
                      if (next.has(sk.id)) next.delete(sk.id);
                      else next.add(sk.id);
                      setSelectedSkills(next);
                    }}
                    className={`w-full text-left px-2.5 py-1.5 rounded flex items-center gap-2 border transition ${
                      checked
                        ? "bg-[#10B981]/10 border-[#10B981]/50 text-slate-100"
                        : "bg-[#0B0F17]/60 border-transparent hover:bg-[#151C2C] text-slate-300"
                    }`}
                  >
                    {checked ? (
                      <CheckSquare className="w-3.5 h-3.5 text-[#10B981] shrink-0" />
                    ) : (
                      <Square className="w-3.5 h-3.5 text-slate-600 shrink-0" />
                    )}
                    <div className="min-w-0">
                      <div className="font-mono text-xs truncate">{sk.id}</div>
                      <div className="text-[10px] text-slate-500 truncate">
                        MM: {sk.mythicmobs_skill_id} • {sk.modifiers.join(", ")}
                      </div>
                    </div>
                  </button>
                );
              })}

              {/* Standalone MythicMobs skills not wrapped by MythicLib */}
              {workspace.mythicmobs_skills
                .filter(
                  (mm) => !workspace.mythiclib_skills.some((ml) => ml.mythicmobs_skill_id === mm.id)
                )
                .map((mm) => {
                  const checked = selectedStandaloneMm.has(mm.id);
                  return (
                    <button
                      key={`mm:${mm.id}`}
                      onClick={() => {
                        const next = new Set(selectedStandaloneMm);
                        if (next.has(mm.id)) next.delete(mm.id);
                        else next.add(mm.id);
                        setSelectedStandaloneMm(next);
                      }}
                      className={`w-full text-left px-2.5 py-1.5 rounded flex items-center gap-2 border transition ${
                        checked
                          ? "bg-[#10B981]/10 border-[#10B981]/50 text-slate-100"
                          : "bg-[#0B0F17]/60 border-transparent hover:bg-[#151C2C] text-slate-300"
                      }`}
                    >
                      {checked ? (
                        <CheckSquare className="w-3.5 h-3.5 text-[#10B981] shrink-0" />
                      ) : (
                        <Square className="w-3.5 h-3.5 text-slate-600 shrink-0" />
                      )}
                      <div className="min-w-0">
                        <div className="font-mono text-xs truncate">{mm.id}</div>
                        <div className="text-[10px] text-slate-500 truncate">
                          MythicMobs only ({mm.file_name})
                        </div>
                      </div>
                    </button>
                  );
                })}
            </div>
          </div>
        </div>

        {/* Footer with Save As / Remember Server Import Dir */}
        <div className="px-4 py-3 border-t border-[#1E293B] bg-[#151C2C] space-y-2">
          <div className="flex items-center justify-between gap-2 flex-wrap">
            <span className="text-[11px] font-mono text-slate-400 truncate max-w-[460px]">
              {resolvedTargetPath() ||
                `plugins/ItemForgeSync/import/${(packName || "custom-pack")
                  .toLowerCase()
                  .replace(/\s+/g, "-")}.ifpack.yml`}
            </span>
            <div className="flex items-center gap-1.5">
              <button
                onClick={async () => {
                  const dir = await pickFolderDialog("Chọn thư mục ItemForgeSync/import/ của server");
                  if (dir) {
                    setCustomOutDir(dir);
                    setCustomOutFile(null);
                    try {
                      localStorage.setItem("itemforge_last_export_dir", dir);
                    } catch {
                      // ignore
                    }
                  }
                }}
                className="flex items-center gap-1 px-2 py-1 rounded bg-[#0B0F17] hover:bg-[#1E293B] border border-[#1E293B] text-[11px] text-slate-300"
              >
                <FolderOutput className="w-3 h-3 text-[#F59E0B]" />
                {lang === "vi" ? "Chọn thư mục đích" : "Target Folder"}
              </button>
              <button
                onClick={async () => {
                  const slug = (packName.trim() || "custom-pack").toLowerCase().replace(/\s+/g, "-");
                  const p = await pickSavePackDialog(`${slug}.ifpack.yml`);
                  if (p) setCustomOutFile(p);
                }}
                className="px-2 py-1 rounded bg-[#0B0F17] hover:bg-[#1E293B] border border-[#1E293B] text-[11px] text-slate-300"
              >
                Save As...
              </button>
            </div>
          </div>

          <div className="flex items-center justify-end gap-2">
            <button
              onClick={onClose}
              className="px-3 py-1.5 rounded bg-[#0B0F17] hover:bg-[#1E293B] border border-[#1E293B] text-xs text-slate-300"
            >
              {lang === "vi" ? "Hủy" : "Cancel"}
            </button>
            <button
              disabled={exporting || totalSelected === 0}
              onClick={handleExport}
              className="flex items-center gap-1.5 px-3.5 py-1.5 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950 font-semibold text-xs disabled:opacity-40"
            >
              <PackageCheck className="w-3.5 h-3.5" />
              {lang === "vi"
                ? `Xuất Pack (${selectedItems.size} item, ${selectedSkills.size + selectedStandaloneMm.size} skill)`
                : `Export Pack (${selectedItems.size} items, ${selectedSkills.size + selectedStandaloneMm.size} skills)`}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
