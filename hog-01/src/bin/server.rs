use std::io;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

const ADDRESS: &str = "127.0.0.1:9000";
const BUFFER_SIZE: usize = 4096;

fn main() -> io::Result<()> {
    let listener = TcpListener::bind(ADDRESS)?;
    println!("listening on {ADDRESS}");
    loop {
        let (stream, addr) = listener.accept()?;
        println!("accepted connection from {addr}");

        if let Err(err) = handle_conn(stream) {
            eprintln!("error handling connection: {err}");
        }
        println!("closed connection: {}", addr);
    }
}
fn handle_conn(mut stream: TcpStream) -> io::Result<()> {
    let mut buffer = [0u8; BUFFER_SIZE];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => {
                println!("received eof");
                return Ok(());
            }
            Ok(n) => {
                let received = &buffer[0..n];
                println!("received {n} bytes: {}", String::from_utf8_lossy(received));
                stream.write_all(received)?;
            }
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => {
                return Err(err);
            }
        }
    }
}
