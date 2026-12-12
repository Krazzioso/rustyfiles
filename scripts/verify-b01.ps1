# Run in a clean checkout in a disposable Windows x64 VM with MSVC Rust.
# Only reviewed tests run. No application, installer or live shell operation.
#requires -Version 7.4
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
if (-not $IsWindows) { throw 'B01 requires Windows' }

$development = '6a651b90f1187b660f433f1b483a3bb721ac860e'
$testFile = 'crates/rf-win/tests/transfer_collisions.rs'
$case = 'replace_twice_keeps_both_incoming_files'
$root = (Resolve-Path "$PSScriptRoot/..").Path
$lab = Join-Path ([IO.Path]::GetTempPath()) ("b01-" + [guid]::NewGuid().ToString('N'))
$baseline = Join-Path $lab 'development'
$env:RUSTYFILES_MULTI_INSTANCE = '1'
$env:CARGO_TERM_COLOR = 'never'
$env:CARGO_INCREMENTAL = '0'

function Invoke-B01Tests {
    param([string[]]$Arguments, [int]$Count, [switch]$ExpectLoss)
    Write-Host "cargo test --locked $Arguments"
    # Capture the expected red run. Every exit code is checked in this scope.
    $PSNativeCommandUseErrorActionPreference = $false
    cargo test --locked @Arguments 2>&1 | Tee-Object -Variable output | Out-Host
    $code = $LASTEXITCODE
    $log = $output -join [Environment]::NewLine
    if ($ExpectLoss) {
        if ($code -ne 101 -or
            $log -notmatch "(?m)^test $case \.\.\. FAILED\r?$" -or
            $log -notmatch '(?m)^test result: FAILED\. 0 passed; 1 failed; 0 ignored; 0 measured;' -or
            -not $log.Contains('D01 inventory: both sources gone, only RIGHT arrived after Ok(true)')) {
            throw "Expected the specific D01 inventory assertion on development, exit $code"
        }
        Write-Host 'Observed the expected loss of the first payload on development.'
    } elseif ($code -ne 0 -or $log -notmatch "(?m)^test result: ok\. $Count passed; 0 failed; 0 ignored; 0 measured;") {
        throw "Required $Count passing tests, exit $code"
    }
}

function Set-B01Lane([string]$Name) {
    $dir = Join-Path $lab $Name
    $env:TEMP = $env:TMP = Join-Path $dir 'tmp'
    $env:RUSTYFILES_CONFIG_DIR = Join-Path $dir 'settings'
    $env:CARGO_TARGET_DIR = Join-Path $dir 'target'
    New-Item -ItemType Directory -Path $env:TEMP,$env:RUSTYFILES_CONFIG_DIR | Out-Null
    git log -1 --format="%H %ct"
    if (git status --porcelain) { throw "Dirty $Name worktree" }
    git diff --exit-code $development -- Cargo.lock crates/rf-mac/Cargo.lock
    Get-FileHash -Algorithm SHA256 -Path Cargo.lock,crates/rf-mac/Cargo.lock | Format-List
    cargo test --locked -p rf-win --lib --no-run
}

Push-Location $root
try {
    [Environment]::OSVersion.VersionString
    rustc -vV
    cargo --locked -V
    if ((rustc -vV) -notcontains 'host: x86_64-pc-windows-msvc') { throw 'Unexpected host' }
    $fixed = git rev-parse HEAD
    if ($env:GITHUB_SHA -and $fixed -ne $env:GITHUB_SHA) { throw 'Wrong checkout' }
    git merge-base --is-ancestor $development $fixed
    $blob = git rev-parse "HEAD:$testFile"
    Write-Host "Regression blob $blob"
    $single = @('-p','rf-win','--test','transfer_collisions',$case,'--','--exact')
    New-Item -ItemType Directory -Path $lab | Out-Null
    git worktree add --detach $baseline $development
    Push-Location $baseline
    try {
        if ((git rev-parse HEAD) -ne $development) { throw 'Wrong development revision' }
        Set-B01Lane 'base'
        git restore --source=$fixed --worktree -- $testFile
        if ((git hash-object $testFile) -ne $blob) { throw 'Baseline test differs' }
        git diff --exit-code HEAD
        cargo test --locked -p rf-win --test transfer_collisions --no-run
        Invoke-B01Tests -Arguments $single -ExpectLoss
        git diff --exit-code HEAD
        $changes = @(git status --porcelain --untracked-files=all)
        if ($changes.Count -ne 1 -or $changes[0] -ne "?? $testFile") { throw 'Unexpected baseline changes' }
    } finally {
        Pop-Location
    }

    Set-B01Lane 'fixed'
    if ((git hash-object $testFile) -ne $blob) { throw 'Modified test differs' }
    cargo test --locked -p rf-win --test transfer_collisions --no-run
    Invoke-B01Tests -Arguments $single -Count 1
    Invoke-B01Tests -Arguments @('-p','rf-win','--test','transfer_collisions','--','--test-threads=1') -Count 12
    Invoke-B01Tests -Arguments @('-p','rf-win','--lib','fastcopy::','--','--test-threads=1') -Count 34
    Invoke-B01Tests -Arguments @('-p','rf-core','--lib','shelf::tests::unique_ordered','--','--exact') -Count 1
    cargo check --locked -p rf-app --lib
    git diff --exit-code $development -- Cargo.lock crates/rf-mac/Cargo.lock
    if (git status --porcelain) { throw 'Unexpected corrected-tree changes' }
    Write-Host "Verified $development against $fixed"
} finally {
    Pop-Location
}
