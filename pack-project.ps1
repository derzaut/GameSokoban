# pack-project.ps1
param(
    [string]$Root = ".",
    [string]$Out  = "project-bundle.txt",
    [string[]]$Include = @("*.rs", "Cargo.toml", "*.md", ".gitignore", "*.txt"),
    [string[]]$ExcludeDirs = @("target", ".git", "node_modules", "project-bundle.txt", "project-checks.txt",
    "prototype"),
    [switch]$RunChecks,                     # ? включаем проверки
    [string]$ChecksCwd = $null,             # где запускать cargo (по умолчанию $Root)
    [string]$ChecksOut = "project-checks.txt" # куда писать вывод проверок
)

$Root = (Resolve-Path $Root).Path
if (-not $ChecksCwd) { $ChecksCwd = $Root }
$ChecksCwd = (Resolve-Path $ChecksCwd).Path

$lines = New-Object System.Collections.Generic.List[string]      # секция файлов
$checkLines = New-Object System.Collections.Generic.List[string] # секция проверок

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
    $content = "$(Get-Content -Path $f.FullName -Raw -Encoding UTF8)"
    $lines.Add($content.TrimEnd())
    $lines.Add("")
}

# ---------- 2. Секция проверок ----------
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
if ($RunChecks) {
    Push-Location $ChecksCwd
    try {
        $checks = @(
            @{ Name = "cargo fmt --check"; Args = @("fmt", "--check") },
            @{ Name = "cargo clippy";      Args = @("clippy", "--all-targets", "--", "-D", "warnings") },
            @{ Name = "cargo test";        Args = @("test") }
        )

        $checkLines.Add("// === CHECKS (cargo fmt / clippy / test) ===")
        foreach ($c in $checks) {
            $checkLines.Add("")
            $checkLines.Add("// ---------- $($c.Name) ----------")

            $sw = [Diagnostics.Stopwatch]::StartNew()
            $cmdLine = "cargo $($c.Args -join ' ') 2>&1"
            $output = cmd /c $cmdLine | Out-String
            $sw.Stop()
            $exit = $LASTEXITCODE

            $checkLines.Add("// exit code: $exit, time: $([int]$sw.Elapsed.TotalMilliseconds) ms")
            $checkLines.Add(($output.TrimEnd()))
        }
        $checkLines.Add("")
    }
    finally {
        Pop-Location
    }
}

$lines -join "`n" | Set-Content -Path $Out -Encoding UTF8
if ($RunChecks) {
    $checkLines -join "`n" | Set-Content -Path $ChecksOut -Encoding UTF8
    Write-Host "Done: $Out ($($files.Count) files), checks: $ChecksOut" -ForegroundColor Green
}
else {
    Write-Host "Done: $Out ($($files.Count) files)" -ForegroundColor Green
}