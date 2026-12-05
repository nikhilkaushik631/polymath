[CmdletBinding()]
param([string] $OutputDirectory)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

if ($env:OS -ne 'Windows_NT' -or -not [Environment]::Is64BitProcess) {
    throw 'Run this script from 64-bit PowerShell on Windows.'
}

if (-not $OutputDirectory) {
    $OutputDirectory = Join-Path (Split-Path -Parent $PSScriptRoot) '.toolchains\windows-helpers'
}
$compiler = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path -LiteralPath $compiler -PathType Leaf)) {
    throw 'The x64 .NET Framework C# compiler was not found.'
}

Add-Type -AssemblyName System.Speech
$speech = [System.Speech.Synthesis.SpeechSynthesizer].Assembly.Location
$directory = New-Item -ItemType Directory -Path $OutputDirectory -Force
$output = Join-Path $directory.FullName 'PolymathWindowsSpeech.exe'
$source = Join-Path $PSScriptRoot 'PolymathWindowsSpeech.cs'
& $compiler /nologo /target:exe /platform:x64 /optimize+ "/reference:$speech" /reference:System.Web.Extensions.dll "/out:$output" $source
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Output "Windows speech helper: $output"
