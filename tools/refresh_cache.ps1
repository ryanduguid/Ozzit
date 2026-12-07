# Copyright 2026 Ryan Duguid
# SPDX-License-Identifier: Apache-2.0

# Recalculate ozzit.xlsx in Excel and save, so the values in the file are the values its
# own formulas produce.
#
# The build edits the workbook as XML and has no formula engine, so anything downstream of
# a value it changes keeps the answer it had before. Shifting the sample dates forward 2
# years left 3,193 cached cells across 43 sheets holding numbers their formulas no longer
# produce. Excel replaced them on open, so no reader ever saw one, but a file that
# disagrees with itself cannot be checked by anything except Excel.
#
# This is the only step in the pipeline that saves through Excel. It changes no formula;
# run ozzit verify_cache afterwards, which is the gate that proves the saved answers.
param([string]$Path = 'ozzit.xlsx')

$ErrorActionPreference = 'Stop'
$Path = (Resolve-Path $Path).Path

# Excel's COM server is shared and this script quits it when it finishes, so refuse to run
# rather than close someone's open workbooks underneath them.
for ($w = 0; $w -lt 10 -and @(Get-Process EXCEL -ErrorAction SilentlyContinue).Count -gt 0; $w++) {
    Start-Sleep -Milliseconds 500
}
if (@(Get-Process EXCEL -ErrorAction SilentlyContinue).Count -gt 0) {
    Write-Output 'Excel is already running. Close it first: this drives Excel over COM and quits it when done.'
    exit 2
}
. (Join-Path $PSScriptRoot 'excel_process.ps1')

$before = (Get-Item $Path).Length
$xl = New-Object -ComObject Excel.Application
# msoAutomationSecurityForceDisable (3), not Low (1). $Path is a parameter, and a
# recalculation needs no macros: the shipped workbook is an ordinary .xlsx with none.
$xl.Visible = $false; $xl.DisplayAlerts = $false; $xl.AutomationSecurity = 3
$wb = $null; $excel = $null; $exit = 0
try {
    $excel = Invoke-Excel { Get-ExcelProcess $xl }
    $wb = Invoke-Excel { $xl.Workbooks.Open($Path, 0, $false) }
    Invoke-Excel { $xl.CalculateFullRebuild() }
    # xlDone = 0. Saving while the engine is still working would write half an answer.
    Wait-ExcelCalculation $xl
    Invoke-Excel { $wb.Save() }
    Invoke-Excel { $wb.Close($false) }; $wb = $null
    $after = (Get-Item $Path).Length
    Write-Output ("refreshed {0}: {1} -> {2} bytes" -f (Split-Path $Path -Leaf), $before, $after)
}
catch { Write-Output ('FAIL: ' + $_.Exception.Message); $exit = 1 }
finally {
    if ($wb) { try { $wb.Close($false) } catch {} }
    try { $xl.Quit() } catch {}
    # Every reference left keeps Excel running after Quit().
    foreach ($com in @($wb, $xl)) {
        if ($null -ne $com -and [Runtime.InteropServices.Marshal]::IsComObject($com)) {
            [void][Runtime.InteropServices.Marshal]::FinalReleaseComObject($com)
        }
    }
    $com = $wb = $xl = $null
    [GC]::Collect(); [GC]::WaitForPendingFinalizers()
    [GC]::Collect(); [GC]::WaitForPendingFinalizers()
    Wait-ExcelExit $excel
}
exit $exit
