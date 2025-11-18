# Bitcoin Vanity Address Generator - Build Script
# This script compiles the Rust project with size optimizations

Write-Host "Building Bitcoin Vanity Address Generator (Optimized for size)..." -ForegroundColor Cyan

# Optimize for smallest binary size
$env:RUSTFLAGS = "-C opt-level=z -C link-arg=-s"

cargo build --release

if ($LASTEXITCODE -eq 0) {
    $size = (Get-Item target\release\bitcoin-vanity-generator.exe).Length / 1MB
    Write-Host "`nBuild successful!" -ForegroundColor Green
    Write-Host "Executable: .\target\release\bitcoin-vanity-generator.exe" -ForegroundColor Yellow
    Write-Host "Size: $([math]::Round($size, 2)) MB" -ForegroundColor Cyan
    Write-Host "`nTo run: .\target\release\bitcoin-vanity-generator.exe" -ForegroundColor Yellow
} else {
    Write-Host "`nBuild failed!" -ForegroundColor Red
    exit $LASTEXITCODE
}
