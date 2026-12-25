use crate::{models::*, types::ClientError, ws_client::WsClient};
pub struct LiquidationsNamespace<'a> {
    pub ws_client: &'a WsClient,
}
impl<'a> LiquidationsNamespace<'a> {
    pub fn new(ws_client: &'a WsClient) -> Self {
        Self { ws_client }
    }
    pub async fn liquidate(
        &self,
        params: PrivateLiquidateRequest,
    ) -> Result<PrivateLiquidateResponse, ClientError> {
        self.ws_client.send_rpc("private/liquidate", &params).await
    }
    pub async fn get_liquidation_history(
        &self,
        params: GetLiquidationHistoryRequest,
    ) -> Result<LiquidationHistoryResult, ClientError> {
        self.ws_client.send_rpc("public/get_liquidation_history", &params).await
    }
    pub async fn get_live_auctions(
        &self,
    ) -> Result<PublicGetLiveAuctionsResponse, ClientError> {
        self.ws_client.send_rpc("public/get_live_auctions", serde_json::json!({})).await
    }
    pub async fn margin_watch(
        &self,
        params: MarginWatchRequest,
    ) -> Result<PublicMarginWatchResponse, ClientError> {
        self.ws_client.send_rpc("public/margin_watch", &params).await
    }
}
