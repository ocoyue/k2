use std::io;
use std::net::{TcpListener };
use std::sync::{Arc, Mutex};
use std::thread::spawn;
use hog_01::session::run_session;
use hog_01::sequencer::SequencerState;
const ADDRESS: &str = "127.0.0.1:9000";

fn main() -> io::Result<()> {
    let listener = TcpListener::bind(ADDRESS)?;
    
    // 整个 Gateway 只有一个 SequencerState
    let sequencer_state = Arc::new(Mutex::new(SequencerState::new()));
    
    println!("listening on {ADDRESS}");
    
    loop {
        let (stream, addr) = listener.accept()?;
        println!("accepted connection from {addr}");

        // 为当前 Session 创建一个共享所有权
        let session_state = Arc::clone(&sequencer_state);

        spawn(move || {
            if let Err(err) = run_session(stream,session_state) {
                eprintln!("session error handling connection: {err}");
            }
            println!("client disconnected: {}", addr);
        });
    }
}

