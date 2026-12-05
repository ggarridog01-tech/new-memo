# New Memo

Transferencia directa P2P de archivos y carpetas entre computadoras (Windows y Linux), cifrada de extremo a extremo y verificada criptograficamente.

## Descarga e instalacion rapida

### Windows (PowerShell - 1 comando)
Abre PowerShell y ejecuta esta linea para descargar la ultima version en tu Escritorio y abrirla automaticamente:

``powershell
\$url = "https://github.com"; $dest = Join-Path ([Environment]::GetFolderPath("Desktop")) "New-Memo.exe"; irm $url -OutFile $dest; Start-Process $dest
``

### Descarga manual
Puedes descargar los ejecutables directamente desde la seccion [**Releases**](https://github.com):
- **Windows:** `new-memo-windows-x64.exe`
- **Linux:** `new-memo-linux-x64`