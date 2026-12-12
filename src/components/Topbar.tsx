import React from "react";
import {
  FolderOpen,
  Sword,
  Layers,
  Sparkles,
  Scale,
  Settings,
  Save,
  ShieldCheck,
  Radio,
  Languages,
} from "lucide-react";
import { AppMode, Lang } from "../types";
import { t } from "../i18n";

interface TopbarProps {
  lang: Lang;
  onToggleLang: () => void;
  mode: AppMode;
  onChangeMode: (m: AppMode) => void;
  workspacePath: string;
  onSelectWorkspace: () => void;
  dirty: boolean;
  onSave: () => void;
  onValidate: () => void;
  errorCount: number;
  warningCount: number;
  bridgeAddr: string;
}

export const Topbar: React.FC<TopbarProps> = ({
  lang,
  onToggleLang,
  mode,
  onChangeMode,
  workspacePath,
  onSelectWorkspace,
  dirty,
  onSave,
  onValidate,
  errorCount,
  warningCount,
  bridgeAddr,
}) => {
  const shortPath = workspacePath.length > 34 ? "..." + workspacePath.slice(-31) : workspacePath;

  const navItems: { id: AppMode; label: string; icon: React.ReactNode }[] = [
    { id: "items", label: t(lang, "modeItems"), icon: <Sword className="w-3.5 h-3.5" /> },
    { id: "sets", label: t(lang, "modeSets"), icon: <Layers className="w-3.5 h-3.5" /> },
    { id: "skills", label: t(lang, "modeSkills"), icon: <Sparkles className="w-3.5 h-3.5" /> },
    { id: "balance", label: t(lang, "modeBalance"), icon: <Scale className="w-3.5 h-3.5" /> },
    { id: "settings", label: t(lang, "modeSettings"), icon: <Settings className="w-3.5 h-3.5" /> },
  ];

  return (
    <header className="h-[44px] shrink-0 bg-[#111827] border-b border-[#1E293B] px-3 flex items-center justify-between gap-2 select-none">
      {/* Brand + Workspace Picker */}
      <div className="flex items-center gap-2.5 min-w-0">
        <div className="flex items-center gap-2 shrink-0">
          <img src="/logo.png" alt="ItemForge" className="w-6 h-6 rounded" />
          <span className="font-semibold text-sm tracking-tight text-slate-100">
            PufferFish <span className="text-[#F59E0B]">ItemForge</span>
          </span>
        </div>

        <div className="h-4 w-px bg-[#1E293B]" />

        <button
          onClick={onSelectWorkspace}
          title={workspacePath}
          className="flex items-center gap-1.5 px-2 py-1 rounded bg-[#151C2C] hover:bg-[#1E293B] border border-[#1E293B] text-xs text-slate-300 transition truncate max-w-[240px]"
        >
          <FolderOpen className="w-3.5 h-3.5 text-[#F59E0B] shrink-0" />
          <span className="truncate font-mono text-[11px]">{shortPath || t(lang, "selectWorkspace")}</span>
        </button>
      </div>

      {/* Mode Switcher */}
      <nav className="flex items-center bg-[#0B0F17] p-0.5 rounded-md border border-[#1E293B]">
        {navItems.map((n) => {
          const active = mode === n.id;
          return (
            <button
              key={n.id}
              onClick={() => onChangeMode(n.id)}
              className={`flex items-center gap-1.5 px-2.5 py-1 rounded text-xs font-medium transition ${
                active
                  ? "bg-[#F59E0B] text-slate-950 shadow-sm"
                  : "text-slate-400 hover:text-slate-200 hover:bg-[#151C2C]"
              }`}
            >
              {n.icon}
              <span>{n.label}</span>
            </button>
          );
        })}
      </nav>

      {/* Right Actions */}
      <div className="flex items-center gap-1.5 shrink-0">
        <button
          onClick={onSave}
          className={`flex items-center gap-1.5 px-2.5 py-1 rounded text-xs font-medium transition border ${
            dirty
              ? "bg-[#F59E0B] hover:bg-amber-400 text-slate-950 border-amber-400"
              : "bg-[#151C2C] hover:bg-[#1E293B] text-slate-300 border-[#1E293B]"
          }`}
          title="Ctrl+S"
        >
          <Save className="w-3.5 h-3.5" />
          <span>{dirty ? t(lang, "save") : t(lang, "saved")}</span>
        </button>

        <button
          onClick={onValidate}
          className="flex items-center gap-1.5 px-2 py-1 rounded text-xs bg-[#151C2C] hover:bg-[#1E293B] border border-[#1E293B] text-slate-300 transition"
        >
          <ShieldCheck
            className={`w-3.5 h-3.5 ${
              errorCount > 0 ? "text-[#F43F5E]" : warningCount > 0 ? "text-[#F59E0B]" : "text-[#10B981]"
            }`}
          />
          <span className="hidden xl:inline">{t(lang, "validate")}</span>
          {errorCount > 0 && (
            <span className="px-1.5 py-0.2 rounded bg-[#F43F5E]/20 text-[#F43F5E] font-mono text-[11px]">
              {errorCount}
            </span>
          )}
        </button>

        <div
          title={`MCP IPC Bridge: http://${bridgeAddr}`}
          className="flex items-center gap-1 px-2 py-1 rounded bg-[#10B981]/10 border border-[#10B981]/30 text-[#10B981] text-[11px] font-medium"
        >
          <Radio className="w-3 h-3 animate-pulse" />
          <span>{t(lang, "mcpLive")}</span>
        </div>

        <button
          onClick={onToggleLang}
          className="flex items-center gap-1 px-2 py-1 rounded bg-[#151C2C] hover:bg-[#1E293B] border border-[#1E293B] text-xs font-mono text-slate-300"
          title="Switch Language VI / EN"
        >
          <Languages className="w-3.5 h-3.5 text-slate-400" />
          <span>{lang.toUpperCase()}</span>
        </button>
      </div>
    </header>
  );
};
