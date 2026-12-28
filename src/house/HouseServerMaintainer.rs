use std::process::{Command, Stdio};
use std::io::{BufRead, BufReader, Error, ErrorKind};
use std::sync::Arc;

use tokio::net::UdpSocket;
use tokio::time::{timeout, Duration};
use tokio::task::JoinSet;
use tokio::io::{stdin, AsyncBufReadExt};

use black_jack::house::protocol::*;

const DISCOVERY_TIMEOUT: Duration = Duration::from_millis(10);
const STANDARD_TIMEOUT: Duration = Duration::from_millis(250);
const LOWER_PORT: u16 = 32768;
const UPPER_PORT: u16 = 60999;
const NUMBER_OF_THREADS: usize = 128;
const BUFFER_SIZE: usize = 1024;


#[tokio::main]
async fn main() -> std::io::Result<()> {
    let mut house_port: u16 = get_house_port().await?;
    let socket = UdpSocket::bind("127.0.0.1:0").await?;
    let mut reader = tokio::io::BufReader::new(stdin());
    let mut input = String::new();

    loop {
        input.clear();

        if reader.read_line(&mut input).await? == 0 {
            break;
        }

        if input.trim() == "exit" {
            break;
        }

        if !ping_house(&socket, house_port).await? {
            house_port = get_house_port().await?;
        }

        let response = match input.trim() {
            "list" | "ls" => {
                get_house_reponse(&socket, house_port, LIST_TABLES).await?
            }
            "create" | "new" => {
                get_house_reponse(&socket, house_port, BASIC_TABLE).await?
            }
            _ => "Unknown command".to_string(),
        };

        // double \n to indicate end of reponse
        println!("{}\n", response.trim_end());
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
            let mut buffer: [u8; BUFFER_SIZE] = [0u8; BUFFER_SIZE];
            tasks.spawn(async move {
                let mut port = starting_port + i as u16;
                while port <= UPPER_PORT {
                    
                    if port == current_port {
                        port += NUMBER_OF_THREADS as u16;
                        continue;
                    }

                    let addr = format!("127.0.0.1:{}", port);
                    sender_socket.send_to(DISCOVER, &addr).await.ok();
                    match timeout(DISCOVERY_TIMEOUT, sender_socket.recv_from(&mut buffer)).await {
                        Ok(Ok((len, sender))) => {
                            if &buffer[..len] == DISCOVER_ACK {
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
    let mut child = Command::new(std::env::current_exe()?.with_file_name("HouseServer"))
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

async fn get_house_port() -> std::io::Result<u16> {
    match discover_house_server().await {
        Ok(port) => Ok(port),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            start_house_server()
        }
        Err(e) => Err(e),
    }
}

async fn ping_house(socket: &UdpSocket, house_port: u16) -> std::io::Result<bool> {
    let addr = format!("127.0.0.1:{}", house_port);
    let mut buffer: [u8; BUFFER_SIZE] = [0u8; BUFFER_SIZE];
    socket.send_to(PING, &addr).await?;
    match timeout(STANDARD_TIMEOUT, socket.recv_from(&mut buffer)).await {
        Ok(Ok((len, _))) => {
            if &buffer[..len] == PONG {
                return Ok(true)
            } else {
                return Ok(false)
            }
        }
        Ok(Err(e)) => {
            // std::io::Error
            return Err(e);
        }
        Err(_) => {
            // Timeout occurred, no response received
            return Ok(false)
        }
    }
}

async fn get_house_reponse(socket: &UdpSocket, house_port: u16, request: &[u8]) -> std::io::Result<String> {
    let addr = format!("127.0.0.1:{}", house_port);
    let mut buffer: [u8; BUFFER_SIZE] = [0u8; BUFFER_SIZE];
    socket.send_to(request, &addr).await?;
    let mut response: String = String::new();
    // timeout to indicate end of content
    loop {
        match timeout(STANDARD_TIMEOUT, socket.recv_from(&mut buffer)).await {
            Ok(Ok((len, sender))) => {
                if sender.port() != house_port {
                    continue;
                }
                response += &String::from_utf8_lossy(&buffer[..len]);
            }
            Ok(Err(e)) => {
                // std::io::Error
                return Err(e);
            }
            Err(_) => {
                if response.is_empty() {
                    return Err(Error::new(
                    ErrorKind::TimedOut,
                    "House server response timed out",
                    ));
                } else {
                    return Ok(response)
                }
            }
        }
    }
}
