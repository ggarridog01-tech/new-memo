use anyhow::Result;
use iroh::{protocol::Router, Endpoint};
use iroh_blobs::{
    net_protocol::Blobs,
    rpc::client::blobs::{DownloadMode, DownloadOptions, WrapOption},
    store::{fs::Store as FsStore, ExportFormat, ExportMode},
    ticket::BlobTicket,
    util::{SetTagOption, Tag},
};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};

pub enum EngineCommand {
    SendPaths { paths: Vec<PathBuf> },
    ReceiveTicket { ticket: String, out_dir: PathBuf },
}

pub enum EngineEvent {
    Status(String),
    ShareTicket(String),
    TransferFinished(String),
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
                    let _ = event_tx.send(EngineEvent::Status("Descargando archivos...".into()));
                    match ticket.parse::<BlobTicket>() {
                        Ok(parsed) => {
                            let opts = DownloadOptions {
                                format: parsed.format(),
                                nodes: vec![parsed.node_addr().clone()],
                                tag: SetTagOption::Named(Tag::from("recv")),
                                mode: DownloadMode::Direct,
                            };
                            blobs.client().download_with_opts(parsed.hash(), opts).await?.finish().await?;
                            blobs.client().export(parsed.hash(), out_dir, ExportFormat::Collection, ExportMode::Copy).await?.finish().await?;
                            let _ = event_tx.send(EngineEvent::TransferFinished("Descarga completada y verificada.".into()));
                        }
                        Err(e) => {
                            let _ = event_tx.send(EngineEvent::Error(format!("Ticket invalido: {e}")));
                        }
                    }
                }
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
}