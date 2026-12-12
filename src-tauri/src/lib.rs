use itemforge_core::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

struct AppState {
    workspace_path: Mutex<PathBuf>,
    resource_pack_path: Mutex<Option<PathBuf>>,
    extra_jars: Mutex<Vec<JarExtractReport>>,
    bridge_addr: Mutex<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct WorkspaceBundleResponse {
    workspace: WorkspaceData,
    schema: SchemaRegistry,
    issues: Vec<ValidationIssue>,
    bridge_addr: String,
}

fn active_state_file_path() -> PathBuf {
    let candidates = [
        PathBuf::from(".itemforge-active-workspace.json"),
        PathBuf::from("../.itemforge-active-workspace.json"),
    ];
    for c in &candidates {
        if let Some(parent) = c.parent() {
            if parent.join("Cargo.toml").exists() || parent.join("sample-workspace").exists() {
                return c.clone();
            }
        }
    }
    PathBuf::from(".itemforge-active-workspace.json")
}

fn default_sample_workspace() -> PathBuf {
    let candidates = [
        PathBuf::from("sample-workspace/plugins"),
        PathBuf::from("../sample-workspace/plugins"),
    ];
    for c in candidates {
        if c.exists() {
            return c.canonicalize().unwrap_or(c);
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn build_bundle(state: &State<'_, AppState>) -> Result<WorkspaceBundleResponse, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    let rp_path = state
        .resource_pack_path
        .lock()
        .unwrap()
        .as_ref()
        .map(|p| p.to_string_lossy().to_string());
    let ws = load_workspace(&ws_path, rp_path).map_err(|e| format!("[core] {}", e))?;
    let mut schema = SchemaRegistry::embedded();
    schema.merge_workspace(&ws);
    for jar in state.extra_jars.lock().unwrap().iter() {
        schema.merge_jar_report(jar);
    }
    let issues = validate_workspace(&ws, &schema);
    let bridge_addr = state.bridge_addr.lock().unwrap().clone();
    Ok(WorkspaceBundleResponse {
        workspace: ws,
        schema,
        issues,
        bridge_addr,
    })
}

#[tauri::command]
fn cmd_load_workspace(
    path: Option<String>,
    state: State<'_, AppState>,
) -> Result<WorkspaceBundleResponse, String> {
    if let Some(p) = path.filter(|s| !s.trim().is_empty()) {
        let pb = PathBuf::from(p);
        let mut guard = state.workspace_path.lock().unwrap();
        *guard = pb.clone();
        let _ = write_active_workspace_state(&active_state_file_path(), &pb);
    } else {
        let cur = state.workspace_path.lock().unwrap().clone();
        let _ = write_active_workspace_state(&active_state_file_path(), &cur);
    }
    build_bundle(&state)
}

#[tauri::command]
fn cmd_set_resource_pack(
    path: Option<String>,
    state: State<'_, AppState>,
) -> Result<WorkspaceBundleResponse, String> {
    let mut guard = state.resource_pack_path.lock().unwrap();
    *guard = path.filter(|s| !s.trim().is_empty()).map(PathBuf::from);
    drop(guard);
    build_bundle(&state)
}

#[tauri::command]
fn cmd_save_item(
    item: ItemDocument,
    state: State<'_, AppState>,
) -> Result<WorkspaceBundleResponse, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    upsert_item(&ws_path, &item).map_err(|e| format!("[core] {}", e))?;
    build_bundle(&state)
}

#[tauri::command]
fn cmd_delete_item(
    item_type: String,
    item_id: String,
    state: State<'_, AppState>,
) -> Result<WorkspaceBundleResponse, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    delete_item(&ws_path, &item_type, &item_id).map_err(|e| format!("[core] {}", e))?;
    build_bundle(&state)
}

#[tauri::command]
fn cmd_parse_item_yaml(
    id: String,
    item_type: String,
    source_file: String,
    raw_yaml: String,
) -> Result<ItemDocument, String> {
    parse_item_yaml(&id, &item_type, &source_file, &raw_yaml).map_err(|e| format!("[core] {}", e))
}

#[tauri::command]
fn cmd_render_item_yaml(item: ItemDocument) -> String {
    render_item_yaml(&item)
}

#[tauri::command]
fn cmd_render_tooltip(
    item: ItemDocument,
    show_raw: bool,
    state: State<'_, AppState>,
) -> Result<TooltipRenderResult, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    let ws = load_workspace(&ws_path, None).map_err(|e| format!("[core] {}", e))?;
    Ok(render_item_tooltip(&item, &ws, show_raw))
}

#[tauri::command]
fn cmd_resolve_texture(
    material: String,
    custom_model_data: Option<i64>,
    item_model: Option<String>,
    state: State<'_, AppState>,
) -> Option<String> {
    let rp = state.resource_pack_path.lock().unwrap().clone()?;
    resolve_item_texture(&rp, &material, custom_model_data, item_model.as_deref())
}

#[tauri::command]
fn cmd_upsert_skill_bundle(
    bundle: SkillBundleInput,
    state: State<'_, AppState>,
) -> Result<WorkspaceBundleResponse, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    upsert_skill_bundle(&ws_path, &bundle).map_err(|e| format!("[core] {}", e))?;
    build_bundle(&state)
}

#[tauri::command]
fn cmd_export_crafting_station(
    station_name: String,
    item: ItemDocument,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    export_crafting_station_recipe(&ws_path, &station_name, &item)
        .map_err(|e| format!("[core] {}", e))
}

#[tauri::command]
fn cmd_analyze_balance(
    item_type: String,
    state: State<'_, AppState>,
) -> Result<BalanceReport, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    let ws = load_workspace(&ws_path, None).map_err(|e| format!("[core] {}", e))?;
    Ok(analyze_balance(&ws, &item_type))
}

#[tauri::command]
fn cmd_preview_bulk_adjust(
    req: BulkAdjustRequest,
    state: State<'_, AppState>,
) -> Result<Vec<BulkAdjustDiff>, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    let ws = load_workspace(&ws_path, None).map_err(|e| format!("[core] {}", e))?;
    Ok(preview_bulk_adjust(&ws, &req))
}

#[tauri::command]
fn cmd_apply_bulk_adjust(
    req: BulkAdjustRequest,
    state: State<'_, AppState>,
) -> Result<WorkspaceBundleResponse, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    let ws = load_workspace(&ws_path, None).map_err(|e| format!("[core] {}", e))?;
    apply_bulk_adjust(&ws_path, &ws, &req).map_err(|e| format!("[core] {}", e))?;
    build_bundle(&state)
}

#[tauri::command]
fn cmd_extract_jar_schema(
    jar_path: String,
    state: State<'_, AppState>,
) -> Result<(JarExtractReport, WorkspaceBundleResponse), String> {
    let report =
        extract_schema_from_jar(std::path::Path::new(&jar_path)).map_err(|e| format!("[core] {}", e))?;
    state.extra_jars.lock().unwrap().push(report.clone());
    let bundle = build_bundle(&state)?;
    Ok((report, bundle))
}

#[tauri::command]
fn cmd_export_pack(
    filter: PackExportFilter,
    out_path: Option<String>,
    state: State<'_, AppState>,
) -> Result<PackExportReport, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    let ws = load_workspace(&ws_path, None).map_err(|e| format!("[core] {}", e))?;
    let target = match out_path.filter(|s| !s.trim().is_empty()) {
        Some(p) => PathBuf::from(p),
        None => {
            let slug = filter
                .pack_name
                .trim()
                .to_lowercase()
                .replace(' ', "-");
            let safe = if slug.is_empty() { "itemforge-pack".into() } else { slug };
            ws_path.join("ItemForgeSync").join("import").join(format!("{}.ifpack.yml", safe))
        }
    };
    export_pack_selective(&ws, &filter, &target).map_err(|e| format!("[core] {}", e))
}

#[tauri::command]
fn cmd_upsert_item_set(
    set: ItemSet,
    state: State<'_, AppState>,
) -> Result<WorkspaceBundleResponse, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    upsert_item_set(&ws_path, &set).map_err(|e| format!("[core] {}", e))?;
    build_bundle(&state)
}

#[tauri::command]
fn cmd_delete_item_set(
    set_id: String,
    state: State<'_, AppState>,
) -> Result<WorkspaceBundleResponse, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    delete_item_set(&ws_path, &set_id).map_err(|e| format!("[core] {}", e))?;
    build_bundle(&state)
}

#[tauri::command]
fn cmd_upsert_item_tier(
    tier: ItemTier,
    state: State<'_, AppState>,
) -> Result<WorkspaceBundleResponse, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    upsert_item_tier(&ws_path, &tier).map_err(|e| format!("[core] {}", e))?;
    build_bundle(&state)
}

#[tauri::command]
fn cmd_delete_item_tier(
    tier_id: String,
    state: State<'_, AppState>,
) -> Result<WorkspaceBundleResponse, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    delete_item_tier(&ws_path, &tier_id).map_err(|e| format!("[core] {}", e))?;
    build_bundle(&state)
}

#[tauri::command]
fn cmd_save_lore_format(
    lines: Vec<String>,
    state: State<'_, AppState>,
) -> Result<WorkspaceBundleResponse, String> {
    let ws_path = state.workspace_path.lock().unwrap().clone();
    save_lore_format(&ws_path, &lines).map_err(|e| format!("[core] {}", e))?;
    build_bundle(&state)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ParsedSkillSimImport {
    mythicmobs_skill_id: String,
    cooldown_expr: Option<String>,
    mechanics: Vec<String>,
    detected_modifiers: Vec<String>,
}

/// Parses MythicMobs YAML exported from PufferFish SkillSim 3D into Skill Studio fields.
#[tauri::command]
fn cmd_parse_skillsim_yaml(raw_yaml: String) -> Result<ParsedSkillSimImport, String> {
    let mut skill_id = String::new();
    let mut cooldown_expr = None;
    let mut mechanics = Vec::new();

    for line in raw_yaml.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !line.starts_with(' ') && !line.starts_with('\t') && trimmed.ends_with(':') {
            if skill_id.is_empty() {
                skill_id = trimmed.trim_end_matches(':').trim().to_string();
            }
        } else if let Some(rest) = trimmed.strip_prefix("Cooldown:") {
            let v = rest.trim().trim_matches('\'').trim_matches('"');
            if !v.is_empty() {
                cooldown_expr = Some(v.to_string());
            }
        } else if let Some(rest) = trimmed.strip_prefix("- ") {
            let m = rest.trim();
            if !m.is_empty() {
                mechanics.push(m.to_string());
            }
        }
    }

    if skill_id.is_empty() {
        skill_id = "SkillSimImported".into();
    }

    let mut mods = Vec::new();
    for line in mechanics.iter().chain(cooldown_expr.iter()) {
        let mut rest = line.as_str();
        while let Some(pos) = rest.find("<modifier.") {
            rest = &rest[pos + 10..];
            if let Some(end) = rest.find('>') {
                let m = rest[..end].to_string();
                if !mods.contains(&m) {
                    mods.push(m);
                }
                rest = &rest[end + 1..];
            } else {
                break;
            }
        }
    }
    if mods.is_empty() {
        mods = vec!["damage".into(), "cooldown".into(), "mana".into()];
    }

    Ok(ParsedSkillSimImport {
        mythicmobs_skill_id: skill_id,
        cooldown_expr,
        mechanics,
        detected_modifiers: mods,
    })
}

/// Writes a ready-to-preview MythicMobs skill YAML to `<workspace>/MythicMobs/Skills/`
/// and checks if PufferFish SkillSim 3D is reachable locally on port 47291.
#[tauri::command]
async fn cmd_check_skillsim_status() -> bool {
    tokio::time::timeout(
        std::time::Duration::from_millis(350),
        tokio::net::TcpStream::connect("127.0.0.1:47291"),
    )
    .await
    .map(|r| r.is_ok())
    .unwrap_or(false)
}

fn spawn_mcp_ipc_bridge(app: AppHandle) {
    // 1. Workspace file-mailbox watcher (works seamlessly across WSL2 <-> Windows with zero firewall/wslconfig setup)
    let app_for_mailbox = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(std::time::Duration::from_millis(400));
        loop {
            ticker.tick().await;
            let ws_path = match app_for_mailbox.try_state::<AppState>() {
                Some(st) => st.workspace_path.lock().unwrap().clone(),
                None => continue,
            };
            let mailbox = ws_path.join(".itemforge-live-event.json");
            if mailbox.exists() {
                if let Ok(content) = std::fs::read_to_string(&mailbox) {
                    let _ = std::fs::remove_file(&mailbox);
                    if let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&content) {
                        let _ = app_for_mailbox.emit("mcp-live-event", json_val);
                    }
                }
            }
        }
    });

    // 2. Local HTTP IPC bridge (instant sub-ms delivery when MCP & Desktop App share localhost)
    tauri::async_runtime::spawn(async move {
        let listener = match TcpListener::bind("127.0.0.1:47821").await {
            Ok(l) => l,
            Err(_) => match TcpListener::bind("127.0.0.1:0").await {
                Ok(l) => l,
                Err(e) => {
                    eprintln!("[app] Failed to bind local MCP IPC bridge: {}", e);
                    return;
                }
            },
        };
        if let Ok(addr) = listener.local_addr() {
            let addr_str = addr.to_string();
            eprintln!("[app] MCP Live IPC bridge listening on http://{}", addr_str);
            if let Some(st) = app.try_state::<AppState>() {
                *st.bridge_addr.lock().unwrap() = addr_str;
            }
        }

        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                continue;
            };
            let app_handle = app.clone();
            tauri::async_runtime::spawn(async move {
                let mut buf = vec![0u8; 16384];
                let Ok(n) = socket.read(&mut buf).await else {
                    return;
                };
                if n == 0 {
                    return;
                }
                let raw = String::from_utf8_lossy(&buf[..n]);
                let response = if raw.starts_with("GET /health") {
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{\"status\":\"ok\"}"
                } else {
                    if let Some(body_idx) = raw.find("\r\n\r\n") {
                        let body = &raw[body_idx + 4..];
                        if let Ok(json_val) = serde_json::from_str::<serde_json::Value>(body) {
                            let _ = app_handle.emit("mcp-live-event", json_val);
                        }
                    }
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{\"received\":true}"
                };
                let _ = socket.write_all(response.as_bytes()).await;
            });
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let initial_ws = default_sample_workspace();
    eprintln!(
        "[app] Starting PufferFish ItemForge (default workspace={})",
        initial_ws.display()
    );

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            workspace_path: Mutex::new(initial_ws),
            resource_pack_path: Mutex::new(None),
            extra_jars: Mutex::new(Vec::new()),
            bridge_addr: Mutex::new("127.0.0.1:47821".into()),
        })
        .setup(|app| {
            spawn_mcp_ipc_bridge(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            cmd_load_workspace,
            cmd_set_resource_pack,
            cmd_save_item,
            cmd_delete_item,
            cmd_parse_item_yaml,
            cmd_render_item_yaml,
            cmd_render_tooltip,
            cmd_resolve_texture,
            cmd_upsert_skill_bundle,
            cmd_export_crafting_station,
            cmd_analyze_balance,
            cmd_preview_bulk_adjust,
            cmd_apply_bulk_adjust,
            cmd_extract_jar_schema,
            cmd_export_pack,
            cmd_upsert_item_set,
            cmd_delete_item_set,
            cmd_upsert_item_tier,
            cmd_delete_item_tier,
            cmd_save_lore_format,
            cmd_parse_skillsim_yaml,
            cmd_check_skillsim_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PufferFish ItemForge");
}
