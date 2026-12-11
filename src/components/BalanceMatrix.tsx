import React, { useEffect, useMemo, useState } from "react";
import { Scale, ArrowUpDown, SlidersHorizontal, Check, AlertTriangle } from "lucide-react";
import {
  BalanceReport,
  BulkAdjustDiff,
  ItemBalanceMetrics,
  Lang,
  WorkspaceBundleResponse,
  WorkspaceData,
} from "../types";
import { analyzeBalance, applyBulkAdjust, previewBulkAdjust } from "../api/tauriBridge";
import { t } from "../i18n";

interface BalanceMatrixProps {
  lang: Lang;
  workspace: WorkspaceData;
  onJumpToItem: (itemType: string, itemId: string) => void;
  onWorkspaceUpdated: (bundle: WorkspaceBundleResponse) => void;
  onNotify: (msg: string) => void;
}

type SortField = "required_level" | "dps" | "crit_dps" | "effective_hp" | "deviation_pct";

export const BalanceMatrix: React.FC<BalanceMatrixProps> = ({
  lang,
  workspace,
  onJumpToItem,
  onWorkspaceUpdated,
  onNotify,
}) => {
  const [itemType, setItemType] = useState(workspace.item_types[0] || "SWORD");
  const [tierFilter, setTierFilter] = useState("ALL");
  const [metricAxis, setMetricAxis] = useState<"dps" | "effective_hp">("dps");
  const [sortBy, setSortBy] = useState<SortField>("required_level");
  const [sortAsc, setSortAsc] = useState(true);
  const [report, setReport] = useState<BalanceReport | null>(null);

  // Bulk Adjust controls
  const [bulkTier, setBulkTier] = useState("ALL");
  const [bulkStat, setBulkStat] = useState("attack-damage");
  const [bulkPct, setBulkPct] = useState(12);
  const [diffs, setDiffs] = useState<BulkAdjustDiff[]>([]);

  useEffect(() => {
    let cancelled = false;
    analyzeBalance(itemType)
      .then((r) => {
        if (!cancelled) setReport(r);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [itemType, workspace]);

  const sortedItems = useMemo(() => {
    if (!report) return [];
    const list = report.items.filter((i) => tierFilter === "ALL" || i.tier === tierFilter);
    return [...list].sort((a, b) => {
      const diff = (a[sortBy] as number) - (b[sortBy] as number);
      return sortAsc ? diff : -diff;
    });
  }, [report, tierFilter, sortBy, sortAsc]);

  const toggleSort = (field: SortField) => {
    if (sortBy === field) {
      setSortAsc((v) => !v);
    } else {
      setSortBy(field);
      setSortAsc(false);
    }
  };

  const maxLevel = useMemo(
    () => Math.max(10, ...sortedItems.map((i) => i.required_level)),
    [sortedItems]
  );
  const maxY = useMemo(
    () => Math.max(10, ...sortedItems.map((i) => (metricAxis === "dps" ? i.dps : i.effective_hp))),
    [sortedItems, metricAxis]
  );

  const dotColor = (m: ItemBalanceMetrics) => {
    if (m.status === "overpowered") return "bg-[#F43F5E] ring-[#F43F5E]/40";
    if (m.status === "underpowered") return "bg-amber-400 ring-amber-400/40";
    return "bg-[#10B981] ring-[#10B981]/40";
  };

  return (
    <div className="flex-1 overflow-y-auto bg-[#0B0F17] p-4 space-y-4">
      {/* Header & Filters */}
      <div className="flex items-center justify-between flex-wrap gap-3">
        <div className="flex items-center gap-2">
          <Scale className="w-4 h-4 text-[#F59E0B]" />
          <h2 className="text-sm font-semibold text-slate-100">{t(lang, "balanceMatrixTitle")}</h2>
        </div>

        <div className="flex items-center gap-2">
          <select
            value={itemType}
            onChange={(e) => {
              setItemType(e.target.value);
              setDiffs([]);
            }}
            className="px-2.5 py-1.5 rounded bg-[#151C2C] border border-[#1E293B] font-mono text-xs text-slate-200"
          >
            <option value="ALL">ALL TYPES</option>
            {workspace.item_types.map((tp) => (
              <option key={tp} value={tp}>
                {tp}
              </option>
            ))}
          </select>

          <select
            value={tierFilter}
            onChange={(e) => setTierFilter(e.target.value)}
            className="px-2.5 py-1.5 rounded bg-[#151C2C] border border-[#1E293B] font-mono text-xs text-slate-200"
          >
            <option value="ALL">{t(lang, "allTiers")}</option>
            {workspace.tiers.map((tr) => (
              <option key={tr.id} value={tr.id}>
                {tr.id}
              </option>
            ))}
          </select>

          <div className="flex rounded bg-[#151C2C] border border-[#1E293B] p-0.5 text-xs">
            <button
              onClick={() => setMetricAxis("dps")}
              className={`px-2 py-1 rounded ${
                metricAxis === "dps" ? "bg-[#F59E0B] text-slate-950 font-semibold" : "text-slate-400"
              }`}
            >
              Level vs DPS
            </button>
            <button
              onClick={() => setMetricAxis("effective_hp")}
              className={`px-2 py-1 rounded ${
                metricAxis === "effective_hp"
                  ? "bg-[#F59E0B] text-slate-950 font-semibold"
                  : "text-slate-400"
              }`}
            >
              Level vs EHP
            </button>
          </div>
        </div>
      </div>

      {/* Power Curve Scatter Chart + Bulk Adjust */}
      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        <div className="lg:col-span-2 bg-[#151C2C] border border-[#1E293B] rounded-md p-3.5">
          <div className="flex items-center justify-between mb-2">
            <span className="text-xs font-semibold text-slate-200">
              Power Curve: Required Level vs {metricAxis === "dps" ? "DPS" : "Effective HP"}
            </span>
            <div className="flex items-center gap-3 text-[11px] text-slate-400">
              <span className="flex items-center gap-1">
                <span className="w-2 h-2 rounded-full bg-[#10B981]" /> Balanced
              </span>
              <span className="flex items-center gap-1">
                <span className="w-2 h-2 rounded-full bg-[#F43F5E]" /> OP Outlier
              </span>
              <span className="flex items-center gap-1">
                <span className="w-2 h-2 rounded-full bg-amber-400" /> Underpowered
              </span>
            </div>
          </div>

          <div className="relative h-[220px] bg-[#0B0F17] border border-[#1E293B] rounded p-3 overflow-hidden">
            {/* Horizontal grid lines */}
            {[0.25, 0.5, 0.75].map((r) => (
              <div
                key={r}
                style={{ bottom: `${r * 100}%` }}
                className="absolute left-0 right-0 border-t border-dashed border-[#1E293B]"
              />
            ))}
            {/* Data points */}
            {sortedItems.map((m) => {
              const xPct = Math.min(94, Math.max(4, (m.required_level / maxLevel) * 90 + 4));
              const yVal = metricAxis === "dps" ? m.dps : m.effective_hp;
              const yPct = Math.min(92, Math.max(6, (yVal / maxY) * 86 + 6));
              return (
                <button
                  key={`${m.item_type}:${m.item_id}`}
                  onClick={() => onJumpToItem(m.item_type, m.item_id)}
                  style={{ left: `${xPct}%`, bottom: `${yPct}%` }}
                  title={`${m.item_id} | Lvl ${m.required_level} | DPS ${m.dps} | EHP ${m.effective_hp} | Dev ${m.deviation_pct}%`}
                  className={`group absolute -translate-x-1/2 translate-y-1/2 w-3.5 h-3.5 rounded-full ring-4 transition hover:scale-125 ${dotColor(
                    m
                  )}`}
                >
                  <span className="pointer-events-none opacity-0 group-hover:opacity-100 absolute bottom-5 left-1/2 -translate-x-1/2 whitespace-nowrap px-2 py-1 rounded bg-[#111827] border border-[#1E293B] text-[10px] font-mono text-slate-100 z-20 shadow-lg">
                    {m.item_id} ({metricAxis === "dps" ? `DPS ${m.dps}` : `EHP ${m.effective_hp}`})
                  </span>
                </button>
              );
            })}

            <div className="absolute bottom-1 right-2 text-[10px] font-mono text-slate-500">
              Max Lvl: {maxLevel}
            </div>
            <div className="absolute top-1 left-2 text-[10px] font-mono text-slate-500">
              Max {metricAxis === "dps" ? "DPS" : "EHP"}: {maxY}
            </div>
          </div>
        </div>

        {/* Bulk Adjust Panel */}
        <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-3.5 space-y-3">
          <div className="text-xs font-semibold text-[#F59E0B] flex items-center gap-1.5">
            <SlidersHorizontal className="w-3.5 h-3.5" />
            {t(lang, "bulkAdjust")}
          </div>

          <div className="grid grid-cols-2 gap-2">
            <div>
              <label className="block text-[10px] text-slate-400 mb-1">Tier Filter</label>
              <select
                value={bulkTier}
                onChange={(e) => setBulkTier(e.target.value)}
                className="w-full px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-200"
              >
                <option value="ALL">ALL</option>
                {workspace.tiers.map((tr) => (
                  <option key={tr.id} value={tr.id}>
                    {tr.id}
                  </option>
                ))}
              </select>
            </div>
            <div>
              <label className="block text-[10px] text-slate-400 mb-1">Delta (%)</label>
              <input
                type="number"
                value={bulkPct}
                onChange={(e) => setBulkPct(Number(e.target.value) || 0)}
                className="w-full px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-100"
              />
            </div>
          </div>

          <div>
            <label className="block text-[10px] text-slate-400 mb-1">Stat Key</label>
            <select
              value={bulkStat}
              onChange={(e) => setBulkStat(e.target.value)}
              className="w-full px-2 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-200"
            >
              <option value="attack-damage">attack-damage</option>
              <option value="attack-speed">attack-speed</option>
              <option value="critical-strike-chance">critical-strike-chance</option>
              <option value="critical-strike-power">critical-strike-power</option>
              <option value="max-health">max-health</option>
              <option value="defense">defense</option>
              <option value="armor">armor</option>
            </select>
          </div>

          <div className="flex gap-2">
            <button
              onClick={async () => {
                const res = await previewBulkAdjust({
                  item_type: itemType,
                  tier_filter: bulkTier === "ALL" ? null : bulkTier,
                  stat_key: bulkStat,
                  percent_delta: bulkPct,
                });
                setDiffs(res);
              }}
              className="flex-1 py-1.5 rounded bg-[#1E293B] hover:bg-slate-700 text-xs text-slate-200 font-medium"
            >
              {t(lang, "previewDiff")}
            </button>
            <button
              disabled={diffs.length === 0}
              onClick={async () => {
                const bundle = await applyBulkAdjust({
                  item_type: itemType,
                  tier_filter: bulkTier === "ALL" ? null : bulkTier,
                  stat_key: bulkStat,
                  percent_delta: bulkPct,
                });
                onWorkspaceUpdated(bundle);
                setDiffs([]);
                onNotify(`Bulk adjusted ${diffs.length} items (${bulkStat} ${bulkPct > 0 ? "+" : ""}${bulkPct}%)`);
              }}
              className="flex-1 py-1.5 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950 text-xs font-semibold disabled:opacity-40 flex items-center justify-center gap-1"
            >
              <Check className="w-3.5 h-3.5" />
              {t(lang, "applyBulk")}
            </button>
          </div>

          {diffs.length > 0 && (
            <div className="max-h-28 overflow-y-auto bg-[#0B0F17] border border-[#1E293B] rounded p-2 space-y-1 font-mono text-[11px]">
              {diffs.map((d) => (
                <div key={d.item_id} className="flex items-center justify-between">
                  <span className="text-slate-300 truncate">{d.item_id}</span>
                  <span>
                    <span className="text-slate-500">{d.old_value}</span> →{" "}
                    <span className="text-amber-400">{d.new_value}</span>
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>

      {/* Sortable Balance Table */}
      <div className="bg-[#151C2C] border border-[#1E293B] rounded-md overflow-x-auto">
        <table className="w-full text-left border-collapse text-xs">
          <thead>
            <tr className="border-b border-[#1E293B] bg-[#111827] text-[11px] text-slate-400">
              <th className="py-2 px-3">Item ID</th>
              <th className="py-2 px-3">Tier</th>
              <th className="py-2 px-3 cursor-pointer" onClick={() => toggleSort("required_level")}>
                <span className="inline-flex items-center gap-1">
                  Lvl <ArrowUpDown className="w-3 h-3" />
                </span>
              </th>
              <th className="py-2 px-3 cursor-pointer" onClick={() => toggleSort("dps")}>
                <span className="inline-flex items-center gap-1">
                  DPS <ArrowUpDown className="w-3 h-3" />
                </span>
              </th>
              <th className="py-2 px-3 cursor-pointer" onClick={() => toggleSort("crit_dps")}>
                <span className="inline-flex items-center gap-1">
                  Crit DPS <ArrowUpDown className="w-3 h-3" />
                </span>
              </th>
              <th className="py-2 px-3 cursor-pointer" onClick={() => toggleSort("effective_hp")}>
                <span className="inline-flex items-center gap-1">
                  EHP <ArrowUpDown className="w-3 h-3" />
                </span>
              </th>
              <th className="py-2 px-3">Abilities</th>
              <th className="py-2 px-3 cursor-pointer" onClick={() => toggleSort("deviation_pct")}>
                <span className="inline-flex items-center gap-1">
                  Deviation <ArrowUpDown className="w-3 h-3" />
                </span>
              </th>
              <th className="py-2 px-3">Status</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-[#1E293B]/60 font-mono">
            {sortedItems.map((m) => (
              <tr
                key={`${m.item_type}:${m.item_id}`}
                onClick={() => onJumpToItem(m.item_type, m.item_id)}
                className="hover:bg-[#1E293B]/40 cursor-pointer transition"
              >
                <td className="py-2 px-3 text-slate-100 font-semibold">{m.item_id}</td>
                <td className="py-2 px-3 text-slate-300">{m.tier}</td>
                <td className="py-2 px-3 text-slate-300">{m.required_level}</td>
                <td className="py-2 px-3 text-slate-100">{m.dps}</td>
                <td className="py-2 px-3 text-amber-400">{m.crit_dps}</td>
                <td className="py-2 px-3 text-emerald-400">{m.effective_hp}</td>
                <td className="py-2 px-3 text-slate-400">{m.ability_count}</td>
                <td
                  className={`py-2 px-3 ${
                    m.deviation_pct >= 35
                      ? "text-[#F43F5E]"
                      : m.deviation_pct <= -35
                      ? "text-amber-400"
                      : "text-[#10B981]"
                  }`}
                >
                  {m.deviation_pct > 0 ? "+" : ""}
                  {m.deviation_pct}%
                </td>
                <td className="py-2 px-3">
                  <span
                    className={`inline-flex items-center gap-1 px-2 py-0.5 rounded text-[10px] font-sans font-semibold ${
                      m.status === "overpowered"
                        ? "bg-[#F43F5E]/20 text-[#F43F5E]"
                        : m.status === "underpowered"
                        ? "bg-amber-500/20 text-amber-400"
                        : "bg-[#10B981]/20 text-[#10B981]"
                    }`}
                  >
                    {m.status !== "balanced" && <AlertTriangle className="w-3 h-3" />}
                    {m.status === "overpowered"
                      ? t(lang, "overpowered")
                      : m.status === "underpowered"
                      ? t(lang, "underpowered")
                      : t(lang, "balanced")}
                  </span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
};
