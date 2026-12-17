use tokio::net::UdpSocket;
use tokio::time::{timeout, Duration};

const IDLE_TIMEOUT: Duration = Duration::from_secs(60);

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:0").await?;
    println!("{}", socket.local_addr()?.port());
    let mut current = [0u8; 1024];

    loop {
        match timeout(IDLE_TIMEOUT, socket.recv_from(&mut current)).await {
            Ok(result) => {
                let (len, sender) = result?;

                if &current[..len] == b"BLACK JACK?" {
                    socket.send_to(b"BLACK JACK!", sender).await?;
                }
            }
            Err(_) => {
                eprintln!("Idle for 1 minute. Shutting down.");
                break;
            }
        }
    }

    Ok(())
}