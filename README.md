# PufferFish ItemForge

Desktop app (Windows, offline hoàn toàn) để tạo, sửa, xem trước tooltip và cân bằng chỉ số cho hệ **MMOItems + MythicLib + MythicMobs**. Đi kèm sẵn MCP server (`itemforge-mcp`) để nối trực tiếp với AI agent và một CLI nhỏ để kiểm tra file trước khi đẩy lên server.

## Có gì bên trong

- **Xem trước Minecraft Tooltip:** Đọc thẳng `lore-format.yml` của server, parse màu `&`, hex `&#RRGGBB` / `<#RRGGBB>` và `<gradient:...>`. Hỗ trợ load icon từ thư mục Resource Pack / ItemsAdder / Nexo / Oraxen (`custom-model-data` hoặc `item-model` 1.21.4+).
- **Soạn Item 2 chiều (Form ↔ Raw YAML):** Hỗ trợ cả số cố định lẫn công thức `base / scale / spread / max-spread`. Khi lưu giữ nguyên thứ tự các item khác trong file và không làm mất stat tùy chỉnh chưa có trong form.
- **Skill Studio (đồng bộ 3 file):** Sửa chung `MythicMobs/Skills/*.yml`, `MythicLib/skill/*.yml` và gắn vào item, tự bắt lỗi lệch `<modifier.xxx>`.
- **Balance Matrix:** Tính DPS, Crit DPS, Effective HP, lọc đồ lệch chỉ số theo Level/Tier và nhân chỉ số hàng loạt có xem diff trước khi ghi.
- **Quét schema từ `.jar`:** Chọn file `MMOItems.jar`, `MythicLib.jar` hoặc `MythicMobs.jar` để lấy danh sách stat/skill/mechanic đúng bản server đang chạy (đọc thẳng bytecode, không cần Java).

## Cấu trúc repo

- `crates/itemforge-core` — lõi Rust (YAML round-trip, tooltip parser, schema registry, `.jar` scanner, validator, balance).
- `crates/itemforge-mcp` — MCP server chạy qua stdio, đẩy sự kiện focus trực tiếp lên app qua `127.0.0.1:47821`.
- `crates/itemforge-cli` — CLI `itemforge` (`validate`, `balance`, `extract-jar`).
- `src-tauri` — Tauri v2 desktop app (build ra bộ cài Windows NSIS).
- `src` — giao diện React + TypeScript + Tailwind.
- `sample-workspace` — thư mục `plugins/` mẫu để mở app test ngay.

## Chạy và build

Yêu cầu: Rust (cargo), Node.js 20+.

```bash
# Test lõi Rust và chạy thử CLI với workspace mẫu
cargo test -p itemforge-core -p itemforge-mcp -p itemforge-cli
cargo run -p itemforge-cli -- validate sample-workspace/plugins
cargo run -p itemforge-cli -- balance sample-workspace/plugins --type SWORD

# Chạy app desktop (dev) hoặc đóng gói .exe (Windows)
npm install
npm run tauri dev
npm run tauri build
```

## Nối `itemforge-mcp` vào AI Agent

Build bản release:

```bash
cargo build --release -p itemforge-mcp
```

Khai báo trong file cấu hình MCP của Antigravity / Claude Desktop / Cursor:

```json
{
  "mcpServers": {
    "pufferfish-itemforge": {
      "command": "D:/PUFFERFISH ITEMFORGE/target/release/itemforge-mcp.exe",
      "args": [
        "--workspace", "D:/Server/plugins",
        "--bridge", "127.0.0.1:47821"
      ]
    }
  }
}
```

MCP cung cấp các tool: `get_workspace_state`, `search_schema`, `list_items`, `get_item`, `upsert_item`, `batch_upsert_items`, `upsert_skill_bundle`, `analyze_balance`, `validate_workspace`, `focus_item_in_ui`. Khi AI ghi item sai stat key, material hoặc trigger, server sẽ từ chối ghi và trả về gợi ý key đúng để tự sửa.
