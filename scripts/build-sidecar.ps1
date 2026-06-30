param(
  [string]$TargetTriple = "x86_64-pc-windows-msvc"
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$Converter = Join-Path $Root "converter"
$Tessdata = Join-Path $Converter "resources\tessdata"
$Binaries = Join-Path $Root "src-tauri\binaries"
$LocalPython = Join-Path $Converter ".venv\Scripts\python.exe"
$Python = if (Test-Path $LocalPython) { $LocalPython } else { "python" }

New-Item -ItemType Directory -Force -Path $Tessdata | Out-Null
New-Item -ItemType Directory -Force -Path $Binaries | Out-Null

$Models = @(
  @{
    Name = "eng.traineddata"
    Sha256 = "7D4322BD2A7749724879683FC3912CB542F19906C83BCC1A52132556427170B2"
  },
  @{
    Name = "chi_sim.traineddata"
    Sha256 = "A5FCB6F0DB1E1D6D8522F39DB4E848F05984669172E584E8D76B6B3141E1F730"
  }
)

foreach ($Model in $Models) {
  $Path = Join-Path $Tessdata $Model.Name
  if (-not (Test-Path $Path)) {
    $Url = "https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/4.1.0/$($Model.Name)"
    Invoke-WebRequest -Uri $Url -OutFile $Path
  }
  $Actual = (Get-FileHash -Algorithm SHA256 $Path).Hash
  if ($Actual -ne $Model.Sha256) {
    throw "Checksum mismatch for $($Model.Name)"
  }
}

& $Python -m pip install --disable-pip-version-check -r (Join-Path $Converter "requirements.lock")
Push-Location $Converter
try {
  & $Python -m PyInstaller --noconfirm --clean "toolbox-converter.spec"
} finally {
  Pop-Location
}

$Source = Join-Path $Converter "dist\toolbox-converter.exe"
$Destination = Join-Path $Binaries "toolbox-converter-$TargetTriple.exe"
Copy-Item -Force $Source $Destination
Write-Host "Sidecar ready: $Destination"
