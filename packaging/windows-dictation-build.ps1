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
$framework = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319'
$compiler = Join-Path $framework 'csc.exe'
$automation = Join-Path $framework 'WPF\UIAutomationClient.dll'
$automationTypes = Join-Path $framework 'WPF\UIAutomationTypes.dll'
foreach ($dependency in @($compiler, $automation, $automationTypes)) {
    if (-not (Test-Path -LiteralPath $dependency -PathType Leaf)) {
        throw "The x64 .NET Framework component was not found at $dependency"
    }
}
$directory = New-Item -ItemType Directory -Path $OutputDirectory -Force
$output = Join-Path $directory.FullName 'PolymathWindowsDictation.exe'
$source = Join-Path $PSScriptRoot 'PolymathWindowsDictation.cs'
& $compiler /nologo /target:exe /platform:x64 /optimize+ /warnaserror+ /reference:System.Web.Extensions.dll `
    "/reference:$automation" "/reference:$automationTypes" "/out:$output" $source
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Output "Windows dictation helper: $output"
