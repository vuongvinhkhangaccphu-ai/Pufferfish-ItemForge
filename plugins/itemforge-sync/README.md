# ItemForgeSync (Paper / Spigot Plugin)

Plugin cầu nối siêu nhẹ cho **PufferFish ItemForge**: nhận 1 file gói `.ifpack.yml` duy nhất, tự backup file cũ, merge an toàn vào **MythicMobs + MythicLib + MMOItems** (không xóa đồ cũ của server) và tự chạy reload đúng thứ tự `mm reload` → `ml reload` → `mi reload`.

## Build `.jar`
Yêu cầu Java 17+ và Maven:

```bash
cd plugins/itemforge-sync
mvn clean package
```

File xuất ra: `target/ItemForgeSync-0.1.0.jar` — copy vào thư mục `plugins/` của server.

## Cách dùng trên Server
1. Trong **PufferFish ItemForge**, chọn 1 Set (hoặc cả workspace) rồi bấm **Xuất Pack (.ifpack.yml)** (hoặc chạy CLI `itemforge export-pack <plugins-dir> --set SOLAR_GUARDIAN --out solar.ifpack.yml`).
2. Ném file `.ifpack.yml` vào `plugins/ItemForgeSync/import/`.
3. Trong game hoặc console chạy:
   - `/iflist` — xem các gói đang có.
   - `/ifimport solar-guardian-pack` — bung gói vào 3 plugin và tự reload đúng thứ tự.
   - `/ifimport solar-guardian-pack --no-reload` — chỉ bung file, chưa reload.
