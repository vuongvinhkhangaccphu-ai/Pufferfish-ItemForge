<div align="center">
  <img src="public/logo.png" width="108" alt="PufferFish ItemForge" />
  <h1>PufferFish ItemForge by khang0811</h1>
  <p>
    Ứng dụng desktop thiết kế trang bị, xem trước Minecraft Tooltip, cân bằng chỉ số và đồng bộ kỹ năng cho hệ <b>MMOItems + MythicLib + MythicMobs</b>. Chạy 100% offline trên Windows, tích hợp sẵn MCP Server (<code>itemforge-mcp</code>) cho AI Agent và plugin cầu nối <code>ItemForgeSync</code>.
  </p>
  <p>
    <a href="https://github.com/vuongvinhkhangaccphu-ai/Pufferfish-ItemForge/releases/latest/download/PufferFish-ItemForge-1.0.0-x64-setup.exe">
      <img src="https://img.shields.io/badge/T%E1%BA%A2I%20V%E1%BB%80%20CHO%20WINDOWS%20(.EXE)-10B981?style=for-the-badge" alt="Tải về cho Windows (.EXE)" />
    </a>
  </p>
  <p>
    <sub>
      Phiên bản mới nhất (v1.0.0) · Windows 10/11 (64-bit) · 100% Offline · Không cần cài Java ·
      <a href="https://github.com/vuongvinhkhangaccphu-ai/Pufferfish-ItemForge/releases">Xem tất cả bản phát hành</a>
    </sub>
  </p>
</div>

## Đang làm được gì

- **Xem trước Minecraft Tooltip & Resource Pack:** Đọc thẳng `lore-format.yml` của server, parse màu `&`, hex `&#RRGGBB` / `<#RRGGBB>`, MiniMessage `<bold><gradient:...>` và copy nhanh lệnh `/mi give`. Hỗ trợ đọc texture trực tiếp từ thư mục hoặc file `.zip` Resource Pack / ItemsAdder / Nexo / Oraxen (`custom-model-data`, `item-model` 1.21.4+) và tô màu `dye-color`.
- **Soạn Item 2 chiều & Quản lý theo Set:** Chuyển đổi nhanh nhóm `Theo Bộ (Set)` / `Theo Loại`, bật/tắt gọn các trường tùy chọn (Tier, Set, Level, Class, Soulbound, Elements, Enchants, Perm Effects). Lưu YAML giữ nguyên thứ tự các item khác và không làm mất stat tùy chỉnh chưa có trên form.
- **Set & Tier Studio:** Tạo/sửa trực tiếp `item-sets.yml` (bonus theo mốc 2/3/4 mảnh), `item-tiers.yml` và `lore-format.yml` ngay trong app.
- **Skill Studio (đồng bộ 3 file) & cầu nối SkillSim 3D:** Sửa chung `MythicMobs/Skills/*.yml`, `MythicLib/skill/*.yml` (chuẩn section `<SKILL_ID>:`) và gắn thẳng vào item, tự kiểm tra khớp biến `<modifier.xxx>`, kèm nhập/xuất YAML sang **PufferFish SkillSim 3D**.
- **Balance Matrix & Bulk Adjust:** Tính DPS, Crit DPS, Effective HP, lọc món bị lệch chỉ số theo Level/Tier và nhân chỉ số hàng loạt có xem trước diff.
- **Quét schema từ `.jar` (không cần Java):** Đọc tĩnh bytecode `.class` từ `MMOItems.jar`, `MythicLib.jar`, `MythicMobs.jar` để lấy đúng danh sách stat/skill/mechanic theo phiên bản server.
- **Xuất gói 1 file (`.ifpack.yml`) & plugin `ItemForgeSync`:** Chọn lẻ từng Item & Skill (hoặc chọn nhanh theo Set) xuất ra 1 file `.ifpack.yml`. Thả vào `plugins/ItemForgeSync/import/` trên server Paper/Spigot là tự backup, merge an toàn và reload đúng thứ tự `mm reload` → `mythiclib reload` → `mi reload skills` → `mi reload`.

## Cấu trúc repo

- `crates/itemforge-core` — lõi Rust (round-trip YAML, tooltip parser, schema registry, `.jar` scanner, validator, balance, pack exporter/importer).
- `crates/itemforge-mcp` — MCP server (13 tools) chạy qua stdio, tự theo workspace đang mở trên Desktop App và đẩy focus live.
- `crates/itemforge-cli` — CLI `itemforge` (`validate`, `balance`, `extract-jar`, `export-pack`, `import-pack`).
- `plugins/itemforge-sync` — plugin Paper/Spigot 1.20.4–1.21.x nhận `.ifpack.yml` có Auto-Watch.
- `src-tauri` & `src` — Tauri v2 Desktop App + React/TypeScript/Tailwind.
- `sample-workspace` — thư mục `plugins/` mẫu để mở app thử ngay.

## Chạy & build từ source

Yêu cầu: Rust (cargo), Node.js 20+, Java 17 + Maven (nếu build thêm `ItemForgeSync`).

```powershell
# Test lõi Rust
cargo test -p itemforge-core -p itemforge-mcp -p itemforge-cli

# Chạy app desktop (dev) hoặc build file .exe Windows
npm install
npm run tauri dev
npm run tauri build

# Hoặc build trọn bộ (.exe + MCP + CLI + Plugin JAR) vào dist-release/
.\scripts\build-and-release.ps1 -SkipRelease
```

## Nối `itemforge-mcp` vào AI Agent

Tải `itemforge-mcp.exe` từ mục [Releases](https://github.com/vuongvinhkhangaccphu-ai/Pufferfish-ItemForge/releases) (hoặc build bằng `cargo build --release -p itemforge-mcp`), sau đó thêm vào file cấu hình MCP của Antigravity / Claude Desktop / Cursor:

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

Khi đổi thư mục server trên Topbar của app, `itemforge-mcp` tự đồng bộ sang workspace mới. Mọi thao tác ghi item/skill đều qua Validator trước (tự từ chối và trả về gợi ý key đúng nếu sai schema).
