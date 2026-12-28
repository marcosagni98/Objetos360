$ErrorActionPreference = "Stop"

Write-Host "==> Checking formatting"
cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "==> Running clippy"
cargo clippy --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "==> Running tests"
cargo test --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "==> Building documentation"
$prevRustdocFlags = $env:RUSTDOCFLAGS
$env:RUSTDOCFLAGS = "-D warnings"
try {
    cargo doc --no-deps
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    $env:RUSTDOCFLAGS = $prevRustdocFlags
}

Write-Host "==> All checks passed"
