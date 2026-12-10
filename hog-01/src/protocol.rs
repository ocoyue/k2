// OrderRequest order_id price qty
// OrderResponse Accept{order_id} InvalidRequest
// parse_request encode_response
#[derive(Debug, Eq, PartialEq)]
pub enum OrderRequest {
    Add { order_id: u64, price: u64, qty: u64 },
    Cancel { order_id: u64 },
}

#[derive(Debug, Eq, PartialEq)]
pub enum OrderResponse {
    Accepted { order_id: u64 },
    InvalidRequest,
}

pub fn parse_request(frame: &[u8]) -> Result<OrderRequest, ()> {
    // 不接受非法 UTF-8
    let text = std::str::from_utf8(frame).map_err(|_| ())?;

    let mut parts = text.split_whitespace();
    match parts.next() {
        Some("ADD") => {
            let order_id = parts.next().ok_or(())?.parse::<u64>().map_err(|_| ())?;
            let price = parts.next().ok_or(())?.parse::<u64>().map_err(|_| ())?;
            let qty = parts.next().ok_or(())?.parse::<u64>().map_err(|_| ())?;
            if parts.next().is_some() {
                return Err(());
            }

            Ok(OrderRequest::Add {
                order_id,
                price,
                qty,
            })
        }
        Some("CANCEL") => {
            let order_id = parts.next().ok_or(())?.parse::<u64>().map_err(|_| ())?;
            if parts.next().is_some() {
                return Err(());
            }
            Ok(OrderRequest::Cancel { order_id })
        }
        _ => Err(()),
    }
}

// Codec：Response → 带换行符的字节消息
pub fn encode_response(resp: &OrderResponse) -> Vec<u8> {
    match resp {
        OrderResponse::Accepted { order_id } => format!("OK {order_id}\n").into_bytes(),
        OrderResponse::InvalidRequest => b"ERR Invalid Request\n".to_vec(),
    }
}

// 模拟业务处理：不修改任何订单状态
pub fn mock_handle(request: OrderRequest) -> OrderResponse {
    match request {
        OrderRequest::Add { order_id, .. } => OrderResponse::Accepted { order_id },

        OrderRequest::Cancel { order_id } => OrderResponse::Accepted { order_id },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_add_request() {
        let request = parse_request(b"ADD 1001 200 10").unwrap();

        assert_eq!(
            request,
            OrderRequest::Add {
                order_id: 1001,
                price: 200,
                qty: 10,
            }
        );
    }

    #[test]
    fn reject_extra_fields() {
        let result = parse_request(b"CANCEL 1001 EXTRA");

        assert!(result.is_err());
    }

    #[test]
    fn encode_accepted_response() {
        let response = OrderResponse::Accepted {
            order_id: 1001,
        };

        assert_eq!(
            encode_response(&response),
            b"OK 1001\n"
        );
    }
}