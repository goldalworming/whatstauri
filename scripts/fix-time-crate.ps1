<#
.SYNOPSIS
  Work around a `time` 0.3.48 + rustc >= 1.88 coherence regression.

.DESCRIPTION
  In this environment the resolved `time` v0.3.48 crate fails to compile under
  rustc >= 1.88 (the only toolchain the rest of the dependency tree accepts).
  Its `modifier!` macro emits

      impl From<$name> for <$name as ModifierValue>::Type { ... }

  Because `ModifierValue` is a private/sealed trait, downstream crates that have
  a blanket `impl<T: Bound> From<T> for LocalType` (cookie, tauri-utils, ...)
  can't normalize the projection `<HourBase as ModifierValue>::Type`, so the
  coherence checker conservatively reports E0119 "conflicting implementations".

  The fix is behaviour-preserving: write the CONCRETE target type in the impl
  header instead of the unnormalizable projection. `target_ty!` already expands
  to that concrete type (`bool` or the public `modifier::X`), which is always
  distinct from the source enum, so the false overlap disappears.

  This is only needed in this forward-dated sandbox; on a current stable
  toolchain `time` builds without any patch. The edit lives in the cargo
  registry cache (not the repo), so re-run this after `cargo clean`-ing the
  registry or on a fresh machine. The script is idempotent.

.NOTES
  No-op (exit 0) if the crate isn't present or is already patched.
#>

$ErrorActionPreference = 'Stop'

$registry = Join-Path $env:USERPROFILE '.cargo\registry\src'
if (-not (Test-Path $registry)) {
    Write-Host "No cargo registry cache found; nothing to patch."
    exit 0
}

$target = Get-ChildItem -Path $registry -Directory -Filter 'time-0.3.48' -Recurse -ErrorAction SilentlyContinue |
    ForEach-Object { Join-Path $_.FullName 'src\format_description\parse\format_item.rs' } |
    Where-Object { Test-Path $_ } |
    Select-Object -First 1

if (-not $target) {
    Write-Host "time-0.3.48 not found in registry cache; nothing to patch."
    exit 0
}

$old = 'impl From<$name> for <$name as ModifierValue>::Type {'
$new = 'impl From<$name> for target_ty!($name $($target_ty)?) {'

$content = Get-Content -LiteralPath $target -Raw
if ($content.Contains($new)) {
    Write-Host "Already patched: $target"
    exit 0
}
if (-not $content.Contains($old)) {
    Write-Warning "Expected impl line not found in $target — `time` may have changed. Skipping."
    exit 0
}

$content = $content.Replace($old, $new)
Set-Content -LiteralPath $target -Value $content -NoNewline -Encoding utf8
Write-Host "Patched: $target"
