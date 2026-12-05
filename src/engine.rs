use anyhow::Result;
use futures_lite::StreamExt;
use iroh::{protocol::Router, Endpoint};
use iroh_blobs::{
    get::db::DownloadProgress,
    net_protocol::Blobs,
    rpc::client::blobs::{DownloadMode, DownloadOptions, WrapOption},
    store::{fs::Store as FsStore, ExportFormat, ExportMode},
    ticket::BlobTicket,
    util::{SetTagOption, Tag},
};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::time::Instant;

pub enum EngineCommand {
    SendPaths { paths: Vec<PathBuf> },
    ReceiveTicket { ticket: String, out_dir: PathBuf },
}

pub enum EngineEvent {
    Status(String),
    ShareTicket(String),
    TransferProgress {
        id: u64,
        title: String,
        downloaded_bytes: u64,
        total_bytes: u64,
        speed_mbps: f64,
        completed: bool,
    },
    Error(String),
}

pub async fn run_p2p_loop(cmd_rx: Receiver<EngineCommand>, event_tx: Sender<EngineEvent>) {
    if let Err(e) = p2p_worker(cmd_rx, event_tx.clone()).await {
        let _ = event_tx.send(EngineEvent::Error(format!("Error en motor P2P: {e}")));
    }
}

async fn p2p_worker(cmd_rx: Receiver<EngineCommand>, event_tx: Sender<EngineEvent>) -> Result<()> {
    let endpoint = Endpoint::builder().discovery_n0().bind().await?;
    let store_path = std::env::temp_dir().join(format!("new_memo_store_{}", std::process::id()));
    let store = FsStore::load(&store_path).await?;
    let blobs = Blobs::builder(store).build(&endpoint);

    let router = Router::builder(endpoint)
        .accept(iroh_blobs::ALPN, blobs.clone())
        .spawn();

    let _ = event_tx.send(EngineEvent::Status("Motor P2P listo".into()));
    let mut active_tags = Vec::new();
    let mut next_transfer_id: u64 = 1;

    loop {
        if let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                EngineCommand::SendPaths { paths } => {
                    if let Some(path) = paths.into_iter().next() {
                        let _ = event_tx.send(EngineEvent::Status("Preparando envio...".into()));
                        let tag = blobs
                            .client()
                            .add_from_path(
                                path,
                                true,
                                SetTagOption::Auto,
                                WrapOption::Wrap { name: None },
                            )
                            .await?
                            .finish()
                            .await?;

                        let node_addr = router.endpoint().node_addr().await?;
                        let ticket = BlobTicket::new(node_addr, tag.hash, tag.format)?;
                        active_tags.push(tag);
                        let _ = event_tx.send(EngineEvent::ShareTicket(ticket.to_string()));
                    }
                }
                EngineCommand::ReceiveTicket { ticket, out_dir } => {
                    let transfer_id = next_transfer_id;
                    next_transfer_id += 1;

                    match ticket.parse::<BlobTicket>() {
                        Ok(parsed) => {
                            let short_hash = format!("Transferencia #{}", transfer_id);
                            let _ = event_tx.send(EngineEvent::TransferProgress {
                                id: transfer_id,
                                title: format!("{short_hash} - Conectando..."),
                                downloaded_bytes: 0,
                                total_bytes: 0,
                                speed_mbps: 0.0,
                                completed: false,
                            });

                            let opts = DownloadOptions {
                                format: parsed.format(),
                                nodes: vec![parsed.node_addr().clone()],
                                tag: SetTagOption::Named(Tag::from(format!("recv_{transfer_id}"))),
                                mode: DownloadMode::Direct,
                            };

                            let mut stream = blobs.client().download_with_opts(parsed.hash(), opts).await?;
                            let mut total_bytes: u64 = 0;
                            let mut downloaded_bytes: u64 = 0;
                            let start_time = Instant::now();
                            let mut last_ui_emit = Instant::now();

                            while let Some(item) = stream.next().await {
                                match item {
                                    Ok(DownloadProgress::Found { size, .. }) => {
                                        total_bytes = total_bytes.saturating_add(size);
                                    }
                                    Ok(DownloadProgress::Progress { offset, .. }) => {
                                        downloaded_bytes = offset;
                                        if last_ui_emit.elapsed().as_millis() >= 80 {
                                            let elapsed = start_time.elapsed().as_secs_f64().max(0.001);
                                            let speed_mbps = (downloaded_bytes as f64 / 1_048_576.0) / elapsed;
                                            let _ = event_tx.send(EngineEvent::TransferProgress {
                                                id: transfer_id,
                                                title: format!("{short_hash} - Descargando"),
                                                downloaded_bytes,
                                                total_bytes: total_bytes.max(downloaded_bytes),
                                                speed_mbps,
                                                completed: false,
                                            });
                                            last_ui_emit = Instant::now();
                                        }
                                    }
                                    Ok(DownloadProgress::Done { .. }) => {}
                                    Err(e) => {
                                        let _ = event_tx.send(EngineEvent::Error(format!("Error en descarga: {e}")));
                                    }
                                    _ => {}
                                }
                            }

                            blobs
                                .client()
                                .export(parsed.hash(), out_dir, ExportFormat::Collection, ExportMode::Copy)
                                .await?
                                .finish()
                                .await?;

                            let elapsed = start_time.elapsed().as_secs_f64().max(0.001);
                            let final_bytes = total_bytes.max(downloaded_bytes);
                            let avg_speed = (final_bytes as f64 / 1_048_576.0) / elapsed;

                            let _ = event_tx.send(EngineEvent::TransferProgress {
                                id: transfer_id,
                                title: format!("{short_hash} - Completada y verificada"),
                                downloaded_bytes: final_bytes,
                                total_bytes: final_bytes,
                                speed_mbps: avg_speed,
                                completed: true,
                            });
                        }
                        Err(e) => {
                            let _ = event_tx.send(EngineEvent::Error(format!("Ticket invalido: {e}")));
                        }
                    }
                }
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(80)).await;
    }
}