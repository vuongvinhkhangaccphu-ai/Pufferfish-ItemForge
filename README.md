# PufferFish ItemForge

Ứng dụng Desktop Windows **100% offline** thuộc hệ sinh thái **PufferFish Tools** (Studio Slate + Amber `#F59E0B`), chuyên thiết kế trang bị, xem trước Minecraft Tooltip, cân bằng chỉ số và đồng bộ kỹ năng cho hệ **MMOItems + MythicLib + MythicMobs**, tích hợp sẵn **MCP Server (`itemforge-mcp`)** và CLI (`itemforge`).

---

## Kiến trúc Cargo Workspace

```text
pufferfish-itemforge/
├── crates/
│   ├── itemforge-core/      # Lõi Rust: Round-trip YAML, Schema Registry, .JAR Extractor, Tooltip Parser, Validator, Balance Engine
│   ├── itemforge-mcp/       # MCP Server stdio (JSON-RPC 2.0) + Live IPC tới Desktop App
│   └── itemforge-cli/       # CLI: itemforge validate / balance / extract-jar
├── src-tauri/               # Tauri v2 Desktop App (Windows NSIS .exe) + Local HTTP IPC Bridge (127.0.0.1:47821)
├── src/                     # React + TypeScript + Vite + Tailwind CSS + lucide-react
└── sample-workspace/        # Workspace mẫu (MMOItems + MythicLib + MythicMobs) chạy ngay không cần server thật
```

---

## Tính năng chính

1. **Live Minecraft Tooltip & Texture Preview:**
   - Render hộp Tooltip nền `#100010` viền gradient tím cổ điển, chuyển đổi Font MC / Font VI sắc nét, nền sáng/tối, xem biến thô hoặc đã giải mã `lore-format.yml`.
   - Hỗ trợ đầy đủ mã màu `&0..&f`, `&l/&o/&n/&m`, `&#RRGGBB`, `<#RRGGBB>`, `<gradient:#a:#b>...</gradient>`, `<color:...>`.
   - Đọc texture PNG từ thư mục Resource Pack / ItemsAdder / Nexo / Oraxen theo `custom-model-data` hoặc `item-model` (1.21.4+).
2. **Trình soạn thảo Item 2 chiều (Visual Form ↔ Raw YAML):**
   - Hỗ trợ chỉ số cố định và công thức MMOItems (`base`, `scale`, `spread`, `max-spread`).
   - Round-trip YAML an toàn: giữ nguyên thứ tự các item khác và giữ nguyên custom stats chưa có trong form.
   - Tích hợp 3×3 Crafting Recipe + xuất nhanh sang `crafting-stations/*.yml`.
3. **Skill Studio (Đồng bộ 3 file):**
   - Soạn đồng thời `MythicMobs/Skills/*.yml` ↔ `MythicLib/skill/*.yml` ↔ gắn trực tiếp vào MMOItem chỉ với 1 click.
   - Tự động kiểm tra khớp 100% các biến `<modifier.xxx>`.
4. **Balance Matrix & Power Curve:**
   - Tính DPS, Crit DPS, Effective HP, phát hiện outlier (quá mạnh/quá yếu theo Level/Tier), biểu đồ phân bố sức mạnh và **Bulk Adjust** có xem trước Diff.
5. **Static `.JAR` Schema Extractor (không cần cài Java):**
   - Quét tĩnh bytecode `.class` từ `MMOItems.jar`, `MythicLib.jar`, `MythicMobs.jar` để cập nhật danh sách stat/skill/mechanic đúng phiên bản server.

---

## Cài đặt & Chạy phát triển

### 1. Chạy bộ test & CLI Rust
```bash
cargo test --workspace
cargo run -p itemforge-cli -- validate sample-workspace/plugins
cargo run -p itemforge-cli -- balance sample-workspace/plugins --type SWORD
```

### 2. Build Frontend & Desktop App (Tauri v2)
```bash
npm install
npm run build
npm run tauri dev       # Chạy chế độ phát triển
npm run tauri build     # Đóng gói Windows NSIS (.exe)
```

---

## Kết nối MCP Server (`itemforge-mcp`) với Antigravity / Claude / Cursor

Build binary MCP server:
```bash
cargo build --release -p itemforge-mcp
```

Thêm vào tệp cấu hình MCP của Antigravity, Claude Desktop hoặc Cursor:
```json
{
  "mcpServers": {
    "pufferfish-itemforge": {
      "command": "D:/PUFFERFISH ITEMFORGE/target/release/itemforge-mcp.exe",
      "args": [
        "--workspace",
        "D:/Server/plugins",
        "--bridge",
        "127.0.0.1:47821"
      ]
    }
  }
}
```

### Danh sách MCP Tools hỗ trợ
- `get_workspace_state` — Đọc Tiers, Sets, Custom Stats, item types và khoảng DPS/Power theo Tier.
- `search_schema` — Tra cứu stat keys, triggers, built-in skills, mechanics/targeters/conditions, materials.
- `list_items` / `get_item` — Liệt kê và đọc chi tiết từng item.
- `upsert_item` / `batch_upsert_items` — Tạo/sửa item với **Self-Correcting Validation** (tự động từ chối nếu sai key và trả về gợi ý hợp lệ).
- `upsert_skill_bundle` — Đồng bộ 3 file MythicMobs + MythicLib + MMOItems trong 1 lệnh gọi.
- `analyze_balance` — Phân tích cân bằng & chỉ ra outlier.
- `validate_workspace` — Quét lỗi toàn bộ workspace.
- `focus_item_in_ui` — Đẩy sự kiện live tới Desktop App để tự reload và mở ngay Tooltip Preview.
