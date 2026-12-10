use crate::framing::read_frame;
use crate::protocol::{OrderResponse, encode_response, parse_request};
use crate::sequencer::*;
use std::io;
use std::io::{BufReader, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use crate::handler::mock_handle;

// 管理一个 Client TCP 连接的整个读写生命周期
pub fn run_session(
    mut stream: TcpStream,
    sequencer_state: Arc<Mutex<SequencerState>>,
) -> io::Result<()> {
    let mut reader = BufReader::new(&mut stream);
    loop {
        // 1. TCP Framing：读取完整消息
        let frame = match read_frame(&mut reader)? {
            Some(frame) => frame,
            None => {
                println!("session received EOF");
                return Ok(());
            }
        };

        // 2. Protocol Parser：解析强类型请求
        let response = match parse_request(&frame) {
            Ok(request) => {
                // 成功拿到有效Req之后，先 sequencer
                let seq = {
                    let mut state = sequencer_state
                        .lock()
                        .map_err(|_| io::Error::other("sequencer mutex poisoned"))?;
                    state.next_seq()?
                };

                // 此时 MutexGuard 已经释放,因为 { ... } 作用域，尽量缩小 MutexGuard 的范围。
                mock_handle(request,seq)
            }
            Err(()) => OrderResponse::InvalidRequest,
        };

        // 3 . response 编码
        let bytes = encode_response(&response);

        // 4. 写回给客户
        reader.get_mut().write_all(&bytes)?;
    }
}
