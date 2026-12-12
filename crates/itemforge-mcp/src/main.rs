use clap::Parser;
use itemforge_core::*;
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(name = "itemforge-mcp", about = "PufferFish ItemForge MCP Server (stdio)")]
struct Args {
    /// Path to Minecraft server plugins/ directory
    #[arg(long, env = "ITEMFORGE_WORKSPACE")]
    workspace: Option<PathBuf>,

    /// Local Desktop App IPC bridge address (host:port)
    #[arg(long, env = "ITEMFORGE_BRIDGE", default_value = "127.0.0.1:47821")]
    bridge: String,

    /// Optional shared active-workspace state file written by Desktop App
    #[arg(long, env = "ITEMFORGE_STATE_FILE")]
    state_file: Option<PathBuf>,
}

fn default_state_file() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        // target/release/itemforge-mcp -> repo root
        if let Some(root) = exe.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            let candidate = root.join(".itemforge-active-workspace.json");
            if root.exists() {
                return candidate;
            }
        }
    }
    PathBuf::from(".itemforge-active-workspace.json")
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let workspace_path = args.workspace.unwrap_or_else(|| {
        let sample = PathBuf::from("sample-workspace/plugins");
        if sample.exists() {
            sample
        } else {
            PathBuf::from(".")
        }
    });

    let state_file = args.state_file.unwrap_or_else(default_state_file);
    eprintln!(
        "[mcp] PufferFish ItemForge MCP Server ready (workspace={}, bridge={}, state={})",
        workspace_path.display(),
        args.bridge,
        state_file.display()
    );

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err_resp = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {}", e) }
                });
                writeln!(out, "{}", err_resp)?;
                out.flush()?;
                continue;
            }
        };

        let id = req.get("id").cloned();
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

        // Notifications have no id and expect no response
        if id.is_none() || method.starts_with("notifications/") {
            continue;
        }

        let response = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "pufferfish-itemforge-mcp",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            }),
            "ping" => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "tools": tool_definitions() }
            }),
            "tools/call" => {
                let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
                let tool_args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                let (is_error, payload) = handle_tool_call(name, &tool_args, &workspace_path, &args.bridge, &state_file);
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{
                            "type": "text",
                            "text": serde_json::to_string_pretty(&payload).unwrap_or_default()
                        }],
                        "isError": is_error
                    }
                })
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Method not found: {}", method) }
            }),
        };

        writeln!(out, "{}", response)?;
        out.flush()?;
    }

    Ok(())
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "get_workspace_state",
            "description": "Returns workspace path, Tiers, Item Sets, Custom Stats, item types, and power/DPS summary per Tier.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "workspace": { "type": "string", "description": "Optional override path to plugins/ directory" }
                }
            }
        },
        {
            "name": "search_schema",
            "description": "Search valid MMOItems stat keys, ability triggers, MythicLib built-in skills + modifiers, materials, or MythicMobs mechanics/targeters/conditions.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "category": { "type": "string", "enum": ["all", "stats", "triggers", "skills", "mechanics", "targeters", "conditions", "materials"] },
                    "query": { "type": "string", "description": "Keyword filter (empty returns top entries)" }
                },
                "required": ["category"]
            }
        },
        {
            "name": "list_items",
            "description": "Lists MMOItems in workspace with optional filters by item_type, tier, min_level, max_level.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "item_type": { "type": "string" },
                    "tier": { "type": "string" },
                    "min_level": { "type": "integer" },
                    "max_level": { "type": "integer" }
                }
            }
        },
        {
            "name": "get_item",
            "description": "Returns full details and raw YAML of a specific MMOItem.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "item_type": { "type": "string" },
                    "item_id": { "type": "string" }
                },
                "required": ["item_type", "item_id"]
            }
        },
        {
            "name": "upsert_item",
            "description": "Creates or updates an MMOItem. Runs strict Validator first; rejects write on any schema error and returns valid key suggestions so AI can self-correct.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "item": { "type": "object", "description": "ItemDocument JSON object" },
                    "focus_ui": { "type": "boolean", "description": "If true, tells Desktop App to reload and focus this item" }
                },
                "required": ["item"]
            }
        },
        {
            "name": "batch_upsert_items",
            "description": "Validates and creates/updates multiple MMOItems atomically. Rejects the batch if any item has validation errors.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "items": { "type": "array", "items": { "type": "object" } }
                },
                "required": ["items"]
            }
        },
        {
            "name": "upsert_skill_bundle",
            "description": "Creates/updates MythicMobs Skill YAML + MythicLib Skill Wrapper YAML (and optionally attaches to an MMOItem) in one synchronized call with modifier cross-check.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "bundle": { "type": "object", "description": "SkillBundleInput JSON object" }
                },
                "required": ["bundle"]
            }
        },
        {
            "name": "analyze_balance",
            "description": "Analyzes DPS, Crit DPS, Effective HP, and Level/Tier power curve for an item_type (or ALL) and flags overpowered/underpowered outliers.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "item_type": { "type": "string", "default": "SWORD" }
                }
            }
        },
        {
            "name": "validate_workspace",
            "description": "Validates all MMOItems, MythicLib, and MythicMobs files in the workspace for schema and cross-reference errors.",
            "inputSchema": {
                "type": "object",
                "properties": {}
            }
        },
        {
            "name": "upsert_item_set",
            "description": "Creates or updates an Item Set (with piece count bonuses & lore-tag) in MMOItems/item-sets.yml so items can reference it cleanly.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "set": { "type": "object", "description": "ItemSet JSON: { id, name, lore_tag: [...], bonuses: { \"2\": { \"skill-damage\": 15 } } }" }
                },
                "required": ["set"]
            }
        },
        {
            "name": "upsert_item_tier",
            "description": "Creates or updates an Item Tier in MMOItems/item-tiers.yml.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "tier": { "type": "object", "description": "ItemTier JSON: { id, name, prefix }" }
                },
                "required": ["tier"]
            }
        },
        {
            "name": "export_pack",
            "description": "Exports selected items and skills (or a Set) into a single 1-file .ifpack.yml bundle for the ItemForgeSync Minecraft plugin.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "pack_name": { "type": "string" },
                    "set_filter": { "type": "string" },
                    "item_keys": { "type": "array", "items": { "type": "string" } },
                    "mythiclib_skill_ids": { "type": "array", "items": { "type": "string" } },
                    "out_path": { "type": "string" }
                },
                "required": ["pack_name"]
            }
        },
        {
            "name": "focus_item_in_ui",
            "description": "Notifies the running PufferFish ItemForge Desktop App to reload workspace and focus a specific item or skill in the live Minecraft Tooltip Preview.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "item_type": { "type": "string" },
                    "item_id": { "type": "string" },
                    "skill_id": { "type": "string" }
                }
            }
        }
    ])
}

fn handle_tool_call(name: &str, args: &Value, default_ws: &Path, bridge: &str, state_file: &Path) -> (bool, Value) {
    let ws_path = args
        .get("workspace")
        .and_then(|v| v.as_str())
        .map(normalize_cross_os_path)
        .or_else(|| read_active_workspace_state(state_file))
        .unwrap_or_else(|| default_ws.to_path_buf());

    let ws = match load_workspace(&ws_path, None) {
        Ok(w) => w,
        Err(e) => return (true, json!({ "error": format!("Failed to load workspace: {}", e) })),
    };
    let mut schema = SchemaRegistry::embedded();
    schema.merge_workspace(&ws);

    match name {
        "get_workspace_state" => {
            let balance = analyze_balance(&ws, "ALL");
            (
                false,
                json!({
                    "root_path": ws.root_path,
                    "item_types": ws.item_types,
                    "total_items": ws.items.len(),
                    "tiers": ws.tiers,
                    "sets": ws.sets,
                    "custom_stats": ws.custom_stats,
                    "upgrade_templates": ws.upgrade_templates,
                    "mythiclib_skills": ws.mythiclib_skills.iter().map(|s| json!({
                        "id": s.id,
                        "mythicmobs_skill_id": s.mythicmobs_skill_id,
                        "modifiers": s.modifiers
                    })).collect::<Vec<_>>(),
                    "tier_power_summary": balance.tier_summaries
                }),
            )
        }
        "search_schema" => {
            let category = args.get("category").and_then(|v| v.as_str()).unwrap_or("all");
            let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            (false, schema.search(category, query))
        }
        "list_items" => {
            let type_filter = args.get("item_type").and_then(|v| v.as_str());
            let tier_filter = args.get("tier").and_then(|v| v.as_str());
            let min_lvl = args.get("min_level").and_then(|v| v.as_i64()).map(|n| n as i32);
            let max_lvl = args.get("max_level").and_then(|v| v.as_i64()).map(|n| n as i32);

            let items: Vec<Value> = ws
                .items
                .iter()
                .filter(|i| type_filter.map(|t| i.item_type.eq_ignore_ascii_case(t)).unwrap_or(true))
                .filter(|i| {
                    tier_filter
                        .map(|t| i.tier.as_deref().unwrap_or("").eq_ignore_ascii_case(t))
                        .unwrap_or(true)
                })
                .filter(|i| min_lvl.map(|m| i.required_level.unwrap_or(0) >= m).unwrap_or(true))
                .filter(|i| max_lvl.map(|m| i.required_level.unwrap_or(0) <= m).unwrap_or(true))
                .map(|i| {
                    let metrics = compute_item_metrics(i);
                    json!({
                        "id": i.id,
                        "item_type": i.item_type,
                        "name": i.name,
                        "material": i.material,
                        "tier": i.tier,
                        "required_level": i.required_level,
                        "dps": metrics.dps,
                        "crit_dps": metrics.crit_dps,
                        "effective_hp": metrics.effective_hp
                    })
                })
                .collect();
            (false, json!({ "count": items.len(), "items": items }))
        }
        "get_item" => {
            let item_type = args.get("item_type").and_then(|v| v.as_str()).unwrap_or("");
            let item_id = args.get("item_id").and_then(|v| v.as_str()).unwrap_or("");
            match ws
                .items
                .iter()
                .find(|i| i.item_type.eq_ignore_ascii_case(item_type) && i.id.eq_ignore_ascii_case(item_id))
            {
                Some(item) => (false, serde_json::to_value(item).unwrap_or(Value::Null)),
                None => (
                    true,
                    json!({ "error": format!("Item {}:{} not found", item_type, item_id) }),
                ),
            }
        }
        "upsert_item" => {
            let Some(item_val) = args.get("item") else {
                return (true, json!({ "error": "Missing 'item' argument" }));
            };
            let item: ItemDocument = match serde_json::from_value(item_val.clone()) {
                Ok(i) => i,
                Err(e) => return (true, json!({ "error": format!("Invalid ItemDocument schema: {}", e) })),
            };
            let issues = validate_item(&item, &ws, &schema);
            let errors: Vec<&ValidationIssue> = issues
                .iter()
                .filter(|i| i.severity == IssueSeverity::Error)
                .collect();
            if !errors.is_empty() {
                return (
                    true,
                    json!({
                        "rejected": true,
                        "reason": "Validation failed. Fix the listed errors using the suggested valid keys and retry.",
                        "errors": errors
                    }),
                );
            }
            match upsert_item(&ws_path, &item) {
                Ok(saved_path) => {
                    if args.get("focus_ui").and_then(|v| v.as_bool()).unwrap_or(true) {
                        let _ = notify_bridge(
                            bridge,
                            &ws_path,
                            &json!({
                                "event": "focus_item",
                                "item_type": item.item_type,
                                "item_id": item.id
                            }),
                        );
                    }
                    (
                        false,
                        json!({
                            "saved": true,
                            "file": saved_path,
                            "item_type": item.item_type,
                            "item_id": item.id,
                            "warnings": issues
                        }),
                    )
                }
                Err(e) => (true, json!({ "error": format!("Failed to save item: {}", e) })),
            }
        }
        "batch_upsert_items" => {
            let Some(arr) = args.get("items").and_then(|v| v.as_array()) else {
                return (true, json!({ "error": "Missing 'items' array" }));
            };
            let mut parsed = Vec::new();
            let mut all_errors = Vec::new();
            for (idx, val) in arr.iter().enumerate() {
                match serde_json::from_value::<ItemDocument>(val.clone()) {
                    Ok(item) => {
                        let errs: Vec<ValidationIssue> = validate_item(&item, &ws, &schema)
                            .into_iter()
                            .filter(|i| i.severity == IssueSeverity::Error)
                            .collect();
                        if !errs.is_empty() {
                            all_errors.push(json!({ "index": idx, "item_id": item.id, "errors": errs }));
                        } else {
                            parsed.push(item);
                        }
                    }
                    Err(e) => {
                        all_errors.push(json!({ "index": idx, "error": format!("Invalid JSON: {}", e) }));
                    }
                }
            }
            if !all_errors.is_empty() {
                return (
                    true,
                    json!({
                        "rejected": true,
                        "reason": "Batch rejected due to validation errors.",
                        "failures": all_errors
                    }),
                );
            }
            let mut saved = Vec::new();
            for item in &parsed {
                match upsert_item(&ws_path, item) {
                    Ok(p) => saved.push(json!({ "item_type": item.item_type, "item_id": item.id, "file": p })),
                    Err(e) => return (true, json!({ "error": format!("Write failed on {}: {}", item.id, e) })),
                }
            }
            if let Some(last) = parsed.last() {
                let _ = notify_bridge(
                    bridge,
                    &ws_path,
                    &json!({
                        "event": "focus_item",
                        "item_type": last.item_type,
                        "item_id": last.id
                    }),
                );
            }
            (false, json!({ "saved_count": saved.len(), "items": saved }))
        }
        "upsert_skill_bundle" => {
            let Some(b_val) = args.get("bundle") else {
                return (true, json!({ "error": "Missing 'bundle' argument" }));
            };
            let bundle: SkillBundleInput = match serde_json::from_value(b_val.clone()) {
                Ok(b) => b,
                Err(e) => return (true, json!({ "error": format!("Invalid SkillBundleInput: {}", e) })),
            };
            // Pre-check: ensure every <modifier.xxx> used in mechanics is declared in modifiers
            let mut undeclared = Vec::new();
            for mech in &bundle.mechanics {
                let mut rest = mech.as_str();
                while let Some(pos) = rest.find("<modifier.") {
                    rest = &rest[pos + 10..];
                    if let Some(end) = rest.find('>') {
                        let m = &rest[..end];
                        if !bundle.modifiers.iter().any(|x| x == m) && !undeclared.contains(&m.to_string()) {
                            undeclared.push(m.to_string());
                        }
                        rest = &rest[end + 1..];
                    } else {
                        break;
                    }
                }
            }
            if !undeclared.is_empty() {
                return (
                    true,
                    json!({
                        "rejected": true,
                        "reason": "Mechanics reference undeclared modifiers.",
                        "undeclared_modifiers": undeclared
                    }),
                );
            }
            match upsert_skill_bundle(&ws_path, &bundle) {
                Ok(res) => {
                    let _ = notify_bridge(
                        bridge,
                        &ws_path,
                        &json!({
                            "event": "focus_skill",
                            "skill_id": res.mythiclib_skill.id
                        }),
                    );
                    (false, serde_json::to_value(res).unwrap_or(Value::Null))
                }
                Err(e) => (true, json!({ "error": format!("Failed to upsert skill bundle: {}", e) })),
            }
        }
        "analyze_balance" => {
            let item_type = args.get("item_type").and_then(|v| v.as_str()).unwrap_or("SWORD");
            let report = analyze_balance(&ws, item_type);
            (false, serde_json::to_value(report).unwrap_or(Value::Null))
        }
        "validate_workspace" => {
            let issues = validate_workspace(&ws, &schema);
            let error_count = issues.iter().filter(|i| i.severity == IssueSeverity::Error).count();
            let warning_count = issues.iter().filter(|i| i.severity == IssueSeverity::Warning).count();
            (
                false,
                json!({
                    "valid": error_count == 0,
                    "error_count": error_count,
                    "warning_count": warning_count,
                    "issues": issues
                }),
            )
        }
        "upsert_item_set" => {
            let Some(set_val) = args.get("set") else {
                return (true, json!({ "error": "Missing 'set' argument" }));
            };
            let set: ItemSet = match serde_json::from_value(set_val.clone()) {
                Ok(s) => s,
                Err(e) => return (true, json!({ "error": format!("Invalid ItemSet schema: {}", e) })),
            };
            match upsert_item_set(&ws_path, &set) {
                Ok(file) => {
                    let _ = notify_bridge(bridge, &ws_path, &json!({ "event": "reload_workspace" }));
                    (false, json!({ "saved": true, "set_id": set.id, "file": file }))
                }
                Err(e) => (true, json!({ "error": format!("Failed to save ItemSet: {}", e) })),
            }
        }
        "upsert_item_tier" => {
            let Some(tier_val) = args.get("tier") else {
                return (true, json!({ "error": "Missing 'tier' argument" }));
            };
            let tier: ItemTier = match serde_json::from_value(tier_val.clone()) {
                Ok(t) => t,
                Err(e) => return (true, json!({ "error": format!("Invalid ItemTier schema: {}", e) })),
            };
            match upsert_item_tier(&ws_path, &tier) {
                Ok(file) => {
                    let _ = notify_bridge(bridge, &ws_path, &json!({ "event": "reload_workspace" }));
                    (false, json!({ "saved": true, "tier_id": tier.id, "file": file }))
                }
                Err(e) => (true, json!({ "error": format!("Failed to save ItemTier: {}", e) })),
            }
        }
        "export_pack" => {
            let pack_name = args
                .get("pack_name")
                .and_then(|v| v.as_str())
                .unwrap_or("itemforge-pack")
                .to_string();
            let filter = PackExportFilter {
                pack_name: pack_name.clone(),
                item_keys: args
                    .get("item_keys")
                    .and_then(|v| serde_json::from_value(v.clone()).ok()),
                mythiclib_skill_ids: args
                    .get("mythiclib_skill_ids")
                    .and_then(|v| serde_json::from_value(v.clone()).ok()),
                mythicmobs_skill_ids: None,
                set_filter: args.get("set_filter").and_then(|v| v.as_str()).map(String::from),
            };
            let out_path = args
                .get("out_path")
                .and_then(|v| v.as_str())
                .map(normalize_cross_os_path)
                .unwrap_or_else(|| {
                    ws_path
                        .join("ItemForgeSync")
                        .join("import")
                        .join(format!("{}.ifpack.yml", pack_name.to_lowercase().replace(' ', "-")))
                });
            match export_pack_selective(&ws, &filter, &out_path) {
                Ok(rep) => (false, serde_json::to_value(rep).unwrap_or(Value::Null)),
                Err(e) => (true, json!({ "error": format!("Failed to export pack: {}", e) })),
            }
        }
        "focus_item_in_ui" => {
            let payload = json!({
                "event": if args.get("skill_id").is_some() { "focus_skill" } else { "focus_item" },
                "item_type": args.get("item_type"),
                "item_id": args.get("item_id"),
                "skill_id": args.get("skill_id")
            });
            match notify_bridge(bridge, &ws_path, &payload) {
                Ok(transport) => (false, json!({ "notified": true, "transport": transport, "bridge": bridge })),
                Err(e) => (
                    false,
                    json!({
                        "notified": false,
                        "bridge": bridge,
                        "note": format!("Desktop App not reachable ({})", e)
                    }),
                ),
            }
        }
        _ => (true, json!({ "error": format!("Unknown tool: {}", name) })),
    }
}

fn notify_bridge(bridge_addr: &str, ws_path: &Path, payload: &Value) -> anyhow::Result<&'static str> {
    let body = serde_json::to_string(payload)?;
    if let Ok(addr) = bridge_addr.parse() {
        if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(400)) {
            let _ = stream.set_write_timeout(Some(Duration::from_millis(400)));
            let req = format!(
                "POST /event HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                bridge_addr,
                body.len(),
                body
            );
            if stream.write_all(req.as_bytes()).is_ok() {
                return Ok("http");
            }
        }
    }
    // Fallback for cross-boundary WSL2 <-> Windows without requiring .wslconfig or firewall rules
    let mailbox = ws_path.join(".itemforge-live-event.json");
    std::fs::write(&mailbox, body)?;
    Ok("workspace-mailbox")
}
