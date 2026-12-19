# One-command install and update of the delivering-tickets skill (Windows PowerShell 5.1+ / PowerShell 7+).
#   irm <raw>/install.ps1 | iex                                       # global: every project on this machine
#   & ([scriptblock]::Create((irm <raw>/install.ps1))) -Project       # this project only (run from its root)
#   & ([scriptblock]::Create((irm <raw>/install.ps1))) -Project -Dir C:\path\to\project
#   ... -DryRun                                                       # fetch the skill and dt, then print the plan only
# With `| iex` no parameters can be passed: set $env:DT_SCOPE = 'project' first instead.
# Env: DT_REPO (git URL), DT_REF (branch or tag, default the latest release), DT_RELEASE_BASE (mirror of the release downloads).
param(
  [switch]$Project,
  [string]$Dir = (Get-Location).Path,
  [switch]$DryRun
)

# Wrapped in a function so `throw` stops the install without closing the shell that ran `iex`.
function Install-DeliveringTickets {
  param([bool]$ProjectScope, [string]$ProjectDir, [bool]$PlanOnly)
  $ErrorActionPreference = 'Stop'
  # Native programs report by exit code; a line on stderr must not stop the script.
  $PSNativeCommandUseErrorActionPreference = $false
  $repo = if ($env:DT_REPO) { $env:DT_REPO } else { 'https://github.com/LuongCongThanh/delivery-ticket.git' }
  $ref = $env:DT_REF
  $site = $repo -replace '\.git$', ''
  $releases = if ($env:DT_RELEASE_BASE) { $env:DT_RELEASE_BASE } else { "$site/releases/download" }
  $name = 'delivering-tickets'

  if (-not (Get-Command git -ErrorAction SilentlyContinue)) { throw 'delivering-tickets: git is required' }

  # Started from Git Bash, PATH finds Git's curl first, which cannot write to a path with accents.
  $curl = Join-Path $env:SystemRoot 'System32\curl.exe'
  if (-not (Test-Path -LiteralPath $curl)) { $curl = 'curl.exe' }

  # The tag of the latest published release. A tag without a release has no binaries yet, so tags are not asked.
  function Get-LatestRelease {
    # Windows PowerShell turns redirected stderr lines into errors.
    $ErrorActionPreference = 'Continue'
    if ($env:DT_RELEASE_BASE) {
      $tag = & $curl -fsL "$releases/latest"
      if ($LASTEXITCODE -eq 0) { return "$tag".Trim() }
      return ''
    }
    $url = & $curl -fsLI -o NUL -w '%{url_effective}' "$site/releases/latest"
    if ($LASTEXITCODE -eq 0 -and "$url" -match '/releases/tag/([^/]+)$') { return $Matches[1] }
    if (-not (Get-Command gh -ErrorAction SilentlyContinue)) { return '' }
    $tag = & gh release view --repo $site --json tagName --jq .tagName 2>$null
    if ($LASTEXITCODE -eq 0) { return "$tag".Trim() }
    return ''
  }
  # gh reads a private repo that curl cannot.
  function Get-ReleaseFile([string]$Version, [string]$File, [string]$Target) {
    $ErrorActionPreference = 'Continue'
    & $curl -fsL -o $Target "$releases/v$Version/$File"
    if ($LASTEXITCODE -eq 0) { return $true }
    if ($env:DT_RELEASE_BASE -or -not (Get-Command gh -ErrorAction SilentlyContinue)) { return $false }
    & gh release download "v$Version" --repo $site --pattern $File --output $Target --clobber 2>&1 | Out-Null
    return $LASTEXITCODE -eq 0
  }
  function Get-Sum([string]$File) {
    $stream = [IO.File]::OpenRead($File)
    try { return ([BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($stream)) -replace '-', '').ToLowerInvariant() }
    finally { $stream.Dispose() }
  }
  function Get-SkillVersion([string[]]$Lines) {
    foreach ($line in $Lines) { if ($line -match '^version: *(\S+)') { return $Matches[1] } }
    throw 'delivering-tickets: SKILL.md has no version'
  }
  # git in the skill folder; a failure stops the install.
  function Invoke-SkillGit {
    $lines = & git -C $dest @args
    if ($LASTEXITCODE -ne 0) { throw "delivering-tickets: git $($args[0]) failed in $dest" }
    return $lines
  }

  # An update replaces the files of the skill: work that exists only in this copy stops it.
  function Assert-CleanCopy {
    if (Invoke-SkillGit status --porcelain --untracked-files=no) { throw "delivering-tickets: $dest has uncommitted changes: commit and push them, or discard them, then rerun. Nothing was changed" }
    if (Invoke-SkillGit rev-list -n 1 HEAD --not --remotes --tags) { throw "delivering-tickets: $dest has commits that were not pushed: push them, then rerun. Nothing was changed" }
    $branch = Invoke-SkillGit branch --show-current
    if ($branch -and $branch -cne 'main' -and $branch -cne $ref) { throw "delivering-tickets: $dest is on branch $branch, a development copy: switch it to main, or set DT_REF=$branch, then rerun. Nothing was changed" }
  }
  # Fetch a branch or tag; returns its kind and commit.
  function Get-Target([string]$Name) {
    $refs = @(Invoke-SkillGit ls-remote origin "refs/heads/$Name" "refs/tags/$Name") -join "`n"
    if ($refs.Contains("refs/heads/$Name")) {
      Invoke-SkillGit fetch --quiet origin "+refs/heads/${Name}:refs/remotes/origin/$Name"
      return @{ Kind = 'branch'; Commit = (Invoke-SkillGit rev-parse "refs/remotes/origin/$Name") }
    }
    if (-not $refs.Contains("refs/tags/$Name")) { throw "delivering-tickets: there is no branch or tag $Name" }
    # A full clone must stay full.
    $depth = if ((Invoke-SkillGit rev-parse --is-shallow-repository) -eq 'false') { @() } else { @('--depth=1') }
    Invoke-SkillGit fetch --quiet @depth origin "+refs/tags/${Name}:refs/tags/$Name"
    return @{ Kind = 'tag'; Commit = (Invoke-SkillGit rev-parse "refs/tags/$Name^{commit}") }
  }
  function Switch-Skill($Target, [string]$Name) {
    if ($Target.Kind -eq 'tag') { Invoke-SkillGit checkout --quiet --detach $Target.Commit; return }
    if (Invoke-SkillGit for-each-ref "refs/heads/$Name") {
      Invoke-SkillGit checkout --quiet $Name
      Invoke-SkillGit merge --quiet --ff-only $Target.Commit
    } else { Invoke-SkillGit checkout --quiet -b $Name $Target.Commit }
  }
  # Put the dt of a commit into $Tmp, verified: the release binary for this machine, or a build from source when there is
  # none. Leaves no dt.exe there when the installed one is already right.
  function Save-Dt([string]$Commit, [string]$Tmp) {
    $version = Get-SkillVersion (Invoke-SkillGit show "${Commit}:SKILL.md")
    $cpu = if ($env:PROCESSOR_IDENTIFIER -like 'ARM*') { 'arm64' } else { 'x64' }
    $asset = "dt-windows-$cpu.exe"
    $sums = Join-Path $Tmp 'SHA256SUMS'
    $new = Join-Path $Tmp 'dt.exe'
    if (Get-ReleaseFile $version 'SHA256SUMS' $sums) {
      $sum = Get-Content -LiteralPath $sums | Where-Object { $_ -match "^([0-9a-f]{64}) [ *]$([regex]::Escape($asset))$" } | ForEach-Object { $Matches[1] }
      if (-not $sum) { throw "delivering-tickets: release v$version has no $asset" }
      if ((Test-Path -LiteralPath $exe) -and (Get-Sum $exe) -eq $sum) {
        Write-Host "DT $version is up to date"
        return
      }
      Write-Host "DOWNLOAD $asset $version"
      if (-not (Get-ReleaseFile $version $asset $new)) { throw "delivering-tickets: cannot download $asset of release v$version" }
      if ((Get-Sum $new) -ne $sum) { throw "delivering-tickets: $asset does not match the checksum of release v${version}: nothing was installed" }
    } elseif (Get-Command cargo -ErrorAction SilentlyContinue) {
      Write-Host "BUILD dt $version (release v$version cannot be downloaded)"
      Remove-Item -Force -ErrorAction Ignore -LiteralPath $sums
      $source = $dest
      if ($Commit -ne (Invoke-SkillGit rev-parse HEAD)) {
        $source = Join-Path $Tmp 'source'
        Invoke-SkillGit worktree add --quiet --detach $source $Commit
      }
      $build = Join-Path $dest 'rust\target'
      & cargo build --quiet --release --locked --manifest-path (Join-Path $source 'rust\Cargo.toml') --target-dir $build
      if ($LASTEXITCODE -ne 0) { throw 'delivering-tickets: cargo build failed' }
      Copy-Item -LiteralPath (Join-Path $build 'release\dt.exe') -Destination $new
    } else {
      throw "delivering-tickets: cannot download release v$version from $releases, and there is no Rust toolchain to build it: check the connection and your access to the repo, or install Rust (https://rustup.rs), then rerun"
    }
  }
  function Move-Dt([string]$Tmp) {
    $new = Join-Path $Tmp 'dt.exe'
    if (Test-Path -LiteralPath $new) {
      # Windows renames a program that runs, such as the dt of `dt update`, but does not replace it.
      if (Test-Path -LiteralPath $exe) { Move-Item -Force -LiteralPath $exe -Destination (Join-Path $bin "old.$PID.exe") }
      Move-Item -Force -LiteralPath $new -Destination $exe
    }
    $sums = Join-Path $Tmp 'SHA256SUMS'
    $installed = Join-Path $bin 'SHA256SUMS'
    if (Test-Path -LiteralPath $sums) { Move-Item -Force -LiteralPath $sums -Destination $installed }
    else { Remove-Item -Force -ErrorAction Ignore -LiteralPath $installed }
  }

  if ($ProjectScope) {
    if (-not (Test-Path -LiteralPath $ProjectDir -PathType Container)) { throw "delivering-tickets: project folder not found: $ProjectDir" }
    $ProjectDir = (Resolve-Path -LiteralPath $ProjectDir).Path
    $dest = Join-Path $ProjectDir ".agents\skills\$name"
  } else {
    $base = if ($env:DT_HOME) { $env:DT_HOME } else { $HOME }
    $dest = Join-Path $base ".agents\skills\$name"
  }
  $bin = Join-Path $dest 'bin'
  $exe = Join-Path $bin 'dt.exe'
  $cloned = Test-Path -LiteralPath (Join-Path $dest '.git')
  if ($cloned) { Assert-CleanCopy }
  elseif (Test-Path -LiteralPath $dest) { throw "delivering-tickets: $dest exists and is not a git clone of the skill: move it aside, then rerun" }

  $chosen = $ref
  if (-not $ref) {
    $ref = Get-LatestRelease
    if (-not $ref) { throw "delivering-tickets: cannot find the latest release of ${site}: check the connection and your access to the repo, or set DT_REF=main to take the branch" }
  }

  $old = ''
  $target = @{ Kind = ''; Commit = '' }
  if ($cloned) {
    $old = Get-SkillVersion (Get-Content -LiteralPath (Join-Path $dest 'SKILL.md'))
    $latest = $ref -replace '^v', ''
    if (-not $chosen -and [version]$latest -le [version]$old) {
      Write-Host "KEEP ${dest}: $old, and the latest release is $latest"
      $target.Commit = Invoke-SkillGit rev-parse HEAD
    } else {
      Write-Host "UPDATE ${dest}: $old -> $ref"
      $target = Get-Target $ref
    }
  } else {
    Write-Host "CLONE $repo ($ref) -> $dest"
    New-Item -ItemType Directory -Force -Path (Split-Path $dest) | Out-Null
    git -c advice.detachedHead=false clone --quiet --depth 1 --branch $ref $repo $dest
    if ($LASTEXITCODE -ne 0) { throw 'delivering-tickets: git clone failed' }
    $target.Commit = Invoke-SkillGit rev-parse HEAD
  }

  $tmp = Join-Path $bin "new.$PID"
  New-Item -ItemType Directory -Force -Path $tmp | Out-Null
  try {
    # dt first: when it cannot be had, the skill and its dt stay as they were.
    Save-Dt $target.Commit $tmp
    if ($target.Kind) { Switch-Skill $target $ref }
    Move-Dt $tmp
  } finally {
    Remove-Item -Recurse -Force -LiteralPath $tmp
    & git -C $dest worktree prune
    # The one that still runs stays until the next update.
    Get-ChildItem -LiteralPath $bin -Filter 'old.*' | ForEach-Object { try { [IO.File]::Delete($_.FullName) } catch { } }
  }

  $installArgs = @('install')
  if (-not $PlanOnly) { $installArgs += '--apply' }
  if ($ProjectScope) { $installArgs += @('--project', '--dir', $ProjectDir) }
  # An older release that DT_REF asked for may not know --since.
  if ($old -and ((& $exe install --help) -match '--since')) { $installArgs += @('--since', $old) }
  & $exe @installArgs
  if ($LASTEXITCODE -ne 0) { throw 'delivering-tickets: the skill is installed, but the links or companion skills are not complete: see the lines above, then rerun' }

  $scope = if ($ProjectScope) { 'project' } else { 'global' }
  if ($PlanOnly) { Write-Host "DRY RUN ($scope): skill and dt fetched, nothing linked or installed. Rerun without -DryRun to apply." }
  else { Write-Host "DONE ($scope). Restart your agent session so it loads the skill." }
}

Install-DeliveringTickets -ProjectScope ($Project -or $env:DT_SCOPE -eq 'project') -ProjectDir $Dir -PlanOnly ([bool]$DryRun)
