use std::net::UdpSocket;

const SOCKET_ADDR: &str = "127.0.0.1:21000";

fn main() {
    println!("UDP server example");

    let mut buf = [0; 1024];

    if let Ok(socket) = UdpSocket::bind(SOCKET_ADDR) {
        println!("Server started at {}", SOCKET_ADDR);
        println!("CTRL+C to exit.");

        loop {
            match socket.recv_from(&mut buf) {
                Ok((length, source)) => {
                    println!(
                        "Received message from {}: {}",
                        source,
                        String::from_utf8(buf[..length].into()).unwrap()
                    );
                }

                Err(e) => {
                    eprintln!("{}", e);
                }
            }
        }
    }
}
