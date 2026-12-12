import React, { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  AppMode,
  BalanceReport,
  ItemDocument,
  Lang,
  ValidationIssue,
  WorkspaceBundleResponse,
} from "./types";
import {
  analyzeBalance,
  deleteItem,
  listenMcpEvents,
  loadWorkspace,
  pickFolderDialog,
  saveItem,
} from "./api/tauriBridge";
import { Topbar } from "./components/Topbar";
import { ItemSidebar } from "./components/ItemSidebar";
import { ItemEditor } from "./components/ItemEditor";
import { TooltipPreview } from "./components/TooltipPreview";
import { SkillStudio } from "./components/SkillStudio";
import { BalanceMatrix } from "./components/BalanceMatrix";
import { SettingsSchema } from "./components/SettingsSchema";
import { DiagnosticsBar } from "./components/DiagnosticsBar";
import { ExportPackModal } from "./components/ExportPackModal";
import { SetTierStudio } from "./components/SetTierStudio";

export const App: React.FC = () => {
  const [lang, setLang] = useState<Lang>("vi");
  const [mode, setMode] = useState<AppMode>("items");
  const [bundle, setBundle] = useState<WorkspaceBundleResponse | null>(null);
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [selectedSkillId, setSelectedSkillId] = useState<string | null>(null);
  const [draft, setDraft] = useState<ItemDocument | null>(null);
  const [dirty, setDirty] = useState(false);
  const [history, setHistory] = useState<ItemDocument[]>([]);
  const [future, setFuture] = useState<ItemDocument[]>([]);
  const [diagOpen, setDiagOpen] = useState(false);
  const [toast, setToast] = useState<string | null>(null);
  const [balanceReport, setBalanceReport] = useState<BalanceReport | null>(null);
  const [exportModalOpen, setExportModalOpen] = useState(false);
  const [exportInitialSet, setExportInitialSet] = useState<string | null>(null);

  const searchRef = useRef<HTMLInputElement>(null);

  const notify = useCallback((msg: string) => {
    setToast(msg);
    setTimeout(() => setToast((cur) => (cur === msg ? null : cur)), 3200);
  }, []);

  const refreshWorkspace = useCallback(
    async (overridePath?: string, focusKey?: string) => {
      try {
        const res = await loadWorkspace(overridePath);
        setBundle(res);
        const targetKey =
          focusKey ||
          selectedKey ||
          (res.workspace.items[0]
            ? `${res.workspace.items[0].item_type}:${res.workspace.items[0].id}`
            : null);
        if (targetKey) {
          const found = res.workspace.items.find((i) => `${i.item_type}:${i.id}` === targetKey);
          if (found) {
            setSelectedKey(targetKey);
            setDraft(found);
            setDirty(false);
            setHistory([]);
            setFuture([]);
          }
        }
      } catch (err) {
        notify(String(err));
      }
    },
    [selectedKey, notify]
  );

  useEffect(() => {
    refreshWorkspace();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Refresh balance summary whenever active item type or workspace changes
  useEffect(() => {
    if (!draft) return;
    analyzeBalance(draft.item_type)
      .then(setBalanceReport)
      .catch(() => {});
  }, [draft?.item_type, bundle]);

  // Listen to MCP Live IPC events from itemforge-mcp
  useEffect(() => {
    let unlisten: (() => void) | null = null;
    listenMcpEvents((ev) => {
      if (ev.event === "focus_item" && ev.item_type && ev.item_id) {
        const key = `${ev.item_type.toUpperCase()}:${ev.item_id}`;
        setMode("items");
        refreshWorkspace(undefined, key);
        notify(`MCP Live focused ${key}`);
      } else if (ev.event === "focus_skill" && ev.skill_id) {
        setMode("skills");
        setSelectedSkillId(ev.skill_id);
        refreshWorkspace();
        notify(`MCP Live focused skill ${ev.skill_id}`);
      } else if (ev.event === "reload_workspace") {
        refreshWorkspace();
        notify("MCP Live updated workspace");
      }
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, [refreshWorkspace, notify]);

  const handleSave = useCallback(async () => {
    if (!draft) return;
    try {
      const updated = await saveItem(draft);
      setBundle(updated);
      const key = `${draft.item_type}:${draft.id}`;
      setSelectedKey(key);
      const fresh = updated.workspace.items.find((i) => `${i.item_type}:${i.id}` === key);
      if (fresh) setDraft(fresh);
      setDirty(false);
      notify(lang === "vi" ? `Đã lưu ${draft.id}` : `Saved ${draft.id}`);
    } catch (err) {
      notify(String(err));
    }
  }, [draft, lang, notify]);

  // Keyboard shortcuts: Ctrl+S (Save), Ctrl+K (Quick search)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        handleSave();
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setMode("items");
        searchRef.current?.focus();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [handleSave]);

  const handleSelectItem = (item: ItemDocument) => {
    setSelectedKey(`${item.item_type}:${item.id}`);
    setDraft(item);
    setDirty(false);
    setHistory([]);
    setFuture([]);
  };

  const handleEditDraft = (next: ItemDocument) => {
    if (draft) {
      setHistory((prev) => [...prev.slice(-30), draft]);
      setFuture([]);
    }
    setDraft(next);
    setDirty(true);
  };

  const handleUndo = () => {
    if (history.length === 0 || !draft) return;
    const prev = history[history.length - 1];
    setHistory((h) => h.slice(0, -1));
    setFuture((f) => [draft, ...f]);
    setDraft(prev);
    setDirty(true);
  };

  const handleRedo = () => {
    if (future.length === 0 || !draft) return;
    const next = future[0];
    setFuture((f) => f.slice(1));
    setHistory((h) => [...h, draft]);
    setDraft(next);
    setDirty(true);
  };

  const handleCreateItem = (itemType: string, initialSet?: string | null) => {
    const prefix = initialSet ? `${initialSet}_` : "NEW_";
    const id = `${prefix}${itemType}_${Math.floor(100 + Math.random() * 900)}`;
    const created: ItemDocument = {
      id,
      item_type: itemType,
      source_file: "",
      material: itemType === "ARMOR" ? "DIAMOND_CHESTPLATE" : itemType === "BOW" ? "BOW" : "DIAMOND_SWORD",
      name: `<bold><gradient:#F59E0B:#FDE047>${id}</gradient></bold>`,
      tier: bundle?.workspace.tiers[0]?.id || "COMMON",
      set: initialSet ?? null,
      lore: ["&7Vật phẩm mới tạo từ PufferFish ItemForge."],
      custom_model_data: null,
      item_model: null,
      dye_color: null,
      unbreakable: true,
      hide_flags: true,
      required_level: 10,
      required_class: [],
      soulbound_level: null,
      gem_color: null,
      gem_sockets: [],
      upgrade: null,
      numeric_stats:
        itemType === "ARMOR"
          ? { armor: 6, "max-health": 20, defense: 15 }
          : { "attack-damage": 15, "attack-speed": 1.6, "critical-strike-chance": 10 },
      elements: {},
      enchants: {},
      perm_effects: {},
      abilities: [],
      crafting: null,
      extra_stats: {},
      raw_yaml: "",
    };
    setDraft(created);
    setSelectedKey(`${itemType}:${id}`);
    setDirty(true);
    setMode("items");
  };

  const handleDuplicateItem = (src: ItemDocument) => {
    const copy: ItemDocument = {
      ...structuredClone(src),
      id: `${src.id}_COPY`,
    };
    setDraft(copy);
    setSelectedKey(`${copy.item_type}:${copy.id}`);
    setDirty(true);
  };

  const handleDeleteItem = async (target: ItemDocument) => {
    try {
      const updated = await deleteItem(target.item_type, target.id);
      setBundle(updated);
      const first = updated.workspace.items[0] || null;
      setDraft(first);
      setSelectedKey(first ? `${first.item_type}:${first.id}` : null);
      setDirty(false);
      notify(`Deleted ${target.id}`);
    } catch (err) {
      notify(String(err));
    }
  };

  const handleJumpToIssue = (iss: ValidationIssue) => {
    if (iss.item_type && iss.item_id && bundle) {
      const found = bundle.workspace.items.find(
        (i) => i.item_type === iss.item_type && i.id === iss.item_id
      );
      if (found) {
        setMode("items");
        handleSelectItem(found);
      }
    } else if (iss.skill_id) {
      setMode("skills");
      setSelectedSkillId(iss.skill_id);
    }
  };

  const activeMetrics = useMemo(() => {
    if (!draft || !balanceReport) return null;
    return balanceReport.items.find((i) => i.item_id === draft.id) || null;
  }, [draft, balanceReport]);

  const tierAvgDps = useMemo(() => {
    if (!draft?.tier || !balanceReport) return null;
    const summary = balanceReport.tier_summaries.find((t) => t.tier === draft.tier);
    return summary ? summary.avg_dps : null;
  }, [draft, balanceReport]);

  const errorCount = bundle?.issues.filter((i) => i.severity === "error").length ?? 0;
  const warningCount = bundle?.issues.filter((i) => i.severity === "warning").length ?? 0;

  return (
    <div className="h-screen w-screen flex flex-col bg-[#0B0F17] text-slate-100 overflow-hidden">
      <Topbar
        lang={lang}
        onToggleLang={() => setLang((l) => (l === "vi" ? "en" : "vi"))}
        mode={mode}
        onChangeMode={setMode}
        workspacePath={bundle?.workspace.root_path || ""}
        onSelectWorkspace={async () => {
          const dir = await pickFolderDialog("Select Minecraft plugins/ directory");
          if (dir) refreshWorkspace(dir);
        }}
        dirty={dirty}
        onSave={handleSave}
        onValidate={() => {
          refreshWorkspace();
          setDiagOpen(true);
        }}
        errorCount={errorCount}
        warningCount={warningCount}
        bridgeAddr={bundle?.bridge_addr || "127.0.0.1:47821"}
      />

      {/* Main Content Area */}
      <div className="flex-1 flex min-h-0 overflow-hidden">
        {bundle ? (
          <>
            {mode === "items" && (
              <>
                <ItemSidebar
                  lang={lang}
                  items={bundle.workspace.items}
                  itemTypes={bundle.workspace.item_types}
                  tiers={bundle.workspace.tiers}
                  sets={bundle.workspace.sets}
                  issues={bundle.issues}
                  selectedKey={selectedKey}
                  searchInputRef={searchRef}
                  onSelect={handleSelectItem}
                  onCreateItem={handleCreateItem}
                  onDuplicateItem={handleDuplicateItem}
                  onDeleteItem={handleDeleteItem}
                  onExportPack={(setFilter) => {
                    setExportInitialSet(setFilter);
                    setExportModalOpen(true);
                  }}
                />
                <ItemEditor
                  lang={lang}
                  item={draft}
                  workspace={bundle.workspace}
                  schema={bundle.schema}
                  canUndo={history.length > 0}
                  canRedo={future.length > 0}
                  onUndo={handleUndo}
                  onRedo={handleRedo}
                  onChange={handleEditDraft}
                  onNotify={notify}
                />
                <TooltipPreview
                  lang={lang}
                  item={draft}
                  metrics={activeMetrics}
                  tierAvgDps={tierAvgDps}
                />
              </>
            )}

            {mode === "sets" && (
              <SetTierStudio
                lang={lang}
                workspace={bundle.workspace}
                schema={bundle.schema}
                onWorkspaceUpdated={(resp) => setBundle(resp)}
                onNotify={notify}
              />
            )}

            {mode === "skills" && (
              <SkillStudio
                lang={lang}
                workspace={bundle.workspace}
                schema={bundle.schema}
                selectedSkillId={selectedSkillId}
                onSelectSkill={setSelectedSkillId}
                onBundleSaved={(resp) => setBundle(resp)}
                onNotify={notify}
              />
            )}

            {mode === "balance" && (
              <BalanceMatrix
                lang={lang}
                workspace={bundle.workspace}
                onJumpToItem={(tp, id) => {
                  const found = bundle.workspace.items.find(
                    (i) => i.item_type === tp && i.id === id
                  );
                  if (found) {
                    setMode("items");
                    handleSelectItem(found);
                  }
                }}
                onWorkspaceUpdated={(resp) => setBundle(resp)}
                onNotify={notify}
              />
            )}

            {mode === "settings" && (
              <SettingsSchema
                lang={lang}
                workspace={bundle.workspace}
                schema={bundle.schema}
                bridgeAddr={bundle.bridge_addr}
                onSelectWorkspace={async () => {
                  const dir = await pickFolderDialog("Select Minecraft plugins/ directory");
                  if (dir) refreshWorkspace(dir);
                }}
                onWorkspaceUpdated={(resp) => setBundle(resp)}
                onNotify={notify}
              />
            )}
          </>
        ) : (
          <div className="flex-1 flex items-center justify-center text-xs text-slate-400">
            Loading PufferFish ItemForge workspace...
          </div>
        )}
      </div>

      {/* VS Code-style Bottom Diagnostics Panel */}
      <DiagnosticsBar
        lang={lang}
        issues={bundle?.issues || []}
        expanded={diagOpen}
        onToggle={() => setDiagOpen((v) => !v)}
        onJumpToIssue={handleJumpToIssue}
      />

      {/* Selective Export Pack Modal */}
      {exportModalOpen && bundle && (
        <ExportPackModal
          lang={lang}
          workspace={bundle.workspace}
          initialSetFilter={exportInitialSet}
          onClose={() => setExportModalOpen(false)}
          onExported={notify}
        />
      )}

      {/* Subtle Toast Notification */}
      {toast && (
        <div className="fixed bottom-10 right-4 z-50 px-3 py-2 rounded bg-[#151C2C] border border-[#F59E0B]/60 text-xs text-slate-100 shadow-xl">
          {toast}
        </div>
      )}
    </div>
  );
};
