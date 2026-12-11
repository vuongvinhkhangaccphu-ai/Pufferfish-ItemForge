# AGENTS.md — Hướng dẫn cho AI Agent làm việc trên PufferFish ItemForge

## Nguyên tắc cốt lõi
- **100% Offline:** Không thêm telemetry, không tự gọi API mạng kiểm tra cập nhật hay đăng nhập.
- **Log gọn, không emoji:** Dùng tiền tố `[app]`, `[core]`, `[mcp]` trong Rust; không dùng emoji trong UI hay log.
- **UI Studio Slate:** Nền `#0B0F17`, surface `#111827`, panel `#151C2C`, viền `#1E293B`, nhấn Amber `#F59E0B`, hợp lệ `#10B981`, lỗi `#F43F5E`. Dùng `lucide-react` cho icon, không vẽ `<svg>` thủ công rải rác.
- **Mặc định Tiếng Việt (`vi-VN`)** có hỗ trợ chuyển nhanh `VI / EN` trong `src/i18n.ts`.

## Quy ước cấu trúc mã nguồn
- Mọi logic nghiệp vụ (YAML round-trip, Tooltip parser, Schema Registry, `.jar` extractor, Validator, Balance Engine) phải đặt trong `crates/itemforge-core` để dùng chung giữa Desktop App (`src-tauri`), MCP Server (`crates/itemforge-mcp`) và CLI (`crates/itemforge-cli`).
- Khi sửa `upsert_item` hoặc YAML serializer, **bắt buộc bảo toàn thứ tự item và `extra_stats`** (không làm mất stat tùy chỉnh của server người dùng).
- Khi AI gọi `upsert_item` / `batch_upsert_items` qua MCP, luôn chạy `validate_item` trước khi ghi xuống đĩa; nếu có lỗi `IssueSeverity::Error` thì từ chối ghi và trả về gợi ý (`suggestions`).

## Lệnh kiểm tra bắt buộc trước khi bàn giao
```bash
cargo test -p itemforge-core -p itemforge-mcp -p itemforge-cli
cargo clippy -p itemforge-core -p itemforge-mcp -p itemforge-cli -- -D warnings
npx tsc --noEmit
npm run build
```
