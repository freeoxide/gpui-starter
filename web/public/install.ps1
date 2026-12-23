# Installs the gpui-starter CLI on Windows.
#   irm https://gpui-starter.freeoxide.com/install.ps1 | iex
# Options (environment):
#   CGS_VERSION      version to install, for example 0.1.0 (default: latest)
#   CGS_INSTALL_DIR  target directory (default: %LOCALAPPDATA%\Programs\gpui-starter-cli)
& {
  $ErrorActionPreference = "Stop"
  $ProgressPreference = "SilentlyContinue"

  if ([Environment]::Is64BitOperatingSystem -eq $false) { throw "A 64-bit Windows is required." }

  $bin = "gpui-starter"
  $tag = if ($env:CGS_VERSION) { "cli-v" + $env:CGS_VERSION.TrimStart("v") } else { "cli-latest" }
  $dir = if ($env:CGS_INSTALL_DIR) { $env:CGS_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Programs\$bin-cli" }
  $arch = if ([Runtime.InteropServices.RuntimeInformation]::OSArchitecture -eq "Arm64") { "aarch64" } else { "x86_64" }
  $file = "$bin-$arch-pc-windows-msvc.zip"
  $url = "https://github.com/freeoxide/gpui-starter/releases/download/$tag/$file"
  $tmp = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
  New-Item -ItemType Directory -Path $tmp | Out-Null

  try {
    Write-Host "Downloading $file ($tag)"
    Invoke-WebRequest -UseBasicParsing -Uri $url -OutFile "$tmp\$file"
    Invoke-WebRequest -UseBasicParsing -Uri "$url.sha256" -OutFile "$tmp\$file.sha256"

    $want = ((Get-Content "$tmp\$file.sha256" -Raw).Trim() -split "\s+")[0]
    $got = (Get-FileHash "$tmp\$file" -Algorithm SHA256).Hash
    if ($want -ne $got) { throw "Checksum mismatch for $file." }

    Expand-Archive -Path "$tmp\$file" -DestinationPath $tmp -Force
    New-Item -ItemType Directory -Path $dir -Force | Out-Null
    Move-Item -Path "$tmp\$bin.exe" -Destination "$dir\$bin.exe" -Force
  } finally {
    Remove-Item -Path $tmp -Recurse -Force
  }

  Write-Host "Installed $dir\$bin.exe"
  if (($env:Path -split ";") -notcontains $dir) {
    Write-Host "Add $dir to your PATH, then run: $bin new my-app"
  } else {
    Write-Host "Run: $bin new my-app"
  }
}
