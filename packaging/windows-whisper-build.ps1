[CmdletBinding()]
param(
    [switch] $CheckOnly,
    [ValidateSet('Baseline', 'Avx2', 'Both')]
    [string] $CpuVariant = 'Both'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false

if ($env:OS -ne 'Windows_NT' -or -not [Environment]::Is64BitProcess) {
    throw 'Run this script from 64-bit PowerShell on Windows.'
}

$root = Split-Path -Parent $PSScriptRoot
$source = Join-Path (Split-Path -Parent $root) 'speech-engine'
$runtime = Join-Path $root '.toolchains\windows-speech'
$manifest = Get-Content -LiteralPath (Join-Path $root 'upstream\manifest.json') -Raw | ConvertFrom-Json
$pin = $manifest.repositories | Where-Object { $_.path -eq 'speech-engine' }
if (-not (Test-Path -LiteralPath (Join-Path $source 'CMakeLists.txt') -PathType Leaf)) {
    throw 'Speech source missing. Run python packaging/bootstrap-upstreams.py --repo speech-engine.'
}
$revision = & git.exe -C $source rev-parse HEAD
if ($LASTEXITCODE -ne 0 -or $revision -ne $pin.revision) {
    throw "Speech source must be at the pinned revision $($pin.revision)."
}
& git.exe -C $source diff --quiet HEAD --
if ($LASTEXITCODE -ne 0) {
    throw 'The pinned speech source has tracked changes. Use the reconstructed speech-engine checkout.'
}

$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (-not (Test-Path -LiteralPath $vswhere -PathType Leaf)) {
    throw 'Install the Visual Studio Build Tools with Desktop development with C++.'
}
$vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -format json |
    Out-String | ConvertFrom-Json
if ($LASTEXITCODE -ne 0 -or -not $vs) {
    throw 'Install the Visual Studio x64/x86 C++ tools, CMake tools, and a Windows SDK.'
}
$cmake = Join-Path $vs.installationPath 'Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin\cmake.exe'
if (-not (Test-Path -LiteralPath $cmake -PathType Leaf)) {
    $detected = Get-Command cmake.exe -CommandType Application -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if (-not $detected) { throw 'Install CMake tools for Windows or add cmake.exe to PATH.' }
    $cmake = $detected.Source
}
$major = ([Version] $vs.installationVersion).Major
$generator = & $cmake --help | ForEach-Object {
    if ($_ -match "^\s*\*?\s*(Visual Studio $major \d{4})\s+=") { $Matches[1] }
}
if ($LASTEXITCODE -ne 0 -or -not $generator) {
    throw "This CMake installation lacks a generator for Visual Studio $major."
}
$toolsetFile = Join-Path $vs.installationPath 'VC\Auxiliary\Build\Microsoft.VCToolsVersion.default.txt'
$toolset = (Get-Content -LiteralPath $toolsetFile -Raw).Trim()
$dumpbin = Join-Path $vs.installationPath "VC\Tools\MSVC\$toolset\bin\Hostx64\x64\dumpbin.exe"
if (-not (Test-Path -LiteralPath $dumpbin -PathType Leaf)) {
    throw "Could not locate the x64 MSVC import inspector at $dumpbin."
}

Write-Output "Pinned Whisper source: $revision"
Write-Output "CMake: $cmake ($generator, x64)"
Write-Output "Whisper CPU variant: $CpuVariant"
if ($CheckOnly) { return }

$generatorArgs = @('-G', $generator, '-A', 'x64', "-DCMAKE_GENERATOR_INSTANCE=$($vs.installationPath)")
$configuration = @(
    '-DCMAKE_POLICY_DEFAULT_CMP0091=NEW', '-DCMAKE_MSVC_RUNTIME_LIBRARY=MultiThreaded',
    '-DBUILD_SHARED_LIBS=OFF', '-DWHISPER_BUILD_TESTS=OFF', '-DWHISPER_BUILD_EXAMPLES=ON',
    '-DWHISPER_BUILD_SERVER=OFF', '-DWHISPER_CURL=OFF', '-DWHISPER_SDL2=OFF',
    '-DWHISPER_COMMON_FFMPEG=OFF', '-DGGML_BACKEND_DL=OFF', '-DGGML_CCACHE=OFF',
    '-DGGML_NATIVE=OFF', '-DGGML_AVX512=OFF', '-DGGML_AVX_VNNI=OFF',
    '-DGGML_BMI2=OFF', '-DGGML_OPENMP=OFF',
    '-DGGML_BLAS=OFF', '-DGGML_ACCELERATE=OFF', '-DGGML_METAL=OFF',
    '-DGGML_CUDA=OFF', '-DGGML_HIP=OFF', '-DGGML_VULKAN=OFF',
    '-DGGML_OPENCL=OFF', '-DGGML_SYCL=OFF'
)

function Get-SystemImports([string] $Binary) {
    $headers = & $dumpbin /nologo /headers $Binary
    if ($LASTEXITCODE -ne 0 -or -not ($headers -match '^\s*8664 machine\s+\(x64\)')) {
        throw "The build did not produce a verified x64 executable: $Binary"
    }
    $imports = & $dumpbin /nologo /dependents $Binary
    if ($LASTEXITCODE -ne 0) { throw "Could not inspect DLL imports: $Binary" }
    $dlls = @($imports | ForEach-Object {
        if ($_ -match '^\s*([a-z0-9_.-]+\.dll)\s*$') { $Matches[1] }
    } | Sort-Object -Unique)
    if ($dlls.Count -eq 0) { throw "No Windows DLL imports were found: $Binary" }
    foreach ($dll in $dlls) {
        if ($dll -match '^(msvcp|msvcr|vcruntime|concrt|vcomp|vcamp)\d' -or
            ($dll -notmatch '^(api|ext)-ms-win-' -and
             -not (Test-Path -LiteralPath (Join-Path ([Environment]::SystemDirectory) $dll) -PathType Leaf))) {
            throw "The static build unexpectedly depends on $dll in $Binary."
        }
    }
    return $dlls
}

function Build-CpuProbe([string] $Destination) {
    $probeSource = Join-Path $PSScriptRoot 'windows-whisper-cpu'
    $probeBuild = Join-Path $runtime 'build-cpu-probe-msvc-x64'
    & $cmake -S $probeSource -B $probeBuild @generatorArgs | Out-Host
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & $cmake --build $probeBuild --config Release --target whisper-cpu-probe --parallel 1 | Out-Host
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $builtProbe = Join-Path $probeBuild 'Release\whisper-cpu-probe.exe'
    $probeImports = @(Get-SystemImports $builtProbe)
    Copy-Item -LiteralPath $builtProbe -Destination $Destination -Force
    return [ordered] @{
        executable = 'whisper-cpu-probe.exe'
        bytes = (Get-Item -LiteralPath $Destination).Length
        sha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $Destination).Hash.ToLowerInvariant()
        dllImports = $probeImports
        requirements = @(
            'SSE3', 'SSSE3', 'SSE4.1', 'SSE4.2', 'AVX', 'AVX2', 'FMA3', 'F16C',
            'BMI1', 'BMI2', 'POPCNT', 'LZCNT', 'MOVBE', 'XSAVE', 'OSXSAVE', 'XCR0 XMM/YMM'
        )
    }
}

$variants = if ($CpuVariant -eq 'Both') { @('Baseline', 'Avx2') } else { @($CpuVariant) }
$bin = Join-Path $runtime 'bin'
$licenses = Join-Path $runtime 'licenses'
[void] [IO.Directory]::CreateDirectory($bin)
[void] [IO.Directory]::CreateDirectory($licenses)
$previousParallelism = $env:CMAKE_BUILD_PARALLEL_LEVEL
try {
    $env:CMAKE_BUILD_PARALLEL_LEVEL = '1'
    foreach ($variant in $variants) {
        $optimized = $variant -eq 'Avx2'
        $suffix = if ($optimized) { '-avx2' } else { '' }
        $simd = if ($optimized) { 'ON' } else { 'OFF' }
        $build = Join-Path $runtime "build-msvc-x64$suffix"
        $name = "whisper-cli$suffix.exe"
        $exe = Join-Path $bin $name
        $variantArgs = @("-DGGML_AVX=$simd", "-DGGML_AVX2=$simd", "-DGGML_SSE42=$simd")
        & $cmake -S $source -B $build @generatorArgs @configuration @variantArgs
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        & $cmake --build $build --config Release --target whisper-cli --parallel 1
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        $built = Join-Path $build 'bin\Release\whisper-cli.exe'
        $dlls = @(Get-SystemImports $built)
        $probe = if ($optimized) { Build-CpuProbe (Join-Path $bin 'whisper-cpu-probe.exe') } else { $null }
        Copy-Item -LiteralPath $built -Destination $exe -Force
        Copy-Item -LiteralPath (Join-Path $source 'LICENSE') -Destination (Join-Path $licenses 'whisper.cpp-MIT.txt') -Force
        $importsFilename = if ($optimized) { 'DLL-IMPORTS-avx2.txt' } else { 'DLL-IMPORTS.txt' }
        [IO.File]::WriteAllLines((Join-Path $bin $importsFilename), [string[]] $dlls)
        $sha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $exe).Hash.ToLowerInvariant()
        $receipt = [ordered] @{
            sourceURL = $pin.url
            sourceRevision = $revision
            target = 'x86_64-pc-windows-msvc'
            cpuVariant = $variant
            executable = $name
            bytes = (Get-Item -LiteralPath $exe).Length
            sha256 = $sha256
            dllImports = $dlls
        }
        if ($optimized) { $receipt['cpuProbe'] = $probe }
        [IO.File]::WriteAllText((Join-Path $bin "build-manifest$suffix.json"), ($receipt | ConvertTo-Json -Depth 5))
        Write-Output "Whisper executable: $exe"
        Write-Output "SHA-256: $sha256"
    }
} finally {
    $env:CMAKE_BUILD_PARALLEL_LEVEL = $previousParallelism
}
