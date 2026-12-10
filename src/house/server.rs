use s2n_quic::Server;
use std::{error::Error, path::Path, sync::Arc, time::Duration};
use tokio::{sync::Notify, time::timeout};

const IDLE_TIMEOUT: Duration = Duration::from_secs(5 * 60);

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let server = Server::builder()
        .with_tls((Path::new("cert.pem"), Path::new("key.pem")))?
        .with_io("127.0.0.1:0")?
        .start()?;
    println!("QUIC server listening on {}", server.local_addr()?);

    let activity = Arc::new(Notify::new());
    tokio::select! {
        () = serve_clients(server, Arc::clone(&activity)) => {}
        () = wait_for_idle(&activity) => {
            println!("No activity for {IDLE_TIMEOUT:?}. Shutting down.");
        }
    }

    Ok(())
}

async fn wait_for_idle(activity: &Notify) {
    while timeout(IDLE_TIMEOUT, activity.notified()).await.is_ok() {}
}

async fn serve_clients(mut server: Server, activity: Arc<Notify>) {
    while let Some(mut connection) = server.accept().await {
        activity.notify_one();
        let activity = Arc::clone(&activity);
        tokio::spawn(async move {
            while let Ok(Some(mut stream)) = connection.accept_bidirectional_stream().await {
                let activity = Arc::clone(&activity);
                tokio::spawn(async move {
                    while let Ok(Some(_)) = stream.receive().await {
                        activity.notify_one();
                        stream
                            .send("BLACK JACK".into())
                            .await
                            .expect("stream should be open");
                    }
                });
            }
        });
    }
}
