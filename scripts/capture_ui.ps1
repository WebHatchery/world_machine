<#
.SYNOPSIS
    Headless screenshot harness for The World Machine.

.DESCRIPTION
    Builds the debug executable and drives it through the env-var capture hook
    (THE_WORLD_MACHINE_CAPTURE_*) provided by macroquad_toolkit::capture.

.EXAMPLE
    ./scripts/capture_ui.ps1
    ./scripts/capture_ui.ps1 -Frames 60 -SkipBuild
#>
param(
    [string[]]$Scenes = @(
        "opening",
        "settings",
        "before_first_repair",
        "after_first_repair",
        "after_first_activation",
        "village_consequence",
        "waterworks_arrival",
        "after_waterworks_activation"
    ),
    [int]$Frames = 150,
    [string]$OutputDir = "docs\verification",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$gameDir = Split-Path -Parent $PSScriptRoot
$shared = Join-Path (Split-Path -Parent $gameDir) "macroquad-toolkit\scripts\capture_ui.ps1"

& $shared -GameDir $gameDir -Prefix "THE_WORLD_MACHINE" -Scenes $Scenes -Frames $Frames -OutputDir $OutputDir -SkipBuild:$SkipBuild
