[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = "Stop"

$AppDir     = Split-Path -Parent $MyInvocation.MyCommand.Path
$ReleaseDir = Join-Path $AppDir "release"
$CargoExe   = Join-Path $AppDir "src-tauri\target\release\account-manager.exe"
$CargoDll   = Join-Path $AppDir "src-tauri\target\release\WebView2Loader.dll"
$MainExe    = Join-Path $ReleaseDir "QuanLyTaiKhoan.exe"
$MainDll    = Join-Path $ReleaseDir "WebView2Loader.dll"

New-Item -ItemType Directory -Force -Path $ReleaseDir | Out-Null

# 1. Build bản release bằng Tauri (vào src-tauri\target\release\account-manager.exe)
Push-Location $AppDir
try {
    & npx tauri build --no-bundle
    if ($LASTEXITCODE -ne 0) {
        throw "Build thất bại với mã lỗi $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

# 2. Đảm bảo có WebView2Loader.dll trong thư mục release\
if ((Test-Path $CargoDll) -and (-not (Test-Path $MainDll))) {
    Copy-Item -Path $CargoDll -Destination $MainDll -Force
}

# 3. Xuất file build có timestamp (luôn thành công kể cả khi app gốc đang mở)
$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$StampedExe = Join-Path $ReleaseDir "QuanLyTaiKhoan-$stamp.exe"
Copy-Item -Path $CargoExe -Destination $StampedExe -Force
Write-Host "[OK] Đã xuất bản build: $StampedExe" -ForegroundColor Green

# 4. Thử copy đè sang file gốc QuanLyTaiKhoan.exe; nếu thành công thì xóa toàn bộ file timestamp cũ & mới
try {
    Copy-Item -Path $StampedExe -Destination $MainExe -Force -ErrorAction Stop
    Get-ChildItem -Path $ReleaseDir -Filter "QuanLyTaiKhoan-*.exe" -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue
    Write-Host "[OK] Đã cập nhật file chính: $MainExe (đã xóa sạch các file timestamp)" -ForegroundColor Cyan
} catch {
    Write-Host "[CHÚ Ý] File chính đang mở nên chưa ghi đè được: $MainExe" -ForegroundColor Yellow
    Write-Host "[OK] Bản build mới vẫn được giữ nguyên tại: $StampedExe" -ForegroundColor Green
}
