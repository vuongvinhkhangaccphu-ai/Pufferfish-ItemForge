import {
  BalanceReport,
  BulkAdjustDiff,
  BulkAdjustRequest,
  ItemDocument,
  ItemSet,
  ItemTier,
  JarExtractReport,
  SkillBundleInput,
  TooltipRenderResult,
  WorkspaceBundleResponse,
} from "../types";

export function isTauriEnv(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function invokeTauri<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

export async function pickFolderDialog(title: string): Promise<string | null> {
  if (!isTauriEnv()) {
    const manual = window.prompt(title);
    return manual && manual.trim() ? manual.trim() : null;
  }
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({ directory: true, multiple: false, title });
  return typeof selected === "string" ? selected : null;
}

export async function pickJarDialog(title: string): Promise<string | null> {
  if (!isTauriEnv()) {
    const manual = window.prompt(title);
    return manual && manual.trim() ? manual.trim() : null;
  }
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({
    directory: false,
    multiple: false,
    title,
    filters: [{ name: "Minecraft Plugin JAR", extensions: ["jar"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickZipDialog(title: string): Promise<string | null> {
  if (!isTauriEnv()) {
    const manual = window.prompt(title);
    return manual && manual.trim() ? manual.trim() : null;
  }
  const { open } = await import("@tauri-apps/plugin-dialog");
  const selected = await open({
    directory: false,
    multiple: false,
    title,
    filters: [{ name: "Resource Pack ZIP", extensions: ["zip"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickSavePackDialog(defaultFileName: string): Promise<string | null> {
  if (!isTauriEnv()) {
    const manual = window.prompt("Save .ifpack.yml path", defaultFileName);
    return manual && manual.trim() ? manual.trim() : null;
  }
  const { save } = await import("@tauri-apps/plugin-dialog");
  const selected = await save({
    title: "Save ItemForge Pack (.ifpack.yml)",
    defaultPath: defaultFileName,
    filters: [{ name: "ItemForge Pack", extensions: ["yml"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function listenMcpEvents(
  handler: (payload: { event?: string; item_type?: string; item_id?: string; skill_id?: string }) => void
): Promise<() => void> {
  if (!isTauriEnv()) {
    return () => {};
  }
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<{ event?: string; item_type?: string; item_id?: string; skill_id?: string }>(
    "mcp-live-event",
    (ev) => handler(ev.payload)
  );
  return unlisten;
}

export async function loadWorkspace(path?: string): Promise<WorkspaceBundleResponse> {
  return invokeTauri<WorkspaceBundleResponse>("cmd_load_workspace", { path: path ?? null });
}

export async function setResourcePack(path?: string): Promise<WorkspaceBundleResponse> {
  return invokeTauri<WorkspaceBundleResponse>("cmd_set_resource_pack", { path: path ?? null });
}

export async function saveItem(item: ItemDocument): Promise<WorkspaceBundleResponse> {
  return invokeTauri<WorkspaceBundleResponse>("cmd_save_item", { item });
}

export async function deleteItem(itemType: string, itemId: string): Promise<WorkspaceBundleResponse> {
  return invokeTauri<WorkspaceBundleResponse>("cmd_delete_item", {
    itemType,
    itemId,
  });
}

export async function parseItemYaml(
  id: string,
  itemType: string,
  sourceFile: string,
  rawYaml: string
): Promise<ItemDocument> {
  return invokeTauri<ItemDocument>("cmd_parse_item_yaml", {
    id,
    itemType,
    sourceFile,
    rawYaml,
  });
}

export async function renderItemYaml(item: ItemDocument): Promise<string> {
  return invokeTauri<string>("cmd_render_item_yaml", { item });
}

export async function renderTooltip(
  item: ItemDocument,
  showRaw: boolean
): Promise<TooltipRenderResult> {
  return invokeTauri<TooltipRenderResult>("cmd_render_tooltip", {
    item,
    showRaw,
  });
}

export async function resolveTexture(
  material: string,
  customModelData?: number | null,
  itemModel?: string | null
): Promise<string | null> {
  return invokeTauri<string | null>("cmd_resolve_texture", {
    material,
    customModelData: customModelData ?? null,
    itemModel: itemModel ?? null,
  });
}

export async function upsertSkillBundle(
  bundle: SkillBundleInput
): Promise<WorkspaceBundleResponse> {
  return invokeTauri<WorkspaceBundleResponse>("cmd_upsert_skill_bundle", { bundle });
}

export async function exportCraftingStation(
  stationName: string,
  item: ItemDocument
): Promise<string> {
  return invokeTauri<string>("cmd_export_crafting_station", {
    stationName,
    item,
  });
}

export async function analyzeBalance(itemType: string): Promise<BalanceReport> {
  return invokeTauri<BalanceReport>("cmd_analyze_balance", { itemType });
}

export async function previewBulkAdjust(req: BulkAdjustRequest): Promise<BulkAdjustDiff[]> {
  return invokeTauri<BulkAdjustDiff[]>("cmd_preview_bulk_adjust", { req });
}

export async function applyBulkAdjust(req: BulkAdjustRequest): Promise<WorkspaceBundleResponse> {
  return invokeTauri<WorkspaceBundleResponse>("cmd_apply_bulk_adjust", { req });
}

export async function extractJarSchema(
  jarPath: string
): Promise<[JarExtractReport, WorkspaceBundleResponse]> {
  return invokeTauri<[JarExtractReport, WorkspaceBundleResponse]>("cmd_extract_jar_schema", {
    jarPath,
  });
}

export interface PackExportFilter {
  pack_name: string;
  item_keys?: string[] | null;
  mythiclib_skill_ids?: string[] | null;
  mythicmobs_skill_ids?: string[] | null;
  set_filter?: string | null;
}

export async function exportPack(
  filter: PackExportFilter,
  outPath?: string | null
): Promise<{
  pack_name: string;
  out_path: string;
  item_count: number;
  mythiclib_skill_count: number;
  mythicmobs_skill_count: number;
  set_filter?: string | null;
}> {
  return invokeTauri("cmd_export_pack", {
    filter,
    outPath: outPath ?? null,
  });
}

export async function upsertItemSet(set: ItemSet): Promise<WorkspaceBundleResponse> {
  return invokeTauri<WorkspaceBundleResponse>("cmd_upsert_item_set", { set });
}

export async function deleteItemSet(setId: string): Promise<WorkspaceBundleResponse> {
  return invokeTauri<WorkspaceBundleResponse>("cmd_delete_item_set", { setId });
}

export async function upsertItemTier(tier: ItemTier): Promise<WorkspaceBundleResponse> {
  return invokeTauri<WorkspaceBundleResponse>("cmd_upsert_item_tier", { tier });
}

export async function deleteItemTier(tierId: string): Promise<WorkspaceBundleResponse> {
  return invokeTauri<WorkspaceBundleResponse>("cmd_delete_item_tier", { tierId });
}

export async function saveLoreFormat(lines: string[]): Promise<WorkspaceBundleResponse> {
  return invokeTauri<WorkspaceBundleResponse>("cmd_save_lore_format", { lines });
}

export async function parseSkillSimYaml(rawYaml: string): Promise<{
  mythicmobs_skill_id: string;
  cooldown_expr?: string | null;
  mechanics: string[];
  detected_modifiers: string[];
}> {
  return invokeTauri("cmd_parse_skillsim_yaml", { rawYaml });
}

export async function checkSkillSimStatus(): Promise<boolean> {
  return invokeTauri<boolean>("cmd_check_skillsim_status");
}
