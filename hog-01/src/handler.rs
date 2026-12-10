use crate::protocol::{
    OrderRequest,
    OrderResponse,
};

pub fn mock_handle(
    request: OrderRequest,
    seq: u64,
) -> OrderResponse {
    match request {
        OrderRequest::Add { order_id, .. } => {
            OrderResponse::Accepted {
                order_id,
                seq,
            }
        }

        OrderRequest::Cancel { order_id } => {
            OrderResponse::Accepted {
                order_id,
                seq,
            }
        }
    }
}