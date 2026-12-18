use std::process::{Command, Stdio};
use std::io::{BufRead, BufReader, Error, ErrorKind};
use std::sync::Arc;

use tokio::net::UdpSocket;
use tokio::time::{timeout, Duration};
use tokio::task::JoinSet;

const DISCOVERY_TIMEOUT: Duration = Duration::from_millis(10);
const LOWER_PORT: u16 = 32768;
const UPPER_PORT: u16 = 60999;
const REQUEST: &[u8] = b"BLACK JACK?";
const RESPONSE: &[u8] = b"BLACK JACK!";
const NUMBER_OF_THREADS: usize = 128;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    match discover_house_server().await {
        Ok(port) => {
            println!("House server discovered on port {}", port);
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {
            println!("House server not found. Starting a new one.");
            let port = start_house_server()?;
            println!("House server started on port {port}");
        }
        Err(e) => return Err(e),
    }
    Ok(())
}

async fn discover_house_server() -> std::io::Result<u16> {
    let socket = Arc::new(
        UdpSocket::bind("127.0.0.1:0").await?
    );    
    let current_port: u16 = socket.local_addr()?.port();
    let starting_port: u16 = LOWER_PORT;
    
        let mut tasks: JoinSet<std::io::Result<Option<u16>>> = JoinSet::new();

        for i in 0..NUMBER_OF_THREADS {
            let sender_socket = Arc::clone(&socket);
            let mut buffer: [u8; 16] = [0u8; 16];
            tasks.spawn(async move {
                let mut port = starting_port + i as u16;
                while port <= UPPER_PORT {
                    
                    if port == current_port {
                        port += NUMBER_OF_THREADS as u16;
                        continue;
                    }

                    let addr = format!("127.0.0.1:{}", port);
                    sender_socket.send_to(REQUEST, &addr).await.ok();
                    match timeout(DISCOVERY_TIMEOUT, sender_socket.recv_from(&mut buffer)).await {
                        Ok(Ok((len, sender))) => {
                            if &buffer[..len] == RESPONSE {
                                return Ok(Some(sender.port()));
                            } else {
                                port += NUMBER_OF_THREADS as u16;
                            }
                        }
                        Ok(Err(e)) => {
                            // std::io::Error
                            return Err(e);
                        }
                        Err(_) => {
                            // Timeout occurred, no response received
                            port += NUMBER_OF_THREADS as u16;
                        }
                    }
                }
                return Ok(None);
            });
        }

        while let Some(result) = tasks.join_next().await {
            if let Some(value) = result?? {
            tasks.abort_all();
            return Ok(value);
            }
        }

    return Err(Error::new(ErrorKind::NotFound, "House server not found"));
}

fn start_house_server() -> std::io::Result<u16> {
    let mut child = Command::new("./target/debug/house")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;

    let stdout = child.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout);

    let mut line = String::new();
    reader.read_line(&mut line)?;

    let port = line.trim().parse::<u16>()
        .map_err(|e| Error::new(ErrorKind::InvalidData, e))?;

    Ok(port)
}