[CmdletBinding()]
param(
    [switch]$Offline, [switch]$Installer, [string]$Iscc,
    [ValidatePattern('^[0-9a-fA-F]{40}$')][string]$SignThumbprint,
    [string]$SignTool, [string]$TimestampUrl
)
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath $PSScriptRoot
$priorFlags = $env:CARGO_ENCODED_RUSTFLAGS
try {
    $version = python -B -c "import sys; sys.path.insert(0,'tools'); from package import VERSION; print(VERSION)"
    if ($LASTEXITCODE -or $version -notmatch '^1\.0\.\d+$') { throw 'Expected a Pulse 1.0.x version' }
    $signOptions = @()
    if ($SignThumbprint -or $SignTool -or $TimestampUrl) {
        if (!$Installer -or !$SignThumbprint -or !$TimestampUrl -or $Offline) {
            throw 'Signing requires -Installer, -SignThumbprint and -TimestampUrl without -Offline.'
        }
        if ($TimestampUrl -notmatch '^https?://[a-zA-Z0-9.-]+(:[0-9]+)?(/[a-zA-Z0-9./_-]*)?$') {
            throw 'Specify a timestamp server without credentials or query parameters.'
        }
        $cert = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
            Where-Object { $_.Thumbprint -eq $SignThumbprint -and $_.HasPrivateKey -and $_.NotAfter -gt (Get-Date) -and $_.NotBefore -le (Get-Date) }
        if (!$cert) {throw 'Signing certificate unavailable in CurrentUser\My'}
        if (!$SignTool) { $SignTool = (Get-Command signtool.exe -ErrorAction Stop).Source }
        $tool = (Get-Item -LiteralPath $SignTool).FullName
        if ($tool -match '[$"]') {throw 'Invalid signing tool path'}
        $cmd = '$q' + $tool + '$q sign /fd SHA256 /sha1 ' + $SignThumbprint + ' /tr ' + $TimestampUrl + ' /td SHA256 $f'
        $signOptions = @('/DPulseSign', ("/Spulsesign=" + $cmd))
    }
    $cargoDir = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
    # Rust uses the last matching prefix. Specific paths must follow the user root.
    $cargoDir = (Get-Item -LiteralPath $cargoDir).FullName
    $env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$env:USERPROFILE=/user","--remap-path-prefix=$cargoDir=/cargo","--remap-path-prefix=$pwd=/pulse") -join [char]31
    $opts = @('--locked','--release','--target-dir','target')
    if ($Offline) { $opts += '--offline' }
    $hostInfo = rustc -vV
    if (-not ($hostInfo -match '^host: x86_64-pc-windows-')) {throw 'Use a Windows x64 Rust toolchain'}
    python -B -m unittest discover -s tools
    if ($LASTEXITCODE) {throw 'Audit tests failed'}
    python -B tools/check_links.py
    if ($LASTEXITCODE) {throw "Source or documentation audit failed"}
    cargo test @opts
    if ($LASTEXITCODE) {throw 'Rust tests failed'}
    cargo build @opts
    if ($LASTEXITCODE) {throw 'Build failed'}
    $file = 'target\release\pulse.exe'
    $archive = "dist\1.0\Pulse-$version-win64.zip"
    New-Item -ItemType Directory -Force -Path dist\1.0 | Out-Null
    Copy-Item -LiteralPath $file -Destination dist\1.0\Pulse.exe -Force
    $file = 'dist\1.0\Pulse.exe'
    python -B tools/icon.py $file
    if ($LASTEXITCODE) {throw 'Icon embedding failed'}
    if ((Get-Item $file).VersionInfo.ProductVersion -ne "$version") {throw "Client version metadata mismatch"}
    python -B tools/package.py --documents
    if ($LASTEXITCODE) {throw 'Documentation staging failed'}
    $packageOptions = @()
    if ($Installer) {
        if (!$Iscc) { $Iscc = if (Test-Path target/inno/ISCC.exe) { "$pwd\target\inno\ISCC.exe" } else { (Get-Command ISCC.exe -ErrorAction Stop).Source } }
        & $Iscc "/DPulseVersion=$version" /Qp @signOptions tools/pulse.iss
        if ($LASTEXITCODE) {throw 'Installer compilation failed'}
        if ($SignThumbprint) {
            foreach ($binary in $file, "dist\1.0\Pulse-$version-Setup.exe") {
                $auth = Get-AuthenticodeSignature -LiteralPath $binary
                if ($auth.Status -ne 'Valid' -or $auth.SignerCertificate.Thumbprint -ne $SignThumbprint -or !$auth.TimeStamperCertificate) {
                    throw 'Missing or invalid code signature or timestamp'
                }
            }
        }
        $packageOptions += '--installer'
    }
    python -B tools/package.py @packageOptions
    if ($LASTEXITCODE) {throw "Source or OpenWrt package failed"}
    if ($Installer) {
        $oldTestPath = $env:PULSE_TEST_MANIFEST
        try {
            $env:PULSE_TEST_MANIFEST = (Resolve-Path dist/1.0/Pulse-update.json).Path
            $result = cargo test @opts update::tests::built_installer -- --exact --ignored
            $result
            if ($LASTEXITCODE -or !($result -match '^test result: ok\. 1 passed;')) {
                throw 'Expected exactly one successful installer test'
            }
        } finally { $env:PULSE_TEST_MANIFEST = $oldTestPath }
    }
    $bundleFiles = @("Pulse.exe", "README.md", "README.ru.md", "CODE_OF_CONDUCT.md", "ROADMAP.md", "LICENSE", "THIRD_PARTY.md",
                     "ARCHITECTURE.md", "CHANGELOG.md", "CHECKS.md", "CONTRIBUTING.md",
                     "OPENWRT.md", "SECURITY.md", "TELEMETRY.md") | ForEach-Object { Join-Path "dist/1.0" $_ }
    Compress-Archive -LiteralPath $bundleFiles -DestinationPath $archive -Force
    python -B tools/audit.py --zip $archive --exe $file
    if ($LASTEXITCODE) {throw 'Package audit failed'}
    $outputs = @($archive, "dist\1.0\Pulse-$version-source.zip", "dist\1.0\Pulse-$version-OpenWrt.zip")
    if ($Installer) { $outputs += @("dist\1.0\Pulse-$version-Setup.exe", "dist\1.0\Pulse-update.json") }
    $sums = foreach ($path in $outputs) {
        (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash.ToLowerInvariant() + '  ' + (Split-Path $path -Leaf)
    }
    Set-Content -LiteralPath 'dist\1.0\SHA256SUMS.txt' -Value (($sums -join [char]10) + [char]10) -NoNewline -Encoding ascii
    $sums
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $priorFlags
    Pop-Location
}
