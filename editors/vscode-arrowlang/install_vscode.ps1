$dst = Join-Path $env:USERPROFILE ".vscode\extensions\lightning-vscode-1.0.0"
New-Item -ItemType Directory -Force -Path $dst | Out-Null
Copy-Item "$PSScriptRoot\*" $dst -Recurse -Force
Write-Host "Installed Lightning Pro VS Code Extension! Reload VS Code to activate." -ForegroundColor Green
