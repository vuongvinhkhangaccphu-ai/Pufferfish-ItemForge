import React from "react";
import { AlertCircle, AlertTriangle, ChevronDown, ChevronUp, CheckCircle2 } from "lucide-react";
import { Lang, ValidationIssue } from "../types";
import { t } from "../i18n";

interface DiagnosticsBarProps {
  lang: Lang;
  issues: ValidationIssue[];
  expanded: boolean;
  onToggle: () => void;
  onJumpToIssue: (issue: ValidationIssue) => void;
}

export const DiagnosticsBar: React.FC<DiagnosticsBarProps> = ({
  lang,
  issues,
  expanded,
  onToggle,
  onJumpToIssue,
}) => {
  const errors = issues.filter((i) => i.severity === "error").length;
  const warnings = issues.filter((i) => i.severity === "warning").length;

  return (
    <div className="shrink-0 bg-[#111827] border-t border-[#1E293B]">
      <button
        onClick={onToggle}
        className="w-full h-7 px-3 flex items-center justify-between text-xs hover:bg-[#151C2C] transition"
      >
        <div className="flex items-center gap-3">
          <span className="font-semibold text-slate-300">{t(lang, "problems")}</span>
          <span className="flex items-center gap-1 text-[#F43F5E] font-mono text-[11px]">
            <AlertCircle className="w-3.5 h-3.5" />
            {errors} {t(lang, "errors")}
          </span>
          <span className="flex items-center gap-1 text-[#F59E0B] font-mono text-[11px]">
            <AlertTriangle className="w-3.5 h-3.5" />
            {warnings} {t(lang, "warnings")}
          </span>
          {errors === 0 && warnings === 0 && (
            <span className="flex items-center gap-1 text-[#10B981] text-[11px]">
              <CheckCircle2 className="w-3.5 h-3.5" />
              {t(lang, "noProblems")}
            </span>
          )}
        </div>
        {expanded ? (
          <ChevronDown className="w-3.5 h-3.5 text-slate-400" />
        ) : (
          <ChevronUp className="w-3.5 h-3.5 text-slate-400" />
        )}
      </button>

      {expanded && (
        <div className="h-[150px] overflow-y-auto border-t border-[#1E293B] bg-[#0B0F17] divide-y divide-[#1E293B]/60">
          {issues.length === 0 ? (
            <div className="px-4 py-6 text-xs text-slate-500 text-center">
              {t(lang, "noProblems")}
            </div>
          ) : (
            issues.map((iss, idx) => (
              <button
                key={idx}
                onClick={() => onJumpToIssue(iss)}
                className="w-full text-left px-3 py-1.5 hover:bg-[#151C2C] flex items-start justify-between gap-3 transition"
              >
                <div className="flex items-start gap-2 min-w-0">
                  {iss.severity === "error" ? (
                    <AlertCircle className="w-3.5 h-3.5 text-[#F43F5E] mt-0.5 shrink-0" />
                  ) : (
                    <AlertTriangle className="w-3.5 h-3.5 text-[#F59E0B] mt-0.5 shrink-0" />
                  )}
                  <div className="min-w-0">
                    <div className="text-xs text-slate-200">{iss.message}</div>
                    {iss.suggestions.length > 0 && (
                      <div className="text-[11px] text-slate-400 font-mono mt-0.5">
                        Gợi ý: {iss.suggestions.join(", ")}
                      </div>
                    )}
                  </div>
                </div>
                <div className="text-[10px] font-mono text-slate-500 shrink-0">
                  {iss.item_id ? `${iss.item_type}:${iss.item_id}` : iss.skill_id || iss.code}
                  {iss.field ? ` • ${iss.field}` : ""}
                </div>
              </button>
            ))
          )}
        </div>
      )}
    </div>
  );
};
