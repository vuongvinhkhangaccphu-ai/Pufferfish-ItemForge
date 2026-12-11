import React, { useEffect, useState } from "react";
import { Eye, Sun, Moon, Type, Code, Gauge, Shield, Flame } from "lucide-react";
import {
  ItemBalanceMetrics,
  ItemDocument,
  Lang,
  TooltipLine,
  TooltipRenderResult,
} from "../types";
import { renderTooltip, resolveTexture } from "../api/tauriBridge";
import { t } from "../i18n";

interface TooltipPreviewProps {
  lang: Lang;
  item: ItemDocument | null;
  metrics: ItemBalanceMetrics | null;
  tierAvgDps: number | null;
}

const RenderSpans: React.FC<{ line: TooltipLine }> = ({ line }) => {
  if (!line.spans.length) {
    return <div className="h-3" />;
  }
  return (
    <div className="leading-[1.45] whitespace-pre-wrap break-words">
      {line.spans.map((sp, idx) => (
        <span
          key={idx}
          style={{
            color: sp.color,
            fontWeight: sp.bold ? 700 : 400,
            fontStyle: sp.italic ? "italic" : "normal",
            textDecoration: `${sp.underlined ? "underline " : ""}${
              sp.strikethrough ? "line-through" : ""
            }`.trim(),
          }}
        >
          {sp.text}
        </span>
      ))}
    </div>
  );
};

export const TooltipPreview: React.FC<TooltipPreviewProps> = ({
  lang,
  item,
  metrics,
  tierAvgDps,
}) => {
  const [pixelFont, setPixelFont] = useState(true);
  const [darkBackdrop, setDarkBackdrop] = useState(true);
  const [showRaw, setShowRaw] = useState(false);
  const [tooltip, setTooltip] = useState<TooltipRenderResult | null>(null);
  const [textureUri, setTextureUri] = useState<string | null>(null);

  useEffect(() => {
    if (!item) {
      setTooltip(null);
      setTextureUri(null);
      return;
    }
    let cancelled = false;
    renderTooltip(item, showRaw)
      .then((res) => {
        if (!cancelled) setTooltip(res);
      })
      .catch(() => {});
    resolveTexture(item.material, item.custom_model_data, item.item_model)
      .then((uri) => {
        if (!cancelled) setTextureUri(uri);
      })
      .catch(() => {
        if (!cancelled) setTextureUri(null);
      });
    return () => {
      cancelled = true;
    };
  }, [item, showRaw]);

  return (
    <aside className="w-[340px] shrink-0 bg-[#111827] border-l border-[#1E293B] flex flex-col min-h-0">
      {/* Header Controls */}
      <div className="px-3 py-2 border-b border-[#1E293B] flex items-center justify-between gap-1">
        <div className="flex items-center gap-1.5 text-xs font-semibold text-slate-200">
          <Eye className="w-3.5 h-3.5 text-[#F59E0B]" />
          <span>{t(lang, "tooltipTitle")}</span>
        </div>
        <div className="flex items-center gap-1">
          <button
            onClick={() => setPixelFont((v) => !v)}
            title={pixelFont ? t(lang, "mcPixelFont") : t(lang, "crispViFont")}
            className="px-1.5 py-0.5 rounded bg-[#151C2C] hover:bg-[#1E293B] border border-[#1E293B] text-[10px] text-slate-300 flex items-center gap-1"
          >
            <Type className="w-3 h-3 text-[#F59E0B]" />
            <span>{pixelFont ? "MC" : "VI"}</span>
          </button>
          <button
            onClick={() => setShowRaw((v) => !v)}
            title={showRaw ? t(lang, "rawVars") : t(lang, "resolvedLore")}
            className={`px-1.5 py-0.5 rounded border text-[10px] flex items-center gap-1 ${
              showRaw
                ? "bg-[#F59E0B]/20 border-[#F59E0B]/50 text-[#F59E0B]"
                : "bg-[#151C2C] border-[#1E293B] text-slate-300"
            }`}
          >
            <Code className="w-3 h-3" />
          </button>
          <button
            onClick={() => setDarkBackdrop((v) => !v)}
            title={darkBackdrop ? t(lang, "darkBg") : t(lang, "lightBg")}
            className="p-1 rounded bg-[#151C2C] hover:bg-[#1E293B] border border-[#1E293B] text-slate-300"
          >
            {darkBackdrop ? <Moon className="w-3 h-3" /> : <Sun className="w-3 h-3 text-amber-400" />}
          </button>
        </div>
      </div>

      {/* Live Preview Stage */}
      <div
        className={`flex-1 overflow-y-auto p-4 flex flex-col gap-4 ${
          darkBackdrop
            ? "bg-[radial-gradient(#1e293b_1px,transparent_1px)] [background-size:16px_16px] bg-[#0B0F17]"
            : "bg-[radial-gradient(#cbd5e1_1px,transparent_1px)] [background-size:16px_16px] bg-slate-200"
        }`}
      >
        {item ? (
          <>
            {/* Inventory Slot + Texture Preview */}
            <div className="flex items-center gap-3">
              <div className="w-12 h-12 rounded bg-[#8B8B8B]/30 border-2 border-[#373737] shadow-inner flex items-center justify-center shrink-0 overflow-hidden">
                {textureUri ? (
                  <img
                    src={textureUri}
                    alt={item.material}
                    className="w-10 h-10 object-contain [image-rendering:pixelated]"
                  />
                ) : (
                  <span className="font-mono text-[9px] text-center px-1 text-amber-300 leading-tight">
                    {item.material.split("_")[0]}
                  </span>
                )}
              </div>
              <div className={`min-w-0 ${darkBackdrop ? "text-slate-300" : "text-slate-800"}`}>
                <div className="font-mono text-xs font-semibold truncate">{item.id}</div>
                <div className="text-[11px] opacity-75 font-mono truncate">
                  {item.material}
                  {item.custom_model_data ? ` • CMD:${item.custom_model_data}` : ""}
                  {item.item_model ? ` • ${item.item_model}` : ""}
                </div>
              </div>
            </div>

            {/* Minecraft Tooltip Box */}
            <div
              className={`mc-tooltip-outer px-3.5 py-2.5 text-[13px] ${
                pixelFont ? "mc-font-pixel" : "mc-font-crisp"
              }`}
            >
              {tooltip ? (
                <>
                  <div className="mb-1.5 text-[14px]">
                    <RenderSpans line={tooltip.title} />
                  </div>
                  <div className="space-y-0.5">
                    {tooltip.lines.map((line, i) => (
                      <RenderSpans key={i} line={line} />
                    ))}
                  </div>
                </>
              ) : (
                <div className="text-slate-400 text-xs">Loading preview...</div>
              )}
            </div>
          </>
        ) : (
          <div className="text-center text-xs text-slate-500 my-auto">
            {lang === "vi" ? "Chọn 1 item bên trái để xem Tooltip." : "Select an item to preview."}
          </div>
        )}
      </div>

      {/* Power & Balance Summary Footer */}
      {metrics && (
        <div className="p-3 border-t border-[#1E293B] bg-[#151C2C] space-y-2">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold text-slate-200 flex items-center gap-1.5">
              <Gauge className="w-3.5 h-3.5 text-[#F59E0B]" />
              {t(lang, "balanceSummary")}
            </span>
            <span
              className={`px-1.5 py-0.5 rounded text-[10px] font-semibold uppercase ${
                metrics.status === "overpowered"
                  ? "bg-[#F43F5E]/20 text-[#F43F5E]"
                  : metrics.status === "underpowered"
                  ? "bg-amber-500/20 text-amber-400"
                  : "bg-[#10B981]/20 text-[#10B981]"
              }`}
            >
              {metrics.status === "overpowered"
                ? t(lang, "overpowered")
                : metrics.status === "underpowered"
                ? t(lang, "underpowered")
                : t(lang, "balanced")}
            </span>
          </div>

          <div className="grid grid-cols-3 gap-1.5 text-center">
            <div className="bg-[#0B0F17] border border-[#1E293B] rounded p-1.5">
              <div className="text-[10px] text-slate-500 flex items-center justify-center gap-1">
                <Flame className="w-3 h-3 text-amber-400" /> DPS
              </div>
              <div className="font-mono text-xs font-semibold text-slate-100">{metrics.dps}</div>
            </div>
            <div className="bg-[#0B0F17] border border-[#1E293B] rounded p-1.5">
              <div className="text-[10px] text-slate-500">Crit DPS</div>
              <div className="font-mono text-xs font-semibold text-amber-400">{metrics.crit_dps}</div>
            </div>
            <div className="bg-[#0B0F17] border border-[#1E293B] rounded p-1.5">
              <div className="text-[10px] text-slate-500 flex items-center justify-center gap-1">
                <Shield className="w-3 h-3 text-emerald-400" /> EHP
              </div>
              <div className="font-mono text-xs font-semibold text-emerald-400">
                {metrics.effective_hp}
              </div>
            </div>
          </div>

          <div className="flex items-center justify-between text-[11px] text-slate-400 font-mono">
            <span>
              Tier Avg DPS: <strong className="text-slate-200">{tierAvgDps ?? "-"}</strong>
            </span>
            <span>
              Dev:{" "}
              <strong
                className={
                  metrics.deviation_pct >= 35
                    ? "text-[#F43F5E]"
                    : metrics.deviation_pct <= -35
                    ? "text-amber-400"
                    : "text-[#10B981]"
                }
              >
                {metrics.deviation_pct > 0 ? "+" : ""}
                {metrics.deviation_pct}%
              </strong>
            </span>
          </div>
        </div>
      )}
    </aside>
  );
};
