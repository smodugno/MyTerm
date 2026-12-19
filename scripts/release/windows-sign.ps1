# Authenticode signing hook of the Windows release build (docs/release/SIGNING.md). Run by the Windows job of
# .github/workflows/release-build.yml: for real only when the owner's secrets exist, and as -SelfTest on every run.
#
#   windows-sign.ps1 -Files a.exe,b.exe      sign with the certificate in WINDOWS_CERT_PFX_BASE64 (password
#                                            WINDOWS_CERT_PASSWORD), SHA-256, RFC 3161 timestamp; every file must
#                                            then verify as Valid (Get-AuthenticodeSignature)
#   windows-sign.ps1 -Files a.exe -SelfTest  sign COPIES with a throw-away self-signed certificate made here and
#                                            check the signature is theirs: proves the hook; the inputs are untouched
#
# The certificate is imported into the current user's store for the length of this script and removed again; the
# .pfx is decoded into the runner's temp folder and deleted right after the import. Nothing secret is printed, and
# the password is never on a command line.
# Other providers: a certificate that lives in a cloud HSM (Azure Trusted Signing, Certum SimplySign, SignPath) has
# no .pfx. Its provider goes into Sign-Files below, behind its own secrets; the verification stays as it is.
[CmdletBinding()]
param(
  [Parameter(Mandatory = $true)][string[]]$Files,
  [switch]$SelfTest
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Find-SignTool {
  $kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
  $tool = Get-ChildItem -Path $kits -Filter signtool.exe -Recurse -ErrorAction SilentlyContinue |
    Where-Object { $_.FullName -match '\\x64\\signtool\.exe$' } |
    Sort-Object FullName | Select-Object -Last 1
  if (-not $tool) { throw "signtool.exe not found under $kits" }
  return $tool.FullName
}

function Sign-Files([string]$Thumbprint, [string[]]$Paths, [string]$TimestampUrl) {
  $signtool = Find-SignTool
  $argv = @('sign', '/sha1', $Thumbprint, '/fd', 'SHA256', '/d', 'MyTerm', '/du', 'https://MyTerm.org')
  if ($TimestampUrl) { $argv += @('/tr', $TimestampUrl, '/td', 'SHA256') }
  & $signtool @argv @Paths
  if ($LASTEXITCODE -ne 0) { throw "signtool sign failed with exit code $LASTEXITCODE" }
}

$paths = @($Files | ForEach-Object { $_ -split ',' } | Where-Object { $_ } | ForEach-Object { (Resolve-Path $_).Path })
if ($paths.Count -eq 0) { throw 'no files to sign' }

if ($SelfTest) {
  $work = Join-Path $env:RUNNER_TEMP ('sign-selftest-' + [guid]::NewGuid().ToString('N'))
  New-Item -ItemType Directory -Force $work | Out-Null
  $copies = @($paths | ForEach-Object { $c = Join-Path $work (Split-Path $_ -Leaf); Copy-Item $_ $c; $c })
  $cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject 'CN=MyTerm signing self-test (not a release certificate)' `
    -CertStoreLocation Cert:\CurrentUser\My -NotAfter (Get-Date).AddHours(2)
  try {
    Sign-Files $cert.Thumbprint $copies ''   # no timestamp: the self-test needs no network
    foreach ($c in $copies) {
      $sig = Get-AuthenticodeSignature $c
      if ($sig.Status -eq 'NotSigned' -or -not $sig.SignerCertificate) { throw "$c carries no signature after signing" }
      if ($sig.SignerCertificate.Thumbprint -ne $cert.Thumbprint) { throw "$c is signed by an unexpected certificate" }
      if ($sig.Status -eq 'HashMismatch') { throw "${c}: the signature does not match the file" }
      Write-Output "self-test: $(Split-Path $c -Leaf) signed (status $($sig.Status): the test certificate is untrusted on purpose)"
    }
    foreach ($p in $paths) {
      if ((Get-AuthenticodeSignature $p).Status -ne 'NotSigned' -and -not $env:WINDOWS_CERT_PFX_BASE64) { throw "the self-test changed $p" }
    }
  } finally {
    Remove-Item -Path ("Cert:\CurrentUser\My\" + $cert.Thumbprint) -Force -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
  }
  Write-Output 'signing hook self-test passed (copies only; nothing that ships was touched)'
  exit 0
}

if (-not $env:WINDOWS_CERT_PFX_BASE64 -or -not $env:WINDOWS_CERT_PASSWORD) {
  throw 'WINDOWS_CERT_PFX_BASE64 and WINDOWS_CERT_PASSWORD are required (docs/release/SIGNING.md)'
}
$timestamp = if ($env:WINDOWS_TIMESTAMP_URL) { $env:WINDOWS_TIMESTAMP_URL } else { 'http://timestamp.digicert.com' }
$pfx = Join-Path $env:RUNNER_TEMP ('cert-' + [guid]::NewGuid().ToString('N') + '.pfx')
$cert = $null
try {
  [IO.File]::WriteAllBytes($pfx, [Convert]::FromBase64String($env:WINDOWS_CERT_PFX_BASE64))
  $secure = ConvertTo-SecureString $env:WINDOWS_CERT_PASSWORD -AsPlainText -Force
  $cert = Import-PfxCertificate -FilePath $pfx -CertStoreLocation Cert:\CurrentUser\My -Password $secure
  Remove-Item -Force $pfx
  $usage = @($cert.EnhancedKeyUsageList | ForEach-Object { $_.ObjectId })
  if ($usage -notcontains '1.3.6.1.5.5.7.3.3') { throw 'the certificate is not a code-signing certificate' }
  Write-Output "signing as: $($cert.Subject) (valid until $($cert.NotAfter.ToString('yyyy-MM-dd')))"
  Sign-Files $cert.Thumbprint $paths $timestamp
  foreach ($p in $paths) {
    $sig = Get-AuthenticodeSignature $p
    if ($sig.Status -ne 'Valid') { throw "${p}: signature status is $($sig.Status) ($($sig.StatusMessage))" }
    if (-not $sig.TimeStamperCertificate) { throw "${p}: the signature has no timestamp" }
    Write-Output "signed: $(Split-Path $p -Leaf) (Valid, timestamped)"
  }
} finally {
  if (Test-Path $pfx) { Remove-Item -Force $pfx }
  if ($cert) { Remove-Item -Path ("Cert:\CurrentUser\My\" + $cert.Thumbprint) -Force -ErrorAction SilentlyContinue }
}
