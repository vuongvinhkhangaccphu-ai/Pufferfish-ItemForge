param(
    [string]$Tag = "v1.0.0",
    [switch]$SkipRelease
)

$ErrorActionPreference = "Stop"

function Assert-Ok([string]$StepName) {
    if ($LASTEXITCODE -ne 0) {
        throw "Step failed ($StepName) with exit code $LASTEXITCODE"
    }
}

Write-Host "[release] Building PufferFish ItemForge $Tag on Windows..." -ForegroundColor Cyan

$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $RepoRoot

# 1. Verify Rust tests & clippy
Write-Host "[1/6] Running cargo test & clippy..." -ForegroundColor Yellow
cargo test -p itemforge-core -p itemforge-mcp -p itemforge-cli
Assert-Ok "cargo test"
cargo clippy -p itemforge-core -p itemforge-mcp -p itemforge-cli -- -D warnings
Assert-Ok "cargo clippy"

# 2. Build Tauri Desktop App + NSIS .exe installer
Write-Host "[2/6] Building Tauri v2 Desktop App (NSIS .exe)..." -ForegroundColor Yellow
if (-not (Test-Path "node_modules\.bin\tauri.cmd")) {
    if (Test-Path "node_modules") {
        Remove-Item -Recurse -Force node_modules
    }
    npm install
    Assert-Ok "npm install"
}
npm run tauri build
Assert-Ok "npm run tauri build"

# 3. Build MCP Server & CLI release binaries
Write-Host "[3/6] Building itemforge-mcp.exe & itemforge.exe..." -ForegroundColor Yellow
cargo build --release -p itemforge-mcp -p itemforge-cli
Assert-Ok "cargo build mcp/cli"

# 4. Build ItemForgeSync Paper/Spigot plugin JAR
Write-Host "[4/6] Building ItemForgeSync JAR..." -ForegroundColor Yellow
$Jdk17 = "C:\Program Files\Eclipse Adoptium\jdk-17.0.18.8-hotspot"
if ((Test-Path $Jdk17) -and (-not $env:JAVA_HOME)) {
    $env:JAVA_HOME = $Jdk17
}
$MvnCmd = if (Test-Path "C:\maven\bin\mvn.cmd") { "C:\maven\bin\mvn.cmd" } else { "mvn" }
Push-Location "plugins\itemforge-sync"
& $MvnCmd -B clean package
Assert-Ok "mvn package"
Pop-Location

# 5. Collect release artifacts into dist-release/
Write-Host "[5/6] Staging release artifacts..." -ForegroundColor Yellow
$OutDir = Join-Path $RepoRoot "dist-release"
if (Test-Path $OutDir) { Remove-Item -Recurse -Force $OutDir }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

$NsisExe = Get-ChildItem -Path "target\release\bundle\nsis", "src-tauri\target\release\bundle\nsis" -Filter "*-setup.exe" -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $NsisExe) { throw "NSIS setup.exe not found!" }
Copy-Item $NsisExe.FullName (Join-Path $OutDir "PufferFish-ItemForge-1.0.0-x64-setup.exe") -Force

$AppExe = if (Test-Path "target\release\pufferfish-itemforge.exe") { "target\release\pufferfish-itemforge.exe" } else { "src-tauri\target\release\pufferfish-itemforge.exe" }
Copy-Item $AppExe (Join-Path $OutDir "PufferFish-ItemForge-1.0.0-portable.exe") -Force
Copy-Item "target\release\itemforge-mcp.exe" $OutDir -Force
Copy-Item "target\release\itemforge.exe" $OutDir -Force

$PluginJar = Get-ChildItem "plugins\itemforge-sync\target\ItemForgeSync-*.jar" | Select-Object -First 1
if ($PluginJar) { Copy-Item $PluginJar.FullName $OutDir -Force }

Write-Host "[release] Staged files in ${OutDir}:" -ForegroundColor Green
Get-ChildItem $OutDir | Format-Table Name, Length

if ($SkipRelease) {
    Write-Host "[release] Done (SkipRelease specified)." -ForegroundColor Green
    exit 0
}

# 6. Push commits & tag + create GitHub Release via gh CLI
Write-Host "[6/6] Pushing git commits/tag and creating GitHub Release $Tag..." -ForegroundColor Yellow
git push origin main
Assert-Ok "git push main"
git tag -f $Tag
git push -f origin $Tag
Assert-Ok "git push tag"

$Notes = @'
## PufferFish ItemForge

Ứng dụng Desktop Windows 100% offline thiết kế, xem trước Minecraft Tooltip, cân bằng chỉ số và quản lý Item + Skill cho **MMOItems + MythicLib + MythicMobs**, kèm sẵn **MCP Server** và plugin cầu nối **ItemForgeSync**.

### Tệp đính kèm trong bản phát hành
- **PufferFish-ItemForge-1.0.0-x64-setup.exe** — Bộ cài Windows (.exe NSIS, khuyên dùng)
- **PufferFish-ItemForge-1.0.0-portable.exe** — Bản portable chạy trực tiếp
- **itemforge-mcp.exe** — MCP Server (13 tools) kết nối Antigravity / Claude / Cursor + tự đồng bộ workspace live với Desktop App
- **itemforge.exe** — CLI kiểm tra lỗi (`validate`), cân bằng (`balance`), xuất/nhập 1-file pack (`export-pack` / `import-pack`)
- **ItemForgeSync-1.0.0.jar** — Plugin Paper/Spigot 1.20.4-1.21.x tự bung `.ifpack.yml` + Auto-Watch + backup + reload đúng thứ tự (`mm` -> `mythiclib` -> `mi reload skills` -> `mi reload`)
'@

$NotesFile = Join-Path $OutDir "RELEASE_NOTES.md"
[System.IO.File]::WriteAllText($NotesFile, $Notes, (New-Object System.Text.UTF8Encoding($false)))

$Assets = (Get-ChildItem $OutDir -Exclude "RELEASE_NOTES.md").FullName
gh release create $Tag $Assets --title "PufferFish ItemForge $Tag" --notes-file $NotesFile
Assert-Ok "gh release create"
Remove-Item -Force $NotesFile
Write-Host "[release] GitHub Release $Tag published successfully!" -ForegroundColor Green
