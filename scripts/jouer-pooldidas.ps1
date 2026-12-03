# Pooldidas : lance le jeu avec le menu F4 actif (LEONIDA_GAME_ACTIONS=1).
# Demande une fois le dossier du jeu (celui qui contient game_scarlett_master.exe) et le retient.
# Les autres options de scripts\play-d3d12.ps1 passent telles quelles (ex. : Jouer-Pooldidas.cmd -SeriesS).
#   Jouer-Pooldidas.cmd -Changer   choisir un autre dossier du jeu
param(
    [string]$Game = '',
    [switch]$Changer,
    [Parameter(ValueFromRemainingArguments = $true)]$Reste
)
$ErrorActionPreference = 'Stop'
$memo = Join-Path $env:LOCALAPPDATA 'Leonida\pooldidas-dossier-jeu.txt'
$exe = 'game_scarlett_master.exe'

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "Rust n'est pas installe. Installe-le depuis https://rustup.rs (choix par defaut)," -ForegroundColor Yellow
    Write-Host "ainsi que Visual Studio 2022 Build Tools avec 'Developpement Desktop en C++', puis relance." -ForegroundColor Yellow
    exit 1
}

if (-not $Game -and -not $Changer -and (Test-Path $memo)) { $Game = (Get-Content $memo -TotalCount 1).Trim() }
if (-not $Game -or -not (Test-Path (Join-Path $Game $exe))) {
    Add-Type -AssemblyName System.Windows.Forms
    $d = New-Object System.Windows.Forms.FolderBrowserDialog
    $d.Description = "Choisis le dossier de TON jeu GTA VI (Xbox 1.0.2.1), celui qui contient $exe"
    if ($d.ShowDialog() -ne [System.Windows.Forms.DialogResult]::OK) { Write-Host 'Aucun dossier choisi.'; exit 1 }
    $Game = $d.SelectedPath
}
if (-not (Test-Path (Join-Path $Game $exe))) {
    Write-Host "Ce dossier ne contient pas $exe : $Game" -ForegroundColor Red
    Write-Host 'Relance et choisis le bon dossier.'
    exit 1
}
New-Item -ItemType Directory -Force (Split-Path $memo) | Out-Null
Set-Content $memo $Game -Encoding utf8

Write-Host "Jeu : $Game"
Write-Host 'Le premier lancement compile et traduit les shaders : plusieurs minutes. En jeu : F4 = menu, F1 = reglages.'
# Options en plus : "-Nom" seul = interrupteur, "-Nom valeur" = valeur.
$opts = @{ Game = $Game; More = @{ LEONIDA_GAME_ACTIONS = '1' } }
$liste = @($Reste | Where-Object { $_ -ne $null })
for ($i = 0; $i -lt $liste.Count; $i++) {
    $nom = "$($liste[$i])".TrimStart('-').TrimEnd(':')
    if ($i + 1 -lt $liste.Count -and "$($liste[$i + 1])" -notmatch '^-[A-Za-z]') { $opts[$nom] = $liste[$i + 1]; $i++ }
    else { $opts[$nom] = $true }
}
& (Join-Path $PSScriptRoot 'play-d3d12.ps1') @opts
