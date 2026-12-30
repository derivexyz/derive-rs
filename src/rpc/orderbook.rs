use crate::{models::*, types::ClientError, ws_client::WsClient};
pub struct OrderbookNamespace<'a> {
    pub ws_client: &'a WsClient,
}
impl<'a> OrderbookNamespace<'a> {
    pub fn new(ws_client: &'a WsClient) -> Self {
        Self { ws_client }
    }
    pub async fn batch_order(
        &self,
        params: BatchOrderRequest,
    ) -> Result<BatchOrderResponse, ClientError> {
        self.ws_client.send_rpc("private/batch_order", &params).await
    }
    pub async fn cancel(
        &self,
        params: CancelOrderRequest,
    ) -> Result<Order, ClientError> {
        self.ws_client.send_rpc("private/cancel", &params).await
    }
    pub async fn cancel_algo_order(
        &self,
        params: CancelAlgoOrderRequest,
    ) -> Result<Order, ClientError> {
        self.ws_client.send_rpc("private/cancel_algo_order", &params).await
    }
    pub async fn cancel_all(
        &self,
        params: CancelAllRequest,
    ) -> Result<CancelAllResponse, ClientError> {
        self.ws_client.send_rpc("private/cancel_all", &params).await
    }
    pub async fn cancel_all_algo_orders(
        &self,
        params: CancelAllAlgoOrdersRequest,
    ) -> Result<CancelAllAlgoOrdersResponse, ClientError> {
        self.ws_client.send_rpc("private/cancel_all_algo_orders", &params).await
    }
    pub async fn cancel_all_trigger_orders(
        &self,
        params: CancelAllTriggerOrdersRequest,
    ) -> Result<CancelAllTriggerOrdersResponse, ClientError> {
        self.ws_client.send_rpc("private/cancel_all_trigger_orders", &params).await
    }
    pub async fn cancel_by_instrument(
        &self,
        params: CancelByInstrumentRequest,
    ) -> Result<CancelByInstrumentResponse, ClientError> {
        self.ws_client.send_rpc("private/cancel_by_instrument", &params).await
    }
    pub async fn cancel_by_label(
        &self,
        params: CancelByLabelRequest,
    ) -> Result<CancelByLabelResponse, ClientError> {
        self.ws_client.send_rpc("private/cancel_by_label", &params).await
    }
    pub async fn cancel_by_nonce(
        &self,
        params: CancelByNonceRequest,
    ) -> Result<CancelByNonceResponse, ClientError> {
        self.ws_client.send_rpc("private/cancel_by_nonce", &params).await
    }
    pub async fn cancel_trigger_order(
        &self,
        params: CancelTriggerOrderRequest,
    ) -> Result<Order, ClientError> {
        self.ws_client.send_rpc("private/cancel_trigger_order", &params).await
    }
    pub async fn get_algo_orders(
        &self,
        params: GetAlgoOrdersRequest,
    ) -> Result<Vec<Order>, ClientError> {
        self.ws_client.send_rpc("private/get_algo_orders", &params).await
    }
    pub async fn get_open_orders(
        &self,
        params: GetOpenOrdersRequest,
    ) -> Result<AggregatedOrdersResult, ClientError> {
        self.ws_client.send_rpc("private/get_open_orders", &params).await
    }
    pub async fn get_order(
        &self,
        params: GetOrderRequest,
    ) -> Result<Order, ClientError> {
        self.ws_client.send_rpc("private/get_order", &params).await
    }
    pub async fn get_trigger_orders(
        &self,
        params: GetTriggerOrdersRequest,
    ) -> Result<AggregatedTriggerOrdersResult, ClientError> {
        self.ws_client.send_rpc("private/get_trigger_orders", &params).await
    }
    pub async fn order(
        &self,
        params: CreateOrderRequest,
    ) -> Result<OrderCreatedResponse, ClientError> {
        self.ws_client.send_rpc("private/order", &params).await
    }
    pub async fn order_debug(
        &self,
        params: CreateOrderRequest,
    ) -> Result<OrderDebugResponse, ClientError> {
        self.ws_client.send_rpc("private/order_debug", &params).await
    }
    pub async fn order_quote(
        &self,
        params: OrderQuoteRequest,
    ) -> Result<OrderQuoteResponse, ClientError> {
        self.ws_client.send_rpc("private/order_quote", &params).await
    }
    pub async fn replace(
        &self,
        params: ReplaceOrderRequest,
    ) -> Result<ReplaceOrderResponse, ClientError> {
        self.ws_client.send_rpc("private/replace", &params).await
    }
    pub async fn public_order_quote(
        &self,
        params: OrderQuoteRequest,
    ) -> Result<OrderQuoteResponse, ClientError> {
        self.ws_client.send_rpc("public/order_quote", &params).await
    }
}
