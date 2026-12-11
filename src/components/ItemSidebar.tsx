import React, { useMemo, useState } from "react";
import {
  Search,
  Plus,
  Copy,
  Trash2,
  ChevronRight,
  ChevronDown,
  Package,
  Filter,
} from "lucide-react";
import { ItemDocument, ItemTier, Lang, ValidationIssue } from "../types";
import { t } from "../i18n";

interface ItemSidebarProps {
  lang: Lang;
  items: ItemDocument[];
  itemTypes: string[];
  tiers: ItemTier[];
  issues: ValidationIssue[];
  selectedKey: string | null;
  searchInputRef: React.RefObject<HTMLInputElement>;
  onSelect: (item: ItemDocument) => void;
  onCreateItem: (itemType: string) => void;
  onDuplicateItem: (item: ItemDocument) => void;
  onDeleteItem: (item: ItemDocument) => void;
}

export const ItemSidebar: React.FC<ItemSidebarProps> = ({
  lang,
  items,
  itemTypes,
  tiers,
  issues,
  selectedKey,
  searchInputRef,
  onSelect,
  onCreateItem,
  onDuplicateItem,
  onDeleteItem,
}) => {
  const [query, setQuery] = useState("");
  const [tierFilter, setTierFilter] = useState("ALL");
  const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});
  const [createType, setCreateType] = useState("SWORD");

  const errorKeys = useMemo(() => {
    const s = new Set<string>();
    for (const iss of issues) {
      if (iss.severity === "error" && iss.item_type && iss.item_id) {
        s.add(`${iss.item_type}:${iss.item_id}`);
      }
    }
    return s;
  }, [issues]);

  const grouped = useMemo(() => {
    const q = query.trim().toLowerCase();
    const map = new Map<string, ItemDocument[]>();
    for (const it of items) {
      if (tierFilter !== "ALL" && (it.tier || "") !== tierFilter) continue;
      if (
        q &&
        !it.id.toLowerCase().includes(q) &&
        !it.name.toLowerCase().includes(q) &&
        !it.item_type.toLowerCase().includes(q)
      ) {
        continue;
      }
      const list = map.get(it.item_type) || [];
      list.push(it);
      map.set(it.item_type, list);
    }
    return Array.from(map.entries()).sort((a, b) => a[0].localeCompare(b[0]));
  }, [items, query, tierFilter]);

  const selectedItem = useMemo(
    () => items.find((i) => `${i.item_type}:${i.id}` === selectedKey) || null,
    [items, selectedKey]
  );

  const tierBadgeColor = (tier?: string | null) => {
    switch ((tier || "").toUpperCase()) {
      case "MYTHIC":
        return "text-rose-400 border-rose-500/30 bg-rose-500/10";
      case "LEGENDARY":
        return "text-amber-400 border-amber-500/30 bg-amber-500/10";
      case "EPIC":
        return "text-purple-400 border-purple-500/30 bg-purple-500/10";
      case "RARE":
        return "text-blue-400 border-blue-500/30 bg-blue-500/10";
      case "UNCOMMON":
        return "text-emerald-400 border-emerald-500/30 bg-emerald-500/10";
      default:
        return "text-slate-400 border-slate-700 bg-slate-800/60";
    }
  };

  return (
    <aside className="w-[264px] shrink-0 bg-[#111827] border-r border-[#1E293B] flex flex-col min-h-0">
      {/* Search + Filter */}
      <div className="p-2.5 space-y-2 border-b border-[#1E293B]">
        <div className="relative">
          <Search className="w-3.5 h-3.5 text-slate-500 absolute left-2.5 top-2" />
          <input
            ref={searchInputRef}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder={t(lang, "searchPlaceholder")}
            className="w-full pl-8 pr-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] text-xs text-slate-200 placeholder:text-slate-500 focus:outline-none focus:border-[#F59E0B]"
          />
        </div>

        <div className="flex items-center gap-1.5">
          <Filter className="w-3.5 h-3.5 text-slate-500 shrink-0" />
          <select
            value={tierFilter}
            onChange={(e) => setTierFilter(e.target.value)}
            className="flex-1 bg-[#0B0F17] border border-[#1E293B] rounded px-2 py-1 text-xs text-slate-300 focus:outline-none focus:border-[#F59E0B]"
          >
            <option value="ALL">{t(lang, "allTiers")}</option>
            {tiers.map((tr) => (
              <option key={tr.id} value={tr.id}>
                {tr.id}
              </option>
            ))}
          </select>
        </div>

        {/* Create / Duplicate / Delete Bar */}
        <div className="flex items-center gap-1">
          <select
            value={createType}
            onChange={(e) => setCreateType(e.target.value)}
            className="w-[92px] bg-[#0B0F17] border border-[#1E293B] rounded px-1.5 py-1 text-[11px] font-mono text-slate-300"
          >
            {Array.from(new Set(["SWORD", "ARMOR", "BOW", "STAFF", "GEM_STONE", "CONSUMABLE", ...itemTypes])).map(
              (tp) => (
                <option key={tp} value={tp}>
                  {tp}
                </option>
              )
            )}
          </select>
          <button
            onClick={() => onCreateItem(createType)}
            className="flex-1 flex items-center justify-center gap-1 px-2 py-1 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950 font-medium text-xs transition"
          >
            <Plus className="w-3.5 h-3.5" />
            <span>{t(lang, "newItem")}</span>
          </button>
          <button
            disabled={!selectedItem}
            onClick={() => selectedItem && onDuplicateItem(selectedItem)}
            title={t(lang, "duplicate")}
            className="p-1.5 rounded bg-[#151C2C] hover:bg-[#1E293B] border border-[#1E293B] text-slate-300 disabled:opacity-40"
          >
            <Copy className="w-3.5 h-3.5" />
          </button>
          <button
            disabled={!selectedItem}
            onClick={() => selectedItem && onDeleteItem(selectedItem)}
            title={t(lang, "delete")}
            className="p-1.5 rounded bg-[#151C2C] hover:bg-rose-500/20 border border-[#1E293B] text-slate-300 hover:text-rose-400 disabled:opacity-40"
          >
            <Trash2 className="w-3.5 h-3.5" />
          </button>
        </div>
      </div>

      {/* Category Tree */}
      <div className="flex-1 overflow-y-auto p-1.5 space-y-1">
        {grouped.map(([type, list]) => {
          const isCollapsed = !!collapsed[type];
          return (
            <div key={type}>
              <button
                onClick={() => setCollapsed((p) => ({ ...p, [type]: !p[type] }))}
                className="w-full flex items-center justify-between px-2 py-1 rounded text-[11px] font-semibold uppercase tracking-wider text-slate-400 hover:bg-[#151C2C]"
              >
                <span className="flex items-center gap-1.5">
                  {isCollapsed ? (
                    <ChevronRight className="w-3.5 h-3.5" />
                  ) : (
                    <ChevronDown className="w-3.5 h-3.5" />
                  )}
                  <Package className="w-3 h-3 text-[#F59E0B]" />
                  {type}
                </span>
                <span className="font-mono text-[10px] text-slate-500">{list.length}</span>
              </button>

              {!isCollapsed && (
                <div className="mt-0.5 space-y-0.5 pl-2">
                  {list.map((it) => {
                    const key = `${it.item_type}:${it.id}`;
                    const active = key === selectedKey;
                    const hasErr = errorKeys.has(key);
                    return (
                      <button
                        key={key}
                        onClick={() => onSelect(it)}
                        className={`w-full text-left px-2 py-1.5 rounded flex items-center justify-between gap-1.5 transition border ${
                          active
                            ? "bg-[#151C2C] border-[#F59E0B]/60 text-slate-100"
                            : "border-transparent hover:bg-[#151C2C]/60 text-slate-300"
                        }`}
                      >
                        <div className="min-w-0">
                          <div className="flex items-center gap-1.5">
                            {hasErr && <span className="w-1.5 h-1.5 rounded-full bg-[#F43F5E] shrink-0" />}
                            <span className="font-mono text-xs truncate">{it.id}</span>
                          </div>
                          <div className="text-[10px] text-slate-500 truncate">{it.material}</div>
                        </div>
                        {it.tier && (
                          <span
                            className={`px-1.5 py-0.5 rounded border text-[9px] font-mono shrink-0 ${tierBadgeColor(
                              it.tier
                            )}`}
                          >
                            {it.tier.slice(0, 4)}
                          </span>
                        )}
                      </button>
                    );
                  })}
                </div>
              )}
            </div>
          );
        })}

        {grouped.length === 0 && (
          <div className="text-center py-8 text-xs text-slate-500">
            {lang === "vi" ? "Không tìm thấy vật phẩm phù hợp." : "No matching items."}
          </div>
        )}
      </div>
    </aside>
  );
};
