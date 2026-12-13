---
name: forge-item-set
description: >-
  Workflow tự động cho AI thiết kế trọn bộ trang bị (Item Set), tạo Custom Skill đồng bộ 3 file
  (MythicMobs ↔ MythicLib ↔ MMOItems), tự cân bằng chỉ số theo đường cong Level/Tier và đẩy
  xem trước live lên PufferFish ItemForge qua MCP. Kích hoạt khi người dùng yêu cầu tạo set đồ,
  tạo vũ khí kèm skill, hoặc thiết kế & cân bằng trang bị MMOItems.
---

# Workflow: Tự thiết kế Set, Skill và Cân Bằng (PufferFish ItemForge MCP)

Thực hiện nghiêm ngặt 6 bước sau bằng bộ tool MCP `pufferfish-itemforge`. **Không bao giờ bịa stat key, material, trigger hoặc mechanic** — luôn kiểm tra qua `search_schema` và để Validator xác nhận.

---

## Bước 1 — Khảo sát Workspace & Đường cong Sức mạnh
1. Gọi `get_workspace_state` để lấy:
   - Danh sách `tiers`, `sets`, `custom_stats`, `upgrade_templates`, `mythiclib_skills`.
   - `tier_power_summary` (mức DPS / Power trung bình theo từng Tier & Level).
2. Gọi `analyze_balance` cho các loại trang bị sắp tạo (VD: `SWORD`, `ARMOR`, `BOW`) để nắm rõ mốc chuẩn `expected_power`, `dps`, `effective_hp`.
3. Nếu cần thêm stat đặc biệt, trigger hoặc mechanic MythicMobs chưa chắc tên, gọi `search_schema` (`category`: `stats` | `triggers` | `skills` | `mechanics` | `targeters` | `materials`).

---

## Bước 2 — Chốt Blueprint Set & Tạo định nghĩa Set/Tier (nếu mới)
Trước khi ghi bất kỳ món đồ nào, xác định rõ:
- **Chủ đề & Hiển thị:** Tên Set, bảng màu MiniMessage `<bold><gradient:#HEX1:#HEX2>Tên</gradient></bold>` (**TUYỆT ĐỐI KHÔNG trộn `&l`/`&o` bên trong `<gradient>`** vì trên Paper 1.21+ sẽ hiện nguyên chữ `&l`), Material, Lore tiếng Việt ngắn gọn.
- **Tạo Set / Tier mới trước:** Nếu bộ trang bị dùng tên Set mới (chưa có trong `sets` của `get_workspace_state`), **bắt buộc gọi `upsert_item_set`** để tạo định nghĩa bộ (kèm `lore_tag` tĩnh — **không dùng `{pieces}`** — và `bonuses` theo mốc 2/3/4 món) trước khi tạo item! Tương tự dùng `upsert_item_tier` nếu cần phẩm chất mới.
- **Tương thích MC 1.21+ & MMOItems 6.10+:**
  - Trong MythicMobs: dùng tên potion mới (`SLOWNESS` thay cho `SLOW`, `INSTANT_DAMAGE` thay cho `HARM`, `STRENGTH` thay cho `INCREASE_DAMAGE`).
  - Trong MMOItems 6.10+: **TUYỆT ĐỐI KHÔNG dùng `hide-flags`** (dùng `hide-enchants`) và **KHÔNG dùng `health-regeneration`** (cần MMOCore, nếu không sẽ lỗi `Could not find stat with ID` và làm rớt ability của item khi post-load!).
- **Trường tùy chọn (Optional):** Chỉ bật `tier`, `set`, `required_level`, `required_class`, `soulbound_level`, `gem_sockets`, `upgrade` khi phù hợp với yêu cầu của người dùng. Nếu người dùng không yêu cầu hệ phái hay độ hiếm thì để `null` / `[]`.
- **Ngân sách chỉ số:**
  - Vũ khí: chọn `attack-damage` × `attack-speed` sao cho `dps` và `power_score` nằm trong khoảng **±15%** so với mốc cùng Level/Tier.
  - Giáp: phân bổ `armor`, `max-health`, `defense` hợp lý theo từng mảnh (Mũ/Giày ~20%, Quần ~25%, Áo ~35% tổng EHP của bộ).

---

## Bước 3 — Tạo Custom Skill đồng bộ 3 file (`upsert_skill_bundle`)
1. Gọi `upsert_skill_bundle` để sinh đồng thời:
   - `MythicMobs/Skills/<slug>.yml` (mechanics + targeters + sound/particle/damage).
   - `MythicLib/skill/<slug>.yml` (wrapper + `lore` + danh sách `modifiers`).
2. **Quy tắc bắt buộc:**
   - Mọi biến `<modifier.xxx>` xuất hiện trong `mechanics` phải được khai báo đầy đủ trong mảng `modifiers`.
   - **ĐỂ TRỐNG `cooldown_expr: null` trong MythicMobs** (không viết `Cooldown: <modifier.cooldown>` vào MythicMobs) để MMOItems + MythicLib tự quản lý cooldown, tự tính `cooldown-reduction` và hiện thông báo đếm ngược chuẩn như vũ khí bình thường!

---

## Bước 4 — Rèn Trang Bị trong Set (`batch_upsert_items` / `upsert_item`)
1. Dùng `batch_upsert_items` (hoặc `upsert_item` từng món) để tạo toàn bộ trang bị trong Set (vũ khí chính, giáp, ngọc/phụ kiện) và gắn luôn skill vừa tạo ở Bước 3 vào món phù hợp.
2. **Tự sửa lỗi (Self-Correction):** Nếu MCP trả về `rejected: true` kèm `errors` và `suggestions`, đọc gợi ý key hợp lệ, sửa lại payload và gọi lại cho tới khi `saved: true` với 0 lỗi.

---

## Bước 5 — Kiểm tra & Tự Cân Bằng (`validate_workspace` + `analyze_balance`)
1. Gọi `validate_workspace`:
   - Bắt buộc đạt `error_count == 0`. Nếu còn bất kỳ lỗi tham chiếu nào (thiếu tier, sai trigger, lệch modifier), sửa ngay trước khi kết thúc.
2. Gọi `analyze_balance` cho từng `item_type` vừa tạo:
   - Kiểm tra các món mới trong set phải có `status == "balanced"` (`deviation_pct` trong khoảng `-30%` đến `+30%`).
   - Nếu món nào bị `overpowered` hoặc `underpowered`, tự tính lại `attack-damage` / `max-health` / `defense` rồi gọi `upsert_item` cập nhật và kiểm tra lại lần cuối.

---

## Bước 6 — Đẩy Live Preview lên Desktop App & Báo cáo
1. Gọi `focus_item_in_ui` vào món chủ lực của bộ (thường là vũ khí chính) để cửa sổ **PufferFish ItemForge** tự reload và hiển thị ngay **Minecraft Tooltip Preview**.
2. Trả về bảng tóm tắt ngắn gọn cho người dùng gồm:
   - Danh sách Item ID đã tạo, Tier/Level, DPS / Crit DPS / EHP, độ lệch cân bằng (`deviation_pct`).
   - Tên Custom Skill đã đồng bộ 3 file và danh sách modifiers.
   - Trạng thái `validate_workspace` (số lỗi / cảnh báo).
