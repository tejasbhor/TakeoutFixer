param(
    [string]$Version = "",
    [switch]$SkipInstaller
)

$ErrorActionPreference = "Stop"
$ProjectDir = Split-Path -Parent $PSScriptRoot
$DistDir = Join-Path $ProjectDir "dist"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

# Ensure Blood & LLVM are discoverable if installed in standard locations
$bloodBin = Join-Path $env:LOCALAPPDATA "Programs\Blood\bin"
$llvmBin = "C:\Program Files\LLVM\bin"
if (Test-Path $bloodBin) { $env:Path = "$bloodBin;$env:Path" }
if (Test-Path $llvmBin)  { $env:Path = "$llvmBin;$env:Path" }

# Read version from package.blood when not explicitly passed
if (-not $Version) {
    $pkgText = Get-Content (Join-Path $ProjectDir "package.blood") -Raw
    if ($pkgText -match 'version:\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        throw "Could not read version from package.blood"
    }
}

Write-Host "=== TakeoutFixer Windows Build v$Version ===" -ForegroundColor Cyan
Push-Location $ProjectDir
try {
    # 1. Static check & full test suite
    & blood check --all-errors
    if ($LASTEXITCODE -ne 0) { throw "blood check failed ($LASTEXITCODE)" }

    & blood test --all-reaching
    if ($LASTEXITCODE -ne 0) { throw "blood test failed ($LASTEXITCODE)" }

    # 2. Build native executable into dist\TakeoutFixer.exe
    $exePath = Join-Path $DistDir "TakeoutFixer.exe"
    if (Test-Path $exePath) { Remove-Item $exePath -Force }
    & blood build takeoutfixer_blood.main -o $exePath
    if ($LASTEXITCODE -ne 0) { throw "blood build failed ($LASTEXITCODE)" }

    # 3. Flip PE subsystem from CONSOLE (3) -> WINDOWS_GUI (2)
    $bytes = [System.IO.File]::ReadAllBytes($exePath)
    $peOffset = [System.BitConverter]::ToInt32($bytes, 0x3C)
    $subOffset = $peOffset + 4 + 20 + 68
    [System.BitConverter]::GetBytes([uint16]2).CopyTo($bytes, $subOffset)
    [System.IO.File]::WriteAllBytes($exePath, $bytes)
    Write-Host "PE subsystem set to WINDOWS_GUI (2)"

    # 4. Embed multi-size 4-color icon (RT_ICON + RT_GROUP_ICON)
    $icoPath = Join-Path $ProjectDir "assets\TakeoutFixer_GPhotos.ico"
    $icoBytes = [System.IO.File]::ReadAllBytes($icoPath)
    $count = [System.BitConverter]::ToUInt16($icoBytes, 4)
    $grpMs = New-Object System.IO.MemoryStream
    $gbw = New-Object System.IO.BinaryWriter($grpMs)
    $gbw.Write([uint16]0); $gbw.Write([uint16]1); $gbw.Write([uint16]$count)
    $entries = New-Object System.Collections.Generic.List[byte[]]
    for ($i = 0; $i -lt $count; $i++) {
        $off = 6 + ($i * 16)
        $len = [System.BitConverter]::ToUInt32($icoBytes, $off + 8)
        $imgOff = [System.BitConverter]::ToUInt32($icoBytes, $off + 12)
        $img = New-Object byte[] $len
        [Array]::Copy($icoBytes, [int]$imgOff, $img, 0, [int]$len)
        $entries.Add($img)
        $gbw.Write($icoBytes[$off]); $gbw.Write($icoBytes[$off + 1])
        $gbw.Write($icoBytes[$off + 2]); $gbw.Write($icoBytes[$off + 3])
        $gbw.Write([System.BitConverter]::ToUInt16($icoBytes, $off + 4))
        $gbw.Write([System.BitConverter]::ToUInt16($icoBytes, $off + 6))
        $gbw.Write($len); $gbw.Write([uint16]($i + 1))
    }
    $gbw.Flush()
    $grpData = $grpMs.ToArray()
    $gbw.Dispose(); $grpMs.Dispose()

    $cs = @"
using System;
using System.Runtime.InteropServices;
public static class TakeoutResUpdater {
    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    public static extern IntPtr BeginUpdateResourceW(string pFileName, bool bDeleteExistingResources);
    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool UpdateResourceW(IntPtr hUpdate, IntPtr lpType, IntPtr lpName, ushort wLanguage, byte[] lpData, uint cbData);
    [DllImport("kernel32.dll", SetLastError = true)]
    public static extern bool EndUpdateResourceW(IntPtr hUpdate, bool fDiscard);
}
"@
    if (-not ("TakeoutResUpdater" -as [type])) {
        Add-Type -TypeDefinition $cs
    }
    $h = [TakeoutResUpdater]::BeginUpdateResourceW($exePath, $false)
    if ($h -eq [IntPtr]::Zero) { throw "BeginUpdateResourceW failed" }
    for ($i = 0; $i -lt $entries.Count; $i++) {
        $d = $entries[$i]
        if (-not [TakeoutResUpdater]::UpdateResourceW($h, [IntPtr]3, [IntPtr]($i + 1), 1033, $d, [uint32]$d.Length)) {
            throw "UpdateResourceW RT_ICON $($i+1) failed"
        }
    }
    if (-not [TakeoutResUpdater]::UpdateResourceW($h, [IntPtr]14, [IntPtr]1, 1033, $grpData, [uint32]$grpData.Length)) {
        throw "UpdateResourceW RT_GROUP_ICON failed"
    }
    if (-not [TakeoutResUpdater]::EndUpdateResourceW($h, $false)) {
        throw "EndUpdateResourceW failed ($([System.Runtime.InteropServices.Marshal]::GetLastWin32Error()))"
    }
    Write-Host "Embedded $count icon sizes into $exePath"

    if (-not $SkipInstaller) {
        # 5. Compile Inno Setup 6 installer
        $isccCandidates = @(
            (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
            "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
            "C:\Program Files\Inno Setup 6\ISCC.exe"
        )
        $iscc = $isccCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
        if (-not $iscc) {
            $cmd = Get-Command iscc -ErrorAction SilentlyContinue
            if ($cmd) { $iscc = $cmd.Source }
        }
        if (-not $iscc) { throw "Inno Setup 6 (ISCC.exe) not found" }

        $setupName = "TakeoutFixer_Setup_v$Version.exe"
        $setupPath = Join-Path $DistDir $setupName
        if (Test-Path $setupPath) { Remove-Item $setupPath -Force }
        & $iscc (Join-Path $ProjectDir "TakeoutFixer.iss")
        if ($LASTEXITCODE -ne 0) { throw "ISCC failed ($LASTEXITCODE)" }

        # 6. Generate SHA256SUMS.txt & update-windows-x64.json manifest
        $exeHash = (Get-FileHash $exePath -Algorithm SHA256).Hash.ToLower()
        $setupHash = (Get-FileHash $setupPath -Algorithm SHA256).Hash.ToLower()
        @(
            "$setupHash  $setupName",
            "$exeHash  TakeoutFixer.exe"
        ) | Set-Content (Join-Path $DistDir "SHA256SUMS.txt") -Encoding UTF8

        $manifest = [ordered]@{
            version      = $Version
            channel      = if ($Version -match "-") { "beta" } else { "stable" }
            url          = "https://github.com/tejasbhor/TakeoutFixer/releases/download/v$Version/$setupName"
            sha256       = $setupHash
            notes_url    = "https://github.com/tejasbhor/TakeoutFixer/releases/tag/v$Version"
            published_at = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
        }
        $manifest | ConvertTo-Json -Depth 3 | Set-Content (Join-Path $DistDir "update-windows-x64.json") -Encoding UTF8

        Write-Host "Built: $setupPath ($((Get-Item $setupPath).Length) bytes)" -ForegroundColor Green
        Write-Host "SHA256: $setupHash" -ForegroundColor Green
    }
} finally {
    Pop-Location
}
