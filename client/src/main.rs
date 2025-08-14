use std::{ io::{ stdin, stdout, Write }, net::UdpSocket };

fn main() {
    println!("UDP client example");
    println!("Trying to connect to the server...");

    let mut message: String = String::default();

    match UdpSocket::bind("127.0.0.1:21001") {
        Ok(socket) => {
            println!("Successfully connected to server!");
            println!("Type messages and press ENTER to send them to server.");
            println!("Type \"EXIT\" to exit.\n");

            match socket.connect("127.0.0.1:21000") {
                Ok(()) => {
                    loop {
                        print!("> ");
                        stdout().flush().unwrap();

                        if let Ok(_size) = stdin().read_line(&mut message) {
                            message = message.trim().to_owned();

                            if message.to_uppercase() == "EXIT" {
                                break;
                            }

                            if let Ok(length) = socket.send(message.as_bytes()) {
                                println!("Wrote {} bytes", length);
                            }

                            message.clear();
                        }
                    }
                }

                Err(e) => { eprintln!("{}", e); }
            }
        }

        Err(e) => { eprintln!("Error: {}", e); }
    }
}
