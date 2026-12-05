[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)] [string] $BinaryDirectory,
    [switch] $CoreOnly,
    [switch] $AllowUnavailableAI
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$destination = [IO.Path]::GetFullPath($BinaryDirectory)
$destinationPrefix = $destination.TrimEnd([IO.Path]::DirectorySeparatorChar, [IO.Path]::AltDirectorySeparatorChar) + [IO.Path]::DirectorySeparatorChar
if (-not (Test-Path -LiteralPath (Join-Path $destination 'polymath.exe') -PathType Leaf)) {
    throw 'BinaryDirectory must contain the newly built polymath.exe.'
}
$python = (Get-Command python.exe -CommandType Application | Select-Object -First 1).Source
$unavailableComponents = @('neural-voices', 'audiobook')

function Invoke-Checked([string] $Program, [string[]] $Arguments) {
    $previous = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        & $Program @Arguments 2>&1 | ForEach-Object { $_.ToString() }
        $nativeCode = $LASTEXITCODE
    } finally { $ErrorActionPreference = $previous }
    if ($nativeCode -ne 0) { throw "$Program failed with exit code $nativeCode." }
}

function Copy-Tree([string] $Source, [string] $Target) {
    [void][IO.Directory]::CreateDirectory($Target)
    foreach ($item in Get-ChildItem -LiteralPath $Source -Force) {
        Copy-Item -LiteralPath $item.FullName -Destination $Target -Recurse -Force
    }
}

$helpers = @('speech', 'dictation', 'sandbox', 'ai', 'actions')
foreach ($helper in $helpers) {
    $script = Join-Path $PSScriptRoot "windows-$helper-build.ps1"
    if (-not (Test-Path -LiteralPath $script -PathType Leaf)) {
        if ($CoreOnly) { continue }
        throw "Missing Windows helper build script: $script"
    }
    & $script -OutputDirectory $destination
    if ($LASTEXITCODE -ne 0) { throw "Windows $helper helper build failed." }
}

$notices = Join-Path $destination 'runtime-licenses'
[void][IO.Directory]::CreateDirectory($notices)
$ocr = Join-Path $root '.toolchains\windows-ocr\models'
if (Test-Path -LiteralPath (Join-Path $ocr 'text-detection.onnx') -PathType Leaf) {
    Invoke-Checked $python @((Join-Path $PSScriptRoot 'windows-ocr-assets.py'), '--verify-only')
    $models = Join-Path $destination 'models'
    [void][IO.Directory]::CreateDirectory($models)
    foreach ($name in @('text-detection.onnx', 'text-recognition.onnx')) {
        Copy-Item -LiteralPath (Join-Path $ocr $name) -Destination $models -Force
    }
    $ocrNotices = Join-Path $notices 'ocrs'
    [void][IO.Directory]::CreateDirectory($ocrNotices)
    foreach ($name in @('CC-BY-SA-4.0.txt', 'ATTRIBUTION.txt')) {
        Copy-Item -LiteralPath (Join-Path $ocr $name) -Destination $ocrNotices -Force
    }
} elseif (-not $CoreOnly) {
    throw 'Provision OCR first: python packaging/windows-ocr-assets.py'
}

$speech = Join-Path $root '.toolchains\windows-speech'
if (Test-Path -LiteralPath (Join-Path $speech 'bin\whisper-cli.exe') -PathType Leaf) {
    Invoke-Checked $python @((Join-Path $PSScriptRoot 'windows-dictation-assets.py'), '--verify-only')
    $speechTarget = Join-Path $destination 'speech'
    Copy-Tree (Join-Path $speech 'bin') $speechTarget
    Copy-Tree (Join-Path $speech 'models') (Join-Path $speechTarget 'models')
    Copy-Tree (Join-Path $speech 'licenses') (Join-Path $notices 'whisper')
} elseif (-not $CoreOnly) {
    throw 'Build the pinned Whisper runtime first: packaging/windows-whisper-build.ps1'
}

$latex = Join-Path $root '.toolchains\windows-latex'
if (Test-Path -LiteralPath (Join-Path $latex 'manifest.json') -PathType Leaf) {
    Invoke-Checked $python @((Join-Path $PSScriptRoot 'windows-latex-runtime.py'), 'verify')
    $latexTarget = Join-Path $destination 'latex'
    [void][IO.Directory]::CreateDirectory($latexTarget)
    foreach ($name in @('tectonic.exe', 'resources.zip', 'manifest.json', 'validation.json')) {
        Copy-Item -LiteralPath (Join-Path $latex $name) -Destination $latexTarget -Force
    }
    Copy-Tree (Join-Path $latex 'licenses') (Join-Path $notices 'tectonic')
} elseif (-not $CoreOnly) {
    throw 'Provision LaTeX first: python packaging/windows-latex-runtime.py prepare'
}

$ai = Join-Path $root '.toolchains\windows-ai'
if (Test-Path -LiteralPath (Join-Path $ai 'manifest.json') -PathType Leaf) {
    Invoke-Checked $python @((Join-Path $PSScriptRoot 'windows-ai-assets.py'), '--verify-only')
    foreach ($name in @('bin', 'models')) {
        Copy-Tree (Join-Path $ai $name) (Join-Path (Join-Path $destination 'ai') $name)
    }
    Copy-Tree (Join-Path $ai 'licenses') (Join-Path $notices 'local-ai')
} elseif (-not $CoreOnly -and -not $AllowUnavailableAI) {
    throw 'Provision local AI first: python packaging/windows-ai-assets.py'
} else {
    $unavailableComponents += 'local-ai'
}

$runtimeFiles = @()
foreach ($name in @('polymath.exe', 'PolymathWindowsSpeech.exe', 'PolymathWindowsDictation.exe', 'PolymathWindowsSandbox.exe', 'PolymathWindowsAI.exe', 'PolymathWindowsActions.exe', 'models', 'speech', 'latex', 'ai', 'runtime-licenses')) {
    $path = Join-Path $destination $name
    if (Test-Path -LiteralPath $path -PathType Leaf) { $runtimeFiles += Get-Item -LiteralPath $path }
    elseif (Test-Path -LiteralPath $path -PathType Container) { $runtimeFiles += Get-ChildItem -LiteralPath $path -Recurse -File }
}
$inventory = foreach ($file in $runtimeFiles) {
    [ordered]@{ path = $file.FullName.Substring($destinationPrefix.Length).Replace('\', '/'); bytes = $file.Length; sha256 = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant() }
}
$receipt = [ordered]@{ schema = 1; coreOnly = [bool]$CoreOnly; unavailableComponents = @($unavailableComponents); files = @($inventory) }
$receipt | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $destination 'WINDOWS-RUNTIME.json') -Encoding UTF8
Write-Output "Staged verified Windows runtimes in $destination"
