use std::io;
use std::net::{TcpListener };
use std::thread::spawn;
use hog_01::session::run_session;
const ADDRESS: &str = "127.0.0.1:9000";

fn main() -> io::Result<()> {
    let listener = TcpListener::bind(ADDRESS)?;
    println!("listening on {ADDRESS}");
    loop {
        let (stream, addr) = listener.accept()?;
        println!("accepted connection from {addr}");

        spawn(move || {
            if let Err(err) = run_session(stream) {
                eprintln!("session error handling connection: {err}");
            }
            println!("client disconnected: {}", addr);
        });
    }
}

