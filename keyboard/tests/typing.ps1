# Checks the installed Persian Layout through Windows itself: for every key in
# tables.txt, Windows must type the listed character, with and without Shift
# (and Ctrl where the table defines one). Run after `Yorget.exe --install-keyboard`.
$ErrorActionPreference = 'Stop'

$root = 'HKLM:\SYSTEM\CurrentControlSet\Control\Keyboard Layouts'
$key = Get-ChildItem $root | Where-Object { (Get-ItemProperty $_.PSPath).'Layout File' -eq 'kbdfapl.dll' } | Select-Object -First 1
if (-not $key) { throw 'Persian Layout is not registered' }
$p = Get-ItemProperty $key.PSPath
if ($p.'Layout Text' -ne 'Persian Layout') { throw "Layout Text is '$($p.'Layout Text')'" }
$klid = $key.PSChildName
Write-Host "registered as $klid, Layout Id $($p.'Layout Id'), display name $($p.'Layout Display Name')"
foreach ($dir in 'System32', 'SysWOW64') {
    if (-not (Test-Path "$env:SystemRoot\$dir\kbdfapl.dll")) { throw "kbdfapl.dll missing in $dir" }
}

Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class Kbd {
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr LoadKeyboardLayoutW(string klid, uint flags);
    [DllImport("user32.dll")] public static extern uint MapVirtualKeyExW(uint code, uint type, IntPtr hkl);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    public static extern int ToUnicodeEx(uint vk, uint sc, byte[] state, StringBuilder buf, int size, uint flags, IntPtr hkl);
}
'@

$hkl = [Kbd]::LoadKeyboardLayoutW($klid, 0x80)   # KLF_NOTELLSHELL
if ($hkl -eq [IntPtr]::Zero) { throw "LoadKeyboardLayout($klid) failed" }
if (($hkl.ToInt64() -band 0xffff) -ne 0x0429) { throw ('unexpected HKL {0:x}' -f $hkl.ToInt64()) }

function Type-Key([int]$vk, [bool]$shift, [bool]$ctrl) {
    $state = New-Object byte[] 256
    if ($shift) { $state[0x10] = 0x80; $state[0xA0] = 0x80 }
    if ($ctrl)  { $state[0x11] = 0x80; $state[0xA2] = 0x80 }
    $sc = [Kbd]::MapVirtualKeyExW($vk, 0, $hkl)
    $buf = New-Object System.Text.StringBuilder 8
    # flag 4: do not change the keyboard state
    $n = [Kbd]::ToUnicodeEx($vk, $sc, $state, $buf, 8, 4, $hkl)
    if ($n -le 0) { return $null }
    return $buf.ToString().Substring(0, $n)
}

$checked = 0; $bad = @()
$tables = Join-Path $PSScriptRoot 'tables.txt'
foreach ($line in Get-Content $tables -Encoding UTF8) {
    if ($line -notmatch '^\s+vk=([0-9a-f]{2}) attr=\d+ (.*)$') { continue }
    $vk = [Convert]::ToInt32($Matches[1], 16)
    if ($vk -eq 0) { continue }
    $cols = $Matches[2].Trim() -split ' ' | ForEach-Object { [Convert]::ToInt32($_, 16) }
    $states = @(@($false, $false), @($true, $false), @($false, $true))
    for ($i = 0; $i -lt $cols.Count; $i++) {
        $want = $cols[$i]
        if ($want -eq 0xF000) { continue }          # no character in the table
        if ($vk -ge 0x60 -and $vk -le 0x69) { continue }  # numpad digits need Num Lock state
        $got = Type-Key $vk $states[$i][0] $states[$i][1]
        $checked++
        if ($got -ne [string][char]$want) {
            $g = if ($got) { ($got.ToCharArray() | ForEach-Object { '{0:x4}' -f [int]$_ }) -join ' ' } else { 'nothing' }
            $bad += ('vk {0:x2} column {1}: want {2:x4}, got {3}' -f $vk, $i, $want, $g)
        }
    }
}
Write-Host "checked $checked key and shift combinations"
if ($bad.Count) { $bad | ForEach-Object { Write-Host $_ }; throw "$($bad.Count) keys type the wrong character" }

# a few by name, as a readable summary
$samples = @{ 'Shift+Space (ZWNJ)' = @(0x20, $true, 0x200C); 'D (ی)' = @(0x44, $false, 0x06CC); "; (ک)" = @(0xBA, $false, 0x06A9);
              'Shift+G (ٔ)' = @(0x47, $true, 0x0654); 'Shift+U (٫)' = @(0x55, $true, 0x066B); '1 (۱)' = @(0x31, $false, 0x06F1) }
foreach ($k in $samples.Keys) {
    $s = $samples[$k]; $got = Type-Key $s[0] $s[1] $false
    if ($got -ne [string][char]$s[2]) { throw "$k failed" }
    Write-Host "ok  $k"
}
Write-Host 'Persian Layout types every key as expected.'
