[CmdletBinding()]
param(
    [ValidateSet('Debug', 'Release')]
    [string] $Configuration = 'Release',
    [switch] $CheckOnly,
    [switch] $Package,
    [switch] $AllowUnavailableAI
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$target = 'x86_64-pc-windows-msvc'
$root = Split-Path -Parent $PSScriptRoot
if (Test-Path -LiteralPath (Join-Path $root 'upstream/active.json')) {
    throw 'This checkout selects accepted source. Use the active-source workflow and run this build from its verified materialized host.'
}

function Import-MsvcEnvironment {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path -LiteralPath $vswhere -PathType Leaf)) {
        throw 'Visual Studio Installer was not found. Install Visual Studio Build Tools with Desktop development with C++.'
    }
    $instance = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($LASTEXITCODE -ne 0 -or -not $instance) {
        throw 'Install the MSVC x64/x86 build tools and a Windows SDK through Visual Studio Installer.'
    }
    $devCmd = Join-Path $instance 'Common7\Tools\VsDevCmd.bat'
    if (-not (Test-Path -LiteralPath $devCmd -PathType Leaf)) {
        throw "Visual Studio developer command file not found: $devCmd"
    }

    $start = [System.Diagnostics.ProcessStartInfo]::new()
    $start.FileName = $env:ComSpec
    $start.Arguments = '/d /u /s /c "call "{0}" -no_logo -arch=x64 -host_arch=x64 && set"' -f $devCmd
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardOutput = $true
    $start.StandardOutputEncoding = [System.Text.Encoding]::Unicode
    $process = [System.Diagnostics.Process]::Start($start)
    try {
        $environment = $process.StandardOutput.ReadToEnd()
        $process.WaitForExit()
        if ($process.ExitCode -ne 0) {
            throw "Visual Studio developer environment setup failed ($($process.ExitCode))."
        }
    } finally {
        $process.Dispose()
    }
    foreach ($line in ($environment -split '\r?\n')) {
        if ($line -match '^([a-z_][a-z0-9_().-]*)=(.*)$') {
            [Environment]::SetEnvironmentVariable($Matches[1], $Matches[2], 'Process')
        }
    }

    $cmake = Join-Path $instance 'Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin'
    if (Test-Path -LiteralPath (Join-Path $cmake 'cmake.exe') -PathType Leaf) {
        $env:Path = "$cmake;$env:Path"
    }
    if (-not (Get-Command cmake.exe -CommandType Application -ErrorAction SilentlyContinue)) {
        throw 'CMake was not found. Install C++ CMake tools for Windows through Visual Studio Installer or add CMake to PATH.'
    }
    if (-not $env:VCToolsInstallDir -or -not $env:WindowsSdkDir) {
        throw 'The Visual Studio environment did not provide both MSVC tools and a Windows SDK.'
    }
}

function Add-PackageDependencies([string] $PackageRoot) {
    $dumpbin = Join-Path $env:VCToolsInstallDir 'bin\Hostx64\x64\dumpbin.exe'
    $exe = Join-Path $PackageRoot 'Polymath.exe'
    $headers = & $dumpbin /nologo /headers $exe
    if ($LASTEXITCODE -ne 0 -or -not ($headers -match '^\s*8664 machine\s+\(x64\)')) {
        throw 'Could not verify that Polymath.exe is an x64 Windows executable.'
    }
    $pending = [System.Collections.Generic.Queue[string]]::new()
    foreach ($file in Get-ChildItem -LiteralPath $PackageRoot -Recurse -File) {
        if ($file.Extension -in @('.exe', '.dll')) { $pending.Enqueue($file.FullName) }
    }
    $visited = [System.Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
    $report = [System.Collections.Generic.List[string]]::new()
    while ($pending.Count -gt 0) {
        $binary = $pending.Dequeue()
        if (-not $visited.Add($binary)) { continue }
        $imports = & $dumpbin /nologo /dependents $binary
        if ($LASTEXITCODE -ne 0) {
            throw "Could not read the DLL imports for $binary."
        }
        $names = @($imports | ForEach-Object {
            if ($_ -match '^\s*([a-z0-9_.-]+\.dll)\s*$') { $Matches[1] }
        } | Sort-Object -Unique)
        $relativeBinary = $binary.Substring($PackageRoot.Length + 1)
        $report.Add("${relativeBinary}: $($names -join ', ')")
        foreach ($name in $names) {
            $destination = Join-Path (Split-Path -Parent $binary) $name
            if (Test-Path -LiteralPath $destination -PathType Leaf) { continue }
            if ($name -match '^(msvcp|msvcr|vcruntime|concrt|vcomp|vcamp)\d') {
                if (-not $env:VCToolsRedistDir) { throw "Missing Visual Studio redistributable for $name." }
                $redist = Join-Path $env:VCToolsRedistDir 'x64'
                $runtime = Get-ChildItem -LiteralPath $redist -Recurse -File -Filter $name |
                    Select-Object -First 1
                if (-not $runtime) { throw "Missing x64 Visual Studio redistributable for $name." }
                Copy-Item -LiteralPath $runtime.FullName -Destination $destination
                $pending.Enqueue($destination)
            } elseif ($name -notmatch '^(api|ext)-ms-win-' -and
                -not (Test-Path -LiteralPath (Join-Path ([Environment]::SystemDirectory) $name) -PathType Leaf)) {
                throw "Unresolved Windows dependency: $name (imported by $(Split-Path -Leaf $binary))."
            }
        }
    }
    [IO.File]::WriteAllLines((Join-Path $PackageRoot 'DLL-IMPORTS.txt'), $report)
}

function Write-WindowsPackage([string] $Executable, [string] $Python) {
    $output = [IO.Path]::GetFullPath((Join-Path $root 'dist\windows'))
    $stage = [IO.Path]::GetFullPath((Join-Path $output ('.polymath-stage-' + [Guid]::NewGuid())))
    $outputPrefix = $output + [IO.Path]::DirectorySeparatorChar
    if (-not $stage.StartsWith($outputPrefix, [StringComparison]::OrdinalIgnoreCase)) {
        throw "Package staging directory is outside $output."
    }
    $packageRoot = Join-Path $stage 'Polymath'
    $zip = Join-Path $output 'Polymath-Windows-x64.zip'
    [void] [IO.Directory]::CreateDirectory($packageRoot)
    try {
        Copy-Item -LiteralPath $Executable -Destination (Join-Path $packageRoot 'Polymath.exe')
        $binaryDirectory = Split-Path -Parent $Executable
        foreach ($name in @('PolymathWindowsSpeech.exe', 'PolymathWindowsDictation.exe', 'PolymathWindowsSandbox.exe', 'PolymathWindowsAI.exe', 'PolymathWindowsActions.exe', 'WINDOWS-RUNTIME.json', 'models', 'speech', 'latex', 'ai')) {
            $component = Join-Path $binaryDirectory $name
            if (-not (Test-Path -LiteralPath $component)) {
                if ($name -eq 'ai' -and $AllowUnavailableAI) { continue }
                throw "Verified Windows runtime component missing: $name"
            }
            Copy-Item -LiteralPath $component -Destination $packageRoot -Recurse -Force
        }
        foreach ($name in @('Speech', 'Dictation', 'Sandbox', 'AI', 'Actions')) {
            $config = Join-Path $binaryDirectory "PolymathWindows$name.exe.config"
            if (Test-Path -LiteralPath $config -PathType Leaf) {
                Copy-Item -LiteralPath $config -Destination $packageRoot
            }
        }
        Copy-Item -LiteralPath (Join-Path $root 'docs\WINDOWS.md') -Destination (Join-Path $packageRoot 'BUILD-NOTES.md')
        & $Python (Join-Path $PSScriptRoot 'platform-notices.py') (Join-Path $packageRoot 'licenses') --target windows
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        $runtimeNotices = Join-Path $binaryDirectory 'runtime-licenses'
        if (Test-Path -LiteralPath $runtimeNotices -PathType Container) {
            foreach ($notice in Get-ChildItem -LiteralPath $runtimeNotices -Force) {
                Copy-Item -LiteralPath $notice.FullName -Destination (Join-Path $packageRoot 'licenses') -Recurse -Force
            }
        }
        Add-PackageDependencies $packageRoot
        @'
import hashlib
import json
import os
from pathlib import Path
import sys

root = Path(sys.argv[1])
receipt_path = root / 'WINDOWS-RUNTIME.json'
receipt = json.loads(receipt_path.read_text(encoding='utf-8-sig'))
files = []
for path in sorted(root.rglob('*')):
    if path == receipt_path or not path.is_file():
        continue
    if path.is_symlink():
        raise SystemExit('Linked runtime files cannot be packaged')
    with path.open('rb') as stream:
        checksum = hashlib.file_digest(stream, 'sha256').hexdigest()
    files.append({'path': path.relative_to(root).as_posix(), 'bytes': path.stat().st_size, 'sha256': checksum})
receipt.update(files=files, packageComplete=True)
temporary = receipt_path.with_suffix('.json.tmp')
temporary.write_text(json.dumps(receipt, indent=2) + '\n', encoding='utf-8')
os.replace(temporary, receipt_path)
'@ | & $Python - $packageRoot
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        @'
import os
from pathlib import Path
import sys
import zipfile

stage, destination = map(Path, sys.argv[1:])
archive_path = stage / destination.name
with zipfile.ZipFile(archive_path, 'w', zipfile.ZIP_DEFLATED) as archive:
    for path in sorted((stage / 'Polymath').rglob('*')):
        if path.is_file():
            archive.write(path, path.relative_to(stage).as_posix())
with zipfile.ZipFile(archive_path) as archive:
    if archive.testzip() is not None:
        raise SystemExit('Windows archive checksum validation failed')
    for name in ('Polymath.exe', 'BUILD-NOTES.md', 'DLL-IMPORTS.txt', 'WINDOWS-RUNTIME.json',
                 'PolymathWindowsSpeech.exe',
                 'PolymathWindowsDictation.exe', 'PolymathWindowsSandbox.exe', 'PolymathWindowsAI.exe', 'PolymathWindowsActions.exe',
                 'models/text-detection.onnx', 'models/text-recognition.onnx',
                 'speech/whisper-cli.exe', 'speech/models/ggml-small-q5_1.bin',
                 'latex/tectonic.exe', 'latex/resources.zip'):
        if archive.getinfo(f'Polymath/{name}').file_size == 0:
            raise SystemExit(f'Empty Windows archive entry: {name}')
    if not any(name.startswith('Polymath/licenses/') for name in archive.namelist()):
        raise SystemExit('Windows archive is missing licenses')
os.replace(archive_path, destination)
'@ | & $Python - $stage $zip
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        Write-Output "Package: $zip"
        Write-Output "SHA256: $((Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash)"
    } finally {
        Remove-Item -LiteralPath $stage -Recurse -Force
    }
}

if ($env:OS -ne 'Windows_NT' -or -not [Environment]::Is64BitProcess) {
    throw 'Run this script from 64-bit PowerShell on Windows.'
}
if ($Package -and ($CheckOnly -or $Configuration -ne 'Release')) {
    throw '-Package requires a Release build without -CheckOnly.'
}

$originalEnvironment = [Environment]::GetEnvironmentVariables('Process')
Push-Location -LiteralPath $root
try {
    Import-MsvcEnvironment
    if (-not (Get-Command cargo.exe -CommandType Application -ErrorAction SilentlyContinue)) {
        throw 'Cargo was not found. Install Rust through rustup and open a new PowerShell session.'
    }
    if ($Package) {
        $python = (Get-Command python.exe -CommandType Application | Select-Object -First 1).Source
        & $python -c 'import tomllib'
        if ($LASTEXITCODE -ne 0) { throw 'Packaging requires Python 3.11 or newer on PATH.' }
    }
    if (-not $env:AWS_LC_SYS_PREBUILT_NASM -and
        -not (Get-Command nasm.exe -CommandType Application -ErrorAction SilentlyContinue)) {
        # Use the bundled Windows x64 assembly objects when NASM is absent.
        $env:AWS_LC_SYS_PREBUILT_NASM = '1'
    }
    $env:CARGO_BUILD_JOBS = '1'
    if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = Join-Path $root 'target\windows-native' }
    if (-not [IO.Path]::IsPathRooted($env:CARGO_TARGET_DIR)) {
        $env:CARGO_TARGET_DIR = [IO.Path]::GetFullPath((Join-Path $root $env:CARGO_TARGET_DIR))
    }
    if ($Configuration -eq 'Release') {
        $defaults = @{
            CARGO_INCREMENTAL = '0'
            CARGO_PROFILE_RELEASE_LTO = 'false'
            CARGO_PROFILE_RELEASE_CODEGEN_UNITS = '16'
            CARGO_PROFILE_RELEASE_OPT_LEVEL = '2'
            CARGO_PROFILE_RELEASE_DEBUG = '0'
        }
        foreach ($name in $defaults.Keys) {
            if (-not [Environment]::GetEnvironmentVariable($name, 'Process')) {
                [Environment]::SetEnvironmentVariable($name, $defaults[$name], 'Process')
            }
        }
    }
    [string[]] $cargoArgs = if ($CheckOnly) { 'check' } else { 'build' }
    $cargoArgs += @('--locked', '--bin', 'polymath', '--target', $target)
    if ($Configuration -eq 'Release') { $cargoArgs += '--release' }
    # Windows PowerShell 5.1 emits error records for redirected native stderr,
    # including ordinary Cargo warnings and progress. Use Cargo's exit status.
    $previousErrorAction = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        & cargo.exe @cargoArgs 2>&1 | ForEach-Object { $_.ToString() }
        $cargoExitCode = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $previousErrorAction
    }
    if ($cargoExitCode -ne 0) { exit $cargoExitCode }
    if (-not $CheckOnly) {
        $exe = Join-Path $env:CARGO_TARGET_DIR "$target\$($Configuration.ToLowerInvariant())\polymath.exe"
        if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "Cargo output missing: $exe" }
        Write-Output "Executable: $exe"
        if ($Package) {
            & (Join-Path $PSScriptRoot 'windows-stage-runtime.ps1') -BinaryDirectory (Split-Path -Parent $exe) -AllowUnavailableAI:$AllowUnavailableAI
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            Write-WindowsPackage $exe $python
        }
    }
} finally {
    Pop-Location
    foreach ($name in [Environment]::GetEnvironmentVariables('Process').Keys) {
        if (-not $originalEnvironment.Contains($name)) {
            [Environment]::SetEnvironmentVariable($name, $null, 'Process')
        }
    }
    foreach ($name in $originalEnvironment.Keys) {
        [Environment]::SetEnvironmentVariable($name, $originalEnvironment[$name], 'Process')
    }
}
