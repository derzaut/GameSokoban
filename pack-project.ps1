# pack-project.ps1
param(
    [string]$Root = ".",
    [string]$Out  = "project-bundle.txt",
    [string[]]$Include = @("*.rs", "Cargo.toml", "*.md", ".gitignore", "*.txt"),
    [string[]]$ExcludeDirs = @("target", ".git", "node_modules"),
    [switch]$RunChecks,                     # ? включаем проверки
    [string]$ChecksCwd = $null              # где запускать cargo (по умолчанию $Root)
)

$Root = (Resolve-Path $Root).Path
if (-not $ChecksCwd) { $ChecksCwd = $Root }
$ChecksCwd = (Resolve-Path $ChecksCwd).Path

$lines = New-Object System.Collections.Generic.List[string]

function Get-RelativePath([string]$base, [string]$full) {
    $baseUri = [Uri](([Uri]$base).AbsoluteUri.TrimEnd('/') + '/')
    $fullUri = [Uri]$full
    [Uri]::UnescapeDataString($baseUri.MakeRelativeUri($fullUri).ToString()).Replace('\','/')
}

# ---------- 1. Секция кода ----------
$files = Get-ChildItem -Path $Root -Recurse -File | Where-Object {
    $rel = Get-RelativePath $Root $_.FullName
    $dir = ($rel -split '/')[0]
    if ($ExcludeDirs -contains $dir) { return $false }
    foreach ($pat in $Include) { if ($_.Name -like $pat) { return $true } }
    return $false
} | Sort-Object FullName

foreach ($f in $files) {
    $rel = Get-RelativePath $Root $f.FullName
    $lines.Add("// === $rel ===")
    $lines.Add((Get-Content -Path $f.FullName -Raw -Encoding UTF8).TrimEnd())
    $lines.Add("")
}

# ---------- 2. Секция проверок ----------
if ($RunChecks) {
    $checks = @(
        @{ Name = "cargo fmt --check"; Args = @("fmt", "--check") },
        @{ Name = "cargo clippy";      Args = @("clippy", "--all-targets", "--", "-D", "warnings") },
        @{ Name = "cargo test";        Args = @("test") }
    )

    $lines.Add("// === CHECKS (cargo fmt / clippy / test) ===")
    foreach ($c in $checks) {
        $lines.Add("")
        $lines.Add("// ---------- $($c.Name) ----------")

        $sw = [Diagnostics.Stopwatch]::StartNew()
        $output = & cargo @($c.Args) 2>&1 | Out-String
        $sw.Stop()
        $exit = $LASTEXITCODE

        $lines.Add("// exit code: $exit, time: $([int]$sw.Elapsed.TotalMilliseconds) ms")
        $lines.Add(($output.TrimEnd()))
    }
    $lines.Add("")
}

$lines -join "`n" | Set-Content -Path $Out
Write-Host "Done: $Out ($($files.Count) files$(if ($RunChecks) { ', + checks' }))" -ForegroundColor Green
