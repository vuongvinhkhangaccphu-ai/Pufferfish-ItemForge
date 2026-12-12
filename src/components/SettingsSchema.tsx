import React, { useState } from "react";
import { FolderOpen, FileArchive, Cpu, Database, Search, Copy, Check } from "lucide-react";
import {
  JarExtractReport,
  Lang,
  SchemaRegistry,
  WorkspaceBundleResponse,
  WorkspaceData,
} from "../types";
import {
  extractJarSchema,
  pickFolderDialog,
  pickJarDialog,
  pickZipDialog,
  setResourcePack,
} from "../api/tauriBridge";
import { t } from "../i18n";

interface SettingsSchemaProps {
  lang: Lang;
  workspace: WorkspaceData;
  schema: SchemaRegistry;
  bridgeAddr: string;
  onSelectWorkspace: () => void;
  onWorkspaceUpdated: (bundle: WorkspaceBundleResponse) => void;
  onNotify: (msg: string) => void;
}

export const SettingsSchema: React.FC<SettingsSchemaProps> = ({
  lang,
  workspace,
  schema,
  bridgeAddr,
  onSelectWorkspace,
  onWorkspaceUpdated,
  onNotify,
}) => {
  const [jarReports, setJarReports] = useState<JarExtractReport[]>([]);
  const [schemaQuery, setSchemaQuery] = useState("");
  const [copied, setCopied] = useState(false);

  const mcpConfigJson = JSON.stringify(
    {
      mcpServers: {
        "pufferfish-itemforge": {
          command: "itemforge-mcp",
          args: ["--workspace", workspace.root_path, "--bridge", bridgeAddr],
        },
      },
    },
    null,
    2
  );

  const filteredStats = schema.stats.filter(
    (s) =>
      !schemaQuery.trim() ||
      s.key.includes(schemaQuery.toLowerCase()) ||
      s.label_vi.toLowerCase().includes(schemaQuery.toLowerCase()) ||
      s.label_en.toLowerCase().includes(schemaQuery.toLowerCase()) ||
      s.category.toLowerCase().includes(schemaQuery.toLowerCase())
  );

  return (
    <div className="flex-1 overflow-y-auto bg-[#0B0F17] p-4 space-y-4">
      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        {/* Workspace & Resource Pack Paths */}
        <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-4 space-y-3">
          <div className="text-xs font-semibold text-[#F59E0B] flex items-center gap-1.5">
            <FolderOpen className="w-4 h-4" />
            Workspace &amp; Resource Pack (100% Offline)
          </div>

          <div className="space-y-1">
            <label className="text-[11px] text-slate-400">Server plugins/ directory</label>
            <div className="flex gap-2">
              <input
                readOnly
                value={workspace.root_path}
                className="flex-1 px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-300"
              />
              <button
                onClick={onSelectWorkspace}
                className="px-3 py-1.5 rounded bg-[#1E293B] hover:bg-slate-700 text-xs text-slate-200"
              >
                {t(lang, "selectFolder")}
              </button>
            </div>
          </div>

          <div className="space-y-1">
            <label className="text-[11px] text-slate-400">{t(lang, "resourcePack")}</label>
            <div className="flex gap-2">
              <input
                readOnly
                value={workspace.resource_pack_path || "(Chưa chọn — dùng fallback vanilla)"}
                className="flex-1 px-2.5 py-1.5 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-xs text-slate-400"
              />
              <button
                onClick={async () => {
                  const dir = await pickFolderDialog(t(lang, "resourcePack"));
                  if (dir) {
                    const bundle = await setResourcePack(dir);
                    onWorkspaceUpdated(bundle);
                    onNotify(`Resource Pack linked: ${dir}`);
                  }
                }}
                className="px-3 py-1.5 rounded bg-[#1E293B] hover:bg-slate-700 text-xs text-slate-200"
              >
                {t(lang, "selectFolder")}
              </button>
              <button
                onClick={async () => {
                  const zipFile = await pickZipDialog("Chọn file Resource Pack .zip");
                  if (zipFile) {
                    const bundle = await setResourcePack(zipFile);
                    onWorkspaceUpdated(bundle);
                    onNotify(`Resource Pack ZIP linked: ${zipFile}`);
                  }
                }}
                className="px-3 py-1.5 rounded bg-[#0B0F17] hover:bg-[#1E293B] border border-[#1E293B] text-xs text-amber-300"
              >
                .ZIP
              </button>
            </div>
          </div>

          {/* Static .JAR Schema Extractor */}
          <div className="pt-3 border-t border-[#1E293B] space-y-2">
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold text-slate-200 flex items-center gap-1.5">
                <FileArchive className="w-4 h-4 text-[#F59E0B]" />
                {t(lang, "jarExtractor")}
              </span>
              <button
                onClick={async () => {
                  const jar = await pickJarDialog("Select MMOItems.jar / MythicLib.jar / MythicMobs.jar");
                  if (!jar) return;
                  try {
                    const [report, bundle] = await extractJarSchema(jar);
                    setJarReports((prev) => [...prev, report]);
                    onWorkspaceUpdated(bundle);
                    onNotify(
                      `Extracted ${report.plugin_kind}: +${report.extracted_stats.length} stats, +${report.extracted_skills.length} skills, +${report.extracted_mechanics.length} mechanics`
                    );
                  } catch (err) {
                    onNotify(String(err));
                  }
                }}
                className="px-3 py-1.5 rounded bg-[#F59E0B] hover:bg-amber-400 text-slate-950 font-semibold text-xs"
              >
                {t(lang, "selectJar")}
              </button>
            </div>
            {jarReports.length > 0 && (
              <div className="space-y-1">
                {jarReports.map((r, i) => (
                  <div
                    key={i}
                    className="p-2 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-[11px] text-slate-300"
                  >
                    <strong className="text-amber-400">{r.plugin_kind}</strong> — stats:{" "}
                    {r.extracted_stats.length}, skills: {r.extracted_skills.length}, mechanics:{" "}
                    {r.extracted_mechanics.length}
                  </div>
                ))}
              </div>
            )}
          </div>
        </div>

        {/* MCP Server Config Card */}
        <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-4 space-y-3">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold text-[#F59E0B] flex items-center gap-1.5">
              <Cpu className="w-4 h-4" />
              {t(lang, "mcpConfigTitle")}
            </span>
            <button
              onClick={() => {
                navigator.clipboard?.writeText(mcpConfigJson);
                setCopied(true);
                setTimeout(() => setCopied(false), 1800);
              }}
              className="flex items-center gap-1 px-2.5 py-1 rounded bg-[#1E293B] hover:bg-slate-700 text-xs text-slate-200"
            >
              {copied ? <Check className="w-3.5 h-3.5 text-[#10B981]" /> : <Copy className="w-3.5 h-3.5" />}
              {copied ? "Copied" : "Copy JSON"}
            </button>
          </div>
          <p className="text-xs text-slate-400">
            {lang === "vi"
              ? `Dán vào cấu hình MCP của Antigravity / Claude Desktop / Cursor. Bridge đang lắng nghe tại http://${bridgeAddr}.`
              : `Paste into Antigravity / Claude Desktop / Cursor MCP config. Live bridge listening at http://${bridgeAddr}.`}
          </p>
          <pre className="p-3 rounded bg-[#0B0F17] border border-[#1E293B] font-mono text-[11px] text-emerald-300 overflow-x-auto">
            {mcpConfigJson}
          </pre>
        </div>
      </div>

      {/* Embedded + Live Schema Registry Browser */}
      <div className="bg-[#151C2C] border border-[#1E293B] rounded-md p-4 space-y-3">
        <div className="flex items-center justify-between flex-wrap gap-2">
          <span className="text-xs font-semibold text-slate-200 flex items-center gap-1.5">
            <Database className="w-4 h-4 text-[#F59E0B]" />
            Active Schema Registry ({schema.stats.length} Stats • {schema.builtin_skills.length} Built-in
            Skills • {schema.mythicmobs_mechanics.length} Mechanics)
          </span>
          <div className="relative w-64">
            <Search className="w-3.5 h-3.5 text-slate-500 absolute left-2.5 top-2" />
            <input
              value={schemaQuery}
              onChange={(e) => setSchemaQuery(e.target.value)}
              placeholder="Filter stat key..."
              className="w-full pl-8 pr-2.5 py-1 rounded bg-[#0B0F17] border border-[#1E293B] text-xs text-slate-200"
            />
          </div>
        </div>

        <div className="max-h-72 overflow-y-auto grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-2">
          {filteredStats.map((st) => (
            <div
              key={st.key}
              className="p-2 rounded bg-[#0B0F17] border border-[#1E293B] flex flex-col gap-0.5"
            >
              <div className="flex items-center justify-between">
                <span className="font-mono text-xs text-amber-400">{st.key}</span>
                <span className="text-[10px] px-1.5 py-0.5 rounded bg-[#151C2C] text-slate-400">
                  {st.category}
                </span>
              </div>
              <div className="text-[11px] text-slate-300">
                {lang === "vi" ? st.label_vi : st.label_en}
              </div>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
};
