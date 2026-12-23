$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo rustc --release --locked --target x86_64-pc-windows-msvc -- -C target-feature=+crt-static
    if ($LASTEXITCODE -ne 0) { throw 'BSS build failed' }
    Copy-Item -LiteralPath 'target/x86_64-pc-windows-msvc/release/BSS.exe' -Destination 'BSS.exe' -Force
    Get-Item -LiteralPath 'BSS.exe'
} finally {
    Pop-Location
}
