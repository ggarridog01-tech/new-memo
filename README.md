# New Memo

Transferencia directa P2P de archivos y carpetas entre computadoras (Windows y Linux), cifrada de extremo a extremo y verificada criptograficamente.

## Caracteristicas
- **Conexion directa P2P:** Impulsado por `iroh` (QUIC + TLS 1.3) con atravesamiento automatico de NAT.
- **Integridad verificada:** Comprobacion de bloques mediante hashes **BLAKE3**.
- **Interfaz nativa ligera:** Construida en Rust con `egui` / `eframe`, con soporte de arrastrar y soltar y temas Claro/Oscuro.
- **Telemetria en tiempo real:** Barra de progreso y calculo de velocidad en **MB/s**.

## Compilacion local
```bash
cargo run --release
```