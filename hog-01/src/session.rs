use crate::framing::read_frame;
use crate::protocol::{OrderResponse, encode_response, mock_handle, parse_request};
use std::io;
use std::io::{BufReader, Write};
use std::net::TcpStream;
// 管理一个 Client TCP 连接的整个读写生命周期
pub fn run_session(mut stream: TcpStream) -> io::Result<()> {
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
            Ok(request) => mock_handle(request),
            Err(()) => OrderResponse::InvalidRequest,
        };

        // 3 . response 编码
        let bytes = encode_response(&response);

        // 4. 写回给客户
        reader.get_mut().write_all(&bytes)?;
    }
}
