# New Memo

Transferencia directa P2P de archivos y carpetas entre computadoras (Windows y Linux), cifrada de extremo a extremo y verificada criptograficamente.

## Descarga e instalacion rapida

### Windows (PowerShell - 1 comando)
Abre PowerShell y ejecuta esta linea para descargar la ultima version en tu Escritorio y abrirla automaticamente:

```powershell
\$u = "https://github.com/ggarridog01-tech/new-memo/releases/latest/download/new-memo-windows-x64.exe"; \(d = Join-Path ([Environment]::GetFolderPath('Desktop')) "New-Memo.exe"; irm \)u -OutFile d; Start-Process d
```

### Descarga manual
Puedes descargar los ejecutables directamente desde la seccion [**Releases**](https://github.com/ggarridog01-tech/new-memo/releases):
- **Windows:** `new-memo-windows-x64.exe`
- **Linux:** `new-memo-linux-x64`

## Caracteristicas
- **Conexion directa P2P:** Impulsado por `iroh` (QUIC + TLS 1.3) con atravesamiento automatico de NAT.
- **Integridad verificada:** Comprobacion de bloques mediante hashes **BLAKE3**.
- **Interfaz nativa ligera:** Construida en Rust con `egui` / `eframe`, con soporte de arrastrar y soltar y temas Claro/Oscuro.
- **Telemetria en tiempo real:** Barra de progreso y calculo de velocidad en **MB/s**.

## Compilacion desde el codigo fuente
```bash
cargo run --release
```