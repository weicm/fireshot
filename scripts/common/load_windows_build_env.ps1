function Initialize-WindowsBuildEnv {
    [CmdletBinding()]
    param()

    $vswhere = Join-Path "${env:ProgramFiles(x86)}" "Microsoft Visual Studio\Installer\vswhere.exe"
    $vsInstallPath = ""
    if (Test-Path -LiteralPath $vswhere) {
        $vsInstallPath = (& $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null | Select-Object -First 1)
        if (-not $vsInstallPath) {
            $vsInstallPath = (& $vswhere -latest -products * -property installationPath 2>$null | Select-Object -First 1)
        }
    }

    if ($vsInstallPath) {
        $vsDevCmd = Join-Path $vsInstallPath "Common7\Tools\VsDevCmd.bat"
        if (Test-Path -LiteralPath $vsDevCmd) {
            $envLines = & cmd.exe /s /c "`"$vsDevCmd`" -arch=x64 -host_arch=x64 >nul && set"
            foreach ($line in $envLines) {
                if ($line -match "^([^=]+)=(.*)$") {
                    [System.Environment]::SetEnvironmentVariable($matches[1], $matches[2], "Process")
                }
            }
        }
    }

    $kitsRoot = "C:\Program Files (x86)\Windows Kits\10"
    $kernel32Path = ""
    if ($env:WindowsSdkDir -and $env:WindowsSDKLibVersion) {
        $kernel32Path = Join-Path $env:WindowsSdkDir ("Lib\{0}\um\x64\kernel32.lib" -f $env:WindowsSDKLibVersion.TrimEnd('\'))
    }
    if (-not $kernel32Path -or -not (Test-Path -LiteralPath $kernel32Path)) {
        $sdkVersions = @()
        $sdkLibRoot = Join-Path $kitsRoot "Lib"
        if (Test-Path -LiteralPath $sdkLibRoot) {
            $sdkVersions = Get-ChildItem -LiteralPath $sdkLibRoot -Directory |
                Where-Object { $_.Name -match '^\d+\.\d+\.\d+\.\d+$' } |
                Sort-Object Name -Descending
        }

        if ($sdkVersions.Count -gt 0) {
            $sdkVersion = $sdkVersions[0].Name
            $env:WindowsSdkDir = "$kitsRoot\"
            $env:WindowsSDKLibVersion = "$sdkVersion\"
            $env:UCRTVersion = "$sdkVersion\"

            $sdkLibPaths = @(
                Join-Path $kitsRoot "Lib\$sdkVersion\ucrt\x64",
                Join-Path $kitsRoot "Lib\$sdkVersion\um\x64"
            )
            foreach ($pathItem in $sdkLibPaths) {
                if ((Test-Path -LiteralPath $pathItem) -and ($env:LIB -notlike "*$pathItem*")) {
                    if ($env:LIB) {
                        $env:LIB = "$pathItem;$env:LIB"
                    } else {
                        $env:LIB = $pathItem
                    }
                }
            }

            $sdkIncludePaths = @(
                Join-Path $kitsRoot "Include\$sdkVersion\ucrt",
                Join-Path $kitsRoot "Include\$sdkVersion\um",
                Join-Path $kitsRoot "Include\$sdkVersion\shared",
                Join-Path $kitsRoot "Include\$sdkVersion\winrt",
                Join-Path $kitsRoot "Include\$sdkVersion\cppwinrt"
            )
            foreach ($pathItem in $sdkIncludePaths) {
                if ((Test-Path -LiteralPath $pathItem) -and ($env:INCLUDE -notlike "*$pathItem*")) {
                    if ($env:INCLUDE) {
                        $env:INCLUDE = "$pathItem;$env:INCLUDE"
                    } else {
                        $env:INCLUDE = $pathItem
                    }
                }
            }

            $sdkBinPath = Join-Path $kitsRoot "bin\$sdkVersion\x64"
            if ((Test-Path -LiteralPath $sdkBinPath) -and ($env:PATH -notlike "*$sdkBinPath*")) {
                $env:PATH = "$sdkBinPath;$env:PATH"
            }
        }
    }

    $cargoHomeBin = Join-Path $env:USERPROFILE ".cargo\bin"
    if (Test-Path -LiteralPath (Join-Path $cargoHomeBin "cargo.exe")) {
        if ($env:PATH -notlike "*$cargoHomeBin*") {
            $env:PATH = "$cargoHomeBin;$env:PATH"
        }
    }
}
