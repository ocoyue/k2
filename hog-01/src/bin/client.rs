use std::io;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};

const ADDRESS: &str = "127.0.0.1:9000";
fn main() -> io::Result<()> {
    let mut stream = TcpStream::connect(ADDRESS)?;

    println!("Connected to {ADDRESS}");

    let request = b"Hello Gateway";

    stream.write_all(request)?;

    stream.shutdown(Shutdown::Write)?;

    let mut response = Vec::new();

    stream.read_to_end(&mut response)?;

    println!("response: {}", String::from_utf8_lossy(&response));
    Ok(())
}
