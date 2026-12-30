$csc = 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path $csc)) {
    Write-Error "Built-in .NET Framework csc.exe not found at $csc"
    exit 1
}

$src = Join-Path $PSScriptRoot 'QuickSnap.cs'
$out = Join-Path $PSScriptRoot 'QuickSnap.exe'

& $csc /nologo /target:winexe /optimize+ /out:$out /r:System.dll /r:System.Drawing.dll /r:System.Windows.Forms.dll $src

if ($LASTEXITCODE -eq 0) {
    $sizeKb = [math]::Round((Get-Item $out).Length / 1KB, 1)
    Write-Host "Built successfully: $out ($sizeKb KB)"
} else {
    Write-Error "Build failed with exit code $LASTEXITCODE"
    exit $LASTEXITCODE
}
