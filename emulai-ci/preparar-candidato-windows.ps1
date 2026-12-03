param(
    [Parameter(Mandatory)]
    [string] $Repositorio,
    [Parameter(Mandatory)]
    [ValidatePattern('^[0-9a-f]{40}$')]
    [string] $CommitValidado,
    [Parameter(Mandatory)]
    [ValidatePattern('^[0-9]+\.[0-9]+\.[0-9]+(?:-(?:alpha|beta)\.[0-9]+)?$')]
    [string] $Version,
    [Parameter(Mandatory)]
    [ValidatePattern('^[A-Za-z0-9][A-Za-z0-9_-]*$')]
    [string] $Binario
)

$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path -LiteralPath $Repositorio).Path
$target = 'x86_64-pc-windows-msvc'
$worktree = Join-Path ([IO.Path]::GetTempPath()) ('emu-' + [guid]::NewGuid().ToString('N').Substring(0, 12))
$outputRoot = Join-Path $env:LOCALAPPDATA 'Emulai\preproduccion'
$output = Join-Path $outputRoot $Version
$staged = Join-Path $outputRoot ('.candidato-' + [guid]::NewGuid())

if (Test-Path -LiteralPath $output) {
    throw "Ya existe un candidato local para $Version."
}

$commit = git -C "$repo" rev-parse --verify "${CommitValidado}^{commit}"
if ($LASTEXITCODE -ne 0 -or $commit -ne $CommitValidado) {
    throw 'El repositorio local no contiene el commit indicado.'
}

git -c core.longpaths=true -C "$repo" worktree add --detach "$worktree" "$CommitValidado"
if ($LASTEXITCODE -ne 0) { throw 'No se pudo preparar el árbol de compilación.' }

try {
    $builtCommit = git -C "$worktree" rev-parse HEAD
    if ($LASTEXITCODE -ne 0 -or $builtCommit -ne $CommitValidado) {
        throw 'El árbol de compilación no corresponde al commit indicado.'
    }

    Push-Location -LiteralPath $worktree
    try {
        cargo build --locked --release --target $target --bin $Binario
        if ($LASTEXITCODE -ne 0) { throw 'Falló la compilación del candidato.' }
    } finally {
        Pop-Location
    }

    $exe = Join-Path $worktree "target\$target\release\$Binario.exe"
    if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) {
        throw 'Cargo no dejó el binario en la ruta esperada.'
    }
    New-Item -ItemType Directory -Path $staged -Force | Out-Null
    $filename = "$Binario.exe"
    $copy = Join-Path $staged $filename
    Copy-Item -LiteralPath $exe -Destination $copy
    $digest = (Get-FileHash -LiteralPath $copy -Algorithm SHA256).Hash.ToLowerInvariant()
    [ordered]@{
        version = $Version
        commit = $CommitValidado
        objetivo = $target
        archivo = $filename
        sha256 = $digest
    } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $staged 'candidato.json') -Encoding utf8

    # Directory.Move fails if a candidate with this version already exists.
    [IO.Directory]::Move($staged, $output)
    Write-Output "Candidato local: $output"
    Write-Output "SHA-256: $digest"
} finally {
    git -c core.longpaths=true -C "$repo" worktree remove --force "$worktree"
    if ($LASTEXITCODE -ne 0) {
        Write-Warning 'No se pudo retirar el árbol temporal de compilación.'
    }
    if (Test-Path -LiteralPath $staged) {
        Remove-Item -LiteralPath $staged -Recurse -Force
    }
}
