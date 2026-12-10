use std::io::{BufRead, Error, ErrorKind};

pub const MAX_FRAME_SIZE: usize = 4096;

pub fn read_frame<R: BufRead>(
    reader: &mut R,
) -> Result<Option<Vec<u8>>, Error> {

    // 用于保存正在组装的 Frame。
    // 一个完整的 Frame 可能需要经过多次读取才能获得。
    let mut frame: Vec<u8> = Vec::new();

    loop {
        // 查看 BufReader 当前缓冲区中的可用数据。
        // 如果缓冲区没有数据，fill_buf() 会尝试从底层读取。
        // 注意：这里只是借用数据，还没有消费这些字节。
        let available = reader.fill_buf()?;

        // ========================================
        // 情况一：已经到达 EOF
        // ========================================

        if available.is_empty() {

            // 如果没有任何尚未组装完成的数据，
            // 说明当前没有新的 Frame，正常结束读取。
            if frame.is_empty() {
                return Ok(None);
            }

            // 如果已经读取了一部分数据，
            // 但是直到 EOF 都没有找到 '\n'，
            // 说明对方发送了一个不完整的 Frame。
            return Err(Error::new(
                ErrorKind::UnexpectedEof,
                "incomplete frame before EOF",
            ));
        }

        // ========================================
        // 情况二：找到了消息结束符 '\n'
        // ========================================

        if let Some(newline_index) =
            available.iter().position(|&byte| byte == b'\n')
        {
            // newline_index 是 '\n' 所在的位置。
            // 取出 '\n' 之前的全部数据，不包含 '\n'。
            let payload = &available[..newline_index];

            // 检查：之前已经读取的数据 + 本次读取的数据，
            // 是否超过 Frame 最大长度限制。
            if frame.len() + payload.len() > MAX_FRAME_SIZE {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "frame too large",
                ));
            }

            // 将本次读取到的数据追加到 Frame 中。
            frame.extend_from_slice(payload);

            // 消费本次处理过的全部字节。
            // +1 是为了把 '\n' 也消费掉。
            // 虽然 '\n' 不存入 Frame，但必须从缓冲区中移除。
            reader.consume(newline_index + 1);

            // 已经找到消息结束符，
            // 说明一个完整的 Frame 已经组装完成。
            return Ok(Some(frame));
        }

        // ========================================
        // 情况三：没有找到消息结束符 '\n'
        // ========================================

        // 能够执行到这里，说明当前缓冲区不为空，
        // 但是里面没有 '\n'。
        //
        // 因此，当前缓冲区中的全部数据，
        // 都属于尚未组装完成的 Frame。

        let chunk_len = available.len();

        // 检查累计长度是否超过最大限制。
        if frame.len() + chunk_len > MAX_FRAME_SIZE {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "frame too large",
            ));
        }

        // 将当前缓冲区中的全部数据追加到 Frame 中。
        frame.extend_from_slice(available);

        // 当前缓冲区中的全部数据都已经处理完毕，
        // 因此将它们全部消费掉。
        reader.consume(chunk_len);

        // 由于还没有找到 '\n'，Frame 尚未组装完成。
        // 继续下一轮循环，读取后续数据。
    }
}