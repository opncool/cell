# Windows entry point. Uses the same version, checksum and immutable cache contract as bin/cell.
# Requires Windows x64 and Windows PowerShell 5.1 or PowerShell 7.
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 2.0
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$forwardedArguments = @($args)
$temporary = $null

# Current installer names take precedence over legacy overrides.
$binaryOverride = if ($env:CELL_BIN) { $env:CELL_BIN } else { $env:CELLS_BIN }
$versionOverride = if ($env:CELL_VERSION) { $env:CELL_VERSION } else { $env:CELLS_VERSION }
$cacheOverride = if ($env:CELL_CACHE_DIR) { $env:CELL_CACHE_DIR } else { $env:CELLS_CACHE_DIR }
$downloadBaseOverride = if ($env:CELL_DOWNLOAD_BASE_URL) { $env:CELL_DOWNLOAD_BASE_URL } else { $env:CELLS_DOWNLOAD_BASE_URL }

function Quote-NativeArgument([string] $Value) {
    # Windows CommandLineToArgvW quoting, including empty arguments and trailing backslashes.
    $quoted = [System.Text.StringBuilder]::new('"')
    $slashes = 0
    foreach ($character in $Value.ToCharArray()) {
        if ($character -eq '\') { $slashes++; continue }
        if ($character -eq '"') {
            [void] $quoted.Append(('\' * (2 * $slashes + 1)))
        } else {
            [void] $quoted.Append(('\' * $slashes))
        }
        [void] $quoted.Append($character)
        $slashes = 0
    }
    [void] $quoted.Append(('\' * (2 * $slashes)))
    [void] $quoted.Append('"')
    return $quoted.ToString()
}

function Start-Developer([string] $Binary, [string[]] $Arguments, [switch] $Capture) {
    $start = [System.Diagnostics.ProcessStartInfo]::new()
    $start.FileName = $Binary
    $start.UseShellExecute = $false
    $start.Arguments = (($Arguments | ForEach-Object { Quote-NativeArgument $_ }) -join ' ')
    $start.RedirectStandardOutput = [bool] $Capture
    $start.RedirectStandardError = [bool] $Capture
    $process = [System.Diagnostics.Process]::new()
    $process.StartInfo = $start
    $started = $false
    try {
        if (-not $process.Start()) { throw 'Could not start cell.' }
        $started = $true
        if ($Capture) {
            $stdout = $process.StandardOutput.ReadToEndAsync()
            $stderr = $process.StandardError.ReadToEndAsync()
            if (-not $process.WaitForExit(10000)) { throw 'cell identity check timed out.' }
            $text = $stdout.GetAwaiter().GetResult().Trim()
            [void] $stderr.GetAwaiter().GetResult()
            if ($process.ExitCode -ne 0) { throw 'Could not read cell identity.' }
            return $text
        }
        $process.WaitForExit()
        return $process.ExitCode
    } finally {
        if ($started -and -not $process.HasExited) {
            # Allow Ctrl-C to reach the CLI and release its session/job before forced cleanup.
            if (-not $process.WaitForExit(5000)) {
                $process.Kill()
                if (-not $process.WaitForExit(5000)) { [Console]::Error.WriteLine('cell cleanup could not be confirmed.') }
            }
        }
        $process.Dispose()
    }
}

function Confirm-Identity([string] $Binary) {
    if (-not (Test-Path -LiteralPath $Binary -PathType Leaf)) { throw 'cell executable is missing.' }
    $identity = Start-Developer $Binary @('--version') -Capture
    if ($identity -cne "cell $($version.Substring(1))") {
        throw 'cell program identity or version does not match VERSION.'
    }
}

function Get-Download([string] $Url, [string] $Destination) {
    for ($attempt = 0; $attempt -lt 3; $attempt++) {
        try {
            Invoke-WebRequest -UseBasicParsing -Uri $Url -OutFile $Destination -TimeoutSec 60 | Out-Null
            return
        } catch {
            if ($attempt -eq 2) { throw 'cell download failed after three attempts.' }
            Start-Sleep -Seconds 1
        }
    }
}

try {
    $repository = Split-Path -Parent $PSScriptRoot
    $repositoryVersion = (Get-Content -Raw -LiteralPath (Join-Path $repository 'VERSION')).Trim()
    $version = if ($versionOverride) { $versionOverride } else { $repositoryVersion }
    if ($version -cnotmatch '^v[0-9]+\.[0-9]+\.[0-9]+([+-][0-9A-Za-z.-]+)?$') {
        throw 'Invalid cell release version.'
    }
    if ($binaryOverride) {
        $binary = (Get-Item -LiteralPath $binaryOverride).FullName
    } else {
        $architecture = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
        if ($env:OS -ne 'Windows_NT' -or $architecture -ne 'AMD64') {
            throw 'This entry point requires Windows x64. Use the documented entry point for your platform.'
        }
        $asset = "cell-$version-windows-x86_64.zip"
        $base = if ($downloadBaseOverride) { $downloadBaseOverride.TrimEnd('/') } else {
            "https://github.com/opncool/cell/releases/download/$version"
        }
        $cache = if ($cacheOverride) { $cacheOverride } else { Join-Path $repository '.local/bin' }
        $cache = [System.IO.Path]::GetFullPath($cache)
        [void] [System.IO.Directory]::CreateDirectory($cache)
        $temporary = Join-Path $cache ('.download-' + [Guid]::NewGuid().ToString('N'))
        [void] [System.IO.Directory]::CreateDirectory($temporary)
        $sums = Join-Path $repository 'SHA256SUMS'
        [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
        if ($versionOverride -and $version -cne $repositoryVersion) {
            $sums = Join-Path $temporary 'SHA256SUMS'
            Get-Download "$base/SHA256SUMS" $sums
        }
        $matchesFound = @()
        foreach ($line in Get-Content -LiteralPath $sums) {
            if ($line -cmatch '^([0-9a-fA-F]{64})\s+\*?(\S+)$' -and $Matches[2] -ceq $asset) {
                $matchesFound += $Matches[1].ToLowerInvariant()
            }
        }
        if ($matchesFound.Count -ne 1) { throw 'No unique SHA-256 entry for this Windows release. The release must be published first.' }
        $expected = $matchesFound[0]
        $destination = Join-Path (Join-Path (Join-Path $cache $version) 'windows-x86_64') $expected
        $binary = Join-Path $destination 'cell.exe'
        if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) {
            $archivePath = Join-Path $temporary $asset
            Get-Download "$base/$asset" $archivePath
            if ((Get-FileHash -Algorithm SHA256 -LiteralPath $archivePath).Hash.ToLowerInvariant() -cne $expected) {
                throw 'cell archive checksum mismatch.'
            }
            Add-Type -AssemblyName System.IO.Compression.FileSystem
            $archive = [System.IO.Compression.ZipFile]::OpenRead($archivePath)
            $staging = Join-Path $temporary 'verified'
            [void] [System.IO.Directory]::CreateDirectory($staging)
            try {
                $allowed = @('cell.exe', 'LICENSE-MIT', 'LICENSE-APACHE', 'THIRD-PARTY-NOTICES.txt')
                $seen = [System.Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
                foreach ($entry in $archive.Entries) {
                    $kind = ([int64] $entry.ExternalAttributes -shr 16) -band 0xF000
                    if ($allowed -cnotcontains $entry.FullName -or -not $seen.Add($entry.FullName) -or $kind -notin @(0, 0x8000)) {
                        throw 'cell archive contains an unexpected or unsafe member.'
                    }
                }
                if ($seen.Count -ne $allowed.Count) { throw 'cell archive has missing members.' }
                foreach ($entry in $archive.Entries) {
                    $source = $entry.Open()
                    $output = [System.IO.File]::Open((Join-Path $staging $entry.FullName), [System.IO.FileMode]::CreateNew)
                    try { $source.CopyTo($output) } finally { $source.Dispose(); $output.Dispose() }
                }
            } finally { $archive.Dispose() }
            Confirm-Identity (Join-Path $staging 'cell.exe')
            [void] [System.IO.Directory]::CreateDirectory((Split-Path -Parent $destination))
            try { [System.IO.Directory]::Move($staging, $destination) } catch {
                # A concurrent installer may already have published this exact digest cache.
                if (-not (Test-Path -LiteralPath $binary -PathType Leaf)) { throw }
            }
        }
    }
    Confirm-Identity $binary
    if ($forwardedArguments.Count -eq 1 -and $forwardedArguments[0] -ceq '--ensure') {
        Write-Output $binary
        $exitCode = 0
    } else {
        $exitCode = Start-Developer $binary $forwardedArguments
    }
} catch {
    [Console]::Error.WriteLine("cell: $($_.Exception.Message)")
    $exitCode = 1
} finally {
    if ($temporary -and (Test-Path -LiteralPath $temporary)) {
        Remove-Item -LiteralPath $temporary -Recurse -Force
    }
}
exit $exitCode
